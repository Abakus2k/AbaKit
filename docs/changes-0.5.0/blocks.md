# 0.5.0 changes of the blocks worker

Owner: blocks (docs/conventions.md, section 13). This worker writes here what the shared files
need, which it does not edit itself; the integrator folds it in and deletes this folder.

Tasks: T50 (rows: actions, below, current, quiet; disclosure: heading, id, held open;
`measure-layout.ps1 -OpenDetails`), T51 (DataTable: footer, row class, stacked), T52 (Markdown:
heading ids, outside links, task lists, text hook, the maud twin), T53 issue 53 (the notice
flash), T40 item 3 (`NoticeKind::Info` draws `Icon::Info`), T57 issues 7 and 84 (image fill,
avatar colour, sizes, whole, crop). Issue lines 5, 7, 13, 14, 22, 27, 45, 48, 53, 59, 72, 76, 80,
84 of AbaRoot's kit-issues-2026-12-04.txt.

## CHANGELOG.md

Lines for `## 0.5.0 (unreleased)`, grouped as the 0.4.1 section is (Layout, Behaviour and
accessibility, aba-kit (maud), Docs). A breaking change starts with **Breaking:** and says what an
app changes.

### Breaking

- **Breaking:** `aba_ui::AvatarSize` has two more variants, `XLarge` (96 px) and `Fill` (as wide
  as its box). An app that `match`es over `AvatarSize` without a `_` arm adds the two arms; an app
  that only passes a size changes nothing.

### Added (aba-ui)

- `Row` takes `actions` (a `ViewFn`: buttons or forms in `div.row-actions` after the value; they
  wrap as one group, under the text when they do not fit), `below` (a `ViewFn`: a fold the row
  wide, `div.row-below`, for an edit form in a `Disclosure`), `current` (`Signal<bool>`:
  `aria-current="step"`, an edge on the start side and a bold title: today in a plan) and `quiet`
  (`Signal<bool>`: `li.row.quiet`, a muted title and value: a done day). Fixtures
  `widgets/row-list-actions`, `widgets/row-list-current`, `widgets/row-list-quiet`.
- `Disclosure` takes `heading` (`Option<u8>`, 2 to 6, anything else 2: the title as `h2` to `h6`
  inside the summary, looking like the summary's text), `id` (on the `details`, an anchor) and
  `bind` (`Bind<bool>`, an `RwSignal<bool>` converts: the open state the app holds and the
  person's toggle writes back; `on_toggle` still reports only the person's changes). Fixture
  `widgets/disclosure-heading`.
- `DataTable` takes `footer` (`Signal<Vec<R>>`: rows in a `tfoot`, drawn by the same columns,
  never sorted), `row_class` (`Callback<R, String>`: a class on a body row, an empty text is none)
  and `stacked` (`bool`: below 700 px each row is a block of its cells, each `td[data-label]` with
  its column's title above it; the table and its parts carry their ARIA roles, which a browser may
  drop when their `display` changes; a header of sort buttons stays as a bar, one without is read,
  not shown). Fixtures `widgets/table-footer`, `widgets/table-row-class`, `widgets/table-stacked`.
- `Notice` takes `flash` (`bool`, class `flash`): the sign of what just happened, in its place;
  after 3 s it fades and folds its height away (CSS only), waits while hovered, shows in full
  while the focus is in it, stays in the accessibility tree (height 0, never hidden) and under
  reduced motion stays as it is. Fixture `widgets/notice-flash`.
- `Avatar` takes `colour` (the app's own colour behind the initials or the picture, set through
  CSSOM, never a style attribute; the initials black or white by WCAG contrast when the colour is
  hex, `aba_ui::widgets::avatar::text_on`), `whole` (the whole picture in its own shape, rounded
  corners, not cut to a circle: `img.avatar.whole`), `crop` (`Signal<AvatarCrop>`: the picture in
  the avatar's frame, `span.avatar.crop[role=img] > img.avatar-picture`, its `object-position` and
  zoom set through CSSOM) and `on_load` (`Callback<(u32, u32)>`: the picture's natural size, to
  choose the crop by its shape). New type `aba_ui::AvatarCrop` (`new(x %, y %, scale)`, clamped
  to the picture and 1 to 4; `CENTRE`). Fixtures `widgets/avatar-fill`, `widgets/avatar-whole`,
  `widgets/avatar-crop`.
- `ImageWithFallback` takes `fill` (`bool`): `.img.fill` covers a framed parent and
  `.img-fallback.fill` takes its whole place, with no minimum height, shape or edge of its own.
  Fixtures `widgets/image-fill`, `widgets/image-fallback-fill`.
- `Markdown` takes `heading_ids`, `external_links` and `task_lists` (`bool`s, all off by default:
  the HTML of 0.4) and `text_hook` (`Callback<String, Option<String>>`: the app's own pass over the
  text outside code, returning HTML). Fixtures `flows/markdown-heading-ids`,
  `flows/markdown-external-links`, `flows/markdown-task-lists`, `flows/markdown-text-hook`.
- `aba_ui::flows::markdown` re-exports `MarkdownOptions`, `to_html_with`, `heading_id` and
  `TextHook` next to `to_html` and `safe_url`.

### Added (aba-core)

- `aba_core::markdown::MarkdownOptions` (`new()` = the rules of 0.4, `all()`, `heading_ids`,
  `external_links`, `task_lists`, `lang`), `to_html_with(src, options, text_hook)`, `TextHook`
  and `heading_id` (GitHub's id of a heading's text). `to_html` gives the same bytes as in 0.4
  (a test compares it with the renderer of 0.4 on a set of sources).
  - Heading ids: lower case, a space is `-`, letters, digits, `-` and `_` stay, the rest goes;
    unique per document with `-1`, `-2` (as AbaKitchen's logbook); taken from the text as written
    (before the hook; raw HTML in a heading is part of it); a heading without a letter or digit
    gets none.
  - Outside links (`http:`, `https:` in any case, `//`): `target="_blank"
    rel="noopener noreferrer"` and, at the end of the link, `span.sr-only` with
    `texts.flows.opens_in_new_tab` in the page's language. `mailto:` and the app's own addresses
    stay as they are.
  - Task lists: `input.md-task[type=checkbox][disabled]` (`[checked]` when done) at the start of
    the item.
  - The text hook gets each run of text joined (pulldown-cmark's `TextMergeStream`, so `m_m`
    comes whole) and unescaped, and returns HTML to put in its place or `None`; it is not called
    for code blocks, inline code, a picture's alt text or raw HTML (which stays text, so the hook
    cannot turn a person's HTML into markup by mistake).

### Changed

- `NoticeKind::Info` draws `Icon::Info` (an i in a circle) in both twins, no longer the speech
  bubble (`MessageCircle`). Fixture `widgets/notice-info` writes the drawing out.

### Layout (aba-theme.css)

- `55-blocks.css`: `.row-actions`, `.row-below`, `.row[aria-current]` (3 px `--primary` edge,
  `Highlight` in forced colours), `.row.quiet`; the heading inside a disclosure's summary;
  `.notice.flash` and its `aba-notice-fold` animation (none under reduced motion); `.avatar.xlarge`,
  `.avatar.fill`, `img.avatar.whole`, `.avatar.crop`, `.avatar-picture`; `.img.fill`,
  `.img-fallback.fill`; `.table tfoot td`; `.table-wrap.stacked` below 700 px (rows as a grid of
  labelled cells; a header without sort buttons read, not shown; a header with them a bar of
  only the sortable columns; an empty cell hidden).
- `65-markdown.css`: task items (`.md-task`, no bullet), `scroll-margin-top` on a heading with an
  id.

### aba-kit (maud)

- `Row::titled(title)` (a row without a value: no `span.row-value`; `Row::new(title, "")` keeps
  its empty value as in 0.4), `Row::actions`, `Row::below`, `Row::current`, `Row::quiet`: the
  twins of the new `Row` props, same fixtures.
- `Disclosure::new(summary, body)` with `.open(bool)`, `.heading(level)`, `.id(..)`, `.class(..)`;
  `disclosure(summary, open, body)` is unchanged (it builds a `Disclosure`). Fixture
  `widgets/disclosure-heading`.
- `Table::footer_row(cells)`, `Table::row_with_class(class, cells)` (the twin of `row_class`) and
  `Table::stacked()` (the `data-label` is the column title's text). Same fixtures as aba-ui.
- `Notice::flash()`. Fixtures `widgets/notice-flash`, `widgets/notice-info`.
- The Markdown twin (T52, issues 45 and 59; T40 item 2): `aba_kit::ui::markdown(source)` (the
  rules of 0.4, fixture `flows/markdown`) and `aba_kit::ui::Markdown::new(lang, source)` with
  `.heading_ids()`, `.external_links()`, `.task_lists()`, `.text_hook(&fn)`, `.content_lang(..)`,
  `.class(..)`. The same renderer as aba-ui (`aba_core::markdown`), compared with the same five
  fixtures.

### Docs and scripts

- `scripts/measure-layout.ps1 -OpenDetails` opens every `details` element before it measures
  (what is in a closed one is not laid out, so a squeezed row in it was not seen); the fixture has
  a row with `.row-actions` and a closed disclosure in `.row-below`; the table shows
  `DetailsOpened`.

## README.md

- Markdown (both twins): the options of 0.5.0 with one example each (`<Markdown text=log
  heading_ids=true external_links=true task_lists=true />`, `Markdown::new(lang,
  src).heading_ids()`), what an outside link writes (the `sr-only` hint and why), and the text
  hook's contract (it gets unescaped text, returns HTML it escaped itself, never sees code or raw
  HTML).
- Rows: a row with its own forms (`Row::titled(..).actions(button_form(..)).below(disclosure(..))`)
  instead of the app's `has-actions` rows; `current` and `quiet` for a plan list.
- Data table: footer rows, row classes, the stacked phone layout (below 700 px, `data-label`).
- Avatar: a card's own colour, a crop chosen once the picture is loaded (`on_load` + `crop`), the
  whole picture, `AvatarSize::Fill` for a tile's cover.
- `scripts/measure-layout.ps1 -OpenDetails` in the section on measuring the layout.

## docs/markup-contract.md

Section 2 (new widgets), new fixtures:

| Widget | Fixtures | Notes |
|---|---|---|
| RowList with Row (0.5.0) | `widgets/row-list-actions`, `row-list-current`, `row-list-quiet` | after `row-main` and the value: `div.row-actions` (the row's buttons or forms) and `div.row-below` (a fold the row wide); the current row `li.row[aria-current=step]`, a quiet one `li.row.quiet`; maud: `Row::titled` has no `span.row-value` |
| Disclosure (0.5.0) | `widgets/disclosure-heading` | `details.disclosure[id]` with `summary > h2..h6` (the title as a heading; no class) |
| DataTable (0.5.0) | `widgets/table-footer`, `table-row-class`, `table-stacked` | `tfoot` rows drawn by the same columns; a body `tr` may carry the app's class; stacked: `div.table-wrap.stacked`, `role` on `table`, `thead`/`tbody`/`tfoot` (`rowgroup`), `tr` (`row`), `th` (`columnheader`), `td` (`cell`), every data cell `td[data-label=<column title>]` |
| Notice (0.5.0) | `widgets/notice-flash`, `notice-info` | `div.notice.<kind>.flash`; Info draws the Info icon (the fixture writes its paths out) |
| Avatar (0.5.0) | `widgets/avatar-fill`, `avatar-whole`, `avatar-crop` | sizes `.xlarge` (96 px) and `.fill`; `img.avatar.whole`; a crop is `span.avatar.crop[role=img][aria-label] > img.avatar-picture[alt=""][width][height]` (position and zoom through CSSOM, no markup); a colour is CSSOM only (no markup) |
| ImageWithFallback (0.5.0) | `widgets/image-fill`, `image-fallback-fill` | `img.img.fill`, `span.img-fallback.fill` |

Section 3 (flows), the Markdown row gets: fixtures `flows/markdown-heading-ids`,
`markdown-external-links`, `markdown-task-lists`, `markdown-text-hook`; `h2[id]` (GitHub's id,
`-1`, `-2`); an outside link `a[href][target=_blank][rel="noopener noreferrer"]` ending in
`span.sr-only` (`flows.opens_in_new_tab`); a task item `li > input.md-task[type=checkbox][disabled]`
(`[checked]`); the text hook's HTML in place of a run of text.

Section 6, new and changed lines (the test reads every backticked fixture name of this section):

| Twin | Fixtures |
|---|---|
| card head, row list, tiles | `widgets/card-head`, `widgets/row-list`, `widgets/row-list-actions`, `widgets/row-list-current`, `widgets/row-list-quiet`, `widgets/tiles` |
| notice | `widgets/notice-warn`, `widgets/notice-error-announced`, `widgets/notice-flash`, `widgets/notice-info` |
| disclosure | `widgets/disclosure`, `widgets/disclosure-open`, `widgets/disclosure-heading` |
| table | `widgets/table`, `widgets/table-footer`, `widgets/table-row-class`, `widgets/table-stacked` |
| Markdown | `flows/markdown`, `flows/markdown-heading-ids`, `flows/markdown-external-links`, `flows/markdown-task-lists`, `flows/markdown-text-hook` |

## docs/adopt-v0.4.md

Gaps closed (remove the gap lines; name the pieces in section 5):

- AbaDay: the Markdown viewer can use `aba_kit::ui::markdown` / `Markdown` (same `md-left`,
  `md-center`, `md-right` classes, so its ALLOWED exception in the check goes); its `has-actions`
  rows (tasks, check-in fields) become `Row::titled(..).actions(..).below(disclosure(..))`; its
  `.done-strip` becomes `Notice::new(NoticeKind::Ok, ..).announced().flash()`.
- AbaKitchen: the logbook (`infused_log.rs`) can use `<Markdown heading_ids=true
  external_links=true task_lists=true />` instead of the server's HTML; the powder tables
  (`.ptable`) become `DataTable` with `footer`, `row_class` and `stacked`; a `Disclosure` that the
  app closes after a save takes `bind`, `heading` and `id`; the `frame-fill` override of the image
  fallback becomes `ImageWithFallback fill=true`.
- AbaLearn: its own `Md` with the symbol pass becomes `<Markdown text_hook=..>` (its
  `symbols_html` already has the hook's contract: unescaped text in, escaped HTML or `None` out).
- AbaWorkout's server: the plan list marks today with `Row::current()` and done days with
  `Row::quiet()`; its layout check runs `measure-layout.ps1 -NoFixture -OpenDetails`.
- The second app: `CardFace` becomes `Avatar` with `colour`, `AvatarSize::XLarge`/`Fill`, `whole`,
  and `crop` set from `on_load` (its `face_crop` stays the app's rule).

## Kit issues and questions

1. **The shared target folder mixes the four clones (please read before trusting any worker's
   test run).** Cargo keys the artifacts and fingerprints of path crates by their path relative
   to the workspace, so all four clones share one `libaba_core-*.rlib`, one `aba-ui`, one `aba-kit`
   and so on, and decides freshness by comparing the source files' times with the last build,
   whichever clone made it. Seen in this clone on 2026-12-04: an `aba-kit` build linked another
   clone's `aba-core` (E0432 on the new Markdown names); `xtask.exe` carried the choice clone's
   path (`env!("CARGO_MANIFEST_DIR")`, so `cargo xtask css` read and would have written the choice
   clone's assets; it said "up to date" and wrote nothing); two `libaba_contract` rlibs carried the
   flows and the choice clone's paths (their fixtures folder); doc tests were compiled against
   another clone's rlib twice, because cargo releases the build lock before it runs the tests and
   doc tests; and once a `cargo test --test contract_widgets` that had waited for the lock ran a
   test binary another clone had built (50 tests, none of this worker's 14), so a red change
   looked green. The crates that bake a path in are `xtask`, `aba-contract` (the fixtures),
   `aba-browser-tests` (repo root, gallery `dist`) and `aba-gallery` (`data-gallery-root`). This
   worker ran every cargo command through a wrapper that first touched every changed file of the
   clone and those four crates' `lib.rs`/`app.rs` (time only) and ran again until a run had not
   waited for the lock at all; a doc-test run whose new names failed to resolve was re-run. A worker whose tests passed
   without such care may have tested another clone's code or fixtures. Ask: the integrator runs
   the whole suite on the joined tree with no other build running in that target; for a later
   wave, give each clone its own `CARGO_TARGET_DIR` (or build one clone at a time).
2. `src/ui/mod.rs` (frozen): `markdown` now has public items, so the `#[allow(unused_imports)]` on
   `pub use markdown::*;` can go. Its module doc table: add `Markdown`, `markdown` and `Disclosure`
   (module `blocks`, aba-ui `Disclosure` with `heading`/`id`), the notice row's fixtures
   (`widgets/notice-flash`, `widgets/notice-info`), the table's (`widgets/table-footer`,
   `widgets/table-row-class`, `widgets/table-stacked`), the row list's (`widgets/row-list-*`); and
   the icon line "a notice is a speech bubble (info)" becomes "an i in a circle (info)".
3. `scripts/measure-layout.ps1` ends Chrome with `taskkill.exe`, so it runs on Windows only; the
   browser test of `-OpenDetails` (`measure_layout_opens_every_details_element_before_it_measures`)
   is `#[cfg(windows)]` and CI (Linux) does not run it. Making the script portable (`$process.Kill($true)`
   when not on Windows) was left out: it could not be tried on Linux here.
4. No new text key was needed (`texts.flows.opens_in_new_tab` was there); no new dependency or
   web-sys feature.
5. The gallery's `.gallery-frame` has no rule in `style/gallery.css`; the `image-fill` states set
   the frame's size through CSSOM (`style:`), which the CSP allows. A frame class in gallery.css
   (frozen) would be tidier.

## Decisions (where the task left a choice)

- **Markdown options, not new defaults:** everything new is off by default, so `to_html`, the
  0.4 fixture `flows/markdown` and an app that sets nothing keep their HTML byte for byte (a
  test compares with the renderer of 0.4). Leptos takes three `bool` props and `text_hook`; maud
  a builder `Markdown::new(lang, src)` plus `markdown(src)` for the 0.4 rules.
- **The new-tab hint is written** (`span.sr-only` at the end of the link, in the page's
  language): a link that opens a new tab moves a screen reader user's context without warning
  otherwise (WCAG technique G201); the visible text stays as the person wrote it. The key existed.
- **Outside** means `http:`, `https:` (any case) and `//`; `mailto:` opens the mail program, not
  a tab, and stays as it is.
- **Heading ids** follow AbaKitchen's logbook (GitHub's rule) and count per Markdown block (each
  document on its own), taken from the text before the hook.
- **The hook** sees only real text (joined runs), never raw HTML: a person's `<b>` stays text even
  when the hook returns HTML. It returns HTML; the app escapes what it keeps (AbaLearn's
  `symbols_html` already does).
- **Row order:** `row-main`, `row-value`, (Leptos children, as in 0.4), `row-actions`,
  `row-below`. `current` is `aria-current="step"` (the issue's word; the CSS selects any
  `aria-current`, so `date` would look the same) with a 3 px start edge (a shape, not only colour)
  and a bold title; `quiet` is a class (no ARIA state fits) with a muted, plain title and value.
- **Disclosure:** the controlled state is `bind: Bind<bool>` (conventions section 2), `open` keeps
  its 0.4 meaning; the heading inherits the summary's font (it adds the outline, not a look); the
  id goes on the `details`.
- **Stacked table:** one breakpoint, 700 px (the theme's); explicit ARIA roles in the stacked
  form only (Safari drops a table's semantics when `display` changes); `row_class` styles body
  rows only; the footer is drawn by the same columns (an app makes a total row of its own type).
- **Notice flash:** 3 s, then a 0.6 s fade and fold; under reduced motion it stays (an instant
  removal would still move the page), as AbaDay's strip does; it stays in the accessibility tree
  folded (as decision 24 for the toast). A flash should carry no actions.
- **Avatar colour** goes through `style:` only in a browser (`in_browser()`), so the host markup
  has no style attribute and the fixtures stay; the initials are black or white by contrast, and a
  colour not in hex keeps the theme's text colour. **Crop** needs a frame (a zoom on a bare
  `img.avatar` would grow the circle), so an avatar given a `crop` renders
  `span.avatar.crop > img.avatar-picture`; the crop is a signal, so the app sets it from `on_load`
  without the markup changing. `whole` applies to the picture only (initials keep their circle).
  `Fill` asks for a 256 px picture (its `width`/`height` attributes; the stylesheet makes it as
  wide as its box).
- **`measure-layout.ps1 -OpenDetails`** is a switch (not on by default with `-NoFixture`): the
  default run stays what it was; its test page is `/maud/blocks-measure` (a closed disclosure with
  a 1600 px picture: passes closed, fails at all four widths opened).

## Tests that fail without the change (proved in the clone, 2026-12-04)

- All API additions (rows, disclosure, table, notice flash, avatar, image fill, Markdown options and
  the maud twins): with the twelve Rust sources set back to the base commit, `contract_maud` stops
  with 10 errors (no `Row::titled`, `actions`, `current`, `quiet`, `Table::footer_row`,
  `row_with_class`, `stacked`, `Notice::flash`; no `ui::Disclosure`, `ui::Markdown`), aba-ui's
  `contract_widgets` with 27 and `contract_flows` with 5 (no `heading`, `bind`, `actions`, `footer`,
  `row_class`, `stacked`, `flash`, `colour`, `whole`, `crop`, `fill`, `AvatarSize::XLarge`/`Fill`,
  `AvatarCrop`, `heading_ids`, `external_links`, `task_lists`, `text_hook`).
- `NoticeKind::Info` drawing `Icon::Info`: with only that line set back in both twins,
  `blocks::an_info_notice_draws_the_info_icon` (aba-ui) and
  `blocks::a_flash_notice_and_an_info_notice_match_their_fixtures` (maud) fail at the fixture
  `widgets/notice-info`.
- With `55-blocks.css`, `65-markdown.css` and `measure-layout.ps1` set back (bundle regenerated),
  seven browser tests of `v05_blocks.rs` fail: rows (current row edge `0px` not `3px`), table
  (stacked row `table-row` not `grid` at 320 px), notice (`animation-name` `none`), avatar (96 px
  avatar `40 x 40`), Markdown (task item `disc` not `none`), the maud flash (never folds in 8 s),
  and `measure_layout_opens_every_details_element_before_it_measures` (the script knows no
  `-OpenDetails`).
