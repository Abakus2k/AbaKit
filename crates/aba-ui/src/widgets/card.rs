//! A card's head (heading plus a link or badge), a list of rows (name left, numbers
//! right) and a grid of tiles.
//!
//! Markup: docs/markup-contract.md, section 2 (CardHead, RowList, Tiles):
//!
//! - [`CardHead`]: `div.card-head > h2 + the aside`. The heading wraps; the aside keeps its width.
//! - [`RowList`] and [`Row`]: `ul.rows > li.row > div.row-main (span.row-title + span.row-meta?) +
//!   span.row-value`; the numbers are tabular and on the right.
//! - [`Tiles`] and [`Tile`]: `ul.tiles > li > a.tile (span.tile-name + span.tile-about)`; a
//!   tile that is not there yet is a `span.tile.planned`, not a link.
//!
//! 0.5.0: a row's actions (`div.row-actions` after the value) and a fold the row wide
//! (`div.row-below`; fixture `widgets/row-list-actions`), the current row
//! (`li.row[aria-current=step]`; fixture `widgets/row-list-current`) and a quiet one
//! (`li.row.quiet`; fixture `widgets/row-list-quiet`). The maud twin is `aba_kit::ui::Row`.
//!
//! 0.7.0: a picture before the title (`span.row-lead` first in `.row-main`; fixture
//! `widgets/row-lead`) and the whole row as one target: `link` makes `.row-main` an
//! `a.row-main[href]` (`widgets/row-link`; `external` as [`LinkButton`](crate::LinkButton) does,
//! `widgets/row-link-external`), `on_click` a `button.row-main[type=button]`
//! (`widgets/row-button`). The target is stretched over the whole row by the stylesheet, at
//! least 44 px high; the row's actions, fold and children stay their own targets.
//!
//! 0.9.0: an icon at the end of a row's value (`end_icon` with `end_label`: `span.row-value >
//! ICON + span.sr-only`; fixture `widgets/row-end-icon`), inside the value so the stretched
//! target of a row that is one link covers it and a tap on the icon follows the row.
//!
//! 0.8.0: a tinted row (`tone`: `li.row.tone-ok`, `tone-warn`, `tone-danger`, `tone-info`;
//! fixture `widgets/row-tone`), a tint and a bar on the start side.

use leptos::prelude::*;

use super::badge::BadgeKind;
use super::common::{class_attr, join_class};
use crate::icon::{Icon, icon};
use crate::lang::text_or;

/// A card's head: the heading on the left and what stands beside it (a link, a badge) on the
/// right.
///
/// ```ignore
/// <CardHead title="Today"><a href="/tasks">"All"</a></CardHead>
/// <CardHead title="Sets" level=3 />
/// ```
#[component]
pub fn CardHead(
    #[prop(into)] title: Signal<String>,
    /// The heading's level: 2 (the default) or 3.
    #[prop(default = 2)]
    level: u8,
    /// The heading's `id`, for a `section` that names itself by it (`aria-labelledby`).
    #[prop(optional, into)]
    id: MaybeProp<String>,
    /// Beside the heading.
    #[prop(optional)]
    children: Option<Children>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let heading = if level == 3 {
        view! {
            <h3 id=move || id.get()>{move || title.get()}</h3>
        }
        .into_any()
    } else {
        view! {
            <h2 id=move || id.get()>{move || title.get()}</h2>
        }
        .into_any()
    };
    view! {
        <div class=class_attr("card-head", class)>{heading} {children.map(|children| children())}</div>
    }
}

/// A list of rows: a name on the left (and a second line), a number on the right. The rows are
/// [`Row`]s.
///
/// ```ignore
/// <RowList label="Exercises">
///     <Row title="Push-ups" meta="3 sets" value="45" />
///     <Row title="Plank" value="2:00" />
/// </RowList>
/// ```
#[component]
pub fn RowList(
    /// Names the list for a screen reader.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    children: Children,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <ul class=class_attr("rows", class) aria-label=move || label.get()>
            {children()}
        </ul>
    }
}

/// One row of a [`RowList`].
///
/// ```ignore
/// <Row title="Water the plants" meta="Today"
///     actions=|| view! { <Button label="Done" /> }
///     below=|| view! { <Disclosure title="Rename"><RenameForm /></Disclosure> } />
/// <Row title="Tuesday" value="30 min" current=true />
/// <Row title="Monday" value="45 min" quiet=true />
/// // A thumbnail first, the whole row one link (or, with `on_click` alone, one button):
/// <Row title="Bench press" meta="3 sets" link="/exercises/7"
///     lead=|| view! { <img src="/img/7.png" alt="" width="40" height="40" /> } />
/// <Row title="Open the log" on_click=Callback::new(move |()| open.set(true)) />
/// ```
#[component]
pub fn Row(
    #[prop(into)] title: Signal<String>,
    /// A second, quieter line under the title.
    #[prop(optional, into)]
    meta: MaybeProp<String>,
    /// The number (or short text) on the right; one too long to stand beside the title goes
    /// onto a line of its own under it.
    #[prop(optional, into)]
    value: MaybeProp<String>,
    /// Makes the title a link (only the title; see `link` for the whole row).
    #[prop(optional, into)]
    href: MaybeProp<String>,
    /// A picture before the title (a thumbnail, an [`Avatar`](crate::Avatar)): `span.row-lead`
    /// as the first part of `.row-main`, beside the title and the second line. It must be
    /// phrasing content (a `span`, an `img`), because it sits inside a link or a button when the
    /// row is one.
    #[prop(optional, into)]
    lead: Option<ViewFn>,
    /// The whole row is one link: `.row-main` becomes `a.row-main[href]`, and a tap anywhere on
    /// the row (the value, the padding) follows it. The row's `actions`, `below` and children
    /// stay their own targets. Wins over `href`.
    #[prop(optional, into)]
    link: MaybeProp<String>,
    /// With `link`: opens in a new tab (`target="_blank"`, `rel="noopener noreferrer"`), as
    /// [`LinkButton`](crate::LinkButton) does, and a screen reader hears that after the text.
    #[prop(optional)]
    external: bool,
    /// Makes the whole row one target. Without `link` it is a button (`button.row-main`) that
    /// runs the callback; with `link` it runs before the browser or the router follows the link.
    #[prop(optional)]
    on_click: Option<Callback<()>>,
    /// Buttons, links or one-button forms that act on the row (`div.row-actions`, after the
    /// value): they wrap as one group, and the row wraps them under its text when they do not
    /// fit beside it.
    #[prop(optional, into)]
    actions: Option<ViewFn>,
    /// A fold under the row, the whole row wide (`div.row-below`): an edit form in a
    /// [`Disclosure`](crate::Disclosure), a note.
    #[prop(optional, into)]
    below: Option<ViewFn>,
    /// The row the list stands at now (`aria-current="step"`): today in a plan, the step being
    /// done. An edge on its start side marks it as well as the attribute (not colour alone).
    #[prop(optional, into)]
    current: Signal<bool>,
    /// A row that matters less now (`.quiet`): a done day, a skipped item. Its title is quieter.
    #[prop(optional, into)]
    quiet: Signal<bool>,
    /// A tinted row with a bar on its start side (0.8.0; `.tone-ok`, `.tone-warn`,
    /// `.tone-danger`, `.tone-info`): a day that went well, a line that needs a look. The default
    /// is no tone. The tint is never the only sign: the row's own text, an icon or a
    /// [`Badge`](crate::Badge) says it too.
    #[prop(optional, into)]
    tone: MaybeProp<BadgeKind>,
    /// An icon at the end of the value (0.9.0), in the same `span.row-value`: a state the row
    /// shows by a picture (a heart for liked, a minus for not wanted). It is part of the value, so
    /// when the row is one link or button the icon is covered by its stretched target and never
    /// takes the tap. With `value` the text comes first. Give `end_label` for what it says: the
    /// icon alone is decoration.
    #[prop(optional, into)]
    end_icon: MaybeProp<Icon>,
    /// What the `end_icon` says for a screen reader and no one else (`span.sr-only` after the
    /// icon): "Liked", "Not wanted".
    #[prop(optional, into)]
    end_label: MaybeProp<String>,
    /// More at the end of the row (a button), after the value.
    #[prop(optional)]
    children: Option<Children>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let row_class = move || {
        let mut own = String::from(if quiet.get() { "row quiet" } else { "row" });
        if let Some(tone) = tone.get().map(BadgeKind::class).filter(|c| !c.is_empty()) {
            own.push_str(" tone-");
            own.push_str(tone);
        }
        join_class(&own, class.get())
    };
    let hint = text_or(MaybeProp::<String>::default(), |t| t.flows.opens_in_new_tab);
    // The picture, the title (a link of its own only when the row is no target) and the second
    // line: what `.row-main` holds, whichever element it is.
    let body = move |title_link: bool| {
        view! {
            {lead.as_ref().map(|lead| view! { <span class="row-lead">{lead.run()}</span> })}
            <span class="row-title">
                {move || match href.get() {
                    Some(href) if title_link => view! { <a href=href>{title.get()}</a> }.into_any(),
                    _ => title.get().into_any(),
                }}
            </span>
            {move || meta.get().map(|line| view! { <span class="row-meta">{line}</span> })}
        }
    };
    let main = move || match (link.get(), on_click) {
        (Some(url), click) => view! {
            <a
                class="row-main"
                href=url
                target=external.then_some("_blank")
                rel=external.then_some("noopener noreferrer")
                on:click=move |_| {
                    if let Some(callback) = click {
                        callback.run(());
                    }
                }
            >
                {body(false)}
                {external.then(|| view! { <span class="sr-only">{move || hint.get()}</span> })}
            </a>
        }
        .into_any(),
        (None, Some(click)) => view! {
            <button class="row-main" type="button" on:click=move |_| click.run(())>
                {body(false)}
            </button>
        }
        .into_any(),
        (None, None) => view! { <div class="row-main">{body(true)}</div> }.into_any(),
    };
    view! {
        <li class=row_class aria-current=move || current.get().then_some("step")>
            {main}
            {move || {
                let (text, end) = (value.get(), end_icon.get());
                (text.is_some() || end.is_some())
                    .then(|| {
                        view! {
                            <span class="row-value">
                                {text}
                                {end.map(icon)}
                                {end.and(end_label.get().filter(|label| !label.is_empty()))
                                    .map(|label| view! { <span class="sr-only">{label}</span> })}
                            </span>
                        }
                    })
            }}
            {children.map(|children| children())}
            {actions.map(|actions| view! { <div class="row-actions">{actions.run()}</div> })}
            {below.map(|below| view! { <div class="row-below">{below.run()}</div> })}
        </li>
    }
}

/// A grid of tiles: a name and a line each, a link to a place. The tiles are [`Tile`]s.
///
/// ```ignore
/// <Tiles label="Apps">
///     <Tile name="Day" about="Tasks and goals" href="/day" />
///     <Tile name="Books" about="Planned" planned=true />
/// </Tiles>
/// ```
#[component]
pub fn Tiles(
    /// Names the list for a screen reader.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    children: Children,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <ul class=class_attr("tiles", class) aria-label=move || label.get()>
            {children()}
        </ul>
    }
}

/// One tile of [`Tiles`]: a link, or with `planned` (or without an `href`) a tile that is not a
/// link yet.
#[component]
pub fn Tile(
    #[prop(into)] name: Signal<String>,
    #[prop(optional, into)] about: MaybeProp<String>,
    #[prop(optional, into)] href: MaybeProp<String>,
    /// Not there yet: shown, not a link.
    #[prop(optional)]
    planned: bool,
) -> impl IntoView {
    let inside = move || {
        view! {
            <span class="tile-name">{move || name.get()}</span>
            {move || about.get().map(|line| view! { <span class="tile-about">{line}</span> })}
        }
    };
    view! {
        <li>
            {move || match href.get() {
                Some(href) if !planned => {
                    view! {
                        <a class="tile" href=href>
                            {inside()}
                        </a>
                    }
                        .into_any()
                }
                _ => {
                    view! { <span class="tile planned">{inside()}</span> }.into_any()
                }
            }}
        </li>
    }
}
