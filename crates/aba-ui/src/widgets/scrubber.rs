//! A slider over a stretch of time with the events along it (0.10.0): [`Scrubber`].
//!
//! Markup: docs/markup-contract.md, section 5i, and the fixtures `tools/scrubber*`. The track is a
//! native range input, so the arrow keys, Home, End, Page Up and Page Down and a finger move it;
//! the marks stand over it with their names ([`aba_core::scrub`]), and two buttons go from one to
//! the next. With `range` a part of the time is selected by "Start here" and "End here", which a
//! finger hits where two more thumbs on one track would be in each other's way.

use aba_core::chart::{LiveMark, coord, time_text};
use aba_core::fill;
use aba_core::scrub::{ends_here, mark_at, mark_beside, scrub, starts_here};
use leptos::html;
use leptos::prelude::*;

use super::button::Button;
use super::common::{class_attr, tool_button};
use crate::form::Bind;
use crate::icon::Icon;
use crate::lang::{lang, texts};
use crate::util::{on_size, uid};

/// A moment in a stretch of time.
///
/// ```ignore
/// <Scrubber
///     label="Position"
///     bind=second
///     to=600.0
///     marks=vec![LiveMark::new(12.0, "Start"), LiveMark::new(340.0, "Valve open")]
///     range=part // RwSignal<Option<(f64, f64)>>
/// />
/// ```
#[component]
pub fn Scrubber(
    #[prop(into)] label: Signal<String>,
    /// The second it stands at.
    #[prop(into)]
    bind: Bind<f64>,
    /// The first second.
    #[prop(optional, into)]
    from: Signal<f64>,
    /// The last second.
    #[prop(into)]
    to: Signal<f64>,
    /// How far an arrow key goes, in seconds.
    #[prop(default = 1.0)]
    step: f64,
    /// The events along the track.
    #[prop(optional, into)]
    marks: Signal<Vec<LiveMark>>,
    /// The selected part. Without it there is nothing to select.
    #[prop(optional, into)]
    range: Option<Bind<Option<(f64, f64)>>>,
    /// The text of a second, instead of a clock ("1:05").
    #[prop(optional)]
    format: Option<Callback<f64, String>>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let id = uid("scrub");
    let width = RwSignal::new(300.0);
    let track = NodeRef::<html::Div>::new();
    on_size(track, move |_, _| {
        let now = track
            .get_untracked()
            .map_or(0.0, |el| f64::from(el.client_width()));
        if now > 0.0 && (now - width.get_untracked()).abs() >= 1.0 {
            width.set(now);
        }
    });
    let write = move |at: f64| match format {
        Some(format) => format.run(at),
        None => time_text(lang(), at, u8::from(step < 1.0)),
    };
    let at = move || bind.value.get().max(from.get()).min(to.get());
    // "0:45", and at a mark its name as well.
    let spoken = move || {
        let now = at();
        let time = write(now);
        marks.with(|marks| match mark_at(marks, now, step) {
            Some(name) => format!("{time}, {name}"),
            None => time,
        })
    };
    let selected = move || range.and_then(|range| range.value.get());
    let geom = Memo::new(move |_| {
        marks.with(|marks| scrub((from.get(), to.get()), marks, selected(), width.get()))
    });
    let go = move |back: bool| {
        let next = marks.with_untracked(|m| mark_beside(m, bind.value.get_untracked(), step, back));
        if let Some(next) = next {
            bind.set.run(next);
        }
    };
    let at_end = move |back: bool| {
        disabled.get() || marks.with(|m| mark_beside(m, at(), step, back).is_none())
    };
    let has_marks = Memo::new(move |_| marks.with(|m| !m.is_empty()));

    let drawing = move || {
        let g = geom.get();
        let (base, height) = (coord(g.base), coord(g.height));
        let pct = |x: f64| format!("{}%", coord(x / 10.0));
        let band = g.band.map(|(from, to)| {
            view! {
                <rect
                    class="scrub-band"
                    x=pct(from)
                    y=base.clone()
                    width=pct(to - from)
                    height="10"
                ></rect>
            }
        });
        let ticks = g
            .marks
            .iter()
            .map(|mark| {
                let top = mark.text_y.map_or(g.base, |y| y - 9.0);
                view! {
                    <line
                        class="chart-mark"
                        x1=pct(mark.x)
                        x2=pct(mark.x)
                        y1=coord(top)
                        y2=height.clone()
                    ></line>
                }
            })
            .collect_view();
        let names = g
            .marks
            .iter()
            .filter_map(|mark| {
                let (anchor, dx) = if mark.before {
                    ("end", "-4")
                } else {
                    ("start", "4")
                };
                let y = coord(mark.text_y?);
                Some(view! {
                    <text class="chart-note" x=pct(mark.x) dx=dx y=y text-anchor=anchor>
                        {mark.label.clone()}
                    </text>
                })
            })
            .collect_view();
        view! {
            <svg class="scrub-marks" width="100%" height=height.clone() aria-hidden="true">
                {band}
                {ticks}
                {names}
            </svg>
        }
    };
    let part = range.map(|range| {
        let set = move |to: Option<(f64, f64)>| range.set.run(to);
        view! {
            <Button
                label=Signal::derive(move || texts().tools.start_here.to_string())
                disabled=disabled
                on_click=Callback::new(move |()| {
                    let now = bind.value.get_untracked();
                    set(Some(starts_here(range.value.get_untracked(), now, to.get_untracked())));
                })
            />
            <Button
                label=Signal::derive(move || texts().tools.end_here.to_string())
                disabled=disabled
                on_click=Callback::new(move |()| {
                    let now = bind.value.get_untracked();
                    set(Some(ends_here(range.value.get_untracked(), now, from.get_untracked())));
                })
            />
            {tool_button(
                Icon::Close,
                || texts().tools.clear_range,
                move || disabled.get() || range.value.get().is_none(),
                move || set(None),
            )}
            <span class="scrub-range" role="status">
                {move || match range.value.get() {
                    Some((first, last)) => {
                        fill(
                            texts().tools.selected,
                            &[("first", &write(first)), ("last", &write(last))],
                        )
                    }
                    None => texts().tools.nothing_selected.to_string(),
                }}
            </span>
        }
    });

    view! {
        <div class=class_attr("field-group scrub", class)>
            <div class="scrub-head">
                <label class="field" for=id.clone()>
                    {move || label.get()}
                </label>
                <output class="slider-value" for=id.clone()>
                    {move || write(at())}
                </output>
            </div>
            <div class="scrub-track" node_ref=track>
                {drawing}
            </div>
            <input
                id=id
                class="slider"
                type="range"
                min=move || from.get().to_string()
                max=move || to.get().to_string()
                step=step.to_string()
                value=move || at().to_string()
                prop:value=move || at().to_string()
                aria-valuetext=spoken
                disabled=move || disabled.get()
                on:input=move |ev| {
                    if let Ok(next) = event_target_value(&ev).parse::<f64>() {
                        bind.set.run(next);
                    }
                }
            />
            <div class="scrub-tools">
                {move || {
                    has_marks
                        .get()
                        .then(|| {
                            view! {
                                {tool_button(
                                    Icon::SkipBack,
                                    || texts().tools.previous_mark,
                                    move || at_end(true),
                                    move || go(true),
                                )}
                                {tool_button(
                                    Icon::SkipForward,
                                    || texts().tools.next_mark,
                                    move || at_end(false),
                                    move || go(false),
                                )}
                            }
                        })
                }}
                {part}
            </div>
        </div>
    }
}
