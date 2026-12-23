//! The gallery page of the notice over everything (0.12.0): over the page, over two sheets, over the
//! pictures' full screen. The buttons have ids, so a browser test can press them by script while a
//! modal dialog covers them.

use aba_ui::*;
use leptos::prelude::*;

use super::{Area, Frame, PageDef, state};

/// The pages this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Widgets => vec![PageDef {
            slug: "notice-over",
            title: "Notice over everything",
            about: "0.12.0: an urgent notice over the page, an open sheet and the pictures, that moves nothing.",
            frame: Frame::Gallery,
            view: over,
        }],
        _ => Vec::new(),
    }
}

/// A text of 600 letters.
fn long_text() -> String {
    "The gate is falling faster than it should and nothing slows it down. "
        .repeat(9)
        .chars()
        .take(600)
        .collect()
}

/// A button of the page that a test finds by its id.
#[component]
fn Act(id: &'static str, label: &'static str, run: Callback<()>) -> impl IntoView {
    view! {
        <button class="btn" type="button" id=id on:click=move |_| run.run(())>
            {label}
        </button>
    }
}

fn over() -> AnyView {
    let first = RwSignal::new(false);
    let second = RwSignal::new(false);
    let long = RwSignal::new(false);
    let words = RwSignal::new(0_u32);
    let calls = RwSignal::new(0_u32);
    let seen = RwSignal::new(0_u32);
    // The sheet that is written first opens over the other one.
    let (upper, lower) = (RwSignal::new(false), RwSignal::new(false));
    let there = RwSignal::new(true);
    let pictures = RwSignal::new(false);
    let toggle = |on: RwSignal<bool>| Callback::new(move |()| on.update(|v| *v = !*v));
    let set = |on: RwSignal<bool>, to: bool| Callback::new(move |()| on.set(to));
    let text = move || match calls.get() {
        0 => "The gate is falling.".to_string(),
        n => format!("The gate is falling, {n} m left."),
    };
    let title = move || match words.get() {
        0 => "Take cover".to_string(),
        n => format!("Take cover, call {n}"),
    };
    view! {
        {state(
            "over",
            view! {
                <div class="btn-row">
                    <Act id="over-first" label="First notice" run=toggle(first) />
                    <Act id="over-second" label="Second notice" run=toggle(second) />
                    <Act id="over-long" label="Long notice" run=toggle(long) />
                    <Act
                        id="over-words"
                        label="Other words"
                        run=Callback::new(move |()| words.update(|n| *n += 1))
                    />
                    <Act
                        id="over-text"
                        label="Another text"
                        run=Callback::new(move |()| calls.update(|n| *n += 1))
                    />
                    <Act id="over-shut" label="Shut the lower sheet" run=set(lower, false) />
                    <Act
                        id="over-blink"
                        label="Set and unset at once"
                        run=Callback::new(move |()| {
                            first.set(true);
                            first.set(false);
                        })
                    />
                </div>
                <p id="over-below">"Pressed: " <span id="over-seen">{move || seen.get()}</span></p>
                <div class="btn-row">
                    <Act id="over-lower" label="Open a sheet" run=set(lower, true) />
                    <Act id="over-upper" label="Open the sheet over it" run=set(upper, true) />
                    <Act id="over-leave" label="Remove both sheets" run=set(there, false) />
                    <Act id="over-pictures" label="Open the pictures" run=set(pictures, true) />
                </div>
                <Show when=move || first.get()>
                    <Notice
                        over=true
                        kind=NoticeKind::Error
                        size=NoticeSize::Big
                        title=Signal::derive(title)
                        text=Signal::derive(text)
                        actions=move || {
                            view! {
                                <Button
                                    id="over-press"
                                    label="Seen"
                                    on_click=Callback::new(move |_| seen.update(|n| *n += 1))
                                />
                                <Button
                                    id="over-close"
                                    label="Close"
                                    on_click=Callback::new(move |_| first.set(false))
                                />
                            }
                        }
                    />
                </Show>
                <div class="legible">
                    <Show when=move || second.get()>
                        <Notice over=true kind=NoticeKind::Ok text="The link is back." flash=true />
                    </Show>
                    <Show when=move || long.get()>
                        <Notice
                            over=true
                            kind=NoticeKind::Warn
                            size=NoticeSize::Big
                            title="A long story"
                            text=long_text()
                            actions=move || {
                                view! {
                                    <Button
                                        id="over-long-close"
                                        label="Close"
                                        on_click=Callback::new(move |_| long.set(false))
                                    />
                                }
                            }
                        />
                    </Show>
                </div>
            },
        )}
        <Show when=move || there.get()>
            <Sheet open=upper title="The upper sheet">
                <p>"It opened last."</p>
                <TextField label="Remark" bind=RwSignal::new(String::new()) />
                <Hold />
            </Sheet>
            <Sheet open=lower title="The lower sheet" back_closes=true>
                <p>"It opened first."</p>
                <Act id="over-upper-inside" label="Open the other one" run=set(upper, true) />
            </Sheet>
        </Show>
        <PictureScreen open=pictures />
    }
    .into_any()
}

/// A button that holds the sheet around it open, as a form with unsaved changes does.
#[component]
fn Hold() -> impl IntoView {
    let guard = use_context::<BackGuard>();
    let hold = move |()| {
        if let Some(guard) = guard {
            guard.set(|| true, || {});
        }
    };
    view! { <Act id="over-hold" label="Hold it open" run=Callback::new(hold) /> }
}

/// One picture in full screen.
#[component]
fn PictureScreen(open: RwSignal<bool>) -> impl IntoView {
    let picture = Picture::new(
        "data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg' width='800' \
         height='600'%3E%3Crect width='800' height='600' fill='%23b7c7e0'/%3E%3C/svg%3E",
        "A gate",
    );
    view! { <FullScreenPictures open label="Pictures of the gate" pictures=vec![picture] /> }
}
