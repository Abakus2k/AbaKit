//! Where the device is and where it looks (0.10.0), as signals with a state each, and the button
//! that asks for them.
//!
//! Markup: docs/markup-contract.md, section 5i, and the fixtures `tools/access*`. A phone shows its
//! question only after a press, so nothing asks by itself: [`AccessButton`] (or any click handler)
//! runs [`DeviceAccess::ask`]. Both need a secure address (https, or localhost).

use aba_core::bearing::compass_heading;
use leptos::leptos_dom::helpers::TimeoutHandle;
use leptos::prelude::*;
use leptos::reactive::owner::LocalStorage;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{JsFuture, spawn_local};

use super::button::Button;
use super::common::class_attr;
use crate::icon::{Icon, icon as draw};
use crate::js;
use crate::lang::texts;
use crate::util::after_cancellable;

/// How long a compass may say nothing before the device counts as one without it.
const SILENT_MS: f64 = 3000.0;

/// How a part of the device answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AccessState {
    /// Nobody asked yet, or it was switched off.
    #[default]
    NotAsked,
    /// The question is open, or the first value has not come.
    Asking,
    /// Values come.
    Granted,
    /// The person or the browser said no.
    Refused,
    /// The device or the browser does not have it, or cannot tell it now.
    Unavailable,
    /// The page has no secure address.
    NotSecure,
}

impl AccessState {
    /// The class of the state beside `.access`.
    pub const fn class(self) -> &'static str {
        match self {
            AccessState::NotAsked => "not-asked",
            AccessState::Asking => "asking",
            AccessState::Granted => "granted",
            AccessState::Refused => "refused",
            AccessState::Unavailable => "unavailable",
            AccessState::NotSecure => "not-secure",
        }
    }

    /// The built-in sentence of the state.
    pub fn sentence(self, texts: &aba_core::Texts) -> &'static str {
        let t = texts.tools;
        match self {
            AccessState::NotAsked => t.access_not_asked,
            AccessState::Asking => t.access_asking,
            AccessState::Granted => t.access_granted,
            AccessState::Refused => t.access_refused,
            AccessState::Unavailable => t.access_unavailable,
            AccessState::NotSecure => t.access_not_secure,
        }
    }

    const fn icon(self) -> Option<Icon> {
        match self {
            AccessState::NotAsked | AccessState::Asking => None,
            AccessState::Granted => Some(Icon::Check),
            AccessState::Refused | AccessState::Unavailable | AccessState::NotSecure => {
                Some(Icon::Warning)
            }
        }
    }
}

/// The switch of a sensor: its state, and what turns it on and off.
#[derive(Clone, Copy)]
pub struct DeviceAccess {
    pub state: Signal<AccessState>,
    /// Whether it listens. A position that cannot be found now is `Unavailable` and still on: it
    /// comes back by itself.
    pub on: Signal<bool>,
    /// Asks the device. Call it in the handler of a press.
    pub ask: Callback<()>,
    /// Stops listening; the battery thanks.
    pub stop: Callback<()>,
}

/// One position of the device.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeviceFix {
    /// Degrees north and east.
    pub lat: f64,
    pub lon: f64,
    /// The radius in metres it is within, with 95 %.
    pub accuracy: f64,
    /// Metres above the ellipsoid, where the device knows it.
    pub altitude: Option<f64>,
    /// Metres a second, where the device knows it.
    pub speed: Option<f64>,
    /// When it was measured (`Date.now()`).
    pub at_ms: f64,
}

/// The device's own position.
#[derive(Clone, Copy)]
pub struct DevicePosition {
    pub access: DeviceAccess,
    /// The last position; it stays while the device has lost it (then the state says so, and
    /// `at_ms` how old it is).
    pub fix: Signal<Option<DeviceFix>>,
}

/// The device's own compass heading.
#[derive(Clone, Copy)]
pub struct DeviceHeading {
    pub access: DeviceAccess,
    /// Whole degrees clockwise from north: where the upper edge of the screen points, or the back
    /// of a phone that is held upright.
    pub heading: Signal<Option<f64>>,
    /// How many degrees it may be wrong by, where the device says so (iPhones do).
    pub accuracy: Signal<Option<f64>>,
}

/// A place for what must live as long as the view: closures, a watch's number.
type Kept<T> = StoredValue<Option<T>, LocalStorage>;

fn kept<T: 'static>() -> Kept<T> {
    StoredValue::new_local(None)
}

/// A fix of a browser's `GeolocationPosition`.
fn read_fix(position: &JsValue) -> Option<DeviceFix> {
    let coords = js::get(position, "coords")?;
    Some(DeviceFix {
        lat: js::number(&coords, "latitude")?,
        lon: js::number(&coords, "longitude")?,
        accuracy: js::number(&coords, "accuracy")?,
        altitude: js::number(&coords, "altitude"),
        speed: js::number(&coords, "speed"),
        at_ms: js::number(position, "timestamp").unwrap_or_else(crate::util::now_ms),
    })
}

/// The position of the device: nothing happens until its `access.ask` runs. It stops when the
/// calling view goes.
///
/// ```ignore
/// let place = use_device_position();
/// view! {
///     <AccessButton label="Use my position" access=place.access />
///     {move || place.fix.get().map(|f| format!("{:.5}, {:.5}", f.lat, f.lon))}
/// }
/// ```
pub fn use_device_position() -> DevicePosition {
    type Told = Closure<dyn FnMut(JsValue)>;
    let state = RwSignal::new(AccessState::NotAsked);
    let on = RwSignal::new(false);
    let fix = RwSignal::new(None::<DeviceFix>);
    let watch: Kept<(JsValue, JsValue, Told, Told)> = kept();
    let stop = move || {
        if let Some((geolocation, id, ..)) = watch.try_update_value(Option::take).flatten() {
            js::call(&geolocation, "clearWatch", &[id]);
        }
        on.try_set(false);
    };
    let ask = move || {
        stop();
        if !js::is_secure() {
            state.set(AccessState::NotSecure);
            return;
        }
        let Some(geolocation) = js::navigator().and_then(|n| js::get(&n, "geolocation")) else {
            state.set(AccessState::Unavailable);
            return;
        };
        state.set(AccessState::Asking);
        let told = Told::new(move |position: JsValue| {
            if let Some(now) = read_fix(&position) {
                fix.try_set(Some(now));
                state.try_set(AccessState::Granted);
            }
        });
        let failed = Told::new(move |error: JsValue| {
            // 1 is a no; 2 and 3 are a position that cannot be found now: the watch goes on.
            let refused = js::number(&error, "code") == Some(1.0);
            if refused {
                on.try_set(false);
            }
            state.try_set(if refused {
                AccessState::Refused
            } else {
                AccessState::Unavailable
            });
        });
        let options = js::object(&[
            ("enableHighAccuracy", JsValue::TRUE),
            ("maximumAge", JsValue::from_f64(1000.0)),
        ]);
        let args = [told.as_ref().clone(), failed.as_ref().clone(), options];
        match js::call(&geolocation, "watchPosition", &args) {
            Some(id) => {
                watch.set_value(Some((geolocation, id, told, failed)));
                on.set(true);
            }
            None => state.set(AccessState::Unavailable),
        }
    };
    on_cleanup(stop);
    DevicePosition {
        access: DeviceAccess {
            state: state.into(),
            on: on.into(),
            ask: Callback::new(move |()| ask()),
            stop: Callback::new(move |()| {
                stop();
                state.set(AccessState::NotAsked);
                fix.set(None);
            }),
        },
        fix: fix.into(),
    }
}

/// The heading and its accuracy in a `deviceorientation` event; none in one that is not measured
/// against the earth.
fn read_heading(event: &JsValue) -> Option<(f64, Option<f64>)> {
    let turned = js::window()
        .and_then(|w| js::get(&w, "screen"))
        .and_then(|s| js::get(&s, "orientation"))
        .and_then(|o| js::number(&o, "angle"))
        .unwrap_or(0.0);
    if let Some(heading) = js::number(event, "webkitCompassHeading") {
        let accuracy = js::number(event, "webkitCompassAccuracy").filter(|a| *a >= 0.0);
        return Some((aba_core::bearing::normal(heading + turned), accuracy));
    }
    if !js::get(event, "absolute").is_some_and(|v| v.is_truthy()) {
        return None;
    }
    let angle = |name| js::number(event, name);
    compass_heading(angle("alpha")?, angle("beta")?, angle("gamma")?, turned).map(|h| (h, None))
}

/// The compass heading of the device: nothing happens until its `access.ask` runs. It stops when
/// the calling view goes.
pub fn use_device_heading() -> DeviceHeading {
    type Told = Closure<dyn FnMut(JsValue)>;
    let state = RwSignal::new(AccessState::NotAsked);
    let on = RwSignal::new(false);
    let heading = RwSignal::new(None::<f64>);
    let accuracy = RwSignal::new(None::<f64>);
    let listener: Kept<(&'static str, Told)> = kept();
    let silence: Kept<TimeoutHandle> = kept();
    // A later ask or a stop makes the answer of an earlier one void.
    let turn = StoredValue::new(0_u32);
    let stop = move || {
        turn.try_update_value(|n| *n += 1);
        if let Some(timer) = silence.try_update_value(Option::take).flatten() {
            timer.clear();
        }
        if let Some((name, told)) = listener.try_update_value(Option::take).flatten()
            && let Some(window) = js::window()
        {
            let args = [JsValue::from_str(name), told.as_ref().clone()];
            js::call(&window, "removeEventListener", &args);
        }
        on.try_set(false);
    };
    let listen = move || {
        let Some(window) = js::window() else {
            return;
        };
        let absolute = JsValue::from_str("ondeviceorientationabsolute");
        let name = if js_sys::Reflect::has(&window, &absolute).unwrap_or(false) {
            "deviceorientationabsolute"
        } else {
            "deviceorientation"
        };
        let told = Told::new(move |event: JsValue| {
            let Some((now, within)) = read_heading(&event) else {
                return;
            };
            // Whole degrees: a sensor tells sixty times a second what nobody sees.
            let now = now.round() % 360.0;
            if heading.try_get_untracked().flatten() != Some(now) {
                heading.try_set(Some(now));
            }
            if accuracy.try_get_untracked().flatten() != within {
                accuracy.try_set(within);
            }
            if state.try_get_untracked() != Some(AccessState::Granted) {
                state.try_set(AccessState::Granted);
            }
        });
        let args = [JsValue::from_str(name), told.as_ref().clone()];
        js::call(&window, "addEventListener", &args);
        listener.try_set_value(Some((name, told)));
        silence.try_set_value(after_cancellable(SILENT_MS, move || {
            if state.try_get_untracked() == Some(AccessState::Asking) {
                state.try_set(AccessState::Unavailable);
            }
        }));
    };
    let ask = move || {
        stop();
        if !js::is_secure() {
            state.set(AccessState::NotSecure);
            return;
        }
        let Some(event) = js::window().and_then(|w| js::get(&w, "DeviceOrientationEvent")) else {
            state.set(AccessState::Unavailable);
            return;
        };
        state.set(AccessState::Asking);
        on.set(true);
        if js::get(&event, "requestPermission").is_none() {
            listen();
            return;
        }
        let Some(answer) = js::call_promise(&event, "requestPermission", &[]) else {
            state.set(AccessState::Refused);
            on.set(false);
            return;
        };
        let mine = turn.get_value();
        spawn_local(async move {
            let answer = JsFuture::from(answer).await;
            if turn.try_get_value() != Some(mine) {
                return;
            }
            if answer.is_ok_and(|a| a.as_string().as_deref() == Some("granted")) {
                listen();
            } else {
                state.try_set(AccessState::Refused);
                on.try_set(false);
            }
        });
    };
    on_cleanup(stop);
    DeviceHeading {
        access: DeviceAccess {
            state: state.into(),
            on: on.into(),
            ask: Callback::new(move |()| ask()),
            stop: Callback::new(move |()| {
                stop();
                state.set(AccessState::NotAsked);
                heading.set(None);
                accuracy.set(None);
            }),
        },
        heading: heading.into(),
        accuracy: accuracy.into(),
    }
}

/// The button that switches a sensor on and off, with what became of it in a sentence under it.
///
/// ```ignore
/// <AccessButton label="Use the compass" access=compass.access />
/// ```
#[component]
pub fn AccessButton(
    /// What it switches on ("Use my position").
    #[prop(into)]
    label: Signal<String>,
    access: DeviceAccess,
    /// More about it while it is on, after the sentence ("Accurate to 5 m.").
    #[prop(optional, into)]
    detail: MaybeProp<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let state = access.state;
    let own = move || format!("access {}", state.get().class());
    view! {
        <div class=move || class_attr(own(), class)()>
            <Button
                label=label
                pressed=Signal::derive(move || Some(access.on.get()))
                on_click=Callback::new(move |()| {
                    if access.on.get_untracked() { access.stop.run(()) } else { access.ask.run(()) }
                })
            />
            <p class="access-state" role="status">
                {move || state.get().icon().map(draw)}
                <span>
                    {move || {
                        let sentence = state.get().sentence(texts());
                        match detail.get().filter(|_| state.get() == AccessState::Granted) {
                            Some(detail) => format!("{sentence} {detail}"),
                            None => sentence.to_string(),
                        }
                    }}
                </span>
            </p>
        </div>
    }
}
