//! Pictures one at a time, and one of them full screen (0.10.0).
//!
//! Markup: docs/markup-contract.md, section 5h, and the fixtures `pictures/picture-viewer*`. A
//! server-rendered page has `aba_kit::ui::PictureStrip`, a row to scroll without a script.
//!
//! - In the page: the picture in a frame of a fixed shape (nothing jumps while the next one
//!   loads), the arrows and the counter under it, its caption. A sideways swipe, ArrowLeft and
//!   ArrowRight step; an up and down swipe scrolls the page.
//! - A tap (Enter, a click) opens the picture full screen in a native `<dialog>`: Escape, the
//!   close button and the phone's back gesture close it. Two fingers zoom, a double tap zooms in
//!   and out, a finger moves the zoomed picture and swipes at rest; the wheel, `+`, `-`, `0`, the
//!   arrow keys and two buttons do the same without a touch screen. The arithmetic is in
//!   `zoom.rs`.

use leptos::html;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

use aba_core::fill;
pub use aba_core::picture::Picture;

use super::avatar::ImageWithFallback;
use super::button::IconButton;
use super::common::class_attr;
use crate::form::Bind;
use crate::icon::Icon;
use crate::lang::texts;
use crate::layer::back_closes;
use crate::sheet::{Step, swipe_step};
use crate::util::now_ms;
use crate::zoom::{Frame, Point, Zoom};

/// A press that moved further than this is no tap.
const TAP_PX: f64 = 10.0;
/// A tap is shorter than this, and the second one of a double tap comes within it.
const TAP_MS: f64 = 300.0;
/// How far apart the two taps of a double tap may be.
const DOUBLE_TAP_PX: f64 = 40.0;
/// One step of the zoom buttons and keys.
const ZOOM_STEP: f64 = 1.5;
/// How far an arrow key moves a zoomed picture.
const KEY_MOVE_PX: f64 = 60.0;

/// Pictures of one thing, one at a time.
///
/// ```ignore
/// <PictureViewer
///     label="Pictures of the dam"
///     pictures=vec![
///         Picture::new("/img/a.jpg", "The dam from the south").caption("Before the rain"),
///         Picture::new("/img/b.jpg", "The spillway").full("/img/b-large.jpg"),
///     ]
///     index=shown
/// />
/// ```
#[component]
pub fn PictureViewer(
    /// What the pictures are of; it names the group and the full screen.
    #[prop(into)]
    label: Signal<String>,
    #[prop(into)] pictures: Signal<Vec<Picture>>,
    /// The picture shown (counted from 0), when the app wants to hold it.
    #[prop(optional, into)]
    index: Option<Bind<usize>>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let index = index.unwrap_or_else(|| RwSignal::new(0_usize).into());
    let count = Memo::new(move |_| pictures.with(Vec::len));
    let current = Memo::new(move |_| index.value.get().min(count.get().saturating_sub(1)));
    let shown = Memo::new(move |_| pictures.with(|p| p.get(current.get()).cloned()));
    let open = RwSignal::new(false);
    back_closes(open);

    let show = move |to: usize| {
        if to < count.get_untracked() && to != current.get_untracked() {
            index.set.run(to);
        }
    };
    let step = move |which: Step| {
        let now = current.get_untracked();
        match which {
            Step::Previous if now > 0 => show(now - 1),
            Step::Next => show(now + 1),
            Step::Previous => {}
        }
    };
    let ends = move |key: &str| match key {
        "Home" => {
            show(0);
            true
        }
        "End" => {
            show(count.get_untracked().saturating_sub(1));
            true
        }
        _ => false,
    };

    // The press on the picture in the page: where and when it began.
    let from = StoredValue::new(None::<(f64, f64, f64)>);
    let swiped = StoredValue::new(false);
    let press_end = move |ev: &web_sys::PointerEvent| {
        if let Some((x, y, at)) = from.try_update_value(Option::take).flatten() {
            let (dx, dy) = (f64::from(ev.client_x()) - x, f64::from(ev.client_y()) - y);
            if let Some(which) = swipe_step(dx, dy, now_ms() - at) {
                swiped.set_value(true);
                step(which);
            }
        }
    };

    view! {
        <div
            class=class_attr("photos", class)
            role="group"
            aria-label=move || label.get()
            on:keydown=move |ev| {
                if open.get_untracked() || with_modifier(&ev) {
                    return;
                }
                let key = ev.key();
                match key.as_str() {
                    "ArrowLeft" => step(Step::Previous),
                    "ArrowRight" => step(Step::Next),
                    _ if ends(&key) => {}
                    _ => return,
                }
                ev.prevent_default();
            }
        >
            {move || {
                (count.get() == 0)
                    .then(|| view! { <p class="photos-none">{move || texts().live.no_pictures}</p> })
            }}
            {move || {
                (count.get() > 0)
                    .then(|| {
                        view! {
                            <button
                                class="photos-open"
                                type="button"
                                aria-haspopup="dialog"
                                on:pointerdown=move |ev| {
                                    swiped.set_value(false);
                                    if ev.is_primary() && ev.button() == 0 {
                                        from.set_value(
                                            Some((
                                                f64::from(ev.client_x()),
                                                f64::from(ev.client_y()),
                                                now_ms(),
                                            )),
                                        );
                                    }
                                }
                                on:pointerup=move |ev| press_end(&ev)
                                on:pointercancel=move |_| from.set_value(None)
                                on:dragstart=move |ev| ev.prevent_default()
                                on:click=move |_| {
                                    // The click that ends a swipe opens nothing.
                                    if !swiped.try_update_value(std::mem::take).unwrap_or(false) {
                                        open.set(true);
                                    }
                                }
                            >
                                <ImageWithFallback
                                    src=Signal::derive(move || picture(shown, |p| p.src.clone()))
                                    alt=Signal::derive(move || picture(shown, |p| p.alt.clone()))
                                    eager=true
                                />
                                <span class="sr-only">{move || texts().live.full_screen}</span>
                            </button>
                            <Controls count current shown step=Callback::new(step) />
                            <Caption shown />
                        }
                    })
            }}
            <FullScreen label open count current shown step=Callback::new(step) ends=Callback::new(move |key: String| ends(&key)) />
        </div>
    }
}

/// A part of the shown picture; empty when there is none.
fn picture(shown: Memo<Option<Picture>>, part: fn(&Picture) -> String) -> String {
    shown.with(|p| p.as_ref().map(part).unwrap_or_default())
}

/// A chord that is the browser's or the app's own.
fn with_modifier(ev: &web_sys::KeyboardEvent) -> bool {
    ev.ctrl_key() || ev.alt_key() || ev.meta_key()
}

/// The arrows with the counter between them; nothing for a single picture.
#[component]
fn Controls(
    count: Memo<usize>,
    current: Memo<usize>,
    shown: Memo<Option<Picture>>,
    step: Callback<Step>,
) -> impl IntoView {
    move || {
        (count.get() > 1).then(|| {
            view! {
                <div class="photos-bar">
                    <Arrow which=Step::Previous off=Signal::derive(move || current.get() == 0) step />
                    <p class="photos-count" role="status">
                        {move || {
                            fill(
                                texts().widgets.position,
                                &[
                                    ("i", &(current.get() + 1).to_string()),
                                    ("n", &count.get().to_string()),
                                ],
                            )
                        }}
                        <span class="sr-only">
                            {move || format!(": {}", picture(shown, |p| p.alt.clone()))}
                        </span>
                    </p>
                    <Arrow
                        which=Step::Next
                        off=Signal::derive(move || current.get() + 1 >= count.get())
                        step
                    />
                </div>
            }
        })
    }
}

/// One arrow. At the end of the row it keeps the focus and says that it is off, where `disabled`
/// would drop the focus and end the arrow keys.
#[component]
fn Arrow(which: Step, off: Signal<bool>, step: Callback<Step>) -> impl IntoView {
    let next = which == Step::Next;
    let name = move || {
        let t = texts().live;
        if next {
            t.next_picture
        } else {
            t.previous_picture
        }
    };
    let icon = if next {
        Icon::ChevronRight
    } else {
        Icon::ChevronLeft
    };
    view! {
        <button
            class="icon-btn"
            type="button"
            aria-label=name
            title=name
            aria-disabled=move || off.get().then_some("true")
            on:click=move |_| step.run(which)
        >
            {crate::icon::icon(icon)}
        </button>
    }
}

#[component]
fn Caption(shown: Memo<Option<Picture>>) -> impl IntoView {
    move || {
        shown
            .with(|p| p.as_ref().and_then(|p| p.caption.clone()))
            .map(|text| view! { <p class="photos-caption">{text}</p> })
    }
}

/// The fingers on the full screen since the last one came or went.
#[derive(Debug, Clone, Default)]
struct Touch {
    fingers: Vec<(i32, Point)>,
    /// Where they stood when their number last changed, and the zoom then.
    base: Vec<Point>,
    zoom: Option<Zoom>,
    /// When the first finger came; `None` once a second one was there (no tap and no swipe).
    alone_since: Option<f64>,
}

impl Touch {
    fn rebase(&mut self, zoom: Zoom) {
        self.base = self.fingers.iter().map(|(_, at)| *at).collect();
        self.zoom = Some(zoom);
    }
}

#[component]
fn FullScreen(
    label: Signal<String>,
    open: RwSignal<bool>,
    count: Memo<usize>,
    current: Memo<usize>,
    shown: Memo<Option<Picture>>,
    step: Callback<Step>,
    ends: Callback<String, bool>,
) -> impl IntoView {
    let dialog = NodeRef::<html::Dialog>::new();
    let stage = NodeRef::<html::Div>::new();
    let mover = NodeRef::<html::Div>::new();
    let zoom = RwSignal::new(Zoom::REST);
    // How far a swipe moved the picture at rest.
    let drag = RwSignal::new(0.0_f64);
    let held = RwSignal::new(false);
    let touch = StoredValue::new(Touch::default());
    let last_tap = StoredValue::new(None::<(f64, Point)>);

    Effect::new(move |_| {
        let is_open = open.get();
        if let Some(d) = dialog.get() {
            if is_open && !d.open() {
                let _ = d.show_modal();
            } else if !is_open && d.open() {
                // The browser gives the focus back to the picture that opened it.
                d.close();
            }
        }
    });
    // Another picture, or opened anew: at rest.
    Effect::new(move |_| {
        current.track();
        open.track();
        zoom.set(Zoom::REST);
        drag.set(0.0);
        touch.set_value(Touch::default());
        held.set(false);
    });
    Effect::new(move |_| {
        let (zoom, drag) = (zoom.get(), drag.get());
        if let Some(mover) = mover.get() {
            let moved = Zoom {
                x: zoom.x + drag,
                ..zoom
            };
            let style = web_sys::HtmlElement::style(&mover);
            let _ = style.set_property("transform", &moved.transform());
        }
    });

    // The sizes now: the picture fills the stage as far as its shape allows (object-fit: contain).
    let frame = move || {
        let node = stage.get_untracked()?;
        let view = (
            f64::from(node.client_width()),
            f64::from(node.client_height()),
        );
        let natural = node
            .query_selector("img")
            .ok()
            .flatten()
            .and_then(|img| img.dyn_into::<web_sys::HtmlImageElement>().ok())
            .map(|img| {
                (
                    f64::from(img.natural_width()),
                    f64::from(img.natural_height()),
                )
            });
        Some(Frame::fitting(view, natural))
    };
    // A point of the window, counted from the middle of the stage.
    let point = move |ev: &web_sys::MouseEvent| {
        let (x, y) = (f64::from(ev.client_x()), f64::from(ev.client_y()));
        stage.get_untracked().map_or((x, y), |view| {
            let r = view.get_bounding_client_rect();
            (
                x - r.left() - r.width() / 2.0,
                y - r.top() - r.height() / 2.0,
            )
        })
    };
    let change = move |f: &dyn Fn(Zoom, Frame) -> Zoom| {
        if let Some(frame) = frame() {
            zoom.update(|z| *z = f(*z, frame));
        }
    };
    let zoom_by = move |factor: f64| change(&|z, frame| z.by(factor, (0.0, 0.0), frame));

    let down = move |ev: web_sys::PointerEvent| {
        if ev.button() != 0 {
            return;
        }
        if let Some(view) = stage.get_untracked() {
            let _ = view.set_pointer_capture(ev.pointer_id());
        }
        let at = point(&ev);
        touch.update_value(|t| {
            if t.fingers.len() >= 2 || t.fingers.iter().any(|(id, _)| *id == ev.pointer_id()) {
                return;
            }
            t.fingers.push((ev.pointer_id(), at));
            t.alone_since = (t.fingers.len() == 1).then(now_ms);
            t.rebase(zoom.get_untracked());
        });
        drag.set(0.0);
        held.set(true);
    };
    let moved = move |ev: web_sys::PointerEvent| {
        let at = point(&ev);
        let Some(t) = touch.try_update_value(|t| {
            let finger = t
                .fingers
                .iter_mut()
                .find(|(id, _)| *id == ev.pointer_id())?;
            finger.1 = at;
            Some(t.clone())
        }) else {
            return;
        };
        let (Some(t), Some(frame)) = (t, frame()) else {
            return;
        };
        let Some(start) = t.zoom else { return };
        match (t.base.as_slice(), t.fingers.as_slice()) {
            ([from], [(_, to)]) => {
                let (dx, dy) = (to.0 - from.0, to.1 - from.1);
                if start.is_rest() {
                    drag.set(if dx.abs() > dy.abs() { dx } else { 0.0 });
                } else {
                    zoom.set(start.moved(dx, dy, frame));
                }
            }
            ([a, b], [(_, c), (_, d)]) => {
                zoom.set(start.pinched([*a, *b], [*c, *d], frame));
            }
            _ => {}
        }
    };
    let up = move |ev: web_sys::PointerEvent, cancelled: bool| {
        let at = point(&ev);
        let before = touch.try_update_value(|t| {
            let known = t.fingers.iter().any(|(id, _)| *id == ev.pointer_id());
            let before = known.then(|| t.clone());
            t.fingers.retain(|(id, _)| *id != ev.pointer_id());
            t.rebase(zoom.get_untracked());
            t.alone_since = None;
            before
        });
        let Some(before) = before.flatten() else {
            return;
        };
        drag.set(0.0);
        if before.fingers.len() > 1 {
            return;
        }
        held.set(false);
        let (Some(since), Some(from)) = (before.alone_since, before.base.first()) else {
            return;
        };
        if cancelled {
            return;
        }
        let (dx, dy, ms) = (at.0 - from.0, at.1 - from.1, now_ms() - since);
        if dx.hypot(dy) <= TAP_PX && ms < TAP_MS {
            let now = now_ms();
            let second = last_tap.get_value().is_some_and(|(then, there)| {
                now - then < TAP_MS + ms && (at.0 - there.0).hypot(at.1 - there.1) <= DOUBLE_TAP_PX
            });
            if second {
                last_tap.set_value(None);
                change(&|z, frame| z.tapped(at, frame));
            } else {
                last_tap.set_value(Some((now, at)));
            }
        } else if zoom.get_untracked().is_rest()
            && let Some(which) = swipe_step(dx, dy, ms)
        {
            step.run(which);
        }
    };
    let key = move |ev: web_sys::KeyboardEvent| {
        if with_modifier(&ev) {
            return;
        }
        let zoomed = !zoom.get_untracked().is_rest();
        let pan = |dx: f64, dy: f64| change(&|z, frame| z.moved(dx, dy, frame));
        let name = ev.key();
        match name.as_str() {
            "+" | "=" => zoom_by(ZOOM_STEP),
            "-" => zoom_by(1.0 / ZOOM_STEP),
            "0" => zoom.set(Zoom::REST),
            "ArrowLeft" if zoomed => pan(KEY_MOVE_PX, 0.0),
            "ArrowRight" if zoomed => pan(-KEY_MOVE_PX, 0.0),
            "ArrowUp" if zoomed => pan(0.0, KEY_MOVE_PX),
            "ArrowDown" if zoomed => pan(0.0, -KEY_MOVE_PX),
            "ArrowLeft" => step.run(Step::Previous),
            "ArrowRight" => step.run(Step::Next),
            _ if ends.run(name.clone()) => {}
            _ => return,
        }
        ev.prevent_default();
    };

    let inside = move || {
        view! {
            <div class="photos-top">
                <button
                    class="icon-btn"
                    type="button"
                    aria-label=move || texts().live.zoom_out
                    title=move || texts().live.zoom_out
                    aria-disabled=move || zoom.get().is_rest().then_some("true")
                    on:click=move |_| zoom_by(1.0 / ZOOM_STEP)
                >
                    {crate::icon::icon(Icon::Minus)}
                </button>
                <IconButton
                    icon=Icon::Plus
                    label=Signal::derive(move || texts().live.zoom_in.to_string())
                    on_click=Callback::new(move |()| zoom_by(ZOOM_STEP))
                />
                <IconButton
                    class="photos-close"
                    icon=Icon::Close
                    label=Signal::derive(move || texts().existing.close.to_string())
                    on_click=Callback::new(move |()| open.set(false))
                />
            </div>
            <div
                class=move || {
                    let mut own = String::from("photos-stage");
                    if !zoom.get().is_rest() {
                        own.push_str(" zoomed");
                    }
                    if held.get() {
                        own.push_str(" held");
                    }
                    own
                }
                node_ref=stage
                on:pointerdown=down
                on:pointermove=moved
                on:pointerup=move |ev| up(ev, false)
                on:pointercancel=move |ev| up(ev, true)
                on:dragstart=move |ev| ev.prevent_default()
                on:wheel=move |ev| {
                    ev.prevent_default();
                    let at = point(&ev);
                    let factor = (-ev.delta_y() * 0.002).clamp(-0.5, 0.5).exp();
                    change(&|z, frame| z.by(factor, at, frame));
                }
            >
                <div class="photos-move" node_ref=mover>
                    <ImageWithFallback
                        src=Signal::derive(move || picture(shown, |p| p.large().to_string()))
                        alt=Signal::derive(move || picture(shown, |p| p.alt.clone()))
                        eager=true
                    />
                </div>
            </div>
            <div class="photos-foot">
                <Caption shown />
                <Controls count current shown step />
            </div>
        }
    };
    view! {
        <dialog
            class="photos-full"
            node_ref=dialog
            aria-label=move || label.get()
            on:keydown=key
            on:close=move |_| open.set(false)
        >
            {move || open.get().then(inside)}
        </dialog>
    }
}
