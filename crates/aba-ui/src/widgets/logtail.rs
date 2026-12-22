//! The last lines of a log that is being written (0.10.0): [`LogTail`] on a [`LogBuffer`].
//!
//! Markup: docs/markup-contract.md, section 5i, and the fixtures `tools/log*`. The newest line is at
//! the bottom and in view until a person scrolls up; the button "To the newest line" (or End) goes
//! on following. Paused, the lines stand still and the new ones are counted. A screen reader is not
//! told each line: it reads the log when a person goes there.

use std::collections::VecDeque;
use std::sync::Arc;

use aba_core::plural;
use leptos::html;
use leptos::prelude::*;

use super::button::{Button, IconButton};
use super::common::class_attr;
use crate::icon::Icon;
use crate::lang::texts;
use crate::search::SearchField;
use crate::util::throttled;

/// The least time between two drawings.
const DRAW_MS: f64 = 200.0;
/// This near to the bottom counts as there.
const NEAR_PX: i32 = 24;

type Line = (u64, Arc<str>);

#[derive(Debug, Default)]
struct Lines {
    lines: VecDeque<Line>,
    /// How many ever came: the number of the next one.
    count: u64,
}

/// The last lines of a log: `Copy`, made once with the number of lines it keeps.
///
/// ```ignore
/// let log = LogBuffer::new(500);
/// log.push("12:00:01 pump on");
/// view! { <LogTail label="Pump" log /> }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct LogBuffer {
    lines: RwSignal<Lines>,
    most: usize,
}

impl LogBuffer {
    /// Keeps the last `most` lines (1 to 5,000).
    pub fn new(most: usize) -> LogBuffer {
        LogBuffer {
            lines: RwSignal::new(Lines::default()),
            most: most.clamp(1, 5000),
        }
    }

    /// Adds a line at the end. A text with line breaks is as many lines.
    pub fn push(self, text: impl AsRef<str>) {
        self.extend(std::iter::once(text));
    }

    /// Adds several lines at once, which draws once.
    pub fn extend(self, texts: impl IntoIterator<Item = impl AsRef<str>>) {
        self.lines.try_update(|all| {
            for text in texts {
                for line in text.as_ref().split('\n') {
                    if all.lines.len() >= self.most {
                        all.lines.pop_front();
                    }
                    let line = line.strip_suffix('\r').unwrap_or(line);
                    all.lines.push_back((all.count, line.into()));
                    all.count += 1;
                }
            }
        });
    }

    /// Forgets every line.
    pub fn clear(self) {
        self.lines.try_update(|all| all.lines.clear());
    }

    fn copy(self) -> (Vec<Line>, u64) {
        self.lines
            .with_untracked(|all| (all.lines.iter().cloned().collect(), all.count))
    }
}

/// Whether a line is shown: it holds the filter's words, in any case and any order.
fn matches(line: &str, words: &[String]) -> bool {
    let line = line.to_lowercase();
    words.iter().all(|word| line.contains(word))
}

fn words(filter: &str) -> Vec<String> {
    filter
        .to_lowercase()
        .split_whitespace()
        .map(String::from)
        .collect()
}

/// Live lines in type of one width.
#[component]
pub fn LogTail(
    /// What the lines are of; it names the group and the lines.
    #[prop(into)]
    label: Signal<String>,
    log: LogBuffer,
    /// The field that filters the lines.
    #[prop(default = true)]
    filter: bool,
    /// Whether it stands still; the log's own signal without it.
    #[prop(optional)]
    paused: Option<RwSignal<bool>>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let paused = paused.unwrap_or_else(|| RwSignal::new(false));
    let query = RwSignal::new(String::new());
    let following = RwSignal::new(true);
    let frame = NodeRef::<html::Div>::new();
    let turn = throttled(DRAW_MS, move || log.lines.track());
    // What it shows: the buffer now, or as it was when it was paused.
    let shown = Memo::new(move |before: Option<&(Vec<Line>, u64)>| {
        if paused.get()
            && let Some(before) = before
        {
            return before.clone();
        }
        turn.track();
        log.copy()
    });
    let lines = Memo::new(move |_| {
        let words = words(&query.get());
        shown.with(|(lines, _)| {
            lines
                .iter()
                .filter(|(_, line)| matches(line, &words))
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    let new_ones = move || {
        turn.track();
        let count = log.lines.with_untracked(|all| all.count);
        count - shown.with(|(_, seen)| *seen).min(count)
    };

    let to_end = move || {
        // The log may be gone before its frame comes: a hidden page draws none.
        if let Some(frame) = frame.try_get_untracked().flatten() {
            frame.set_scroll_top(frame.scroll_height());
        }
    };
    Effect::new(move |_| {
        lines.track();
        if following.get() {
            // After the new lines stand in the page.
            request_animation_frame(to_end);
        }
    });
    let top_before = StoredValue::new(0);
    let scrolled = move || {
        let Some(frame) = frame.get_untracked() else {
            return;
        };
        let top = frame.scroll_top();
        let below = frame.scroll_height() - frame.client_height() - top;
        // Only a person scrolls up; lines that come make it longer at the bottom.
        if below <= NEAR_PX {
            following.set(true);
        } else if top < top_before.get_value() - 2 {
            following.set(false);
        }
        top_before.set_value(top);
    };

    view! {
        <div class=class_attr("log", class) role="group" aria-label=move || label.get()>
            <div class="log-tools">
                {filter
                    .then(|| {
                        view! {
                            <SearchField
                                value=query
                                label=Signal::derive(move || {
                                    texts().tools.filter_lines.to_string()
                                })
                                placeholder=Signal::derive(move || {
                                    texts().tools.filter_lines.to_string()
                                })
                            />
                        }
                    })}
                <IconButton
                    icon=Signal::derive(move || {
                        Some(if paused.get() { Icon::Play } else { Icon::Pause })
                    })
                    label=Signal::derive(move || {
                        let t = texts().charts;
                        if paused.get() { t.go_on } else { t.pause }.to_string()
                    })
                    on_click=Callback::new(move |()| paused.update(|on| *on = !*on))
                />
            </div>
            <div
                class="log-lines"
                role="log"
                aria-live="off"
                aria-label=move || label.get()
                tabindex="0"
                node_ref=frame
                on:scroll=move |_| scrolled()
                on:keydown=move |ev| {
                    if ev.key() == "End" {
                        ev.prevent_default();
                        following.set(true);
                        to_end();
                    }
                }
            >
                {move || {
                    lines
                        .with(Vec::is_empty)
                        .then(|| {
                            let t = texts().tools;
                            let none = shown.with(|(all, _)| all.is_empty());
                            view! {
                                <p class="log-none">
                                    {if none { t.log_empty } else { t.log_no_match }}
                                </p>
                            }
                        })
                }}
                <For
                    each=move || lines.get()
                    key=|line| line.0
                    children=|(_, line)| view! { <div class="log-line">{line.to_string()}</div> }
                />
            </div>
            <div class="log-foot">
                <span class="log-state">
                    {move || {
                        let t = texts().tools;
                        if paused.get() {
                            plural(new_ones() as i64, t.log_paused_one, t.log_paused_other)
                        } else if following.get() {
                            String::new()
                        } else {
                            t.log_behind.to_string()
                        }
                    }}
                </span>
                {move || {
                    (!following.get())
                        .then(|| {
                            view! {
                                <Button
                                    label=Signal::derive(move || {
                                        texts().tools.log_newest.to_string()
                                    })
                                    icon=Icon::ArrowDown
                                    on_click=Callback::new(move |()| {
                                        following.set(true);
                                        if let Some(frame) = frame.get_untracked() {
                                            let _ = frame.focus();
                                        }
                                    })
                                />
                            }
                        })
                }}
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(log: LogBuffer) -> Vec<(u64, String)> {
        let (lines, _) = log.copy();
        lines.into_iter().map(|(n, l)| (n, l.to_string())).collect()
    }

    #[test]
    fn it_keeps_the_last_lines_and_their_numbers() {
        let owner = Owner::new();
        owner.with(|| {
            let log = LogBuffer::new(3);
            log.push("one");
            log.push("two\r\nthree");
            log.extend(["four", "five"]);
            let kept = all(log);
            assert_eq!(kept.iter().map(|l| l.0).collect::<Vec<_>>(), [2, 3, 4]);
            assert_eq!(kept[0].1, "three");
            log.clear();
            log.push("six");
            assert_eq!(all(log), [(5, "six".to_string())]);
        });
    }

    #[test]
    fn a_filter_is_words_in_any_case_and_order() {
        let words = words("  Pump ERR ");
        assert!(matches("12:00 err: pump 2 stands", &words));
        assert!(!matches("12:00 pump on", &words));
        assert!(matches("anything", &[]));
    }
}
