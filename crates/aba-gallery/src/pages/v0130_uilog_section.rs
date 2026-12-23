//! The gallery pages of the usage log's settings section (0.13.0): `/flows/usage-log-section`, a
//! settings page with the section last on it (`?asks=1` for an app that may ask), and
//! `/flows/usage-log-outbox`, where buttons drive what waits on the device and how it is sent, so a
//! browser test can do what the capture will. The lines are invented.

use aba_core::uilog::{Line, Session};
use aba_ui::uilog::outbox::{self, Sent, harness};
use aba_ui::*;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::use_query_map;

use super::{Area, Frame, PageDef, state};

/// The pages this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Flows => vec![
            PageDef {
                slug: "usage-log-section",
                title: "Settings: the usage log",
                about: "0.13.0: the switch, what waits, and the way to the log; last on the page.",
                frame: Frame::Gallery,
                view: section,
            },
            PageDef {
                slug: "usage-log-outbox",
                title: "Usage log: what waits on the device",
                about: "0.13.0: lines that wait, how they are sent and what each answer does.",
                frame: Frame::Gallery,
                view: waiting_lines,
            },
        ],
        _ => Vec::new(),
    }
}

fn section() -> AnyView {
    let asks = use_query_map().read_untracked().get("asks").is_some();
    view! {
        {state(
            "usage-log",
            view! {
                <AboutSection version=env!("CARGO_PKG_VERSION") build_id="gallery" />
                <UiLogSection asks />
            },
        )}
    }
    .into_any()
}

/// A number typed into a field.
#[component]
fn Number(id: &'static str, value: RwSignal<String>) -> impl IntoView {
    view! {
        <label class="kv">
            {id}
            <input
                id=id
                inputmode="numeric"
                prop:value=move || value.get()
                on:input=move |ev| value.set(event_target_value(&ev))
            />
        </label>
    }
}

fn number(value: RwSignal<String>) -> u64 {
    value.get_untracked().trim().parse().unwrap_or(0)
}

/// A route of the longest length, for lines that fill the storage.
const LONG_ROUTE: &str = "/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

fn waiting_lines() -> AnyView {
    // The session's number, how many lines, how long ago they were written (ms), whether they are
    // long, and what is added to the clock of a tick.
    let seed = RwSignal::new("1".to_string());
    let count = RwSignal::new("1".to_string());
    let age = RwSignal::new("0".to_string());
    let long = RwSignal::new("0".to_string());
    let ahead = RwSignal::new("0".to_string());
    let next = StoredValue::new(0_u32);
    let session = RwSignal::new(Session::from_random(1));
    let opened = RwSignal::new(String::new());
    let lost = RwSignal::new(0_u32);
    let answered = RwSignal::new(String::new());
    let ended = RwSignal::new(String::new());
    let waits = RwSignal::new(0_u32);
    let read = move || {
        ended.set(harness::ended().to_string());
        waits.set(outbox::waiting());
    };
    let push = move |lines: u64| {
        let t = harness::now().saturating_sub(number(age));
        let s = session.get_untracked();
        for _ in 0..lines {
            next.update_value(|n| *n += 1);
            let (n, s) = (next.get_value(), s.as_str());
            let text = if number(long) == 0 {
                format!(r#"{{"t":{t},"s":"{s}","n":{n},"e":"away","p":"/week","ms":183000}}"#)
            } else {
                format!(
                    r#"{{"t":{t},"s":"{s}","n":{n},"e":"press","p":"{LONG_ROUTE}","at":"main/button1","k":"button","x":1,"y":2,"deep":0,"by":"touch","r":"none"}}"#
                )
            };
            match Line::read(&text) {
                Ok(line) => lost.update(|lost| *lost += harness::push(&line)),
                Err(why) => answered.set(format!("{why:?}")),
            }
        }
        read();
    };
    let tick = move || {
        harness::tick(harness::now() + number(ahead));
        read();
    };
    let press = |label: &'static str, id: &'static str, act: Callback<()>| {
        view! {
            <button class="btn" type="button" id=id on:click=move |_| act.run(())>
                {label}
            </button>
        }
    };
    view! {
        {state(
            "outbox",
            view! {
                <Number id="ob-seed" value=seed />
                <Number id="ob-count" value=count />
                <Number id="ob-age" value=age />
                <Number id="ob-long" value=long />
                <Number id="ob-ahead" value=ahead />
                <div class="btn-row">
                    {press(
                        "Open",
                        "ob-open",
                        Callback::new(move |()| {
                            let new = Session::from_random(number(seed));
                            session.set(new);
                            next.set_value(0);
                            opened.set(harness::open(new).to_string());
                            read();
                        }),
                    )}
                    {press("Push", "ob-push", Callback::new(move |()| push(number(count))))}
                    {press("Tick", "ob-tick", Callback::new(move |()| tick()))}
                    {press(
                        "Tick, then push",
                        "ob-tick-push",
                        Callback::new(move |()| {
                            tick();
                            push(1);
                        }),
                    )}
                    {press(
                        "Leave",
                        "ob-leave",
                        Callback::new(move |()| {
                            harness::leave();
                            read();
                        }),
                    )}
                    {press(
                        "Go on",
                        "ob-go-on",
                        Callback::new(move |()| {
                            harness::go_on();
                            read();
                        }),
                    )}
                    {press(
                        "Forget",
                        "ob-forget",
                        Callback::new(move |()| {
                            outbox::forget();
                            read();
                        }),
                    )}
                    {press(
                        "Send now",
                        "ob-send",
                        Callback::new(move |()| {
                            answered.set(String::new());
                            spawn_local(async move {
                                let word = match outbox::send_now().await {
                                    Sent::All => "all",
                                    Sent::Kept => "kept",
                                    Sent::Off => "off",
                                };
                                answered.set(word.to_string());
                                read();
                            });
                        }),
                    )}
                    {press(
                        "Ask",
                        "ob-ask",
                        Callback::new(move |()| {
                            answered.set(String::new());
                            spawn_local(async move {
                                answered.set(harness::ask().await.to_string());
                                read();
                            });
                        }),
                    )}
                    {press("Read", "ob-read", Callback::new(move |()| read()))}
                    // A second page of this address, with its own session: the test drives it from
                    // here.
                    {press(
                        "Second page",
                        "ob-second",
                        Callback::new(move |()| {
                            if let Some(window) = web_sys::window() {
                                let _ = window
                                    .open_with_url_and_target(
                                        "/flows/usage-log-outbox",
                                        "second",
                                    );
                            }
                        }),
                    )}
                </div>
                <p data-out="opened">{move || opened.get()}</p>
                <p data-out="lost">{move || lost.get()}</p>
                <p data-out="answered">{move || answered.get()}</p>
                <p data-out="ended">{move || ended.get()}</p>
                <p data-out="waiting">{move || waits.get()}</p>
            },
        )}
    }
    .into_any()
}
