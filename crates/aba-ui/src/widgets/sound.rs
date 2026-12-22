//! Short sounds and spoken phrases, one after the other (0.10.0): [`SoundCues`], which an app makes
//! once, and [`SoundControls`], its switch, its volume and its test button.
//!
//! Markup: docs/markup-contract.md, section 5i, and the fixture `tools/sound`. The tones are made in
//! the browser and a phrase is read by a voice of the device, so both work without a network; where
//! the device has no voice of its own for the language, two tones take the phrase's place. A browser
//! plays nothing before a person pressed something on the page: the test button is that press.

use std::cell::RefCell;
use std::collections::VecDeque;

use leptos::leptos_dom::helpers::TimeoutHandle;
use leptos::prelude::*;
use leptos::reactive::owner::LocalStorage;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{JsFuture, spawn_local};

use super::button::Button;
use super::common::class_attr;
use super::slider::Slider;
use crate::form::{Bind, Checkbox};
use crate::icon::{Icon, icon as draw};
use crate::lang::{Lang, texts, use_lang};
use crate::util::{after_cancellable, in_browser, now_ms, uid};

/// How many cues wait at most; the oldest goes.
const MOST_WAITING: usize = 8;
/// A cue that waited longer than this is not played any more: what it says is over.
const STALE_MS: f64 = 10_000.0;
/// The silence between two tones of one cue, and between two cues.
const PAUSE_MS: f64 = 120.0;

/// A tone, once or a few times.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tone {
    hertz: f64,
    ms: f64,
    times: u32,
}

impl Tone {
    /// `hertz` high (100 to 8,000; 880 is heard well) and `ms` long (up to 5 seconds).
    pub fn new(hertz: f64, ms: f64) -> Tone {
        let sound = |v: f64, low: f64, high: f64| if v.is_nan() { low } else { v.clamp(low, high) };
        Tone {
            hertz: sound(hertz, 100.0, 8000.0),
            ms: sound(ms, 30.0, 5000.0),
            times: 1,
        }
    }

    /// So many times (up to 10), with a short silence between.
    pub fn times(mut self, times: u32) -> Tone {
        self.times = times.clamp(1, 10);
        self
    }

    /// How long it takes, with its silences.
    fn total_ms(self) -> f64 {
        f64::from(self.times) * (self.ms + PAUSE_MS)
    }
}

/// Something to hear.
#[derive(Debug, Clone, PartialEq)]
pub enum Cue {
    Tone(Tone),
    /// A phrase, read in the app's language.
    Say(String),
}

impl From<Tone> for Cue {
    fn from(tone: Tone) -> Cue {
        Cue::Tone(tone)
    }
}

/// Whether sounds are heard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SoundState {
    /// Nothing was played yet.
    #[default]
    Untried,
    /// The browser waits for a press on the page.
    Waiting,
    Ready,
    Unavailable,
}

/// The cues that wait, with the time each came.
#[derive(Debug, Default)]
struct Queue(VecDeque<(Cue, f64)>);

impl Queue {
    fn push(&mut self, cue: Cue, now: f64) {
        if self.0.len() >= MOST_WAITING {
            self.0.pop_front();
        }
        self.0.push_back((cue, now));
    }

    fn next(&mut self, now: f64) -> Option<Cue> {
        while let Some((cue, came)) = self.0.pop_front() {
            if now - came <= STALE_MS {
                return Some(cue);
            }
        }
        None
    }
}

thread_local! {
    /// The page's one audio context, and the tones that sound now.
    static AUDIO: RefCell<Option<web_sys::AudioContext>> = const { RefCell::new(None) };
    static SOUNDING: RefCell<Vec<web_sys::OscillatorNode>> = const { RefCell::new(Vec::new()) };
}

/// The page's audio context, made at the first use; none where the browser has none.
fn audio() -> Option<web_sys::AudioContext> {
    if !in_browser() {
        return None;
    }
    AUDIO.with_borrow_mut(|audio| {
        if audio.is_none() {
            *audio = web_sys::AudioContext::new().ok();
        }
        audio.clone()
    })
}

fn is_running(audio: &web_sys::AudioContext) -> bool {
    audio.state() == web_sys::AudioContextState::Running
}

/// Writes one tone's beeps into the context.
fn sound(audio: &web_sys::AudioContext, tone: Tone, volume: f64) -> Result<(), JsValue> {
    // What is twice as loud to an ear is more than twice as strong.
    let strong = (volume * volume) as f32;
    let start = audio.current_time() + 0.01;
    for k in 0..tone.times {
        let from = start + f64::from(k) * (tone.ms + PAUSE_MS) / 1000.0;
        let to = from + tone.ms / 1000.0;
        let (wave, gain) = (audio.create_oscillator()?, audio.create_gain()?);
        wave.frequency().set_value(tone.hertz as f32);
        // Rising and falling in a hundredth of a second: a hard edge clicks.
        let level = gain.gain();
        level.set_value_at_time(0.0, from)?;
        level.linear_ramp_to_value_at_time(strong, from + 0.01)?;
        level.set_value_at_time(strong, to - 0.01)?;
        level.linear_ramp_to_value_at_time(0.0, to)?;
        wave.connect_with_audio_node(&gain)?;
        gain.connect_with_audio_node(&audio.destination())?;
        wave.start_with_when(from)?;
        wave.stop_with_when(to + 0.01)?;
        SOUNDING.with_borrow_mut(|all| all.push(wave));
    }
    Ok(())
}

fn speech() -> Option<web_sys::SpeechSynthesis> {
    if !in_browser() {
        return None;
    }
    web_sys::window()?.speech_synthesis().ok()
}

/// A voice of the device itself for `lang`: one that needs a server is no voice in a field.
fn own_voice(
    speech: &web_sys::SpeechSynthesis,
    lang: Lang,
) -> Option<web_sys::SpeechSynthesisVoice> {
    speech
        .get_voices()
        .iter()
        .filter_map(|v| v.dyn_into::<web_sys::SpeechSynthesisVoice>().ok())
        .find(|v| v.local_service() && v.lang().to_lowercase().starts_with(lang.code()))
}

type Kept<T> = StoredValue<Option<T>, LocalStorage>;

/// What an app plays its sounds through: `Copy`, made once (`SoundCues::new()`) and provided as
/// context or passed on. Two cues never sound at the same time.
///
/// ```ignore
/// let cues = SoundCues::new();
/// cues.play(Tone::new(880.0, 200.0).times(2));
/// cues.say("Valve open");
/// view! { <SoundControls cues /> }
/// ```
#[derive(Clone, Copy)]
pub struct SoundCues {
    /// Nothing is heard and nothing waits while it is true.
    pub muted: RwSignal<bool>,
    /// From 0 to 1.
    pub volume: RwSignal<f64>,
    state: RwSignal<SoundState>,
    /// A cue sounds now.
    playing: RwSignal<bool>,
    lang: Signal<Lang>,
    queue: StoredValue<Queue>,
    /// Counts up with each cue and each stop, so the end of a stopped one means nothing.
    turn: StoredValue<u32>,
    timer: Kept<TimeoutHandle>,
    phrase: Kept<(web_sys::SpeechSynthesisUtterance, Closure<dyn FnMut()>)>,
}

impl Default for SoundCues {
    fn default() -> Self {
        SoundCues::new()
    }
}

impl SoundCues {
    /// On, at seven tenths of the volume.
    pub fn new() -> SoundCues {
        SoundCues::with(RwSignal::new(false), RwSignal::new(0.7))
    }

    /// With the app's own signals, for example ones it stores.
    pub fn with(muted: RwSignal<bool>, volume: RwSignal<f64>) -> SoundCues {
        let cues = SoundCues {
            muted,
            volume,
            state: RwSignal::new(SoundState::Untried),
            playing: RwSignal::new(false),
            lang: use_lang(),
            queue: StoredValue::new(Queue::default()),
            turn: StoredValue::new(0),
            timer: StoredValue::new_local(None),
            phrase: StoredValue::new_local(None),
        };
        // The list of voices comes some time after it was asked for the first time.
        if let Some(speech) = speech() {
            let _ = speech.get_voices();
        }
        Effect::new(move |_| {
            if muted.get() {
                cues.stop();
            }
        });
        on_cleanup(move || cues.stop());
        cues
    }

    pub fn state(self) -> Signal<SoundState> {
        self.state.into()
    }

    /// Whether a cue sounds now.
    pub fn playing(self) -> Signal<bool> {
        self.playing.into()
    }

    /// Plays `cue` after the ones that wait. Muted, it is dropped.
    pub fn play(self, cue: impl Into<Cue>) {
        if self.muted.try_get_untracked().unwrap_or(true) || !in_browser() {
            return;
        }
        self.queue
            .try_update_value(|q| q.push(cue.into(), now_ms()));
        self.wake();
    }

    /// Reads a phrase aloud after the cues that wait.
    pub fn say(self, phrase: impl Into<String>) {
        self.play(Cue::Say(phrase.into()));
    }

    /// Ends what sounds and forgets what waits.
    pub fn stop(self) {
        self.queue.try_update_value(|q| q.0.clear());
        self.quiet();
    }

    fn quiet(self) {
        self.turn.try_update_value(|n| *n += 1);
        if let Some(timer) = self.timer.try_update_value(Option::take).flatten() {
            timer.clear();
        }
        for wave in SOUNDING.with_borrow_mut(std::mem::take) {
            // A tone that is over cannot be stopped again: nothing to do then.
            #[allow(deprecated)]
            let _ = wave.stop();
            let _ = wave.disconnect();
        }
        if let Some((phrase, _over)) = self.phrase.try_update_value(Option::take).flatten() {
            // The browser tells the end of a cancelled phrase later, when `_over` is gone.
            phrase.set_onend(None);
            phrase.set_onerror(None);
            if let Some(speech) = speech() {
                speech.cancel();
            }
        }
        self.playing.try_set(false);
    }

    /// Starts the next cue once the browser lets the page sound.
    fn wake(self) {
        let Some(audio) = audio() else {
            self.state.try_set(SoundState::Unavailable);
            return;
        };
        if is_running(&audio) {
            self.state.try_set(SoundState::Ready);
            self.next();
            return;
        }
        if self.state.try_get_untracked() != Some(SoundState::Waiting) {
            self.state.try_set(SoundState::Waiting);
        }
        // Resolved at once after a press, else when one comes.
        let Ok(running) = audio.resume() else {
            return;
        };
        spawn_local(async move {
            if JsFuture::from(running).await.is_ok() && is_running(&audio) {
                self.state.try_set(SoundState::Ready);
                self.next();
            }
        });
    }

    fn next(self) {
        if self.playing.try_get_untracked().unwrap_or(true) {
            return;
        }
        let Some(cue) = self.queue.try_update_value(|q| q.next(now_ms())).flatten() else {
            return;
        };
        self.quiet();
        self.playing.try_set(true);
        let volume = self.volume.get_untracked().clamp(0.0, 1.0);
        match cue {
            Cue::Tone(tone) => self.tone(tone, volume),
            Cue::Say(phrase) => self.phrase(&phrase, volume),
        }
    }

    /// `turn`'s cue is over: the next one.
    fn done(self, turn: u32) {
        if self.turn.try_get_value() == Some(turn) {
            self.playing.try_set(false);
            self.next();
        }
    }

    fn done_after(self, ms: f64) {
        let turn = self.turn.get_value();
        self.timer
            .set_value(after_cancellable(ms, move || self.done(turn)));
    }

    fn tone(self, tone: Tone, volume: f64) {
        let sounds = audio().is_some_and(|audio| sound(&audio, tone, volume).is_ok());
        if !sounds {
            self.state.try_set(SoundState::Unavailable);
        }
        self.done_after(tone.total_ms());
    }

    fn phrase(self, phrase: &str, volume: f64) {
        let lang = self.lang.get_untracked();
        let voice = speech().and_then(|s| own_voice(&s, lang).map(|voice| (s, voice)));
        let made = web_sys::SpeechSynthesisUtterance::new_with_text(phrase);
        let (Some((speech, voice)), Ok(made)) = (voice, made) else {
            self.tone(Tone::new(660.0, 150.0).times(2), volume);
            return;
        };
        made.set_voice(Some(&voice));
        made.set_lang(&voice.lang());
        made.set_volume(volume as f32);
        let turn = self.turn.get_value();
        let over = Closure::<dyn FnMut()>::new(move || {
            // The timer below is for a browser that never says that it is done.
            after_cancellable(PAUSE_MS, move || self.done(turn));
        });
        let handler = over.as_ref().unchecked_ref();
        made.set_onend(Some(handler));
        made.set_onerror(Some(handler));
        speech.speak(&made);
        self.phrase.set_value(Some((made, over)));
        self.done_after(3000.0 + 150.0 * phrase.chars().count() as f64);
    }
}

/// The switch, the volume and the test button of an app's sounds.
#[component]
pub fn SoundControls(
    cues: SoundCues,
    /// What the test button plays; one tone without it.
    #[prop(optional, into)]
    test: Option<Cue>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let id = uid("sound");
    let state = cues.state;
    let on = Bind::new(
        Signal::derive(move || !cues.muted.get()),
        move |on: bool| cues.muted.set(!on),
    );
    let percent = Bind::new(
        Signal::derive(move || (cues.volume.get() * 100.0).round()),
        move |percent: f64| cues.volume.set(percent / 100.0),
    );
    let muted = Signal::derive(move || cues.muted.get());
    let test = test.unwrap_or(Cue::Tone(Tone::new(880.0, 250.0)));
    view! {
        <div
            class=class_attr("sound", class)
            role="group"
            aria-label=move || texts().tools.sound
        >
            <Checkbox
                label=Signal::derive(move || texts().tools.sound.to_string())
                bind=on
                switch=true
                id=id
            />
            <Slider
                label=Signal::derive(move || texts().tools.volume.to_string())
                bind=percent
                step=5.0
                unit="%"
                disabled=muted
            />
            <Button
                label=Signal::derive(move || texts().tools.test_sound.to_string())
                icon=Icon::Speaker
                disabled=muted
                on_click=Callback::new(move |()| cues.play(test.clone()))
            />
            <p class="access-state" role="status">
                {move || {
                    matches!(state.get(), SoundState::Waiting | SoundState::Unavailable)
                        .then(|| draw(Icon::Warning))
                }}
                <span>
                    {move || {
                        let t = texts().tools;
                        match state.get() {
                            SoundState::Waiting => t.sound_waiting,
                            SoundState::Unavailable => t.sound_unavailable,
                            SoundState::Untried | SoundState::Ready => "",
                        }
                    }}
                </span>
            </p>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_oldest_goes_when_too_many_wait_and_a_stale_one_is_skipped() {
        let mut queue = Queue::default();
        for k in 0..10 {
            queue.push(Cue::Say(k.to_string()), f64::from(k) * 1000.0);
        }
        // 0 and 1 had no room; 2 is older than ten seconds at 12.5 s.
        assert_eq!(queue.next(12_500.0), Some(Cue::Say("3".into())));
        assert_eq!(queue.next(12_500.0), Some(Cue::Say("4".into())));
        assert_eq!(queue.next(99_000.0), None);
        assert!(queue.0.is_empty());
    }

    #[test]
    fn a_tone_has_bounds() {
        let odd = Tone::new(f64::NAN, 1e9).times(0);
        assert_eq!((odd.hertz, odd.ms, odd.times), (100.0, 5000.0, 1));
        let twice = Tone::new(880.0, 200.0).times(2);
        assert_eq!(twice.total_ms(), 640.0);
    }

    #[test]
    fn nothing_is_played_on_the_host() {
        let owner = Owner::new();
        owner.with(|| {
            let cues = SoundCues::with(RwSignal::new(false), RwSignal::new(1.0));
            cues.say("Hello");
            assert_eq!(cues.state().get_untracked(), SoundState::Untried);
            assert!(!cues.playing().get_untracked());
        });
    }
}
