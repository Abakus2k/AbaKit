# Moving an app onto AbaKit v0.8.0

The recipe for the 0.8.0 widgets, per widget: what an app deletes and what it calls. It continues
[adopt-v0.7.md](adopt-v0.7.md) (and through it [adopt-v0.6.md](adopt-v0.6.md) and
[adopt-v0.4.md](adopt-v0.4.md)) and assumes the app is on 0.7.x already. Read the 0.8.0 entry of
[CHANGELOG.md](../CHANGELOG.md) first (the **Breaking** lines), then [charts.md](charts.md) for the
chart tips and [conventions.md](conventions.md) section 5 for when a tip is the right tool. The
markup of every new piece is in [markup-contract.md](markup-contract.md), section 5c. The gallery
shows each in its states: the pages `widgets/tips`, `widgets/browse`, `widgets/scroll-more`,
`widgets/scroll-more-short`, `flows/sheet-pager`, the new states on `charts/bars` and
`charts/small`, and the maud pages `/maud/blocks-tips`, `/maud/charts-bars` and
`/maud/charts-small` (every state has an address `#state-<name>`).

Rule of the move, as before: the app keeps no widget of its own and no CSS rule for a kit class.
When the kit lacks something, the change does not build it: it follows
[kit-requests.md](kit-requests.md) (one journal record, a stopgap only where the release cannot
wait, marked `KIT GAP (AbaKit vX.Y.Z): ...`).

## 1. Dependencies and the three things every app checks

| Kind | Change |
|---|---|
| Leptos client | `aba-ui = { git = "https://github.com/Abakus2k/AbaKit", tag = "v0.8.0" }` and its server crate on the same tag; then `cargo update -p aba-kit -p aba-ui -p aba-core` |
| maud server | `aba-kit = { git = "...", tag = "v0.8.0" }` (and `aba-core` on the same tag where the page names its types) |
| static app | copy `assets/aba-theme.css` and `assets/aba-chart.js` from the tag (the chart script now also shows the tips of the dot pair, the ranked bars and the heat tiles); `aba_kit::http::check_static_copy(dir)` is the one-line test that the copies equal the tag's |

1. **`DotRow` literals.** `aba_core::chart::DotRow` has two more fields, `lead` and `delta_text`.
   An app that builds one by hand adds `lead: None, delta_text: String::new()`, or better calls
   `dot_pair` / `dot_pair_by`, which fill them. The `DotPair` builders need no change.
2. **`Icon` matches and arrays.** `Icon` has 23 more variants; an exhaustive `match` over it needs
   the new arms (or a wildcard), and a type that names `[Icon; 70]` becomes `[Icon; 93]`.
3. **Classes.** The new classes are reserved (list in the CHANGELOG, Changed). Before the move,
   grep the app's own stylesheet for `tip`, `tip-anchor`, `fact-*`, `tone-*`, `scroll-more*`,
   `sheet-pager`, `icon-only`, `lead-*`, `has-tips` and `heat-wrap`: a rule with one of those names
   collides with the kit and goes (the kit's widget replaces the hand-made one anyway). A legend
   whose swatches the app coloured by hand needs no rule any more: the swatch follows its series.

## 2. Tips and facts

| Instead of | Call (Leptos / maud) |
|---|---|
| a `title` attribute carrying a sentence, or a hand-made hover box | `<Tooltip tip=..>trigger</Tooltip>` / `Tooltip::new(trigger, tip)`; `focusable` when the trigger is text or an icon and no control; `place=TipPlace::Below` / `.place(TipPlace::Below)` near the top of a window |
| a line of icons with a number each (time, count, level) built by hand | `<FactList facts=Signal<Vec<Fact>>>` with `Fact::new(text).icon(..).label(..).tone(..)` / `FactList::new().fact(Fact::new(text))`; inside a `Tooltip` or in a card |
| a row tinted by an app class (a good day, a line that needs a look) | `<Row tone=BadgeKind::Ok ..>` / `Row::tone(BadgeKind::Ok)`: tint and 3 px bar; the row still carries a badge or an icon so colour is never the only sign |

Rules: a tip only adds. What a person needs to use the page stays in its text or its
`aria-label`. A tip holds text, badges or a `FactList`, nothing to click. A trigger that holds a
control gets `aria-describedby` at run time in the Leptos twin; in the maud twin the app sets
`Tooltip::id` and the control's own `aria-describedby` (`tip_id`). The maud tip is CSS only: keep
its trigger away from the window's edge and put the anchor in a block (`div`), not a `p`, when
the tip holds a list.

## 3. Charts

| Instead of | Call (Leptos / maud) |
|---|---|
| a coloured row or a hand-written "who is ahead" text beside a dot pair | `<DotPair lead=Better::Higher ..>` / `DotPair::lead(Better::Lower)`: the line between the two dots is `ok` when the second is ahead, `danger` when the first is, neutral when they are equal at the row's digits; two legend keys and the row's accessible text say it too. The unit writes `delta_text`, so the app chooses the sign style ("+2.5 pp" or "2.5 pp") by its unit |
| a hover box written by a script on a dot pair row | `tips`, `row_tip: Callback<usize, Option<AnyView>>` / `DotPair::tips()`, `row_with_tip(label, a, b, extra)` |
| a ranked bar chart without a read-out, or a legend of its own | `tips`, `tip: Callback<String, Option<AnyView>>` (row id to the app's extra), `keys` / `BarChart::tips()`, `tip(id, extra)`, `key(slot, label)` |
| heat tiles with a `title` on each link | `tile_tip` (index to the extra), `id` and `label` (the name of the focusable group around a list with tips; a built-in text when not set) / `HeatTiles::tile_with_tip(label, text, step, href, tip)`, `id(..)`, `label(..)` |

The extra (`div.chart-tip-extra`) is the app's own markup under the kit's head and value rows:
badges, a `FactList`, a sentence. A tile or row whose callback gives `None` has no tip. The tip
is reached by hover, tap, focus and the keys of the figure (Up, Down, Home, End, Escape); a tap on a
tile that is a link follows the link.

## 4. Browse widgets (Leptos)

| Instead of | Call |
|---|---|
| a chip row with an icon drawn by hand, or a row of icon toggles | `<CheckChips option_icon=Callback<T, Icon>>`; with `icons_only` each chip is a 44 px round toggle (the text only for a screen reader and as `title`; pass `option_title` for a better tooltip) |
| an infinite-scroll observer written by the app | `<ScrollMore on_more busy done>`: place it after the list; append the next page to the list, then set `busy` false; set `done` when nothing is left (it then renders nothing). The quiet button is the keyboard's way and works without `IntersectionObserver` |
| previous and next buttons added to a sheet that shows one item of a list | `<Sheet on_prev on_next has_prev has_next position>` (position is the text between the arrows, e.g. `texts.widgets.position`): arrow buttons, ArrowLeft / ArrowRight, a swipe; a field, a slider or another widget that owns the arrows keeps them. The arrows use `aria-disabled` (the focus stays), so the app must not assume `disabled`. The app swaps the item's content when it handles `on_prev` or `on_next` |
| a broken-picture frame with the app's own glyph | `<ImageWithFallback fallback_icon=Icon::Egg ..>` |

Server-rendered pages: `ScrollMore`, the `Sheet` pager and the icon chips have no maud twin yet
(a server page has no use for them so far); ask by [kit-requests.md](kit-requests.md) when one needs
them.

## 5. Check before the promote

Same as the earlier moves: the app's own tests, its browser tests, a look at the pages with a tip at
320 and 390 px (the tip stays inside the window), in both colour schemes, once with the keyboard
only (focus a trigger, read the tip, Escape) and once with a touch emulation (tap opens, tap
elsewhere closes).
