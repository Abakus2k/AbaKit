//! `GET /aba/log`: the page on which the person switches the log on and off, looks at it, takes it along and deletes
//! it. A page without a script, in the person's look.

use aba_core::theme::{Look, Palette};
use aba_core::uilog::LOG_PATH;
use aba_core::{fill, plural, texts};
use axum::{
    extract::State,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use chrono::{DateTime, Local, NaiveDate};
use maud::{DOCTYPE, Markup, PreEscaped, html};
use percent_encoding::percent_decode_str;

use super::{
    Caller, Context, Now, Receiver, context, device_ids, failed, no_store, state_of, turned_away,
};
use crate::{
    Lang,
    theme::{ThemeCookie, current_look, safe_back, themed_head},
    ui::{Button, disclosure},
};

/// The lines the page shows.
const SHOWN: usize = 50;

/// The icon of a page whose app names none: an empty one, so the browser does not ask for `/favicon.ico`.
const NO_ICON: PreEscaped<&str> = PreEscaped(r#"<link rel="icon" href="data:,">"#);

/// What the page is made of.
struct View {
    app: String,
    local: bool,
    on: bool,
    today: usize,
    last: Option<u64>,
    lines: Vec<String>,
    /// Lines of another app lie here too: a button for all of them is true.
    others: bool,
}

pub(super) async fn show(State(log): State<Receiver>, caller: Caller) -> Response {
    let ctx = match context(&log, &caller) {
        Ok(ctx) => ctx,
        Err(code) => return turned_away(code),
    };
    let lang = language(&caller);
    let back = way_back(&caller);
    let look = current_look()
        .unwrap_or_else(|| ThemeCookie::from_headers(&caller.headers).look(Palette::default()));
    if !ctx.may {
        let t = texts(lang).flows;
        let body = html! {
            h1 { (t.log_title) }
            p { (t.log_not_you) }
            (back_link(lang, &back))
        };
        return answer(StatusCode::FORBIDDEN, page(lang, look, body));
    }
    match view(&log, &ctx, &caller) {
        Ok(view) => {
            let body = html! { (content(lang, &view)) (back_link(lang, &back)) };
            answer(StatusCode::OK, page(lang, look, body))
        }
        Err(error) => failed(error),
    }
}

fn view(log: &Receiver, ctx: &Context, caller: &Caller) -> std::io::Result<View> {
    let cookies = caller.cookies();
    let now = Now::read();
    let mut store = log.store(now);
    let known = store.device(ctx.local, device_ids(&cookies))?.is_some();
    let state = state_of(&mut store, ctx, aba_core::uilog::mark(&cookies), known, now)?;
    Ok(View {
        app: ctx.app.clone(),
        local: ctx.local,
        on: state.on,
        today: state.today,
        last: state.last,
        lines: store.newest(&ctx.app, SHOWN)?,
        others: !ctx.local || store.has_others(&ctx.app)?,
    })
}

/// Where "Back" goes, as on `/aba/theme`: `?back=` when it is a path of this app, else the app's
/// start. In an installed app without the browser's bar this page has no other way out.
fn way_back(caller: &Caller) -> String {
    let named = caller
        .uri
        .query()
        .and_then(|query| super::field(query.as_bytes(), "back"))
        .map(|value| percent_decode_str(value).decode_utf8_lossy().into_owned());
    safe_back(named.as_deref()).to_owned()
}

fn back_link(lang: Lang, back: &str) -> Markup {
    html! { p { a class="btn" href=(back) { (texts(lang).themes.back) } } }
}

/// The `?lang=`, else the first language of `Accept-Language` the kit speaks, else German, as `/aba/theme`.
fn language(caller: &Caller) -> Lang {
    let named = caller
        .uri
        .query()
        .and_then(|query| super::field(query.as_bytes(), "lang"))
        .and_then(Lang::parse);
    named
        .or_else(|| {
            caller
                .headers
                .get(header::ACCEPT_LANGUAGE)?
                .to_str()
                .ok()?
                .split(',')
                .filter_map(|tag| Lang::parse(tag.split(';').next().unwrap_or("")))
                .next()
        })
        .unwrap_or_default()
}

fn answer(status: StatusCode, page: Markup) -> Response {
    no_store((status, page).into_response())
}

fn page(lang: Lang, look: Look, body: Markup) -> Markup {
    html! {
        (DOCTYPE)
        html lang=(lang.code()) data-palette=(look.palette.name()) data-theme=[look.scheme.attribute()] {
            head {
                (themed_head(look, texts(lang).flows.log_title))
                (NO_ICON)
            }
            body {
                main id="main" class="main" tabindex="-1" {
                    div class="page" { (body) }
                }
            }
        }
    }
}

/// `last at {time}`: the clock time of today, with the date for another day.
fn when(ms: u64, today: NaiveDate) -> Option<String> {
    let at = DateTime::from_timestamp_millis(i64::try_from(ms).ok()?)?.with_timezone(&Local);
    let format = if at.date_naive() == today {
        "%H:%M"
    } else {
        "%Y-%m-%d %H:%M"
    };
    Some(at.format(format).to_string())
}

fn content(lang: Lang, view: &View) -> Markup {
    let t = texts(lang).flows;
    let today = i64::try_from(view.today).unwrap_or(i64::MAX);
    let mut counts = plural(today, t.log_today_one, t.log_today);
    if let Some(time) = view.last.and_then(|ms| when(ms, Local::now().date_naive())) {
        counts.push_str(", ");
        counts.push_str(&fill(t.log_last, &[("time", &time)]));
    }
    let (action, switch) = if view.on {
        ("/aba/log/off", Button::new(t.log_stop).submit())
    } else {
        ("/aba/log/on", Button::new(t.log_start).primary().submit())
    };
    let delete = |label: &str, what: &str| {
        disclosure(
            label,
            false,
            html! {
                form method="post" action=(format!("{LOG_PATH}/delete")) {
                    (Button::new(label).danger().submit().named("what", what))
                }
            },
        )
    };
    html! {
        h1 { (t.log_title) }
        p { (t.log_what) }
        form method="post" action=(action) { (switch) }
        p class="muted" { @if view.local { (t.log_where_pc) } @else { (t.log_where) } }
        p { (counts) }
        p {
            (Button::new(t.export)
                .href(format!("{LOG_PATH}/mine"))
                .download(format!("usage-log-{}.jsonl", view.app)))
        }
        (disclosure(t.log_lines, false, html! {
            // A box that scrolls: reached by keyboard in every browser, and named.
            pre class="log-lines log-line" tabindex="0" role="region" aria-label=(t.log_lines) {
                (view.lines.join("\n"))
            }
        }))
        (delete(t.log_delete_app, "app"))
        @if view.others { (delete(t.log_delete_all, "all")) }
    }
}
