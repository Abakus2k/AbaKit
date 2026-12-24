//! Pictures one at a time or in a strip, and one of them full screen (0.10.0; the strip and the
//! full screen on its own 0.11.0).
//!
//! Markup: docs/markup-contract.md, section 5h, and the fixtures `pictures/picture-*`. A
//! server-rendered page has `aba_kit::ui::PictureStrip`, a row to scroll without a script.
//!
//! - In the page, [`PictureViewer`]: the picture in a frame of a fixed shape (nothing jumps while
//!   the next one loads), the arrows and the counter under it, its caption. A sideways swipe,
//!   ArrowLeft and ArrowRight step; an up and down swipe scrolls the page.
//! - With `strip`: the browser scrolls and snaps the pictures itself, so a swipe moves with the
//!   finger; each picture keeps its own shape up to a largest height; dots up to five pictures, a
//!   counter above that. An element stands for a place, not for a source: a picture added at the
//!   end or a source that changes leaves the reader where they are.
//! - A tap (Enter, a click) opens the picture full screen in a native `<dialog>`: Escape, the
//!   close button and the phone's back gesture close it. Two fingers zoom, a double tap zooms in
//!   and out, a finger moves the zoomed picture and swipes at rest; the wheel, `+`, `-`, `0`, the
//!   arrow keys and two buttons do the same without a touch screen. The arithmetic is in
//!   `zoom.rs`. [`FullScreenPictures`] is that full screen alone, opened by the app.

use leptos::html;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

use aba_core::fill;
use aba_core::markdown::safe_url;
pub use aba_core::picture::Picture;

use super::avatar::ImageWithFallback;
use super::common::class_attr;
use crate::form::Bind;
use crate::icon::Icon;
use crate::lang::texts;
use crate::layer::back_closes;
use crate::over;
use crate::sheet::{OWN_ARROWS, Step};
use crate::toast::{ToastArea, Toasts};
use crate::util::{active_element, after, in_browser, now_ms, on_size};
use crate::zoom::{Frame, MAX_SCALE, Point, Zoom};

/// A finger that goes this far down over the picture at rest closes the full screen.
const SWIPE_DOWN_PX: f64 = 100.0;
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
/// A swipe goes at least this far sideways, however long it takes ...
const SWIPE_PX: f64 = 70.0;
/// ... or at least this far when it is a flick, over within [`FLICK_MS`].
const FLICK_PX: f64 = 35.0;
const FLICK_MS: f64 = 250.0;
/// The most pictures of a strip that get a dot each; above that a counter says where it stands.
const MAX_DOTS: usize = 5;
/// How long a strip's own scroll may take before the finger's word counts again.
const SCROLL_MS: u64 = 1200;

/// The step a press on a picture asks for that moved `dx`, `dy` px in `ms` milliseconds: clearly
/// more sideways than vertical, and either a long way (at any pace) or a quick short flick.
pub(crate) fn picture_swipe(dx: f64, dy: f64, ms: f64) -> Option<Step> {
    let far = dx.abs() >= SWIPE_PX;
    let flick = dx.abs() >= FLICK_PX && (0.0..FLICK_MS).contains(&ms);
    ((far || flick) && dx.abs() > 1.5 * dy.abs()).then_some(if dx < 0.0 {
        Step::Next
    } else {
        Step::Previous
    })
}

/// Where the picture that was shown (`shown`, at the place `at`) is in `list` now: at its place,
/// else where its source went (a picture came before it), else the same place or the last one (it
/// was removed or its source changed: its neighbour, or the new one, shows).
fn follow(shown: Option<&str>, at: usize, list: &[Picture]) -> usize {
    let last = list.len().saturating_sub(1);
    let Some(src) = shown else {
        return at.min(last);
    };
    if list.get(at).is_some_and(|p| p.src == src) {
        return at;
    }
    list.iter()
        .position(|p| p.src == src)
        .unwrap_or_else(|| at.min(last))
}

/// The place a strip scrolled to `left` shows; each picture is as wide as the strip (`width`).
fn strip_place(left: f64, width: f64, count: usize) -> usize {
    if width <= 0.0 || count == 0 {
        return 0;
    }
    ((left / width).round().max(0.0) as usize).min(count - 1)
}

/// Whether the system asks for less motion.
fn still() -> bool {
    web_sys::window()
        .and_then(|w| {
            w.match_media("(prefers-reduced-motion: reduce)")
                .ok()
                .flatten()
        })
        .is_some_and(|query| query.matches())
}

/// Gives `el` the focus without scrolling to it.
fn focus_in_place(el: &web_sys::HtmlElement) {
    let options = web_sys::FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = el.focus_with_options(&options);
}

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
/// // A strip for pictures that arrive one after the other, saved from the full screen.
/// <PictureViewer label="Pictures" pictures=made strip=true save=true max_zoom=4.0 />
/// ```
#[component]
pub fn PictureViewer(
    /// What the pictures are of; it names the group and the full screen.
    #[prop(into)]
    label: Signal<String>,
    #[prop(into)] pictures: Signal<Vec<Picture>>,
    /// The picture shown (counted from 0), when the app wants to hold it: the app sets it, and a
    /// step, a swipe or a scroll of the strip writes it.
    #[prop(optional, into)]
    index: Option<Bind<usize>>,
    /// A strip that the browser scrolls and snaps, each picture in its own shape, in place of one
    /// picture in a fixed frame.
    #[prop(optional)]
    strip: bool,
    /// The full screen offers a link that saves the shown picture.
    #[prop(optional)]
    save: bool,
    /// The largest zoom of the full screen (6 by default).
    #[prop(optional)]
    max_zoom: Option<f64>,
    /// The app's own content under the picture on the full screen, built anew for each picture
    /// shown, with its place.
    #[prop(optional)]
    footer: Option<Callback<usize, AnyView>>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let index = index.unwrap_or_else(|| RwSignal::new(0_usize).into());
    let count = Memo::new(move |_| pictures.with(Vec::len));
    let any = Memo::new(move |_| count.get() > 0);
    let current = Memo::new(move |_| index.value.get().min(count.get().saturating_sub(1)));
    let shown = Memo::new(move |_| pictures.with(|p| p.get(current.get()).cloned()));
    let open = RwSignal::new(false);
    // The last picture was shown and is removed: the index goes to the one before it, or a picture
    // added later would pull the row along. An open full screen follows the shown picture itself.
    Effect::new(move |had: Option<usize>| {
        let n = count.get();
        if n > 0
            && had.is_some_and(|had| n < had)
            && !open.get_untracked()
            && index.value.get_untracked() >= n
        {
            index.set.run(n - 1);
        }
        n
    });
    let group = NodeRef::<html::Div>::new();
    let row = NodeRef::<html::Div>::new();
    // Where a scroll of the strip that the widget started goes, the number of that scroll, and the
    // width the strip had when it was last put in its place.
    let aim = StoredValue::new(None::<usize>);
    let aimed = StoredValue::new(0_u32);
    let wide = StoredValue::new(0.0_f64);

    let scroll_to = move |to: usize, smooth: bool| {
        let Some(el) = row.get_untracked() else {
            return;
        };
        let width = f64::from(el.client_width());
        if width <= 0.0 {
            return;
        }
        wide.set_value(width);
        let left = width * to as f64;
        // Already there and nothing else under way: nothing to scroll.
        if aim.get_value().is_none() && (el.scroll_left() as f64 - left).abs() < 1.0 {
            return;
        }
        aim.set_value(Some(to));
        aimed.update_value(|n| *n = n.wrapping_add(1));
        let mine = aimed.get_value();
        after(SCROLL_MS, move || {
            if aimed.try_get_value() == Some(mine) {
                aim.try_set_value(None);
            }
        });
        let options = web_sys::ScrollToOptions::new();
        options.set_left(left);
        options.set_behavior(if smooth && !still() {
            web_sys::ScrollBehavior::Smooth
        } else {
            web_sys::ScrollBehavior::Instant
        });
        el.scroll_to_with_scroll_to_options(&options);
    };
    // The place the strip shows by its scroll position; nothing while it is not laid out.
    let in_view = move || {
        let el = row.get_untracked()?;
        let width = f64::from(el.client_width());
        (width > 0.0).then(|| {
            strip_place(
                el.scroll_left() as f64,
                width,
                pictures.with_untracked(Vec::len),
            )
        })
    };
    if strip {
        // The index moved from outside (the app, the full screen) or the list changed: the strip
        // follows at once, unless it shows that place already (a finger's own scroll).
        Effect::new(move |_| {
            let at = current.get();
            count.track();
            // A scroll of the widget's own to another place counts as elsewhere too.
            let elsewhere = move |at| match aim.try_get_value().flatten() {
                Some(to) => to != at,
                None => in_view().is_some_and(|here| here != at),
            };
            if elsewhere(at) {
                // Once the new places are in the page, when the list changed with the index.
                after(0, move || {
                    if current.try_get_untracked() == Some(at) && elsewhere(at) {
                        scroll_to(at, false);
                    }
                });
            }
        });
        // Laid out, or a new width (a turned phone): back to the shown picture.
        on_size(row, move |_, _| {
            let Some(el) = row.try_get_untracked().flatten() else {
                return;
            };
            let width = f64::from(el.client_width());
            if width <= 0.0 {
                // Hidden: whatever the index does meanwhile, it is put right when it shows again.
                wide.set_value(0.0);
            } else if wide.get_value() != width {
                aim.set_value(None);
                scroll_to(current.get_untracked(), false);
            }
        });
    }
    let scrolled = move || {
        let Some(el) = row.get_untracked() else {
            return;
        };
        let width = f64::from(el.client_width());
        // Of another width: the size observer puts the strip right first.
        if width != wide.get_value() {
            return;
        }
        if let Some(to) = aim.get_value() {
            if (el.scroll_left() as f64 - width * to as f64).abs() < 1.5 {
                aim.set_value(None);
            }
            return;
        }
        if let Some(here) = in_view()
            && here != current.get_untracked()
        {
            index.set.run(here);
        }
    };

    let show = move |to: usize| {
        if to < count.get_untracked() && to != current.get_untracked() {
            if strip {
                scroll_to(to, true);
            }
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
    // The picture of the strip that stands for the shown place.
    let place_button = move || {
        row.try_get_untracked()
            .flatten()
            .and_then(|el| el.children().item(current.get_untracked() as u32))
            .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok())
    };
    // Where the focus goes when the full screen closed: the browser gives it back to what opened
    // it, which in a strip may be a picture that was stepped away from, or nothing any more.
    let closed = Callback::new(move |()| {
        if count.get_untracked() == 0 {
            if let Some(el) = group.try_get_untracked().flatten() {
                focus_in_place(&el);
            }
        } else if strip && let Some(el) = place_button() {
            focus_in_place(&el);
        }
    });

    // The press on the picture in the frame: where and when it began.
    let from = StoredValue::new(None::<(f64, f64, f64)>);
    let swiped = StoredValue::new(false);
    let press_end = move |ev: &web_sys::PointerEvent| {
        if let Some((x, y, at)) = from.try_update_value(Option::take).flatten() {
            let (dx, dy) = (f64::from(ev.client_x()) - x, f64::from(ev.client_y()) - y);
            if let Some(which) = picture_swipe(dx, dy, now_ms() - at) {
                swiped.set_value(true);
                step(which);
            }
        }
    };

    let framed = move || {
        view! {
            <button
                class="photos-open"
                type="button"
                aria-haspopup="dialog"
                on:pointerdown=move |ev| {
                    swiped.set_value(false);
                    if ev.is_primary() && ev.button() == 0 {
                        from.set_value(
                            Some((f64::from(ev.client_x()), f64::from(ev.client_y()), now_ms())),
                        );
                    }
                }
                on:pointerup=move |ev| press_end(&ev)
                on:pointercancel=move |_| from.set_value(None)
                on:dragstart=move |ev| ev.prevent_default()
                on:click=move |ev| {
                    // The click that ends a swipe opens nothing. A click of a key or a screen
                    // reader (no click count) ends none.
                    let after_swipe = swiped.try_update_value(std::mem::take).unwrap_or(false);
                    if !after_swipe || ev.detail() == 0 {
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
        }
    };
    let many = Memo::new(move |_| count.get() > 1);
    let row_of_pictures = move || {
        // A new strip (the first pictures came): the size observer puts it in its place.
        wide.set_value(0.0);
        aim.set_value(None);
        view! {
            <div class="photos-frame">
                <div
                    class="photos-strip"
                    node_ref=row
                    on:scroll=move |_| scrolled()
                    on:pointerdown=move |_| aim.set_value(None)
                    on:touchstart=move |_| aim.set_value(None)
                    on:wheel=move |_| aim.set_value(None)
                >
                    <For
                        each=move || 0..count.get()
                        key=|i| *i
                        children=move |i| {
                            view! {
                                <Place
                                    pictures
                                    at=i
                                    current
                                    on_open=Callback::new(move |()| {
                                        show(i);
                                        open.set(true);
                                    })
                                />
                            }
                        }
                    />
                </div>
                {move || {
                    many.get()
                        .then(|| {
                            view! {
                                <StripArrow
                                    which=Step::Previous
                                    off=Signal::derive(move || current.get() == 0)
                                    step=Callback::new(step)
                                />
                                <StripArrow
                                    which=Step::Next
                                    off=Signal::derive(move || current.get() + 1 >= count.get())
                                    step=Callback::new(step)
                                />
                            }
                        })
                }}
                <Tag count current shown />
            </div>
            <Dots count current shown />
        }
    };

    view! {
        <div
            class=class_attr("photos", class)
            role="group"
            aria-label=move || label.get()
            tabindex=move || (!any.get()).then_some("-1")
            node_ref=group
            on:keydown=move |ev| {
                if open.get_untracked() || with_modifier(&ev) {
                    return;
                }
                // A strip's focus goes with the picture it stands on.
                let on_picture = strip
                    && ev
                        .target()
                        .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                        .is_some_and(|el| el.class_list().contains("photos-place"));
                let key = ev.key();
                match key.as_str() {
                    "ArrowLeft" => step(Step::Previous),
                    "ArrowRight" => step(Step::Next),
                    _ if ends(&key) => {}
                    _ => return,
                }
                ev.prevent_default();
                if on_picture && let Some(el) = place_button() {
                    focus_in_place(&el);
                }
            }
        >
            {move || {
                (!any.get())
                    .then(|| view! { <p class="photos-none">{move || texts().live.no_pictures}</p> })
            }}
            {move || {
                any.get()
                    .then(|| {
                        let pictures_in_page = if strip {
                            row_of_pictures().into_any()
                        } else {
                            framed().into_any()
                        };
                        view! {
                            {pictures_in_page}
                            <Caption shown />
                        }
                    })
            }}
            <FullScreen
                label
                open
                pictures
                index
                save
                max_zoom=max_zoom.unwrap_or(MAX_SCALE)
                footer=footer
                on_closed=Some(closed)
            />
        </div>
    }
}

/// The full screen of [`PictureViewer`] on its own: the app opens it, over pictures that have no
/// frame in the page (a grid of small ones, a list, a button).
///
/// The shown picture stays the shown one when others are added around it; when it is removed its
/// neighbour shows; an emptied list closes the screen. The focus goes back to what had it when
/// the screen opened.
///
/// ```ignore
/// <FullScreenPictures open label="Pictures" pictures=made index=at save=true max_zoom=4.0
///     footer=Callback::new(move |i| view! { <Button label="Discard" /> }.into_any()) />
/// ```
#[component]
pub fn FullScreenPictures(
    /// Open or closed; the screen sets it to `false` when it closes itself.
    open: RwSignal<bool>,
    /// Names the screen.
    #[prop(into)]
    label: Signal<String>,
    #[prop(into)] pictures: Signal<Vec<Picture>>,
    /// The picture shown (counted from 0): the app sets it before it opens the screen, a step
    /// writes it.
    #[prop(optional, into)]
    index: Option<Bind<usize>>,
    /// A link in the top bar that saves the shown picture.
    #[prop(optional)]
    save: bool,
    /// The largest zoom (6 by default).
    #[prop(optional)]
    max_zoom: Option<f64>,
    /// The app's own content under the shown picture, built anew for each picture, with its place.
    #[prop(optional)]
    footer: Option<Callback<usize, AnyView>>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let index = index.unwrap_or_else(|| RwSignal::new(0_usize).into());
    view! {
        <FullScreen
            label
            open
            pictures
            index
            save
            max_zoom=max_zoom.unwrap_or(MAX_SCALE)
            footer=footer
            on_closed=None
            class=class
        />
    }
}

/// One place of a strip: whatever picture stands there now.
#[component]
fn Place(
    pictures: Signal<Vec<Picture>>,
    at: usize,
    current: Memo<usize>,
    on_open: Callback<()>,
) -> impl IntoView {
    let own = Memo::new(move |_| pictures.with(|p| p.get(at).cloned()).unwrap_or_default());
    let size = Memo::new(move |_| own.with(|p| p.size));
    let src = Signal::derive(move || own.with(|p| p.src.clone()));
    let alt = Signal::derive(move || own.with(|p| p.alt.clone()));
    view! {
        <button
            class="photos-place"
            type="button"
            aria-haspopup="dialog"
            // One stop for Tab, the shown one; the arrow keys step from there.
            tabindex=move || if current.get() == at { "0" } else { "-1" }
            on:click=move |_| on_open.run(())
            on:dragstart=move |ev| ev.prevent_default()
        >
            {move || match size.get() {
                Some((width, height)) => {
                    view! { <ImageWithFallback src alt width=width height=height /> }.into_any()
                }
                None => view! { <ImageWithFallback src alt /> }.into_any(),
            }}
            <span class="sr-only">{move || texts().live.full_screen}</span>
        </button>
    }
}

/// An arrow over the edge of a strip, for a mouse (a finger swipes).
#[component]
fn StripArrow(which: Step, off: Signal<bool>, step: Callback<Step>) -> impl IntoView {
    let side = if which == Step::Next {
        "photos-side next"
    } else {
        "photos-side"
    };
    view! { <span class=side><Arrow which off step /></span> }
}

/// Which picture of how many, in words.
fn position(i: usize, n: usize) -> String {
    fill(
        texts().widgets.position,
        &[("i", &(i + 1).to_string()), ("n", &n.to_string())],
    )
}

/// The counter over a strip of more pictures than get a dot.
#[component]
fn Tag(count: Memo<usize>, current: Memo<usize>, shown: Memo<Option<Picture>>) -> impl IntoView {
    let wanted = Memo::new(move |_| count.get() > MAX_DOTS);
    move || {
        wanted.get().then(|| {
            view! {
                <p class="photos-count photos-tag" role="status">
                    {move || position(current.get(), count.get())}
                    <span class="sr-only">
                        {move || format!(": {}", picture(shown, |p| p.alt.clone()))}
                    </span>
                </p>
            }
        })
    }
}

/// The dots under a strip of two to five pictures.
#[component]
fn Dots(count: Memo<usize>, current: Memo<usize>, shown: Memo<Option<Picture>>) -> impl IntoView {
    let wanted = Memo::new(move |_| (2..=MAX_DOTS).contains(&count.get()));
    move || {
        wanted.get().then(|| {
            view! {
                <div class="photos-dots">
                    <For
                        each=move || 0..count.get()
                        key=|i| *i
                        children=move |i| {
                            view! {
                                <span
                                    class=move || {
                                        if current.get() == i {
                                            "photos-dot now"
                                        } else {
                                            "photos-dot"
                                        }
                                    }
                                    aria-hidden="true"
                                ></span>
                            }
                        }
                    />
                    <span class="sr-only" role="status">
                        {move || {
                            format!(
                                "{}: {}",
                                position(current.get(), count.get()),
                                picture(shown, |p| p.alt.clone()),
                            )
                        }}
                    </span>
                </div>
            }
        })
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
    // Built once while there are several: a picture added does not take the focus off an arrow.
    let many = Memo::new(move |_| count.get() > 1);
    move || {
        many.get().then(|| {
            view! {
                <div class="photos-bar">
                    <Arrow which=Step::Previous off=Signal::derive(move || current.get() == 0) step />
                    <p class="photos-count" role="status">
                        {move || position(current.get(), count.get())}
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

/// What the full screen shows: whether it is open, the place the app asked for and the place
/// shown, and the source there, by which the picture is found again when the list changes.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Shown {
    open: bool,
    asked: usize,
    at: usize,
    count: usize,
    src: Option<String>,
    /// The place asked for has not arrived yet (a list that is still loading): it is kept.
    waiting: bool,
}

/// How far a picture has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Loading {
    Waiting,
    Here,
    Failed,
}

#[component]
fn FullScreen(
    label: Signal<String>,
    open: RwSignal<bool>,
    pictures: Signal<Vec<Picture>>,
    index: Bind<usize>,
    save: bool,
    max_zoom: f64,
    #[prop(optional_no_strip)] footer: Option<Callback<usize, AnyView>>,
    #[prop(optional_no_strip)] on_closed: Option<Callback<()>>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    back_closes(open);
    let dialog = NodeRef::<html::Dialog>::new();
    let stage = NodeRef::<html::Div>::new();
    let mover = NodeRef::<html::Div>::new();
    let shut = NodeRef::<html::Button>::new();
    let zoom = RwSignal::new(Zoom::REST);
    // How far a swipe moved the picture at rest.
    let drag = RwSignal::new(0.0_f64);
    let held = RwSignal::new(false);
    let touch = StoredValue::new(Touch::default());
    let last_tap = StoredValue::new(None::<(f64, Point)>);
    // No version of the shown picture loads (nothing to zoom), and the address that can be saved.
    let broken = RwSignal::new(false);
    let saved = RwSignal::new(None::<String>);

    let place = Memo::new(move |was: Option<&Shown>| {
        let is_open = open.get();
        let asked = index.value.get();
        pictures.with(|list| {
            let (at, waiting) = match was {
                // While it is open the shown picture is followed, unless the app (or a step)
                // asks for another place, or the place asked for is still to come.
                Some(was) if is_open && was.open && was.asked == asked && !was.waiting => {
                    (follow(was.src.as_deref(), was.at, list), false)
                }
                _ => (asked.min(list.len().saturating_sub(1)), asked >= list.len()),
            };
            Shown {
                waiting,
                open: is_open,
                asked,
                at,
                count: list.len(),
                src: list.get(at).map(|p| p.src.clone()),
            }
        })
    });
    let count = Memo::new(move |_| place.with(|p| p.count));
    let current = Memo::new(move |_| place.with(|p| p.at));
    let shown = Memo::new(move |_| pictures.with(|p| p.get(current.get()).cloned()));
    // The addresses of the shown picture: another one is a new picture on the screen.
    let sources = Memo::new(move |_| {
        shown.with(|p| p.as_ref().map(|p| (p.src.clone(), p.large().to_string())))
    });
    // The followed place is the index.
    Effect::new(move |_| {
        let p = place.get();
        if p.open && p.count > 0 && p.at != p.asked && !p.waiting {
            index.set.run(p.at);
        }
    });
    // The last picture went: nothing is left to look at.
    Effect::new(move |had: Option<bool>| {
        let (is_open, n) = place.with(|p| (p.open, p.count));
        if is_open && n == 0 && had == Some(true) {
            open.set(false);
        }
        is_open && n > 0
    });
    let at_rest = move || {
        zoom.set(Zoom::REST);
        drag.set(0.0);
        touch.set_value(Touch::default());
        held.set(false);
    };
    // Another picture, or opened anew: at rest.
    Effect::new(move |_| {
        sources.track();
        open.track();
        at_rest();
    });
    // No picture, nothing to save.
    Effect::new(move |_| {
        if sources.with(Option::is_none) {
            saved.set(None);
        }
    });
    // The neighbours of the shown picture are asked for, so a step shows them at once.
    Effect::new(move |_| {
        if !open.get() || !in_browser() {
            return;
        }
        let at = current.get();
        pictures.with(|list| {
            for near in [at.checked_sub(1), Some(at + 1)].into_iter().flatten() {
                if let Some(picture) = list.get(near)
                    && let Ok(image) = web_sys::HtmlImageElement::new()
                {
                    image.set_src(picture.large());
                }
            }
        });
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

    let go = move |to: usize| {
        if to < count.get_untracked() && to != current.get_untracked() {
            at_rest();
            index.set.run(to);
        }
    };
    let step = move |which: Step| {
        let now = current.get_untracked();
        match which {
            Step::Previous if now > 0 => go(now - 1),
            Step::Next => go(now + 1),
            Step::Previous => {}
        }
    };

    // The sizes now: the picture fills the stage as far as its shape allows (object-fit: contain).
    let frame = move || {
        if broken.get_untracked() {
            return None;
        }
        let node = stage.try_get_untracked().flatten()?;
        let view = (
            f64::from(node.client_width()),
            f64::from(node.client_height()),
        );
        let natural = node.query_selector_all("img").ok().and_then(|all| {
            (0..all.length())
                .filter_map(|i| all.item(i))
                .filter_map(|n| n.dyn_into::<web_sys::HtmlImageElement>().ok())
                .find(|img| img.natural_width() > 0)
                .map(|img| {
                    (
                        f64::from(img.natural_width()),
                        f64::from(img.natural_height()),
                    )
                })
        });
        Some(Frame::fitting(view, natural).most(max_zoom))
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
    // The stage or the picture changed its size (a turned phone, a resized window, a larger
    // version that arrived): a zoomed picture is put back into its bounds.
    let keep = move || {
        if !zoom.get_untracked().is_rest() {
            change(&|z, frame| z.kept(frame));
        }
    };
    on_size(stage, move |_, _| keep());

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
        let Some(t) = t else { return };
        let Some(start) = t.zoom else { return };
        match (t.base.as_slice(), t.fingers.as_slice()) {
            ([from], [(_, to)]) => {
                let (dx, dy) = (to.0 - from.0, to.1 - from.1);
                if !start.is_rest() {
                    change(&|_, frame| start.moved(dx, dy, frame));
                } else {
                    // Only a finger that was alone from the start swipes: what is left of a
                    // pinch moves nothing.
                    let sideways = t.alone_since.is_some() && dx.abs() > dy.abs();
                    drag.set(if sideways { dx } else { 0.0 });
                }
            }
            ([a, b], [(_, c), (_, d)]) => {
                change(&|_, frame| start.pinched([*a, *b], [*c, *d], frame));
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
        } else if zoom.get_untracked().is_rest() {
            if let Some(which) = picture_swipe(dx, dy, ms) {
                step(which);
            } else if ev.pointer_type() == "touch" && dy >= SWIPE_DOWN_PX && dy > 2.0 * dx.abs() {
                open.set(false);
            }
        }
    };
    let key = move |ev: web_sys::KeyboardEvent| {
        if with_modifier(&ev) {
            return;
        }
        // A question the app opened over its content under the picture keeps its keys.
        let inner = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .and_then(|el| el.closest("dialog").ok().flatten())
            .zip(dialog.get_untracked())
            .is_some_and(|(theirs, own)| !own.is_same_node(Some(&theirs)));
        if inner {
            return;
        }
        let zoomed = !zoom.get_untracked().is_rest();
        let name = ev.key();
        // A field or a slider in the app's content under the picture keeps its keys.
        let own = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .is_some_and(|el| el.closest(OWN_ARROWS).ok().flatten().is_some());
        if own && name != "Escape" {
            return;
        }
        let pan = |dx: f64, dy: f64| change(&|z, frame| z.moved(dx, dy, frame));
        match name.as_str() {
            // The first Escape puts a zoomed picture back, the next one closes the screen.
            "Escape" if zoomed => zoom.set(Zoom::REST),
            "+" | "=" => zoom_by(ZOOM_STEP),
            "-" => zoom_by(1.0 / ZOOM_STEP),
            "0" => zoom.set(Zoom::REST),
            "ArrowLeft" if zoomed => pan(KEY_MOVE_PX, 0.0),
            "ArrowRight" if zoomed => pan(-KEY_MOVE_PX, 0.0),
            "ArrowUp" if zoomed => pan(0.0, KEY_MOVE_PX),
            "ArrowDown" if zoomed => pan(0.0, -KEY_MOVE_PX),
            "ArrowLeft" => step(Step::Previous),
            "ArrowRight" => step(Step::Next),
            "Home" => go(0),
            "End" => go(count.get_untracked().saturating_sub(1)),
            _ => return,
        }
        ev.prevent_default();
    };

    // The toasts of the app are behind a modal dialog: it shows them itself, as a sheet does.
    let toasts = use_context::<Toasts>();
    let was_open = StoredValue::new(false);
    let opener = StoredValue::new_local(None::<web_sys::HtmlElement>);
    let lost = move || {
        active_element().is_none_or(|a| {
            a.tag_name().eq_ignore_ascii_case("body")
                || dialog
                    .try_get_untracked()
                    .flatten()
                    .is_some_and(|d| d.contains(Some(&a)))
        })
    };
    Effect::new(move |_| {
        let is_open = open.get();
        let Some(d) = dialog.get() else {
            return;
        };
        if is_open && !d.open() {
            let before = active_element()
                .filter(|el| !d.contains(Some(el)))
                .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok());
            opener.set_value(before);
            let _ = d.show_modal();
            over::modal_opened(&d);
            // The focus starts on the close button, not on the first button, which is off.
            after(0, move || {
                if let Some(button) = shut.try_get_untracked().flatten() {
                    let _ = button.focus();
                }
            });
        } else if !is_open && d.open() {
            d.close();
            over::modal_closed(&d);
        }
        if was_open.get_value() != is_open {
            was_open.set_value(is_open);
            if let Some(t) = toasts {
                t.sheet_opened(is_open);
            }
            if !is_open {
                after(0, move || {
                    if let Some(el) = opener.try_get_value().flatten()
                        && el.is_connected()
                        && lost()
                    {
                        focus_in_place(&el);
                    }
                    if let Some(f) = on_closed {
                        f.try_run(());
                    }
                });
            }
        }
    });
    on_cleanup(move || {
        if was_open.get_value()
            && let Some(t) = toasts
        {
            t.sheet_opened(false);
        }
        // Removed while open: a notice over it goes back to the page.
        if let Some(d) = dialog.try_get_untracked().flatten() {
            over::modal_closed(&d);
        }
    });
    // The focused control can go with the picture it was about (the app's content under it): the
    // focus stays in the screen, so its keys go on.
    Effect::new(move |_| {
        current.track();
        sources.track();
        count.track();
        if !open.get_untracked() || !in_browser() {
            return;
        }
        after(0, move || {
            let Some(d) = dialog.try_get_untracked().flatten() else {
                return;
            };
            let outside = active_element().is_none_or(|a| !d.contains(Some(&a)));
            if d.open() && outside {
                let _ = d.focus();
            }
        });
    });

    let inside = move || {
        let off_zoom_out = move || zoom.get().is_rest().then_some("true");
        let off_zoom_in =
            move || (broken.get() || zoom.get().scale >= max_zoom - 0.001).then_some("true");
        // Built anew when another picture, or the same one at another place, is shown.
        let under = Memo::new(move |_| {
            sources.track();
            (current.get(), count.get() > 0, sources.get())
        });
        view! {
            <div class="photos-top">
                <button
                    class="icon-btn"
                    type="button"
                    aria-label=move || texts().live.zoom_out
                    title=move || texts().live.zoom_out
                    aria-disabled=off_zoom_out
                    on:click=move |_| zoom_by(1.0 / ZOOM_STEP)
                >
                    {crate::icon::icon(Icon::Minus)}
                </button>
                <button
                    class="icon-btn"
                    type="button"
                    aria-label=move || texts().live.zoom_in
                    title=move || texts().live.zoom_in
                    aria-disabled=off_zoom_in
                    on:click=move |_| zoom_by(ZOOM_STEP)
                >
                    {crate::icon::icon(Icon::Plus)}
                </button>
                {save
                    .then(|| {
                        view! {
                            <a
                                class="icon-btn photos-save"
                                role=move || saved.with(Option::is_none).then_some("link")
                                tabindex=move || saved.with(Option::is_none).then_some("0")
                                aria-disabled=move || saved.with(Option::is_none).then_some("true")
                                href=move || saved.get()
                                download=move || picture(shown, |p| {
                                    p.file_name.clone().unwrap_or_default()
                                })
                                aria-label=move || texts().live.save_picture
                                title=move || texts().live.save_picture
                            >
                                {crate::icon::icon(Icon::Download)}
                            </a>
                        }
                    })}
                <button
                    class="icon-btn photos-close"
                    type="button"
                    node_ref=shut
                    aria-label=move || texts().existing.close
                    title=move || texts().existing.close
                    on:click=move |_| open.set(false)
                >
                    {crate::icon::icon(Icon::Close)}
                </button>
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
                    {move || {
                        sources
                            .get()
                            .map(|(src, large)| {
                                view! {
                                    <Large
                                        src
                                        large
                                        alt=Signal::derive(move || picture(shown, |p| p.alt.clone()))
                                        broken
                                        saved
                                        sized=Callback::new(move |()| keep())
                                    />
                                }
                            })
                    }}
                </div>
                {move || {
                    (count.get() == 0)
                        .then(|| {
                            view! { <p class="photos-none">{move || texts().live.no_pictures}</p> }
                        })
                }}
            </div>
            <div class="photos-foot">
                <Caption shown />
                <Controls count current shown step=Callback::new(step) />
                {footer
                    .map(|footer| {
                        view! {
                            <div class="photos-extra">
                                // Keyed: a view of the same kind would else be patched in
                                // place, and a typed note would stand under the next picture.
                                <For
                                    each=move || {
                                        let (at, any, sources) = under.get();
                                        any.then_some((at, sources))
                                    }
                                    key=Clone::clone
                                    children=move |(at, _)| untrack(|| footer.run(at))
                                />
                            </div>
                        }
                    })}
            </div>
            {toasts.map(|_| view! { <ToastArea in_sheet=true /> })}
        }
    };
    view! {
        <dialog
            class=class_attr("photos-full", class)
            node_ref=dialog
            aria-label=move || label.get()
            tabindex=move || open.get().then_some("-1")
            on:keydown=key
            // A swipe on this screen is not one of a sheet around it.
            on:pointerdown=|ev| ev.stop_propagation()
            on:close=move |_| {
                if let Some(d) = dialog.get_untracked()
                    && !d.open()
                {
                    over::modal_closed(&d);
                }
                open.set(false);
            }
        >
            {move || open.get().then(inside)}
        </dialog>
    }
}

/// Whether an address may stand behind the save link: a picture of this page, of the web or one
/// the app made (`data:image/`, `blob:`), never a script.
fn may_save(url: &str) -> bool {
    safe_url(url, true)
        || safe_url(url, false)
        || url
            .trim()
            .get(..5)
            .is_some_and(|scheme| scheme.eq_ignore_ascii_case("blob:"))
}

/// The picture of the full screen: the small version at once, the larger one over it when it has
/// loaded, a spinner while it is on its way, and a calm frame when no version loads.
#[component]
fn Large(
    src: String,
    large: String,
    alt: Signal<String>,
    /// Set while no version of the picture loads.
    broken: RwSignal<bool>,
    /// Set to the best address that is there to save.
    saved: RwSignal<Option<String>>,
    /// Runs when a version arrived (its size may differ).
    sized: Callback<()>,
) -> impl IntoView {
    let two = large != src;
    let small = RwSignal::new(Loading::Waiting);
    let full = RwSignal::new(if two {
        Loading::Waiting
    } else {
        Loading::Failed
    });
    let gone = Memo::new(move |_| small.get() == Loading::Failed && full.get() == Loading::Failed);
    let waiting = Memo::new(move |_| match full.get() {
        Loading::Here => false,
        Loading::Waiting => true,
        Loading::Failed => small.get() == Loading::Waiting,
    });
    let (address, larger) = (src.clone(), large.clone());
    Effect::new(move |_| {
        broken.set(gone.get());
        // The large one when it is here; the small one once nothing is on its way.
        let there = match (small.get(), full.get()) {
            (_, Loading::Here) => Some(&larger),
            (Loading::Here, Loading::Failed) => Some(&address),
            _ => None,
        };
        saved.set(there.filter(|url| may_save(url)).cloned());
    });
    let arrived = move |which: RwSignal<Loading>, how: Loading| {
        which.set(how);
        sized.run(());
    };
    let no_small = Memo::new(move |_| small.get() == Loading::Failed);
    let no_full = Memo::new(move |_| full.get() == Loading::Failed);
    view! {
        {move || {
            (!no_small.get())
                .then(|| {
                    view! {
                        <img
                            class="img"
                            src=src.clone()
                            alt=move || alt.get()
                            on:load=move |_| arrived(small, Loading::Here)
                            on:error=move |_| arrived(small, Loading::Failed)
                        />
                    }
                })
        }}
        {move || {
            (two && !no_full.get())
                .then(|| {
                    view! {
                        <img
                            class=move || {
                                if full.get() == Loading::Here {
                                    "img photos-large"
                                } else {
                                    "img photos-large coming"
                                }
                            }
                            src=large.clone()
                            // The small one carries the name, as long as there is one.
                            alt=move || if no_small.get() { alt.get() } else { String::new() }
                            on:load=move |_| arrived(full, Loading::Here)
                            on:error=move |_| arrived(full, Loading::Failed)
                        />
                    }
                })
        }}
        {move || {
            gone.get()
                .then(|| {
                    let named = move || !alt.with(String::is_empty);
                    view! {
                        <span
                            class="img-fallback"
                            role=move || named().then_some("img")
                            aria-label=move || named().then(|| alt.get())
                        >
                            {crate::icon::icon(Icon::Image)}
                        </span>
                    }
                })
        }}
        {move || {
            waiting.get().then(|| view! { <span class="spinner photos-wait" aria-hidden="true"></span> })
        }}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_swipe_is_long_at_any_pace_or_a_quick_flick() {
        assert_eq!(picture_swipe(-70.0, 5.0, 4000.0), Some(Step::Next));
        assert_eq!(picture_swipe(90.0, 5.0, 900.0), Some(Step::Previous));
        assert_eq!(picture_swipe(-35.0, 0.0, 120.0), Some(Step::Next));
        assert_eq!(picture_swipe(-34.0, 0.0, 120.0), None);
        assert_eq!(picture_swipe(-60.0, 0.0, 250.0), None);
        assert_eq!(picture_swipe(-90.0, 60.0, 100.0), None, "diagonal");
        assert_eq!(picture_swipe(5.0, 200.0, 100.0), None);
        assert_eq!(picture_swipe(-40.0, 0.0, -1.0), None, "a clock gone back");
    }

    #[test]
    fn only_a_picture_address_is_offered_for_saving() {
        for url in [
            "/img/a.jpg",
            "https://example.org/a.jpg",
            "data:image/png;base64,AAAA",
            "blob:https://example.org/1",
        ] {
            assert!(may_save(url), "{url}");
        }
        for url in [
            "javascript:alert(1)",
            " JavaScript:alert(1)",
            "data:text/html,x",
        ] {
            assert!(!may_save(url), "{url}");
        }
    }

    #[test]
    fn the_shown_picture_is_followed() {
        let list = |all: &[&str]| -> Vec<Picture> {
            all.iter().map(|src| Picture::new(*src, "")).collect()
        };
        assert_eq!(follow(Some("b"), 1, &list(&["a", "b", "c"])), 1);
        assert_eq!(follow(Some("b"), 1, &list(&["new", "a", "b"])), 2);
        assert_eq!(follow(Some("b"), 1, &list(&["a", "c"])), 1, "the next one");
        assert_eq!(
            follow(Some("c"), 2, &list(&["a", "b"])),
            1,
            "the one before"
        );
        assert_eq!(follow(Some("b"), 1, &list(&["a", "b2", "c"])), 1);
        assert_eq!(follow(Some("b"), 1, &list(&[])), 0);
        assert_eq!(follow(None, 4, &list(&["a", "b"])), 1);
        // Twice the same source: the place it stood at counts.
        assert_eq!(follow(Some("a"), 1, &list(&["a", "a"])), 1);
    }

    #[test]
    fn a_strip_says_its_place_by_its_scroll() {
        assert_eq!(strip_place(0.0, 360.0, 4), 0);
        assert_eq!(strip_place(179.0, 360.0, 4), 0);
        assert_eq!(strip_place(181.0, 360.0, 4), 1);
        assert_eq!(strip_place(9000.0, 360.0, 4), 3);
        assert_eq!(strip_place(-30.0, 360.0, 4), 0);
        assert_eq!(strip_place(100.0, 0.0, 4), 0);
        assert_eq!(strip_place(100.0, 360.0, 0), 0);
    }
}
