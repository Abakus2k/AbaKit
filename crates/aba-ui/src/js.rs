//! What the browser offers and web-sys has no stable type for (the position, the wake lock, the
//! permission of a sensor), reached by name.

use js_sys::{Array, Function, Promise, Reflect};
use wasm_bindgen::prelude::*;

use crate::util::in_browser;

/// The property `name` of `on`; none when it is missing, `undefined` or `null`.
pub(crate) fn get(on: &JsValue, name: &str) -> Option<JsValue> {
    if !on.is_object() && !on.is_function() {
        return None;
    }
    Reflect::get(on, &JsValue::from_str(name))
        .ok()
        .filter(|value| !value.is_undefined() && !value.is_null())
}

/// A property that is a number.
pub(crate) fn number(on: &JsValue, name: &str) -> Option<f64> {
    get(on, name)?.as_f64().filter(|value| value.is_finite())
}

/// Calls the method `name`. An error it throws and a method that is missing are none.
pub(crate) fn call(on: &JsValue, name: &str, args: &[JsValue]) -> Option<JsValue> {
    let method: Function = get(on, name)?.dyn_into().ok()?;
    let list = Array::new();
    for arg in args {
        list.push(arg);
    }
    method.apply(on, &list).ok()
}

/// Calls a method that answers with a promise; one that answers with nothing counts as done.
pub(crate) fn call_promise(on: &JsValue, name: &str, args: &[JsValue]) -> Option<Promise> {
    let answer = call(on, name, args)?;
    Some(match answer.dyn_into::<Promise>() {
        Ok(promise) => promise,
        Err(value) => Promise::resolve(&value),
    })
}

/// The window, in a browser.
pub(crate) fn window() -> Option<JsValue> {
    if in_browser() {
        web_sys::window().map(JsValue::from)
    } else {
        None
    }
}

pub(crate) fn navigator() -> Option<JsValue> {
    get(&window()?, "navigator")
}

/// Whether the page has a secure address, which the sensors and the wake lock ask for.
pub(crate) fn is_secure() -> bool {
    window()
        .and_then(|w| get(&w, "isSecureContext"))
        .is_some_and(|v| v.is_truthy())
}

/// An object with the given properties.
pub(crate) fn object(entries: &[(&str, JsValue)]) -> JsValue {
    let object = js_sys::Object::new();
    for (name, value) in entries {
        let _ = Reflect::set(&object, &JsValue::from_str(name), value);
    }
    object.into()
}
