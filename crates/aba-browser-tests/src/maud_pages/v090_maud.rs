//! The maud gallery's pages of the 0.9.0 maud twins of the browse widgets, served at `/maud/<slug>`
//! next to the pages of `maud_pages.rs` (tests/v090_maud.rs drives them): chips with an icon and
//! icon-only chips in a form, `ScrollMore` on a list that goes on over three pages (with
//! `/aba/aba-more.js`), and the `Pager` of a detail page over five items (with
//! `/aba/aba-pager.js`). The list and the items are pages of their own, so the script has real
//! pages to fetch; the language is carried in each link's query.
//!
//! | Page | Twins (0.9.0) |
//! |---|---|
//! | `/maud/v090-chips` | `ChoiceChips`: `ChoiceChip::icon`, `icons_only`, twelve icon-only chips, in a form |
//! | `/maud/v090-more` | `ScrollMore` on page 1 of a list: 20 rows, the next page is `v090-more-2` (and `-3` is the last, with no link) |
//! | `/maud/v090-more-short` | a first page of three rows: the script asks for the next page at once |
//! | `/maud/v090-more-nolist` | the next link leads to a page without the list: followed as a link |
//! | `/maud/v090-more-broken` | the next link leads to a page that does not exist: followed as a link |
//! | `/maud/v090-pager-1` to `-5` | `Pager` on five detail pages, with a text field and a note |

use aba_kit::theme::{MORE_PATH, PAGER_PATH};
use aba_kit::ui::{Button, ChipsLegend, ChoiceChip, ChoiceChips, Icon, Pager, ScrollMore, texts};
use maud::{Markup, Render, html};

use super::{Ctx, Page, state};

/// The pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[
    Page {
        slug: "v090-chips",
        title: "Chips with an icon and icon-only chips",
        about: "0.9.0: ChoiceChips with an icon before the text, and icon-only chips (44 px, the text for a screen reader), in a form.",
        body: chips_page,
    },
    Page {
        slug: "v090-more",
        title: "End-of-list link, page 1",
        about: "0.9.0: ScrollMore, a link to the next page that /aba/aba-more.js loads into the list.",
        body: more_page,
    },
    Page {
        slug: "v090-more-2",
        title: "End-of-list link, page 2",
        about: "The second page of the list.",
        body: more_page,
    },
    Page {
        slug: "v090-more-3",
        title: "End-of-list link, page 3",
        about: "The last page of the list: no link.",
        body: more_page,
    },
    Page {
        slug: "v090-more-short",
        title: "End-of-list link on a short page",
        about: "A first page too short to leave the window: the next one is asked for at once.",
        body: more_page,
    },
    Page {
        slug: "v090-more-nolist",
        title: "End-of-list link to a page without the list",
        about: "The next page has no list of this id: the link is followed.",
        body: more_page,
    },
    Page {
        slug: "v090-more-broken",
        title: "End-of-list link to a page that is gone",
        about: "The next page answers 404: the link is followed.",
        body: more_page,
    },
    Page {
        slug: "v090-pager-1",
        title: "Pager, item 1",
        about: "0.9.0: Pager on a detail page, the arrow keys and a swipe follow its links.",
        body: pager_page,
    },
    Page {
        slug: "v090-pager-2",
        title: "Pager, item 2",
        about: "The second item.",
        body: pager_page,
    },
    Page {
        slug: "v090-pager-3",
        title: "Pager, item 3",
        about: "The third item.",
        body: pager_page,
    },
    Page {
        slug: "v090-pager-4",
        title: "Pager, item 4",
        about: "The fourth item.",
        body: pager_page,
    },
    Page {
        slug: "v090-pager-5",
        title: "Pager, item 5",
        about: "The fifth item, the last.",
        body: pager_page,
    },
];

/// The slug of the page being rendered (`v090-more-2`).
fn slug(ctx: &Ctx) -> &str {
    ctx.path.rsplit('/').next().unwrap_or_default()
}

/// A link to another page of this gallery, in the page's language.
fn to(ctx: &Ctx, slug: &str) -> String {
    format!("/maud/{slug}?lang={}", ctx.lang.code())
}

// ---- chips ------------------------------------------------------------------------------------

fn chips_page(ctx: &Ctx) -> Markup {
    let back = format!("{}?lang={}", ctx.path, ctx.lang.code());
    let send = Button::new(texts(ctx.lang).maud.send)
        .primary()
        .icon(Icon::Send)
        .submit();
    let diet = |icons_only: bool| {
        let group = ChoiceChips::check(ChipsLegend::shown("Diet"), "diet")
            .chip(ChoiceChip::new("veg", "Vegetarian").icon(Icon::Check))
            .chip(
                ChoiceChip::new("quick", "Quick")
                    .icon(Icon::Clock)
                    .title("Under 30 minutes"),
            )
            .chip(ChoiceChip::new("fav", "Favourites").icon(Icon::Heart));
        if icons_only {
            group.icons_only()
        } else {
            group
        }
    };
    let icons = [
        Icon::Check,
        Icon::Clock,
        Icon::Heart,
        Icon::Plus,
        Icon::Edit,
        Icon::Trash,
        Icon::Search,
        Icon::Send,
        Icon::Star,
        Icon::Close,
        Icon::Refresh,
        Icon::Gear,
    ];
    let many = ChoiceChips::check("Many", "many").icons_only().chips(
        icons
            .iter()
            .enumerate()
            .map(|(i, icon)| ChoiceChip::new(format!("c{i}"), format!("Choice {i}")).icon(*icon)),
    );
    html! {
        (state("chips-icons", html! {
            form method="post" action=(back) {
                (diet(false))
                div class="btn-row" { (send.clone()) }
            }
        }))
        (state("chips-icons-only", html! {
            form method="post" action=(back) {
                (diet(true))
                div class="btn-row" { (send.clone()) }
            }
        }))
        (state("chips-icons-only-many", many.render()))
        (state("chips-icons-radio", html! {
            form method="post" action=(back) {
                (ChoiceChips::radio("Sort", "sort").icons_only()
                    .chip(ChoiceChip::new("new", "Newest").icon(Icon::Clock).checked(true))
                    .chip(ChoiceChip::new("fav", "Favourites").icon(Icon::Heart)))
                div class="btn-row" { (send) }
            }
        }))
    }
}

// ---- the end-of-list link ---------------------------------------------------------------------

/// Rows of one page of the list: `count` rows numbered from `first`.
fn rows_of(first: u32, count: u32) -> Markup {
    html! {
        @for n in first..first + count {
            li class="row" {
                span class="row-title" { a href=(format!("#recipe-{n}")) { "Recipe " (n) } }
                span class="row-meta" { "Number " (n) }
            }
        }
    }
}

fn more_page(ctx: &Ctx) -> Markup {
    let which = slug(ctx).to_owned();
    // (first row, rows, the next page's slug, the link's margin)
    let (first, count, next, margin) = match which.as_str() {
        "v090-more-2" => (21, 20, Some("v090-more-3"), 100),
        "v090-more-3" => (41, 7, None, 100),
        "v090-more-short" => (1, 3, Some("v090-more-2"), 100),
        "v090-more-nolist" => (1, 20, Some("v090-pager-1"), 100),
        "v090-more-broken" => (1, 20, Some("v090-more-gone"), 100),
        _ => (1, 20, Some("v090-more-2"), 100),
    };
    html! {
        script src=(MORE_PATH) defer {}
        (state("more-list", html! {
            ul id="recipes" class="rows" { (rows_of(first, count)) }
            @if let Some(next) = next {
                (ScrollMore::new(ctx.lang, to(ctx, next)).list("recipes").margin_px(margin))
            }
        }))
        p id="after" { "After the list." }
    }
}

// ---- the pager --------------------------------------------------------------------------------

fn pager_page(ctx: &Ctx) -> Markup {
    let n: u32 = slug(ctx)
        .rsplit('-')
        .next()
        .and_then(|n| n.parse().ok())
        .unwrap_or(1);
    let item = |i: u32| format!("v090-pager-{i}");
    let previous = (n > 1).then(|| to(ctx, &item(n - 1)));
    let next = (n < 5).then(|| to(ctx, &item(n + 1)));
    html! {
        script src=(PAGER_PATH) defer {}
        (state("pager", html! {
            (Pager::new(ctx.lang, previous.as_deref(), next.as_deref()).position(n, 5))
            p id="item" { "Item " (n) " of 5" }
            label class="field" {
                span class="field-label" { "A note" }
                input class="input" id="note" type="text" name="note";
            }
        }))
    }
}
