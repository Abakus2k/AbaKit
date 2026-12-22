//! A screen that stays on, and a page that fills it (0.10.0): [`KeepAwake`] and
//! [`FullScreenButton`]. A browser may refuse either, so each says what became of it.
//!
//! Markup: docs/markup-contract.md, section 5i, and the fixtures `tools/keep-awake*` and
//! `tools/full-screen`.

use leptos::ev;
use leptos::prelude::*;
use leptos::reactive::owner::LocalStorage;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{JsFuture, spawn_local};

use super::button::Button;
use super::common::class_attr;
use crate::form::{Bind, Checkbox};
use crate::icon::{Icon, icon as draw};
use crate::js;
use crate::lang::{text, texts};
use crate::util::{document_of_page, element_by_id};

/// What became of the wish to keep the screen on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AwakeState {
    /// Nobody wishes it.
    #[default]
    Off,
    /// The screen stays on.
    Held,
    /// The browser said no: a low battery, or power saving.
    Refused,
    /// The browser cannot do it, or the page has no secure address.
    Unavailable,
}

impl AwakeState {
    /// The class of the state beside `.awake`.
    pub const fn class(self) -> &'static str {
        match self {
            AwakeState::Off => "off",
            AwakeState::Held => "held",
            AwakeState::Refused => "refused",
            AwakeState::Unavailable => "unavailable",
        }
    }
}

/// Keeps the screen on while `on` is true and the calling view is there. A browser lets go when
/// the page is hidden; it is asked again when the page is back.
pub fn use_keep_awake(on: Signal<bool>) -> Signal<AwakeState> {
    let state = RwSignal::new(AwakeState::Off);
    let lock: StoredValue<Option<JsValue>, LocalStorage> = StoredValue::new_local(None);
    // Every wish and every end of one counts up: an answer that comes later is void.
    let turn = StoredValue::new(0_u32);
    let release = move || {
        turn.try_update_value(|n| *n += 1);
        if let Some(held) = lock.try_update_value(Option::take).flatten() {
            js::call(&held, "release", &[]);
        }
    };
    let ask = move || {
        release();
        let wake_lock = js::navigator().and_then(|n| js::get(&n, "wakeLock"));
        let Some(wake_lock) = wake_lock else {
            state.set(AwakeState::Unavailable);
            return;
        };
        let args = [JsValue::from_str("screen")];
        let Some(answer) = js::call_promise(&wake_lock, "request", &args) else {
            state.set(AwakeState::Refused);
            return;
        };
        let mine = turn.get_value();
        spawn_local(async move {
            let answer = JsFuture::from(answer).await;
            if turn.try_get_value() != Some(mine) {
                if let Ok(late) = answer {
                    js::call(&late, "release", &[]);
                }
                return;
            }
            match answer {
                Ok(held) => {
                    // The browser may let go by itself, as when the battery runs low.
                    let gone = Closure::once_into_js(move || {
                        let hidden = document_of_page().is_some_and(|d| d.hidden());
                        if turn.try_get_value() == Some(mine) && !hidden {
                            state.try_set(AwakeState::Refused);
                        }
                    });
                    let once = js::object(&[("once", JsValue::TRUE)]);
                    js::call(
                        &held,
                        "addEventListener",
                        &[JsValue::from_str("release"), gone, once],
                    );
                    lock.try_set_value(Some(held));
                    state.try_set(AwakeState::Held);
                }
                Err(_) => {
                    state.try_set(AwakeState::Refused);
                }
            }
        });
    };
    if crate::util::in_browser() {
        Effect::new(move |_| {
            if on.get() {
                ask();
            } else {
                release();
                state.set(AwakeState::Off);
            }
        });
        let back = window_event_listener(ev::visibilitychange, move |_| {
            let shown = document_of_page().is_some_and(|d| !d.hidden());
            if shown && on.get_untracked() {
                ask();
            }
        });
        on_cleanup(move || back.remove());
        on_cleanup(release);
    }
    state.into()
}

/// Keeps the screen on while it is shown, and says whether it does; with `bind` as a switch.
///
/// ```ignore
/// <KeepAwake />              // while this view is open
/// <KeepAwake bind=awake />   // a switch
/// ```
#[component]
pub fn KeepAwake(
    /// The switch's value. Without it there is no switch: the screen stays on.
    #[prop(optional, into)]
    bind: Option<Bind<bool>>,
    /// The switch's label.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let on = bind.map_or_else(|| Signal::stored(true), |bind| bind.value);
    let state = use_keep_awake(on);
    let label = crate::lang::text_or(label, |t| t.tools.keep_awake);
    let own = move || format!("awake {}", state.get().class());
    view! {
        <div class=move || class_attr(own(), class)()>
            {bind.map(|bind| view! { <Checkbox label=label bind=bind switch=true /> })}
            <p class="access-state" role="status">
                {move || match state.get() {
                    AwakeState::Off => None,
                    AwakeState::Held => Some(draw(Icon::Check)),
                    AwakeState::Refused | AwakeState::Unavailable => Some(draw(Icon::Warning)),
                }}
                <span>
                    {move || {
                        let t = texts().tools;
                        match state.get() {
                            AwakeState::Off => t.awake_off,
                            AwakeState::Held => t.awake_held,
                            AwakeState::Refused => t.awake_refused,
                            AwakeState::Unavailable => t.awake_unavailable,
                        }
                    }}
                </span>
            </p>
        </div>
    }
}

/// Fills the screen with the page, or with one element of it, and gives it back. Where the browser
/// cannot (iPhones) or does not want to, a sentence says so.
#[component]
pub fn FullScreenButton(
    /// The id of the element that fills the screen; the whole page without it. Sheets and toasts
    /// show over the whole page only.
    #[prop(optional, into)]
    target: MaybeProp<String>,
    /// The button's label; "Full screen" without it.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let full = RwSignal::new(false);
    let refused = RwSignal::new(false);
    // Until the page runs nobody knows; then the browser says whether it can.
    let can = RwSignal::new(true);
    if crate::util::in_browser() {
        let read = move || {
            if let Some(document) = document_of_page() {
                let now = js::get(&document, "fullscreenElement").is_some();
                full.try_set(now);
                if now {
                    refused.try_set(false);
                }
            }
        };
        Effect::new(move |_| {
            let able = document_of_page()
                .and_then(|d| js::get(&d, "fullscreenEnabled"))
                .is_some_and(|v| v.is_truthy());
            can.set(able);
            read();
        });
        let changed = window_event_listener(
            ev::Custom::<web_sys::Event>::new("fullscreenchange"),
            move |_| read(),
        );
        on_cleanup(move || changed.remove());
    }
    let act = move || {
        let Some(document) = document_of_page() else {
            return;
        };
        if !can.get_untracked() {
            return;
        }
        if full.get_untracked() {
            js::call(&document, "exitFullscreen", &[]);
            return;
        }
        let element: Option<JsValue> = match target.get_untracked() {
            Some(id) => element_by_id(&id).map(Into::into),
            None => document.document_element().map(Into::into),
        };
        let answer = element.and_then(|e| js::call_promise(&e, "requestFullscreen", &[]));
        spawn_local(async move {
            let done = match answer {
                Some(answer) => JsFuture::from(answer).await.is_ok(),
                None => false,
            };
            refused.try_set(!done);
        });
    };
    let word = text(|t| t.live.full_screen);
    view! {
        <div class=class_attr("access full-screen", class)>
            <Button
                label=Signal::derive(move || label.get().unwrap_or_else(|| word.get()))
                icon=Signal::derive(move || {
                    Some(if full.get() { Icon::Minimize } else { Icon::Maximize })
                })
                pressed=Signal::derive(move || Some(full.get()))
                disabled=Signal::derive(move || !can.get())
                on_click=Callback::new(move |()| act())
            />
            <p class="access-state" role="status">
                {move || (!can.get() || refused.get()).then(|| draw(Icon::Warning))}
                <span>
                    {move || {
                        let t = texts().tools;
                        match (can.get(), refused.get()) {
                            (false, _) => t.full_screen_unavailable,
                            (true, true) => t.full_screen_refused,
                            _ => "",
                        }
                    }}
                </span>
            </p>
        </div>
    }
}
