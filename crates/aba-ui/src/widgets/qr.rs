//! A text as a QR code (0.10.0): [`QrCode`] on [`aba_core::qr`].
//!
//! Markup: docs/markup-contract.md, section 5i, and the fixtures `tools/qr-code*`, which the maud
//! twin matches but for the copy button. The code is dark on light in every theme: many scanners
//! read no light code on a dark ground.
//!
//! With `size` the drawing is that square whatever the text (the modules scale), and an empty or
//! too long text keeps the square: a dashed frame with the message over it.

use aba_core::fill;
use aba_core::qr::{fixed_px, qr};
use leptos::prelude::*;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{JsFuture, spawn_local};

use super::button::Button;
use super::common::class_attr;
use crate::icon::Icon;
use crate::js;
use crate::lang::texts;
use crate::util::after;

/// How long the button says "Copied".
const SAID_MS: u64 = 3000;

/// Puts `text` on the clipboard: `true` once it is there. A browser gives the clipboard only to a
/// page with a secure address and after a press.
pub async fn copy_text(text: &str) -> bool {
    let clipboard = js::navigator().and_then(|n| js::get(&n, "clipboard"));
    let answer =
        clipboard.and_then(|c| js::call_promise(&c, "writeText", &[JsValue::from_str(text)]));
    match answer {
        Some(answer) => JsFuture::from(answer).await.is_ok(),
        None => false,
    }
}

/// A text or an address as a QR code, with the text itself beside it.
///
/// ```ignore
/// <QrCode label="This page" text=address caption="Open it on another phone" />
/// ```
#[component]
pub fn QrCode(
    /// What the code leads to; it names the picture.
    #[prop(into)]
    label: Signal<String>,
    /// What it says: up to about 2,300 bytes, better under 200.
    #[prop(into)]
    text: Signal<String>,
    /// A line under the code.
    #[prop(optional, into)]
    caption: MaybeProp<String>,
    /// The least size in px; a long text takes more, so its squares stay large enough to scan. A
    /// place that is narrower makes it smaller.
    #[prop(default = 192.0)]
    least: f64,
    /// The side of the drawn square with its empty edge, in px: it is exactly that, whatever the
    /// text, and the modules scale; it wins over `least`. A narrower place makes it smaller, still
    /// square. An empty or too long text keeps the square. Zero, a negative number and one that is
    /// not a number are as no size. Do not make it too small for the text: under about 3 px a
    /// module many cameras fail, and a text of 40 bytes has 37 modules with its edge.
    #[prop(optional)]
    size: Option<f64>,
    /// The text beside the code, with a button that copies it. Leave it out for a text nobody
    /// should read, such as a Wi-Fi password.
    #[prop(default = true)]
    show_text: bool,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let code = Memo::new(move |_| text.with(|text| qr(text)));
    let copied = RwSignal::new(None::<bool>);
    let act = move || {
        let text = text.get_untracked();
        spawn_local(async move {
            copied.try_set(Some(copy_text(&text).await));
            after(SAID_MS, move || {
                if copied.try_get_untracked().flatten() == Some(true) {
                    copied.try_set(None);
                }
            });
        });
    };
    let size = fixed_px(size);
    // What stands in the picture's place when there is none: why, or nothing for an empty text.
    let none = move || {
        view! {
            <p class="qr-none">
                {move || {
                    if text.with(String::is_empty) { "" } else { texts().tools.qr_too_long }
                }}
            </p>
        }
    };
    let picture = move || match code.get() {
        Some(code) => {
            let px = size.unwrap_or_else(|| code.px(least)).to_string();
            let view_box = code.view_box();
            view! {
                <svg
                    class="qr-code"
                    viewBox=view_box
                    width=px.clone()
                    height=px
                    role="img"
                    aria-label=move || fill(texts().tools.qr_code, &[("label", &label.get())])
                    shape-rendering="crispEdges"
                >
                    <rect width="100%" height="100%" fill="#fff"></rect>
                    <path d=code.path fill="#000"></path>
                </svg>
            }
            .into_any()
        }
        None => match size {
            Some(side) => {
                let side = side.to_string();
                view! {
                    <div class="qr-square">
                        <svg
                            class="qr-blank"
                            viewBox=format!("0 0 {side} {side}")
                            width=side.clone()
                            height=side
                            aria-hidden="true"
                        ></svg>
                        {none()}
                    </div>
                }
                .into_any()
            }
            None => none().into_any(),
        },
    };
    view! {
        <figure class=class_attr("qr", class)>
            {picture}
            {move || {
                caption.get().map(|c| view! { <figcaption class="qr-caption">{c}</figcaption> })
            }}
            {show_text
                .then(|| {
                    view! {
                        <div class="qr-text">
                            <code>{move || text.get()}</code>
                            <Button
                                label=Signal::derive(move || {
                                    let t = texts().tools;
                                    if copied.get() == Some(true) { t.copied } else { t.copy }
                                        .to_string()
                                })
                                icon=Signal::derive(move || {
                                    Some(
                                        if copied.get() == Some(true) {
                                            Icon::Check
                                        } else {
                                            Icon::Copy
                                        },
                                    )
                                })
                                on_click=Callback::new(move |()| act())
                                widest_of=Signal::derive(move || {
                                    let t = texts().tools;
                                    vec![t.copy.to_string(), t.copied.to_string()]
                                })
                            />
                            <p class="qr-said" role="status">
                                {move || {
                                    let t = texts().tools;
                                    match copied.get() {
                                        Some(false) => t.copy_failed,
                                        Some(true) => t.copied,
                                        None => "",
                                    }
                                }}
                            </p>
                        </div>
                    }
                })}
        </figure>
    }
}
