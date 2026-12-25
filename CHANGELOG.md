# Changelog

Each release is a tag (`vX.Y.Z`) that is never moved. An app moves to a new one by changing the
`tag` in its `Cargo.toml` and running `cargo update -p aba-kit` (and `-p aba-ui` for a Leptos
client), then its own tests. From 0.3.0 the repo holds two crates with one version and one tag:
aba-kit and aba-ui; from 0.4.0 also aba-core, which both depend on.

## Unreleased

## 0.14.0 (2026-12-25)

An app may have a theme of its own: the theme picker has a switch for it. And the first page after a deploy has
its own stylesheet, an answer of the API is kept nowhere unless it says so, and an upgrade of a database that
fails and restarts keeps the way back.
No Breaking line: no signature changed. Moving an app: docs/adopt-v0.14.md.

### Added: an app's own theme

- **The theme picker has a switch "Override the Aba theme"** ("Aba-Darstellung überschreiben"), off by default, with
  a line that says what a pick changes now ("Shared by all Aba apps", or "This app only"). On: the app keeps the look
  it shows, and from then on a pick here changes this app only and a pick elsewhere does not change it. Off: the
  shared theme is back at once. An app gets it with the bump: it is in `ThemePicker`, `ThemeSection`, their maud
  twins and `/aba/theme`, and works without JavaScript. docs/themes.md, section 4.
- Stored in a second cookie for this address only, `aba_theme_app` (`aba_theme_app_<port>` where the address has a
  port), read before `aba_theme`, by the server and by `aba-boot.js`, so nothing flashes. Apps on an older kit
  see no difference.
- Left out with `own_switch=false` (`ThemePicker`, `ThemeSection`) or `theme_picker_with(lang, back, look, None)`.
- New: `ThemeState::{is_own, set_own, new_own}`; `aba_kit::ui::theme_picker_with`, `aba_kit::theme::current_own`;
  `aba_core::theme::{StoredTheme, own_cookie_name, own_cookie_header, OWN_COOKIE_NAME}`;
  `window.abaTheme.own()`, `setOwn(on)`, `ownName(host)` for a static app.
- `ThemeCookie`, `with_look`, `read_theme_cookie`, `write_theme_cookie` and `window.abaTheme.read` and `set` mean the
  theme that counts in this app: its own one while it has one.
- **An app's own sentence** that a pick counts for every app is wrong while the switch is on: take it out, the
  picker says it. The kit's `texts.themes.applies_everywhere` has new words that are true either way ("All Aba apps
  without an override"), and the page `/aba/theme` no longer shows it.
- **An app's own test** that counts the picker's buttons finds one more.
- A page answered outside `http::reject_cross_site_writes` and `theme::with_look` shows the maud picker without the
  switch.

### Fixed

- Every swatch of the theme picker keeps the room of its check mark, so a pick no longer moves the others.
- **An upgrade that fails and restarts keeps the way back.** With two or more pending migrations a
  step that worked stays when a later one fails, so each restart of the container copied a newer
  schema, and the fourth start deleted the only copy the previous build can open. `sqlite::open` now
  keeps, besides the newest three `.pre-v<N>` copies, the one with the oldest schema of this upgrade: at
  most four files. Nothing to change in an app.
- Two programs that open the same old database at once (a server and one of its commands) run a
  migration once. The second one looks at the version again when it has the write lock.
- **The usage log records only the person who switched the device on.** While somebody else is signed
  in on that device, `POST /aba/log` keeps nothing and answers 204, so their page drops its lines. An
  address where nobody signs in works as before. Nothing to change in an app; it takes effect with
  the server that holds the receiver.
- **The first page after a deploy has its own stylesheet.** The service worker that was still in charge
  answered `/aba/aba-theme.css` from its cache, so new markup stood under the old rules until the next page.
  Every page of a `Shell`, the theme page and the page of the usage log now link the stylesheet and the boot
  script with a version (`/aba/aba-theme.css?v=<16 hex digits>`), which changes exactly when one of the two
  files does. Asked for with it, `theme::router()` lets the browser keep the file for a year; without it
  they are revalidated as before.
  - **An app's own test that names the plain link** (`href="/aba/aba-theme.css"`) takes the version in:
    `format!("/aba/aba-theme.css?v={}", aba_kit::theme::files_version())`.
  - **An app with an `index.html` of its own** (a Leptos client) and a service worker writes
    `theme::files_version()` into its two links when it serves the page. An app that already does so with a
    function of its own (FNV-1a over both files, a zero byte between) gets the same digits and drops it.
- **An answer of the API is kept nowhere by default.** `http::security_headers` and `security_headers_strict` add
  `Cache-Control: private, no-store` to an answer under `/api`, or with a JSON body, that has none of
  `Cache-Control`, `ETag` and `Last-Modified`. An app that sets one of them, or has a cache layer inside
  this one, sees no change. An answer that should be kept says so itself. Pages (HTML) get no
  default: an app sets `no-store` on them as before.

### Tests and docs

- Browser test `theme_own.rs` (two ports and two host names, the focus, without JavaScript, the script against the
  server).
- docs/adopt-v0.14.md (new), docs/themes.md (section 4, "An app's own theme"), docs/markup-contract.md, docs/pwa.md,
  docs/ui-log.md, README.

## 0.13.0 (2026-12-25)

One layout for every app: a head for every screen, a settings entry, five places in a phone's bar, an offline
line and a start in the frame, a page exactly one screen high, and a check an app runs. Server pages keep their
values up to date in place. A held button can be ended by the program and says when the finger is off. And the
usage log: what is pressed and what changes, never a text, off until a device is switched on.
Additive but for the short Breaking lists. Moving an app: docs/adopt-v0.13.md.

**Size:** the capture of the usage log is in every browser app that uses `AppFrame`, also with
`ui_log=UiLog::Off`: about 90 KB more WebAssembly (44 KB of them gzipped), twice what was aimed at. The script of
server pages is 36 KB (12 KB gzipped) and is loaded only on a device that records.

**Breaking**, only for code that builds these types field by field (the builders are unchanged):

- `aba_ui::NavLink` has a new public field `settings`, `aba_kit::theme::NavItem` two, `icon` and `settings`, and
  `Shortcut` has `over_sheets`.
- The tables of texts have new public fields: `texts::existing::Existing` `nav_settings`; `texts::widgets::Widgets`
  `back_to`; `texts::live::Live` `hold_over`; `texts::maud::Maud` `page_stale`; `texts::flows::Flows`
  `offline_line`, `online_again` and the words of the usage log, all whose names begin with `log_`.

**Breaking**, the behaviour or the look of a widget that was there:

- `HoldButton`: `hold_key="Escape"` is no key (Escape ends a hold); of several buttons with one `hold_key` only
  one is held by a press, in the uppermost open sheet that shows one, else in the page, the first that is not off
  (all of them were); a context menu that is opened elsewhere ends a hold, because it takes the key's letting go; a
  button that is hidden when the time is up does not act.
- Under a status strip `main` has more room at its end when the page has a floating button (it was missing there).

**Dependencies:** `getrandom` is new in aba-kit, and `tokio` (`rt`, in axum's tree already) is now a dependency also
without the feature `sqlite`; both are for the usage log's receiver. An app that builds with `--locked` updates its
`Cargo.lock`. `aba-contract` is now a normal dependency of `aba-browser-tests`.

### Added: one layout for every app

- **`PageHead`** (aba-ui and `aba_kit::ui`): one head for every screen. A way back above the title (the
  parent's name and address, an ordinary link that says "Back to Recipes"), the one `h1`, a line below,
  and a place for the screen's actions: under 480 px below the title, from there right of it in a column
  of their own, never moved by the title's length; `actions_beside` keeps one to three icon buttons right of it everywhere,
  `hide_title` is for a live dashboard. Room is kept from the start for a title, a line and actions
  that come later. `.page-head` written by hand stays as it was. Fixtures `widgets/page-head*`.
- **The navigation has a settings entry.** `NavLink::settings()` (maud `NavItem::settings(lang)`):
  "Settings" or "Einstellungen" in the language of the frame or the page, the gear and `/settings`. It
  is drawn last wherever it stands in the list, with a line above it in the side navigation, and is the
  last tab or, when anything is behind More, the last line behind More. Of two the first counts.
- **At most five places in a phone's bar** by a call: `five_places(links)` (aba-ui), `.five_places()` on
  a maud `DenseShell`. With more than five the first four entries stay and the rest go behind More;
  up to five nothing changes. The rule is `aba_core::nav`, the one both twins use.
- **Icons on server pages:** `NavItem::icon(..)` draws the sign as the Leptos frame does, the More tab
  gets its three dots, and `DenseShell::brand_icon(..)` puts the app's sign before its name.
- **The offline line of the app frame**: `AppFrame offline_note=true` keeps a line of 44 px at the top of
  every page and says there that the device is offline (`offline`, `offline_text`, `on_reconnect`);
  nothing moves, a screen reader hears it once and once that the app is online again. `OfflineNote` has the
  same line as `one_line`. Fixtures `flows/offline-line*`.
- **The start of an app**: `#aba-start` in the app's `index.html` (class `.frame-start`, shown after
  300 ms), which `AppFrame` removes when it is mounted, and `AppFrame ready=signal`: the navigation and a
  spinner until the app has what every page needs.
- **A page exactly one screen high that keeps the bar**: `AppFrame one_screen`. On a phone held upright
  strip, `main` and tab bar share what is in view, the document does not scroll, and `main` scrolls only
  when its content is higher; elsewhere nothing changes. Fixture `flows/app-frame-one-screen`.
- **The layout written down, and a check an app runs** (`docs/layout.md`): twenty numbered rules for the
  frame, settings, a screen's head, states, forms and width, and what may differ.
  `aba_contract::layout::{Layout, Rule}` reads a page's or the navigation's HTML without a browser
  (`assert_page`, `assert_nav`); `aba_browser_tests::layout::assert_layout` opens every address at
  390 x 844 and 1280 x 800, reads it the same way and adds where the bar, the title and the back link
  stand and that nothing scrolls sideways. Exceptions carry a reason; one that is not needed fails.

### Added: server pages that stay up to date, and rows of a status list

- **Parts of a server page refresh in place** (maud only): `aba_kit::ui::LivePage` once on
  the page, `LivePart::new(key, content)` round each piece that changes, and the script
  `/aba/aba-live.js` (`theme::LIVE_PATH`, `theme::LIVE_JS`, served with an ETag like the others).
  The script asks for the page again every 30 s, replaces only what the server changed, holds a
  part back while the person is in it, keeps folds and sideways scroll, reloads once when the parts
  are others, and says when the page is old. Fixtures `maud/live-page`, `maud/live-part`.
- **A lamp that is a link.** `href` on `StatusLight` and `AnswerLight` (maud `.href(url)`): the whole
  lamp is one `a.lamp`, at least 44 px high, with a hover tone and a focus ring, named by its name
  and its shown word ("Backup, Caution"; the time is not in the name). While the link holds the
  focus the name stands still, as a pressable readout's does. Fixture `live/lamp-link`.
- **A lamp that says its own changes** (Leptos): `announce` on both lights, for a lamp with no
  `Annunciator` around it. A linked one then stands in `div.lamp-row` with its region beside the
  link.
- **A lamp as the line of a fold.** `bare` on both lights (maud `.bare()`): `span.lamp.bare`, no box,
  phrasing content only, on a line of its own. Its time is for the eye only. aba-ui's `Disclosure` gets
  `title_view`, drawn in place of the title's text; maud's `Disclosure::new` takes a bare lamp as it is.
  Fixtures `live/lamp-bare`, `widgets/disclosure-lamp`.
- **A text of a fixed number of lines.** `Row` `meta_lines` (maud `.meta_lines(n)`) and a table
  column's `lines` (aba-ui `Column::lines(n)`, maud `Table::lines(n)`), 1 to 4: cut with an ellipsis,
  the room of all lines kept for a shorter and an empty text, the whole text as `title`.
  `aba_core::table::lines_class` and `MOST_LINES`. Fixtures `widgets/row-lines`, `widgets/table-lines`.

### Added: the held button

- **A held button says when the finger is off.** `on_let_go` on `HoldButton` runs once per press, after its
  `on_hold` or `on_release` and before the next `on_start`: when the finger, the mouse or the key goes up, and
  when nobody would tell later (the window loses the focus, the tab goes to the background, the button goes).
  Escape, a second finger, a scroll or a button switched off end the hold at once and are no letting go.
- **A program ends a hold that runs.** `HoldControl` and `HoldPress`: `control.press()` in `on_start` is the press
  that has just begun, `press.end("The gate is locked")` ends exactly that one, also in its gap or while its
  sheet asks, and answers whether it did. The reason stands in the place of the hint until the finger is off and
  for three seconds at least, is said once, and moves nothing: with `control` the hint has room for two lines from
  the start. Fixture `press/hold-button-control`.
- **Keys that pass an open sheet**, for what matters more than the sheet: `hold_key_over_sheets=true` on
  `HoldButton` and `Shortcut::over_sheets()`. They pass every dialog the kit opened itself, not an app's own
  `<dialog>`; only letters, 1 to 9 and F1 to F24 do. While a sheet covers the held button, a sign over it shows
  the hold and how it ended. `use_keys_reach_over_sheets()` says whether such a key works now.

### Added: the usage log

What is pressed and what changes on the screen, as short lines that cannot hold a text of a page, so that a
program can find long ways in an app. The tag alone switches nothing on. docs/ui-log.md is the whole of it.

- **In a browser app:** `AppFrame` starts it. On a device that is not switched on nothing changes: no
  listener, no timer, no request, nothing stored. `ui_routes=UiRoutes::new(&["/", "/recipes/:id"])` names the pages,
  `ui_log=UiLog::Strict` (also `NoKeys`, `Off`) says how much may be recorded, `ui_log_asks=true` lets the app ask its
  own server once per start whether the device records by itself (only where every visitor is known to it). `<Quiet>`
  keeps what is inside it out of the log, as a password field always is. An app without the frame calls
  `aba_ui::uilog::start`.
- **On server pages:** the script `/aba/aba-log.js` (`theme::LOG_JS`, `LOG_JS_PATH`), by the same rules. An app with
  `theme::with_look` gets it without a change of its own: while a device records, a `Shell` page has
  `data-route` on `<html>` and the script tag; without the mark it is unchanged. `theme::current_log()`,
  the layer `theme::log_asks` for an app only its own people can open, `ui::ui_log_section(lang, page)` and
  `ui::quiet(content)` with the class `.ui-quiet`.
- **The receiver:** `aba_kit::uilog` (`Receiver::shared`, `Receiver::local`, `uilog::router`)
  takes, checks, keeps and shows the lines, with a page `/aba/log` in both languages and without a script.
  `People::One` or `Several` per app (`set_people` while it runs) says whether a device may switch itself on. An app
  that does not mount the router has no new route.
- **The settings section:** `UiLogSection` (aba-ui), last on the settings page: what is
  recorded, the switch, today's count, what waits on the device with "Send now", and the way to
  `/aba/log`. With `asks` it asks the server whether this person records; without it, and on a device
  that does not record, it draws nothing and sends nothing. Where the server has no switch it says that
  recording is on. Under it, what waits on the device and how it is sent (`aba_ui::uilog::outbox`:
  `waiting`, `send_now`, `forget`). Fixtures `flows/usage-log*`.
- **Names:** `ui=ui_name!("save-week")` on aba-ui's `Button`, `IconButton`, `LinkButton`, `IconLinkButton`, `Row` (its
  link or button) and `Sheet` (the `dialog`), `.ui(ui_name!("save-week"))` on the maud `Button`, `IconButton` and
  `IconLinkButton`: `data-ui`, a literal of `a-z`, `0-9` and `-` checked while compiling, never made from data. Without
  it nothing changes. Fixture `widgets/button-ui-name`.
- **What widgets tell it:** spinners (only while they stand in the page: the fallback of a `<Suspense>`
  that is never shown is no wait), busy buttons, error boxes, toasts, announced notices, message
  pages and the offline line tell a listening log what kind of thing was shown or waited for, never
  its words; without a log nothing is made for it and no markup changes.
- **The words, lines and rules** (`aba_core::uilog`): `Line::read` takes a line only in its one written form,
  `Line::for_level` leaves out what a stricter level does not record, the mark cookie is read and written by `mark`
  and `mark_lines`, and `Recorder` makes lines from facts: one line for a press and what followed it, repeats and scroll
  runs gathered, a budget with the dropped lines counted, and a level `NoKeys` at which nothing tells what was typed. The
  kit's markup as tables (`ZONES`, `BLOCKS`, `KINDS`, `VARIANTS`, `LAYS`) says which element is which word. The rules are
  cases in `tests/contract/uilog/cases.json`, which the script of server pages passes too.
- `Icon::name` (`dots-horizontal`), `Icon::parse_name` and `Icon::from_paths`.

### Fixed

- A long More list is never higher than the room above the bar (it scrolls by itself; it ran off the top of a phone on
  its side), and in forced colours the More tab is underlined while the current entry is behind it.
- Words hidden far down a full-screen view (`.sr-only`, a hidden legend) no longer make the document scroll; `main` holds
  them there.
- Under a status strip `main` keeps the room for a floating button at its end again, so the button no longer covers the
  last lines of a long page.
- A hold whose letting go was lost went on when the same key or the same pointer went down again. It
  ends now, and the new press begins from zero.
- A `HoldButton` in a closed `Disclosure` counted as seen, so its `hold_key` held it unseen.
- A button that was hidden or made `inert` under a resting finger, without moving, acted when the time
  was up. It does not.
- A `Sheet` that was closed by Escape and opened again before the browser had sent its `close` event was
  closed again by that late event.
- A quote that a page wrote unescaped in markup no longer ends a `data-label` of a stacked maud table.

### Tests and docs

- Browser tests `v0130_head.rs`, `v0130_one_screen.rs`, `v0130_nav.rs`, `v0130_live_parts.rs`, `v0130_rows.rs`,
  `v0130_layout.rs`, `v0130_hold.rs`, `v0130_uilog.rs`, `v0130_uilog_maud.rs`, `v0130_uilog_page.rs`,
  `v0130_uilog_section.rs` and `v0130_uilog_names.rs`.
- docs/adopt-v0.13.md, docs/layout.md and docs/ui-log.md (new), docs/testing-an-app.md (the layout check),
  docs/conventions.md, docs/markup-contract.md (section 5n), README.

## 0.12.0 (2026-12-23)

Nothing on a screen moves as data comes in: readouts, badges, buttons, table columns, lights, codes
and charts keep the room of what they can hold. A value can be pressed as a whole, there is a light
for yes, no or not known, and an urgent notice lies over the page and over an open sheet.
Additive but for the three short Breaking lists. Moving an app: docs/adopt-v0.12.md.

**Breaking**, only for code that names every case of an enum or builds these types field by field:

- `aba_core::Icon` has one more variant, `Gauge` (`Icon::ALL` holds 102).
- The table of texts `texts::live::Live` has three new public fields: `yes`, `no` and `not_known`.

**Breaking**, the markup of a widget that was there:

- The copy button of `QrCode` (aba-ui) has its label in `span.kept` (`tools/qr-code-copy`), so it is as
  wide as "Copied" from the start. A test that reads the button's whole text also gets the hidden
  words: read `.kept-now`.

**Breaking**, the behaviour or the size of a widget that was there:

- A live chart (aba-ui and maud) draws a plot as low as 40 px (it was 80), so a `height` under 80 is
  drawn as asked now. Where two labels of its value axis would be under 12 px apart, some are left
  out; the lines stay. `LiveGeom::y_ticks` has an empty `text` there. A low plot also has fewer rows
  for the names of its marks: under 71 px fewer than three, under 45 px none (the lines stay).
- A busy `Button` with an icon no longer shrinks by 4 px: the spinner keeps the icon's width. One
  without an icon and without `widest_of` still grows when it turns busy, by 28 px (it was 24).
- A compact `Readout` keeps the place of its state's icon (16 px) also while there is none, so a long
  label is cut that much earlier, and always at the same letter.

### Added: values that are pressed, and room that is kept

- **A `Readout` can be pressed.** `on_click` makes the whole of it one button (`haspopup` says what it
  opens), `href` one link (also maud: `.href("/altitude")`); without them its markup is what it was. It
  has the box and the places of a plain one to the pixel, in all four sizes, and is at least 44 px high
  with its edge. Its one name is label, value, unit, trend and state ("Altitude, 120.0 m, Caution").
  A focused button's name stands still while the value changes (a screen reader would say each change);
  otherwise it follows at most every 2 s. `announce` still says a lasting state, from beside the button.
  Fixtures `live/readout-press`, `readout-press-compact`, `readout-link`, `readout-link-state`.
- **A `Readout` keeps the room of words and units.** `widest_of` lists the words that can stand in the
  number's place (beside `widest`): one size from the start, and a longer text ends in an ellipsis; a
  number is never cut. `widest_unit` keeps the unit's place, also while there is none. In maud
  `.widest_of(["OPEN", "connected"])` and `.widest_unit("km/h")`. Fixtures `live/readout-words`,
  `readout-unit-room`. In `aba_core::live`: `press_name`, `trend_word`, `widest_text`, `room_texts`,
  `words_room_class`, `room_unit`.
- `Badge` and `Button` take `widest_of` (maud `.widest_of(["ok", "caution"])`): every word they can
  say. They are as wide and as high as the widest, the present word centred, so a new word moves
  nothing; a screen reader has only the present word. A word that is not in the list and is wider is
  shown whole and takes its room. A busy button without an icon spins in the middle of its word,
  which is see-through meanwhile and still names it. Not on `LinkButton` and `IconButton`, and not
  on a button whose face is the app's own content. Fixtures `widgets/badge-widest`,
  `widgets/button-widest`, `button-widest-busy`; `aba_core::kept`.
- `QrCode` takes `size` (maud `.size(224.0)`): the drawn square with its quiet edge is exactly that
  many px whatever the text, and an empty or too long text keeps the square, a dashed frame with the
  message over it. A narrower place still makes it smaller, as a square. Fixtures
  `tools/qr-code-size`, `qr-code-size-empty`.

### Added: a light for yes or no, and columns that stand still

- `AnswerLight` (aba-ui and maud): a light for yes, no or not known, with a tick, a cross and a
  third sign, the app's words or "Yes", "No" and "Not known", and `yes` and `no` saying which
  state each is; a caution and a warning also have a thicker edge. The room of all three words and
  of the time is kept. In an `Annunciator` it is said with the word that shows; a maud panel takes
  it with `Annunciator::lamp(..)`. Fixture `live/lamp-answer`; `aba_core::answer`.
- `StatusLight` and `AnswerLight` have a size, `LampSize::Big` (maud `.big()`), read from a few
  metres beside large readouts. Fixture `live/lamp-big`.
- `DataTable` and the maud `Table` have columns that stand still: `Column::width_chars(n)` (maud
  `.width_chars(n)` for the column added last) gives a column room for n digits, and with a width
  on any column the table has a fixed layout, in which the others share the rest and a frame too
  narrow scrolls. `Column::one_line()` (maud `.one_line()`) keeps a cell on one line, cuts what
  does not fit with an ellipsis and, for a text, puts the whole text into its `title`. A column that
  sorts is 4 digits wide at least, so its button can be pressed. Without the two calls the markup is
  as before. Fixture `widgets/table-fixed`; the classes are `aba_core::table`.
- `--cell-x`, a custom property on `.table`: the cell's side padding, with the values it had.

### Added: a notice over everything

- `Notice` takes `over` (maud `Notice::over()`): an urgent notice that lies over the page, over an
  open `Sheet` (also over a second one) and over the pictures' full screen, and moves nothing. It
  takes neither the focus nor a press beside its own box, closes no sheet, is announced once, and
  gives the focus back when it goes. Its place: `--over-top`, `--over-bottom` and `--over-width` on
  `:root`. The maud twin lies over the page without a script, not over a dialog that a script opened;
  several of them go into one layer with `over_layer([..])`.
  Fixtures `widgets/notice-over`, `maud/notice-over`; stylesheet part `61-over.css`.

### Added: a live chart that fits its box, and a gauge icon

- `LiveChart fill=true` (Leptos): the whole figure, with title, legend, read-out and time axis, is as
  high as its container, and the plot takes what is left. Without a height it is `height` px high as
  before; in a box too low for all of it the plot stays 40 px high and the chart runs out at the bottom.
  While it stands still "Paused" shows in the plot's upper corner, so a title never wraps for it.
  Fixture `live/chart-fill`.
- `LiveChart head=false` (maud `.head(false)`): title and legend for screen readers only, no pause
  button; while it stands still "Paused" shows in the plot's upper corner and takes no room. Fixture
  `live/chart-no-head`.
- `Icon::Gauge`: a dial with a needle, for a dashboard.

### Fixed

- A state that comes to a compact `Readout` made it 0.4 px higher, and in the high legibility
  mode and in forced colours a caution or a warning moved a readout's content by the thicker edge.
  The same for a `StatusLight`.

### Tests and docs

- Browser tests `v0120_press.rs`, `v0120_words.rs`, `v0120_fixed.rs`, `v0120_fill.rs` and
  `v0120_over.rs`. The test of two sound cues counts the early stop of the first one.
- docs/adopt-v0.12.md, docs/charts.md (section 2), docs/conventions.md (room is kept; a new modal
  dialog tells the layer over everything), docs/markup-contract.md (section 5m), README.

## 0.11.0 (2026-12-23)

What pages with live values, pictures and tables asked for next: a held button that tells the page
about every try and can be held by a key, a side view drawn to scale, named areas and moving marks
on the ground track, a problem step in the timeline, a picture strip and a full screen the app
opens, a count on an icon button, rows, tiles and figures that are one target with content of the
app's own, tables whose rows keep their element, and the fixes of a review of the widgets that were
there. Many small changes of behaviour and markup: read the three Breaking lists.
Moving an app: docs/adopt-v0.11.md.

**Breaking**, only for code that names every case of an enum or builds these types field by field:

- `aba_core::Icon` has three more variants, `Sun`, `SunBright` and `Moon` (`Icon::ALL` holds 101).
- `aba_core::timeline::StepState` has one more variant, `Problem` (`StepState::ALL` holds 6).
- `ButtonKind` (aba-ui and maud) has a sixth case, `Practice`, and `ButtonSize` a third, `Huge`.
- `MarkerKind` has a variant `Moving`; `TrackMarker` has the fields `course`, `old` and `outside_fit`
  (build one with `TrackMarker::new`). In `aba_core::track`, `TrackSpec` has `areas` and `dots`,
  `TrackGeom` has `areas`, `dots` and `edges`, `MarkerGeom::label` is an `Option` and it has
  `course` and `old`.
- `chart::LiveSpec` has two new fields, `floor` and `no_end_label` (a `LiveSpec` written with
  `..LiveSpec::new(lang)` needs no change).
- `Picture` has two new fields, `size` and `file_name`, with the builders `.size(width, height)` and
  `.file_name(name)`.
- The tables of texts have new public fields. `texts::live::Live`: `problem`, `hold_or_key`,
  `save_picture`, seven for the ground track (`area`, `old_note`, `dots_one`, `dots_other`,
  `moving_one`, `moving_other`, `moving_old`) and six for the side view (`side_of`, `side_length`,
  `side_from_tip`, `side_mark`, `side_between`, `side_empty`). `texts::tools::Tools`:
  `follow_newest` and `cursor_close`. `texts::Widgets`: `badge_waiting` and `load_more_failed`.

**Breaking**, the markup of a widget that was there:

- A `Button` that is only `busy` is no longer `disabled`: it says `aria-disabled` and `aria-busy`,
  takes no press, sends no form and keeps the keyboard focus. The same for `HoldButton`, and for the
  input of `FileButton` and `FileDrop`. A test that asks `.disabled` of a busy button must ask
  `aria-busy`.
- A whole-row `a.row-main` or `button.row-main` with a value (or an end icon with a label) has
  `aria-describedby` to its `span.row-value`, which gets an `id`, so a screen reader hears the
  value with the row (aba-ui and maud).
- An `external` `LinkButton` says "(opens in a new tab)" in its accessible name.
- A maud `Button::href(..).disabled()` was a live link; it is a `span` that says it is a link and
  `aria-disabled` now.
- A link button with a face of its own (also an existing maud `Button::href(..).label_markup(..)`)
  is running text that wraps: its `span` is a block, no longer a centred row with a gap. A face of
  a picture and a text gives itself that layout.
- A maud `ProgressBar` with a value and no `text` shows its percentage, and a maud `Meter` without
  one its number, as aba-ui's do (`.hide_value()` shows none), in German unless `.lang(..)` is set.
- A `Meter` without a value text (both twins) writes its number as the language does with at most
  two decimals (`0,3`, not `0.30000000000000004`) and says it as `aria-valuetext`.
- A maud `Table` without rows has the row the Leptos one has ("Nothing to show", `.lang(..)`,
  `.empty(..)`) instead of an empty body, in German unless `.lang(..)` is set. An empty maud
  `PictureStrip` says "No pictures".
- An `EventTimeline` with `announce` has two `span.sr-only[role=status]`, no longer one.
- `ChartZoomBar` has a `span.sr-only[role=status]` that says what a press shows. The read-out
  `p.chart-at` of a `LiveChart` with a cursor can end with `button.chart-at-close`, which puts the
  cursor away.
- Inside the open full screen of a `PictureViewer` the zoom buttons at their limit are
  `aria-disabled`, and a picture with a larger version has the small one and a spinner under it
  while the large one loads.

**Breaking**, the behaviour of a widget that was there:

- A `LiveChart` (aba-ui and maud) writes no value beside the plot for a series whose last value is
  older than `gap` before the newest second, since that edge reads as "now".
  `LiveSeries::end_label(false)` switches it off for any series. With a `gap` that joins everything
  (`f64::MAX`) no series counts as ended: give a finite one.
- A zoom of a `ChartCursor` starts from what the charts show (their windows) and keeps the newest
  second in view; "Zoom out" works on windowed charts. A finger that scrolls the page leaves no
  cursor.
- A `GroundTrack` that is zoomed or moved draws an arrow at its edge toward a marker that left the
  picture, with its name and distance; before, the marker was gone. The track's newest point gets
  such an arrow too, with its distance. Arrows toward one corner stand beside one another.
- An `EventTimeline` with `announce` says the step that became current or overdue (also a second
  one behind the first) and the last one when it is done.
- A `HoldButton` whose `label` changes while it is held (or while its sheet asks) ends the hold
  without acting. A label that carries a live value can no longer be held to the end: what is to be
  read during the hold goes into `holding_label`.
- A `MenuItem`'s callback runs after the menu's history step is taken back, a moment after the
  click, so it may navigate or open a sheet. An item that needs the click itself (clipboard,
  share, a file chooser, a new window) says `.at_once()`. A click outside an open `ActionMenu` is
  given again, to the same element, once that step is taken, so a link or a button that opens a
  sheet lands where it should.
- A `PictureViewer` steps at a swipe of 70 px at any speed or a flick of 35 px within a quarter
  second (before: 60 px within 600 ms). The open full screen stays on the picture it shows when the
  list changes (it was the place), and the first Escape on a zoomed picture only undoes the zoom.

### Added: held buttons, timelines, notices

- `HoldButton` tells the page about every try: `on_start` when a hold begins, `on_release` (with the time
  held) when it ended without acting. After every start comes exactly one `on_hold` or one
  `on_release`, whatever ends it, also when the button is taken out of the page; where the button
  asks with its sheet, the sheet belongs to the hold.
- `HoldButton hold_key="KeyE"`: a key, named by its place on the keyboard, holds the button wherever
  the focus is (not in a text entry, not while a sheet is open, not with Ctrl, Alt or Meta). The hint
  names it (`hold_key_label` for another name) and `aria-keyshortcuts` says it.
- `HoldButton gap_ms=200`: letting go for a moment pauses the hold instead of ending it.
- `HoldButton`: `detail` (a second line that names the effect), `holding_label` (stands in the place of
  the label during the hold; the button keeps its size) and `sheet_text` (what the sheet says for a
  click without a press). Fixtures `press/hold-button-huge` and `hold-button-busy`.
- `ButtonSize::Huge` (`.btn.huge`; maud `Button::huge`): at least 72 px high, as wide as its container.
- `ButtonKind::Practice` (`.btn.practice`; maud `Button::practice`): the look of a rehearsal, stripes and
  a dashed edge, told from the danger button without colour too. The class `practice-area` is the same
  look for a bar or a panel around it. Fixture `widgets/button-practice`.
- `use_keys_reach()`: a signal that is false while no key reaches the page (the window lacks the focus,
  or a sheet is open). `flows::keys::is_text_entry` says whether the keys of an element are typing.
- A problem step of `EventTimeline` (aba-ui and maud): `TimelineStep::problem()`
  (`StepState::Problem`) for something that happened and is bad. A square filled mark with its own
  sign (the octagon) and the word "Problem" ("Störung") in the danger colour, told apart without
  colour too. It is never the current step and does not make an open step before it "skipped". With
  `announce` the Leptos one has a second region that says each new problem with its time. Fixture
  `live/timeline-problem`; docs/markup-contract.md section 5h.
- `Notice` `size=NoticeSize::Big` (maud `.size(..)`): one urgent prompt read at arm's length, larger
  text and icon and a thicker edge, larger still in the legible look. The same kinds and roles.
  Fixture `widgets/notice-big`.
- `Icon::Sun`, `Icon::SunBright` (a sun with a solid disc and long rays: bright sunlight) and `Icon::Moon`,
  for a switch of the look.

### Added: live drawings

- `SideView` (aba-ui and maud): a long thing drawn to scale from the side. Closed shapes and lines
  in metres, each of one kind (outside, inside, highlighted: told apart by the line, not by colour),
  one scale in both directions, and a ruler with round steps. Named marks at places along the axis,
  each with a shape (`AxisMarkKind`) and a label that covers no other one (standing there is an end:
  from about 17 names of one line at 240 px height they are squeezed together). Zero is the tip: left
  when the thing lies, at the top when it stands; without `standing` it stands where its box is
  narrower than 500 px. A screen reader is told the places and the distances between neighbouring
  marks, and the app's `description`. Thicker lines in the legible look, no script. New:
  `aba_core::sideview`, fixtures `sideview/*`, docs/markup-contract.md section 5j.
- `GroundTrack` (aba-ui and maud): `areas` (`TrackArea`: an `AreaShape::Ellipse` or `Polygon` in
  metres, a label, an `AreaStroke` `Strong`, `Thin` or `Dashed`, and `old`), up to six, with a key
  under the plot; `dots`, up to 300, drawn as one path; maud `.area(..)` and `.dots(..)`. Both
  count for the fitted picture. Fixtures `live/track-areas`. Give each area its own `AreaStroke` (or
  its own stroke and `old`) where the key has to say which is which: the plot does not name them.
- `MarkerKind::Moving`: an arrow head along `.course(degrees)`, a hexagon without one. Its name is
  left out where it would cover another one's, the farther mark first. `TrackMarker::old(true)`
  dims a marker, `.outside_fit()` keeps it from shrinking the picture. The plot's text for a screen
  reader names the areas and counts the dots, the moving marks and how many of those are old.
  Fixtures `live/track-moving`.
- `BearingPointer` `size` (`ReadoutSize`, aba-ui and maud): `Big` grows with its width, `Fill` takes
  the height and the width of its box. The words are as large as their widest piece allows and
  never run out; the dial goes above them where there is no room beside it. `Normal` (and
  `Compact`) look as before. Fixtures `live/pointer-big`, `pointer-fill`.
- `LiveChart`: `floor`, a value the y axis never goes below. `ChartZoomBar follow=true` adds a button
  that keeps a zoomed part at the newest second (`ChartCursor::follow`); pausing a chart of that
  cursor switches it off. `aba_ui::Dash` is exported.

### Added: pictures

- `PictureViewer strip=true` (aba-ui): a row the browser itself scrolls and snaps, so a swipe moves
  with the finger. One element per place, so the row keeps its place while pictures are added at its
  end and when one picture's source changes; `index` is two-way; each picture in its own shape up to
  a largest height; dots up to five pictures, a counter above that; arrows over the edges for a
  mouse; the arrow keys step and each picture opens the full screen. New props `save` (a save link
  on the full screen), `max_zoom` and `footer`. Fixture `pictures/picture-strip`.
- `FullScreenPictures` (aba-ui): the full screen on its own, opened by the app (`open`, `label`,
  `pictures`, `index`, `save`, `max_zoom`, `footer`: the app's own content under the shown picture,
  built anew for each picture). A finger that goes down over the picture at rest closes it, and the
  neighbours of the shown picture are loaded ahead. A removed picture gives way to its neighbour,
  added ones do not move the reader, an emptied list closes it and the focus goes back to what
  opened it. Toasts of the app show on it.
- `ImagePicker`: `fit` (`PreviewFit::Cover` as before, `Contain` shows the whole picture) and
  `aspect` (the preview's shape, `"2 / 3"`). Fixture `flows/image-picker-contain`.
- `CoverTiles shape=CoverShape::Portrait` (maud `cover_tiles_shaped`): covers of 2:3 that show the
  whole picture. Fixture `widgets/cover-tile-portrait`.

### Added: buttons and menus

- `IconButton` (aba-ui and maud): a count `badge` in the upper corner (nothing at 0, "99+" above
  99) whose words are part of the accessible name ("Make a picture, 3 waiting"; `badge_label` with
  `{n}` for your own words) and a `description`, a second sentence that is its accessible
  description and tooltip. The maud one also takes `pressed` and `class`.
- `IconButton` and `FilePicker` take `busy`.
- `LinkButton` takes its face as children (markup such as an index); `label` is then the accessible
  name.
- `ActionMenu`: the phone's back closes it and stays on the page, and the focus leaving it closes
  it. `MenuItem::link`, `.checked(on)` (`menuitemradio`; maud `aria-current`) and `.at_once()`.
- `ScrollMore`: `failed`; while it is true nothing is asked for by itself, the button offers "Try
  again", and a screen reader hears that it did not work.

### Added: rows, tiles, figures and tables

- `Row` takes `body` (maud `Row::body`): a block of the app's own between the title and the second
  line (`div.row-body`), inside the whole-row link or button, so two progress bars under a title
  are part of one target. Fixture `widgets/row-body`.
- `Disclosure` takes `summary_line` (maud `Disclosure::line`): a line under the title, inside the
  summary and outside the heading, shown closed and open (`span.disclosure-line`).
- `Stat` takes `href` or `on_click` and the maud `Stat::href`: the whole tile is a link
  (`a.stat`) or a button (`button.stat`), at least 44 px high, with a focus ring.
- `Tile` takes `heading`, `label_view`, `badges` and children (maud `.heading(..)`,
  `.label_markup(..)`, `.badges(..)`, `.body(..)`): a linked card without a cover
  (`a.tile.detailed`), named by its name and described by the rest, in a grid of wider cells.
- `ColorKey` (aba-ui and maud) with `KeyEntry`, `KeyColor` and `KeyMark` (`aba_core::key`): a key
  of swatches (a chart series slot or a tone; solid, dashed or outline) and their texts, outside a
  chart (`ul.color-key`).
- `FieldPair` (maud `field_pair`): two fields side by side, stacked on a phone (`div.field-pair`).
- `DataTable` has a `key` (`Callback<R, String>`): each row stays in the document under it through
  a sort, an insert and a live update, and its cells are changed in place, so a focused button, a
  typed text or an open fold stays with its record; and an `id` for its caption. Without a `key`
  nothing changes. `version` (`Callback<R, String>`) draws a row's cells again only when that
  text changes, so an open menu or an armed confirm in another row stays. A removed row passes
  its focus to the same control of the row that takes its place.
- `DayGroupList` keeps a day's group under its date, and takes a `key` for its rows (keyed by day
  and row) and a `version` as `DataTable` does.
- Markdown tables: `row_headers` (aba-ui and maud, `MarkdownOptions::row_headers`) makes the first
  cell of each body row a `th[scope=row]` and gives that column, its head included, a readable
  width; it stays in view while the other columns scroll.
- Markdown: `id_prefix` (aba-ui and maud; `aba_core::markdown::to_html_with_ids`) keeps one
  block's heading and footnote ids apart from another's (`md-<prefix>-fn-1`).
- `ProgressBar` and `Meter`: `label_view` (maud `label_markup`) for a label with markup; the plain
  label stays the name. Both twins' `hide_value` and value texts agree (`aba_core::meter`).

### Changed

- `LiveChart`: a sliver below a tick takes no whole step any more (values from -1 to 990 got an axis
  down to -250 or -500); the names of limits that lie close together are kept apart.
- Charts: in high contrast a series in slot 2 and up without a dash of its own gets one, in the
  line chart too.
- `GroundTrack` (aba-ui) draws new points of the track at most five times a second.
- The chart's Values table (aba-ui) is a `DataTable`.
- aba-ui uses three more features of web-sys (`MutationObserver`, `MutationObserverInit`,
  `Performance`); no new dependency.

### Fixed

- `HoldButton` acted inside a disabled `fieldset`, after a yes in its sheet although it had been
  switched off meanwhile, after a scroll or a change of the page had moved it from under a pointer that
  did not move, and after the first of two mouse buttons was let go. A tab in the background and a
  second finger end the hold now, and so does a sheet that opens over the button. A button hidden by
  `visibility` takes no `hold_key`.
- A held Enter or Space no longer presses what has the focus after the `HoldButton` acted and went.
- An Escape that ends a hold runs no shortcut of the page; one Escape ends every button that is held.
- `KeyboardShortcuts` were dead while the focus was on a checkbox, a radio or a slider. Those keep only
  the keys they use: the arrows, and Space where the keyboard brought the focus. An `input` of type
  `button`, `submit`, `reset` or `image` keeps its Enter, as a button does.
- A `Sheet` that is taken out of the page in the moment it opens or closes no longer panics.
- Closing a `Sheet`, an `EditorFrame` or a menu put a page that had been scrolled behind it back to
  where it was when it opened.
- A key on a focused chart whose data ended before the zoomed part stopped the whole app.
- A paused chart emptied itself once the app had dropped the old points; a zoomed chart stopped
  short of its right edge, or drew nothing between two points.
- A map tile that failed to load was never asked for again. It is now, after a wait that doubles from
  one second to a minute, and at once when the browser is online again (aba-ui).
- A finger that was down on a map while the origin got lost stayed "down" once the plot came back,
  so the next finger zoomed it (aba-ui).
- Pictures: the finger left over from a pinch dragged or swiped the picture; a zoomed picture could
  lie outside its frame after the window turned or was resized; after a touch swipe the next Enter
  or screen-reader activation did nothing; a picture that did not load left an empty screen; the
  focus landed on "Zoom out" when the full screen opened.
- A slow earlier read of an `ImagePicker` could overwrite a later pick or bring back a removed
  picture, and a read that ended after the view was closed panicked. A `FileDrop` or `FileButton`
  whose view closed while a file was read stopped the app too.
- `ScrollMore` asked for a failed load again at once, without end; it no longer does for a list that
  passes `failed`.
- An `ActionMenu` whose items are all disabled stayed open.
- An app that closed a `Disclosure` through `bind` while the focus was inside it dropped the focus to
  the page; the summary gets it now.
- A Markdown table is the containing block of what is positioned in its cells, so a screen reader
  hint in a far cell no longer makes a phone's page wider.
- A `ProgressBar` or `Meter` takes no harm from a value or a range that is no number.
- The icon of an info `Notice` took the accent colour, not the info colour.

### Tests and docs

- Browser-test harness (`aba-browser-tests`): `Session::app(dist)` serves an app's own build with
  its files before every route of the test server, so the app's own `/sw.js`,
  `/manifest.webmanifest` and `/aba/pwa.js` are served (`server::Precedence`,
  `server::start_with`, `router_with`); `Session::new` is as before. See docs/testing-an-app.md.
- Fixed (harness): two test programs started side by side both ran trunk into the one gallery
  `dist`, and a source saved while it built left a stale one. The build now takes a file lock and
  notes what it saw, and each program serves a copy of its own.
- Browser tests `v0110_hold.rs`, `v0110_live.rs`, `v0110_charts.rs`, `v0110_track.rs`,
  `v0110_sideview.rs`, `v0110_pictures.rs`, `v0110_buttons.rs`, `v0110_rows.rs`, `v0110_data.rs`,
  `v0110_harness.rs` and `v0110_forced_colors.rs` (the drawings of 0.10.0 and 0.11.0 in high
  contrast). The fixtures of `tests/contract/buttons` moved to `tests/contract/widgets`.
- CI keeps the dependencies' builds with `Swatinem/rust-cache` and builds the gallery optimised for
  the browser tests, with the debug assertions and the overflow checks left in.
- docs/testing-an-app.md (new): how an app tests a view rendered to HTML (its own `ssr`
  dev-dependency) and its build in Chrome. `Checkbox` without a label or children has no
  accessible name (said in the README). docs/adopt-v0.11.md, docs/charts.md,
  docs/conventions.md (the look of a rehearsal), docs/markup-contract.md (sections 5h and 5j to 5l),
  README.

## 0.10.0 (2026-12-22)

What a page that shows live values needs: big numbers, gauges, lamps, live charts, a plan view on a
map, a timeline, held buttons, pictures, sensors, sounds, a log and a check list. No markup of an
earlier widget changed. Moving an app: docs/adopt-v0.10.md.

**Breaking** (only for code that names every case):

- `aba_core::Icon` has five more variants (below; `Icon::ALL` holds 98), so a `match` over it without a
  `_` arm needs them; `aba_core::Texts` has two more public fields, `live` and `tools`, and
  `aba_core::texts::AREAS` ten entries.

### Added

- `Readout` and `Readouts` (aba-ui and maud): one big live number with its label, unit, trend
  (`Direction`), lowest and highest value and a state (`LiveState`: normal, caution, warning,
  stale, no data) that is a word and an icon beside the colour. The digits are tabular and the
  number's place is as wide as the widest value, so ten values a second move nothing; a screen
  reader is told nothing when the value changes, and with `announce` once when the state changed
  for a second. Two more sizes: `ReadoutSize::Fill` takes its box and is read from across a room,
  `ReadoutSize::Compact` is two short lines for a strip; `note` is a short word beside the label
  ("est.", "max", "derived"). In a place too narrow for its digits (150 px) a number gets smaller
  instead of running out of it. Fixtures `live/readout*`; docs/markup-contract.md section 5h.
- `StatusStrip` (aba-ui and maud): one row of four to eight compact values with a control at its
  end, on two lines on a phone. `AppFrame strip=..` (and `Shell`) keeps one at the top of every
  page, full-screen views too; the focus, sticky bars and toasts stay clear of it (`--strip-h`).
  Without `strip` the frame's markup is unchanged. Fixture `live/strip`.
- `LiveChart` (aba-ui and maud): up to three series over seconds that grow while they are shown, with
  a window of the last seconds or everything, named vertical marks and horizontal limits, dashed
  estimates, holes that are not bridged, the last values beside the plot and a pause button. One
  path per series, drawn at most five times a second and thinned out without losing a peak: smooth
  after a quarter of an hour at ten points a second (measured, docs/charts.md). The geometry is
  `aba_core::chart::live`. Fixtures `live/chart*`.
- `GroundTrack` (aba-ui and maud): a plan view in metres around an origin, north up, without a map:
  a track, markers of three shapes, a circle of doubt, range rings, a scale bar, and zoom buttons
  (aba-ui). It fits what it shows in round steps, so it stands still while the track grows. The
  geometry is `aba_core::track`. Fixtures `live/track*`.
- `BearingPointer` (aba-ui and maud): an arrow along a bearing with a compass word, the degrees and
  the distance; relative to the viewer's heading where there is one. It turns the short way round,
  at once with reduced motion, and says when it arrived, has no target or no position of its own.
  `aba_core::bearing` holds the directions and words. Fixtures `live/pointer*`.
- `Gauge` (aba-ui and maud): where a live value stands between `min` and `max`, with zones
  (`GaugeZone::normal`, `caution`, `warning`, told apart by their thickness as well as by colour)
  and a marker, as a horizontal bar or a half circle (`GaugeShape::Arc`); the number and the zone's
  state stand beside it, and the drawing is a `role=meter`. Fixtures `live/gauge*`.
- `StatusLight` and `Annunciator` (aba-ui and maud): named lamps (`LampState`: off, OK, caution,
  warning, unknown) with a drawing and a word per state and the time since the last change, alone
  or in a panel. The panel tells a screen reader the changes of a second in one sentence. Fixture
  `live/lamps`.
- `EventTimeline` (aba-ui and maud): expected steps in their order (`TimelineStep`), each done,
  current, overdue, skipped or waiting, with the time it happened or is planned for around a zero
  time (`T−0:10`, `T+1:05`; `aba_core::format::relative_time`). Upright in a narrow place, along
  the line in a wide one. The rules are `aba_core::timeline`. Fixture `live/timeline`.
- `HoldButton` (aba-ui): acts only after it was held for a set time, by finger, mouse, Space or
  Enter; a bar shows the progress, letting go or leaving ends it. With `confirm` a sheet then names
  the effect and asks. A click without a press (a screen reader's) goes to that sheet. Fixture
  `press/hold-button`.
- `on_long_press` on `Button` and `IconButton` (aba-ui): a resting finger, a right click, the menu
  key or Shift+F10 opens more than the click does; no text selection, no browser menu, no stray
  click. A disabled or busy button runs nothing. Fixtures `press/*-long-press`. Without the prop
  their markup is unchanged.
- `PictureViewer` (aba-ui): pictures (`Picture`) one at a time with arrows, keys, a swipe and a
  counter; a tap opens a full screen with pinch and double-tap zoom, panning, the wheel, keys and
  buttons, closed by Escape, its button and the back gesture. For a page without a script
  `PictureStrip` (maud), a row that snaps to one picture at a time. Fixtures
  `pictures/picture-viewer*`, `maud/picture-strip`.
- Map tiles under `GroundTrack` (aba-ui and maud): `map=TileLayer::new("/tiles/{z}/{x}/{y}.png", origin,
  credit)` draws raster tiles of the app's own server under the plot, placed by latitude and
  longitude, with the credit always shown. In aba-ui the map moves by a drag, a pinch, the wheel
  with Control, buttons and keys, and a button shows everything again; a missing tile is plain
  ground. No map library. `GeoPoint` turns positions into metres. Fixtures `tools/track-map`,
  `maud/track-map`. Without `map` the markup is unchanged.
- `ChartCursor` and `ChartZoomBar` (aba-ui): `LiveChart`s with the same `cursor` share one cursor and one
  zoom, and each writes its values at that second over its plot; by pointer, finger, pinch and
  keys. The seconds they share are the ones the charts hold now: old points may go in front, a chart
  may leave, and a zoom into seconds that nobody has any more ends. A quarter of an hour of points
  stays smooth with it (measured, docs/charts.md). Fixture `tools/chart-cursor`.
- `Scrubber` (aba-ui): a slider over a stretch of time with named marks, its time as text, buttons from
  mark to mark and, with `range`, a selected part. The geometry is `aba_core::scrub`. Fixtures
  `tools/scrubber*`.
- `use_device_position` and `use_device_heading` (aba-ui): the device's own position and compass
  heading with their accuracy, as signals with a state each (`AccessState`: not asked, asking,
  granted, refused, unavailable, not secure) and whether they listen (`access.on`), and
  `AccessButton`, the press that asks or stops and what became of it. Fixture `tools/access`.
- `QrCode` (aba-ui and maud): a text as a QR code in SVG with its quiet zone, dark on light in every
  theme and large enough to scan, a caption, and the text beside it with a button that copies it
  (`copy_text`). `aba_core::qr` (feature `qr`) uses the crate `qrcode`. Fixtures `tools/qr-code*`,
  `maud/qr-code`.
- `SoundCues` and `SoundControls` (aba-ui): tones (`Tone`) and spoken phrases that never overlap, a
  switch, a volume and a test button, which is also the press a browser asks for; without a
  network. Fixture `tools/sound`.
- `KeepAwake`, `use_keep_awake` and `FullScreenButton` (aba-ui): the screen stays on while a view is open,
  and the page or a part of it fills the screen; each says when the browser refuses. A part without
  a ground of its own takes the page's, and scrolls. Fixtures `tools/keep-awake`,
  `tools/full-screen`.
- `LogTail` with `LogBuffer` (aba-ui; maud: the lines): the last lines of a log in type of one width, the
  newest at the bottom, following until somebody scrolls up, with a pause that counts, a filter
  and a highest number of lines. Fixtures `tools/log*`, `maud/log`.
- `CheckList` (aba-ui; maud: a form): items ticked by hand in their order, each with the time it was
  ticked, how many are left, and a reset that asks once more. Fixtures `tools/check-list`,
  `maud/check-list*`.
- The high legibility mode: the class `legible` (docs/themes.md, section 7) makes the live widgets'
  lines thicker, their small type 1rem and their states' edges differ without a colour;
  `LegibilitySwitch` and `provide_legibility` (aba-ui) keep a person's choice. Fixture
  `tools/legibility-switch`.
- The icons `Copy`, `Maximize`, `Minimize` and `SkipBack`.
- `aba_core::live` (the states, their words and icons), `aba_core::gauge` (the geometry) and the icon `Icon::WarningOctagon`.

## 0.9.0 (2026-12-20)

The release of the apps' 27 requests: an action menu, buttons that say they open something, an
icon link and a file picker, a colour field, inline-rename and held-Save support in the forms,
avatars in small sizes and stacks, cover cards, a key and value list, a row whose end can hold an
icon, scrim and pill-radius tokens, a bar colour that follows the theme, and the maud twins of the
0.8.0 browse widgets (icon chips, an end-of-list that loads more, a pager). Moving an app:
docs/adopt-v0.9.md.

**Breaking:**

- `aba_core::tokens::Tokens` has two more public fields, `scrim` and `scrim_strong`
  (the dim layer behind a popup, see the next point). A struct literal of `Tokens` (only the
  kit's own tests build one) names them or spreads another set; `BASE_COUNT` is 26 and `TOKEN_COUNT`
  47, `entries()` returns the two pairs after `--shadow`, and `FOR_THE_APP` is
  `["--scrim-strong"]` (its type is `[&str; 1]`, was `[&str; 0]`).
- `aba_ui::AvatarSize` has two more variants, `XSmall` (24 px) and `Compact` (36
  px). A `match` over it without a `_` arm names them; `pixels()` and `class()` give 24 and
  `avatar xsmall`, 36 and `avatar compact`. The enum and `initials()` now live in
  `aba_core::avatar` (aba-ui re-exports both under their old paths, `aba_ui::AvatarSize` and
  `aba_ui::widgets::avatar::initials`), so the maud twin shares them.
- the dialog of a `Sheet` with a pager (`on_prev` or `on_next`) is written with
  `tabindex="-1"` (fixture `flows/sheet-pager`), and it opens with the focus on the dialog itself,
  named by its heading, not on the previous arrow; the arrows stay in the Tab order and the keys
  step from the dialog. A sheet without a pager is unchanged. The markup of an existing widget
  changed, so a test of an app that compares a paged sheet's markup follows it.

### Added

- Tokens `--scrim` and `--scrim-strong` per scheme (black at an alpha: `rgb(0 0 0 / 0.5)` and
  `0.8` in light, `0.6` and `0.85` in dark, a deeper pair in `contrast`), for a popup menu's or an
  image viewer's backdrop. The kit's Sheet draws its backdrop with `--scrim` (light is the 50 %
  it always had; a dark page is dimmed a little more, 60 %); `--scrim-strong` is declared for
  the apps. docs/themes.md.
- aba-ui `NumberField` takes `width` (`NumberWidth::Narrow` for 8 characters, `Medium` for 16,
  `Full`, the default, for the whole line) and the maud `Field::number(..).width(..)` writes the
  same class on the input (`w-narrow`, `w-medium`; never wider than its row); fixture
  `existing/field-number-width` in both twins.
- aba-ui `DeleteEverything` takes `safety_copy_label` (the checkbox's text) and `second_text`
  (the explanation in the second confirmation's sheet); both default to the built-in texts.
- `aba_kit::ui::chart_spec` re-exports `aba_core::chart`, so a maud app that builds a chart spec
  (`LineSpec`, `BarSpec`, `Series`, `Slot`, `Unit`, `XAxis`) no longer has to name `aba-core`.
- aba-ui `TextArea` takes `inputmode` and `enterkeyhint` like `TextField` (a chat composer
  wants `enterkeyhint="send"`), and the maud `Field::textarea(..)` writes them from
  `.inputmode(..)` and `.enterkeyhint(..)`; fixture `existing/field-textarea-keyboard` in both
  twins.
- `LinkButton` (aba-ui) takes `download` and the maud `Button::href(..)` has `.download(..)`: a
  link that saves a file under a given name, with no hand-written `a.btn`; fixture
  `widgets/link-button-download` in both twins.
- Buttons that open something (all additive): aba-ui `Button` and `IconButton` take `expanded`
  (`aria-expanded`) and `haspopup` (`Haspopup::{Menu, Listbox, Dialog}`, `aria-haspopup`), written
  only when set; the maud `Button` and `IconButton` have `.expanded(..)` and `.haspopup(..)` (a
  link opens nothing and writes neither). Fixtures `buttons/button-expanded`,
  `button-expanded-open`, `button-disclosure`, `icon-button-menu` in both twins.
- `IconLinkButton` (aba-ui) and `aba_kit::ui::IconLinkButton`: an icon-only link that looks like
  `IconButton` (`a.icon-btn[aria-label][title]`, the same text for both), for a back arrow or a
  plus that goes to a page; fixture `buttons/icon-link-button` in both twins.
- `FilePicker` (aba-ui) and `aba_kit::ui::FilePicker`: a button-looking picker for files
  (`label.btn.file-btn` around a hidden `input[type=file]`, icon, `accept`, `capture` with the
  existing `CameraSide`, `multiple`, `disabled`, a `ButtonKind`). The Leptos one hands the
  `web_sys::File`s to `on_files` as they are (nothing read, nothing checked: `FileDrop` is the
  reading widget); the maud one carries the file in the form the page posts (`.name(..)`).
  Fixtures `buttons/file-picker`, `file-picker-camera`, `file-picker-busy` in both twins.
- `ActionMenu` (aba-ui): a popup menu of actions behind an icon button, the WAI-ARIA menu button
  (`aria-haspopup` and `aria-expanded` on the trigger, `div[role=menu]` with `button[role=menuitem]`
  items named by the trigger; the focus goes to the first item when it opens, ArrowDown, ArrowUp,
  Home and End move and wrap and skip a disabled item, Escape, a press outside, Tab and a choice
  close it, the focus goes back to the trigger). It opens below the trigger, flips above it when
  there is no room and stays inside a 320 px viewport (`--menu-x` through the CSSOM). `MenuItem`
  has a label, an icon, `danger` and `disabled`; `open` (a `Bind<bool>`) lets the app hold the
  state; `use_menu`, `MenuAnchor` and `MenuList` are the parts for a trigger of the app's own.
  New text key `widgets.more_actions` ("More actions" / "Weitere Aktionen"). New partial
  `assets/theme/53-menu.css`. The maud twin `aba_kit::ui::ActionMenu` is a native `details` with
  links (`MenuItem::link`) and one-button forms (`MenuItem::post`) and no script: it has no
  `role=menu`, since without a script the keys would not work. Fixtures
  `buttons/action-menu-closed`, `action-menu-open` (Leptos) and `maud/action-menu`.
- `Avatar` takes `lazy`: `loading="lazy" decoding="async"` on the picture (and on the picture of a
  crop's frame), so a grid of many portraits fetches the ones in view. Initials write nothing.
  Fixture `widgets/avatar-lazy`.
- Sizes `.avatar.xsmall` (24 px) and `.avatar.compact` (36 px) for a face beside a message and in a
  list row; fixture `widgets/avatar-small-sizes`.
- `AvatarStack` (aba-ui) and `AvatarStack::new(lang)` (aba-kit): overlapping faces, each over the
  one before, a ring between them, and `+n` for the people left out (`more`; an avatar of its own,
  `span.avatar.avatar-more`, named "n more" / "n weitere"). The page decides how many faces show
  (`max` of the request is the app's `take(n)`; the kit cannot cut children). A `span`, so it
  fits a row's `lead`. New text key `widgets.avatar_more`. Fixture `widgets/avatar-stack`.
- aba-kit has an `Avatar` twin now (`aba_kit::ui::Avatar`, `AvatarSize`): initials or a picture,
  `.src()`, `.size()`, `.decorative()`, `.whole()`, `.lazy()`. It cannot swap a failed picture for
  the initials, and has no colour or crop (script and CSSOM), as the module doc says.
- `CoverTiles` and `CoverTile` (aba-ui), `cover_tiles` and `CoverTile` (aba-kit): a grid of link
  cards (`ul.tiles.covers > li > a.tile.with-cover`) with a square cover (an `Avatar` at
  `AvatarSize::Fill` or an `ImageWithFallback` with `fill`), a title, a short line and a row of
  badges (`span.badge`s). Two across at 320 px (cells of at least 120 px). aba-ui's `tint` sets a colour behind the cover
  through CSSOM. Classes `.covers`, `.with-cover`, `.tile-cover`, `.tile-body`, `.tile-badges`.
  Fixture `widgets/cover-tile`.
- `KeyValueList` (aba-ui) and `key_value_list(items, columns)` (aba-kit): the kit's `dl.kv` with
  the pairs as data. `columns` 2 to 4 (`.kv.cols-2` to `.cols-4`) lays the pairs out as a grid of
  at most that many columns, each at least 12 rem wide, so a phone shows one. Fixtures
  `widgets/key-value`, `widgets/key-value-columns`.
- `Row` takes `end_icon` (and `end_label` for a screen reader), and the maud `Row::end_icon(icon,
  label)`: the icon sits inside `span.row-value`, after the value's text, so the stretched link of
  a row that is one target covers it and the icon never takes the tap (an app no longer needs
  `pointer-events: none` on an icon put in `children`). Fixture `widgets/row-end-icon`.
- The maud twins of the 0.8.0 browse widgets (all additive):
  - `ChoiceChips` (aba-kit): the builder behind `check_chips` and `radio_chips`
    (`ChoiceChips::check(legend, name)` or `::radio(..)`, `.chip(..)`, `.chips(..)`) with
    `.icons_only()`, and `ChoiceChip::icon(Icon)`: chips with an icon before the text, or icons
    only (`label.chip.icon-only`, a 44 px square, the text `span.sr-only` names it, the input's
    `title` is its own title or else its text), the markup of aba-ui's `CheckChips` with
    `option_icon` and `icons_only`. No script; a form posts them as before. `check_chips` and
    `radio_chips` write what they wrote. The two existing fixtures `widgets/chips-icons` and
    `widgets/chips-icons-only` are now compared by both twins.
  - `ScrollMore::new(lang, next_href)` (aba-kit; `.list(id)`, `.label(..)`, `.busy(..)`,
    `.margin_px(..)`, `.class(..)`): the end of a list that goes on over several pages, as a link
    to the next page (`div.scroll-more > a.btn.ghost.scroll-more-btn[href]`; an `a` where aba-ui's
    button is, so a page without a script still goes on). The new script `assets/aba-more.js`
    (`theme::MORE_JS`, served at `theme::MORE_PATH` = `/aba/aba-more.js`, load it with `defer`)
    fetches the next page when the element comes within `margin_px` of the window (800 by default)
    or when the link is pressed, once per approach and never while one loads, appends the children
    of the element with the list's id (`data-list`, from `.list(id)`) to the list on the page, takes
    the next link from the new page's own element and removes the element when the new page has
    none (the focus then goes to the first new control). A request that fails, a page without the
    list and a link to another origin are left to the link: the page goes there. A request in
    flight is stopped when the page goes away. The script writes no HTML and sets no style. New
    fixtures `maud/scroll-more`, `maud/scroll-more-busy`, and for the Leptos `ScrollMore`, which
    had none, `widgets/scroll-more` and `widgets/scroll-more-busy`.
  - `Pager::new(lang, previous, next)` (aba-kit; `.position(i, n)`, `.labels(..)`, `.label(..)`):
    the pager of a detail page, `div.sheet-pager` with two `a.icon-btn` (`rel=prev`, `rel=next`,
    named "Previous" and "Next" or the app's words; at an end an `a[role=link][aria-disabled]`
    without `href`, so it takes no focus) around `span.sheet-position` ("3 of 40"), the markup of the
    Sheet's pager. The new script `assets/aba-pager.js` (`theme::PAGER_JS`, `theme::PAGER_PATH` =
    `/aba/aba-pager.js`) follows the links with the left and right arrow keys and with a quick
    swipe sideways (60 px, 1.5 times more sideways than up or down, under 600 ms, finger or pen);
    it leaves a text field, a slider, a radio group, a menu, a scrolling region, an open dialog and
    a key with a modifier alone, and a page written right to left turns both round. `main` keeps
    scrolling up and down and pinch zoom (`touch-action: pan-y pinch-zoom`, only on a page whose
    pager has links). A maud `Sheet` does not exist and is not built: a page that shows one item
    of a list steps through it with `Pager`. Fixtures `maud/pager`, `maud/pager-first`. No new
    text key: `widgets.previous`, `next`, `position`, `load_more` and `loading_more` serve both.
  - `theme::router` serves the two new scripts; `theme::MORE_JS` and `PAGER_JS` are for a static
    app to copy next to `aba-theme.css` (they are not in `http::STATIC_APP_FILES`, as the chart
    and number scripts are not).
- `ColorField` (aba-ui) and `aba_kit::ui::Field::color`: the browser's colour input in the field
  frame (label, help and error lines like the other fields, 44 px high). `bind` is
  `Option<String>`: `Some("#rrggbb")` for a colour (written lower case with six digits), `None`
  for automatic. With `automatic` (the built-in text, new key `existing.color_automatic`,
  "Automatic" / "Automatisch") or `automatic_label` there is a box beside the input, ticked while
  the bind is `None`, which then shows `fallback` (the colour the app derives; black without
  one); unticking gives back the colour picked last. A form post carries the input as `name` and
  the box as `name_auto`. The maud field has `.automatic(lang)`, `.automatic_label(..)` and
  `.fallback(..)`; without a script its box is not unticked by a pick, so the server takes a
  ticked box as automatic. `aba_core::contrast::hex_colour` and `Rgb::hex` write a colour the
  input takes. Fixtures `fields/field-color`, `field-color-automatic`, `field-color-plain`.
- aba-ui `TextField` takes `hide_label` (the label is `label.field.sr-only`, for a one-line field in
  a list row with no room for a visible label; the maud `Field::hide_label()` already did this;
  fixture `fields/field-text-hidden-label` in both twins) and `on_escape`: Escape in the field
  runs it, the key stays with the field (default prevented and not passed on), so a `Sheet` or a
  menu around it does not also close; a key an input method uses to compose a word is left alone.
- aba-ui `RadioGroup` takes `option_trailing` (`Callback<T, AnyView>`) and the maud `RadioOption`
  has `.trailing(..)`: a control (a play or an info button) after an option's card, outside its
  `label`, so a tap on the card does not press it. Such an option is `div.radio-option >
  label.radio-card + span.radio-option-trailing`; without the prop the markup is as before, and the
  row form ignores it. Fixture `fields/radio-group-trailing` in both twins.
- aba-ui `EditorFrame` and `DiscardBar` take `can_save` (`MaybeProp<bool>`) and `save_hold`
  (`MaybeProp<String>`): while `can_save` is false the bar's Save is `aria-disabled` (not
  `disabled`: it stays in the Tab order), a click, Enter in a field and a submit do nothing, and
  `save_hold` is a status line in the bar (`p.discard-hold[role=status]`) that names the button
  (`aria-describedby`). Nothing is written while Save is free. Fixture `fields/editor-save-held`.
- `LeaveGuard` has `ask_leave(on_leave) -> bool`, `holds()`, and `EditorFrame` takes a `guard` made
  by the app (`LeaveGuard::new(dirty)` with the same `dirty`, where a Cancel of its own sits) and
  provides its guard to its children as context: `guard.ask_leave(callback)` holds the way out
  back with the bar's "Leave without saving?" and runs `callback` after Discard, or runs it at once
  when nothing is unsaved. The way out is reported as `Leaving::Back`.
- New partial rules: `.color-row`, `.color-input`, `.color-auto` (`35-forms.css`), `.radio-option`,
  `.radio-option-trailing` (`50-widgets.css`), `.discard-hold` and the aria-disabled Save
  (`60-flows.css`), `.sheet-paged:focus` (`56-browse.css`) and the colour input in forced-colors
  (`70-themes.css`).

### Changed

- Token `--pill-radius` (16 px, half the height of a one-line chip): a chip, a badge and a toast's
  action button take it instead of `999px`, so one line still looks like a pill and a piece whose
  text wraps to two or more lines is a rounded box whose round ends no longer cut into the words.
  The switch track, the progress and meter bars, the tab bar's icon pill and the round month step
  never hold text and keep their full round ends. `aba_kit::theme::wrapping_pill_rules(css,
  never_text)` (in `aba_core::theme`) returns the rules of a stylesheet that have a `999px`-style
  radius where text can wrap; the kit tests its own stylesheet with it and an app can run it over
  its own.
- The action button of a toast is 44 px high (was 40), the touch target size.
- The toast stack takes the tokens `--toasts-left` and `--toasts-right` (the app's to set on
  `:root`, 0 without them): an app with a side rail or a narrow column keeps the toasts over its
  content column. From 900 px the stack's width gives way when the column is narrower than 400 px.
- `aba-boot.js` (its `set` and `apply`) and aba-ui's theme picker, theme switch and
  `ThemeState` rewrite the page's `meta[name=theme-color]` entries after a change at run time:
  one entry for a picked scheme, a light and a dark one for the system's, in the new look's bar
  colour (the accent in light, the page in dark, as the server writes them). A page without such
  a meta keeps none, and the first paint leaves the page's own metas alone. New:
  `aba_ui::apply_theme_color(look)`.
- The icon-only chip (`CheckChips icons_only`, `ChoiceChips::icons_only`) stays a circle: it takes
  `max(var(--pill-radius), 22px)`, so the move of the text chips to the smaller pill radius does
  not turn its 44 px square into a rounded box.
- `ThemeState::set_default` and `refresh` (aba-ui) rewrite the `theme-color` metas too, not only a
  pick: a page that keeps its own fixed colour in a `meta[name=theme-color]` has it replaced the
  first time the look changes; an app that wants a fixed bar colour leaves the meta out.
- The dark Sheet backdrop is 60 % black instead of 50 % (see the `--scrim` token above); the light
  one is as it was.
- An open `ActionMenu` in a row that is one link or button is painted above the rows after it
  (`z-index` of the open menu and of the `row-actions` that hold it), so the list is not covered by
  the next row's own trigger.
- With `EditorFrame` `bar_when=Asking` the bar, and with it the `save_hold` line, shows only once a
  way out is held back: a form of that kind that holds Save shows its own reason (a refused Enter
  is silent there).
- `aba-pager.js` leaves a focused `video` or `audio` (the arrows seek) and a swipe while the page
  is pinch-zoomed in (a pan) alone. `aba-more.js` does not load the next page again when only its
  last step after the new rows are in fails.
- `aba_kit::ui::cover_tiles_labelled(label, items)` names the grid for a screen reader (the twin
  of aba-ui's `CoverTiles` `label`); `cover_tiles` is as before.
- aba-ui `Row` writes no empty `span.sr-only` for an empty `end_label` (the maud twin never did).
- `ColorField` gives back the colour the app set after the mount when Automatic is unticked, not
  the one it had at the first paint.
- A forced-colors page draws the ring between two `AvatarStack` faces as an outline.


### Fixed

- A line chart whose day axis is thinned to one label (a week on a narrow plot) now ends that
  label at the plot's right edge (`Anchor::End`) instead of centring it there, where half of it
  hung outside. `aba_core::chart::scale::anchor_at` keeps an edge anchor for a lone mark that
  sits on an edge; a lone mark inside the plot is still centred.
- aba-ui `Button` with `autofocus` takes the focus once it is in the page, as the fields do: a
  button that a client-side app adds after the first load (a step that appears after a click)
  had only the attribute, which a browser honours for the loaded page alone.
- aba-ui `NumberField`: a fractional `step` without `decimal` fails a debug assertion (the field
  would write a separator that its own whole-number error then flags); a release build and a
  decimal field are unchanged.
- aba-ui `initials()` takes the first letter or digit of a word: a quote or a bracket in front no
  longer becomes the initial ("(Group) name" is "GN"), and a word of signs only is skipped.

### Texts

- German and English: `widgets.more_actions`, `widgets.avatar_more` and `existing.color_automatic`.

### Tests and docs

- The kit's own tests: the stylesheet token test no longer keeps a hand-written list of the
  helper properties a rule sets itself (`--dock-*`), it reads them from the stylesheet.
- The browser-test harness (`aba_browser_tests::Session`) has `hover`, `move_mouse`, `tap`,
  `swipe`, `swipe_as` and `add_init_script`; the 0.8.0 tests that kept local copies use them.
- Browser tests `v090_theme.rs`, `v090_buttons.rs`, `v090_menu.rs`, `v090_tiles.rs`,
  `v090_maud.rs` and `v090_fields.rs` (both twins where there are two; the open menu in a linked
  row, the circle of an icon-only chip, a colour that loads late); `v080_browse.rs` and the other
  0.8.0 tests use the harness helpers now. Host tests for the token table, the boot script's
  colours, `wrapping_pill_rules` on the kit's own stylesheet, and the two new scripts.
- docs/adopt-v0.9.md, docs/conventions.md (the pill radius), docs/markup-contract.md (sections 5d
  to 5g), docs/themes.md (scrims, pill radius, bar colour), README.


## 0.8.0 (2026-12-17)

The release of tips, lead colours and browsing: a tip that a pointer, a finger and a keyboard all
reach, a list of short facts, a tinted row, a dot pair that colours who is ahead, tips on three
more charts, icon chips, a list that loads more as it scrolls, a sheet that steps to the next
item, and 23 food and kitchen icons. Moving an app: docs/adopt-v0.8.md. How an app asks for a
change of the kit: docs/kit-requests.md.

**Breaking:**

- `aba_core::chart::DotRow` has two new public fields, `lead: Option<Lead>` and
  `delta_text: String`: a literal `DotRow { .. }` no longer compiles (add `lead: None,
  delta_text: String::new()`, or call `dot_pair` / `dot_pair_by`, which fill them). An app that
  only uses the `DotPair` builder or the Leptos `DotPair` is not affected.
- `Icon` has 23 more variants (`Apple`, `Basket`, `Bean`, `Cake`, `Carrot`, `Coffee`, `Cup`,
  `Droplet`, `Drumstick`, `Egg`, `Fish`, `Fridge`, `IceCream`, `Milk`, `Mushroom`, `Nut`,
  `Package`, `Sandwich`, `ShieldCheck`, `Snowflake`, `Soup`, `Utensils`, `Wheat`) and is not
  `#[non_exhaustive]`: an exhaustive `match` over it needs the new arms, and a type that names
  `[Icon; 70]` becomes `[Icon; 93]` (`Icon::ALL`).
- A chart legend key's swatch is now drawn in its series colour. Before, `.chart-key` took the
  text colour for the whole key, so a swatch that follows `currentColor` was text-coloured in
  some legends; the key's name and value keep the text colour. An app that set its own colour
  on a swatch or a key can drop the rule.

### Added

- `Tooltip` (aba-ui, maud twin `ui::Tooltip`, `TipPlace`): a short extra on text, an icon or a
  control. It opens after 150 ms of mouse hover, at once on keyboard focus, and on a tap; Escape
  or a tap elsewhere closes it, the pointer may move onto it, and a screen reader hears it
  (`aria-describedby`). The Leptos twin slides the tip into the window (8 px margin) and flips it
  below when there is no room above; the maud twin is CSS only (no flip, no slide). `focusable`
  puts a trigger that is no control in the tab order; maud `Tooltip::id`, `tip_id` for a control
  that the app describes itself.
- `FactList` and `Fact` (both twins): a row of short facts, each with an icon, a label for a
  screen reader and as `title`, and a tone (`ok`, `warn`, `danger`, `info`); it wraps at 320 px.
- `Row` `tone` (aba-ui prop, maud `Row::tone(BadgeKind)`): a tinted row with a 3 px bar at its
  start, readable on every palette (forced colours draw the bar in the system colour).
- DotPair lead (both twins): `DotPair::lead(Better)` / `lead: Option<Better>` colours the line
  between the two dots of a row (`lead-second` ok, `lead-first` danger, `lead-even` neutral), adds
  two legend keys and ends the row's accessible text with who is ahead and by how much;
  `aba_core::chart::{Better, Lead, dot_pair_by}`, `DotRow::lead`, `DotRow::delta_text` (the
  difference written by the unit with the row's digits, empty with a missing value). Two values
  that are equal at the row's digits are `Even`, never "ahead by 0.0". `dot_pair` keeps its
  signature and judges by `Better::Higher`.
- Chart tips (both twins): tips on the DotPair (`tips`, `row_with_tip` / `row_tip`), on the ranked
  BarChart (`tips`, `tip(id, extra)` / `tip`), and on HeatTiles (`tile_with_tip` / `tile_tip`,
  `id`, `label`, `lang`), with one tip box, one live region and one template per hit; pointer, tap, focus and keys
  (Up, Down, Home, End, Escape) work as on the line chart, a tap on a tile that is a link follows
  the link. The app's own markup goes into the tip as an extra (`div.chart-tip-extra`). Without
  tips every chart's markup is byte for byte the old one (and a chart without tips adds no
  window listener; with tips the listener goes when the chart does). A list of tiles with tips is
  wrapped in a focusable `role="group"` named by `label` or by a built-in text that says the
  arrow keys move between the tiles. `BarChart::key(slot, label)` / `keys`
  adds a static legend to a ranked chart. The Leptos callbacks return `Option<AnyView>`.
- `CheckChips` `option_icon` (an icon before each option's text) and `icons_only` (a 44 px round
  chip that shows the icon, with the text for a screen reader and as `title`); no check mark, the
  chip is filled when on.
- `ScrollMore` (aba-ui): the end of a list that asks for the next page when it comes within
  `margin_px` (800) of the window, once per approach and never while `busy` or `done`; a quiet
  button stays as the keyboard's way and the fallback where `IntersectionObserver` is missing;
  `aria-busy` keeps the focus. The app appends the page before it clears `busy`.
- `Sheet` pager: `on_prev`, `on_next`, `has_prev`, `has_next`, `position`: two arrow buttons and
  "3 of 40" in the header, ArrowLeft and ArrowRight (not while a field, a slider or another
  widget that owns the arrows has the focus; not on a sheet under another sheet) and a swipe
  (touch and pen, 60 px, mostly sideways, under 600 ms) step to the previous or next item; the
  body slides for 150 ms (not under reduced motion), the title and position are announced.
- `ImageWithFallback` `fallback_icon` (default `Icon::Image`): the icon the frame shows after the
  picture failed.
- 23 icons (see Breaking), 22 of them Lucide's drawings (ISC licence, text in the module docs),
  `Mushroom` drawn for the set.
- Stylesheet partials `51-tips.css` and `56-browse.css`; chart CSS for the lead lines, the
  tip hit areas and their `.on` states, `.chart-tip-extra`.
- `aba_core::tokens` checks the pairs the new CSS uses: `--text` on `--warn-bg`, `--warn-text` on
  `--bg` and on `--surface`, on every palette.
- `aba-chart.js` shows the tips of the DotPair, the ranked BarChart and HeatTiles (placement,
  clamp, live region, touch).
- Fixtures `widgets/tooltip`, `tooltip-focusable`, `tooltip-below`, `fact-list`, `row-tone`,
  `chips-icons`, `chips-icons-only`, `image-fallback-icon`, `flows/sheet-pager`,
  `charts/dot-pair-lead`, `bars-ranked-tips`, `heat-tiles-tips`.

### Changed

- The chart legend swatches take their series colour (see Breaking).
- The new widgets' classes (`tip-anchor`, `tip`, `fact-*`, `tone-*`, `scroll-more*`,
  `sheet-pager`, `sheet-position`, `sheet-paged`, `slide-next`, `slide-prev`, `icon-only`,
  `has-tips`, `heat-wrap`, `lead-*`, `chart-tip-extra`) are reserved: an app rule with one of these
  names collides with the kit.
- `aba-ui` enables web-sys `IntersectionObserver`, `IntersectionObserverEntry` and
  `IntersectionObserverInit`.

### Texts

- German and English: `charts.ahead`, `ahead_by`, `even`; `widgets.load_more`, `loading_more`,
  `previous`, `next`, `position`.

### Tests and docs

- Browser tests `v080_tips.rs`, `v080_charts.rs` and `v080_browse.rs` (hover, focus and tap tips
  in both twins, no overflow at 320, 390 and 1280 px, contrast of every tone on every palette and
  scheme, the pager's keys and swipes, ScrollMore's asks, the legend colours); host tests for the
  tip placement, the lead rule and the swipe.
- docs/adopt-v0.8.md, docs/kit-requests.md (how an app asks for a kit change and how the kit
  releases it), docs/charts.md (tips and lead colours), docs/conventions.md (tips, facts, tone),
  docs/markup-contract.md (the new rows).
- Known follow-ups: maud twins of `ScrollMore`, the `Sheet` pager and the icon chips (a server
  page has no use for them yet); browser-harness helpers for hover, tap and swipe in `Session`.

## 0.7.0 (2026-12-16)

The release of the widgets that apps drew by hand: a row that is one target, a sheet with a footer
and a three-way question, buttons and a segmented bar that follow data, numbers that step, a
floating button and a dock, the installable-app module, and Markdown options for an app that
renders its own files. Moving an app: docs/adopt-v0.7.md.

**Breaking:**

- A Markdown heading id is `md-` and GitHub's id now (`## Next time (B2)` is `md-next-time-b2`,
  a second `## Steps` is `md-steps-1`), so a heading never takes an id of the page around it
  (before, a heading "Title" was `title`, a field's id; only the shell's `main` was kept apart). A
  link inside the same document to `#next-time-b2` (also percent-encoded) is pointed at
  `#md-next-time-b2` for you; a link from another page, and a stored link to a heading, must name
  the prefix (`/log/b2#md-next-time-b2`). An app that stores such links rewrites them in the same
  change as its move to 0.7.0. `heading_id()` still returns GitHub's id without the prefix; fixture
  `flows/markdown-heading-ids` changed. `MarkdownOptions::all()` now also switches on footnotes
  and dropped HTML comments.
- `Segmented`'s `options` is a `Signal<Vec<..>>`: `options=vec![..]` still works, a variable made
  by `.collect()` without a type needs `Vec<_>`. `IconButton`'s `icon` is a `MaybeProp<Icon>`:
  `icon=Icon::X` still works.

### Added

- `Row`: a picture before the title (`lead`, maud `Row::lead`) and the whole row as one target:
  `link` and `external` (maud `Row::link`, `Row::link_external(lang, href)`) make `.row-main` an
  `a.row-main`, `on_click` a `button.row-main`. The target is at least 44 px and stretched over
  the row; the row's actions stay their own targets.
- `Sheet` `footer` (outside the scrolling body, so the main action stays in view) and `ChoiceSheet`:
  a question with several answers, with `ConfirmSheet`'s focus, back and busy rules (Leptos only).
- `Button` children as its face (a pressed toggle with `aria-pressed`), `autofocus`; `Button`,
  `IconButton` and `LinkButton` `icon` follows a signal; `Segmented` `options` as a signal and
  `option_disabled`; maud `Button::autofocus`, `pressed`, `label_markup`.
- `ProgressBar` and `Meter` `max` as a signal; `Chips` `highlighted` and `highlight_label` (maud
  `Chips` builder); `Disclosure` `count_label` (maud `Disclosure` `count`, `count_label`).
- `NumberField` `step`, `min`, `max`, `show_range`: ArrowUp and ArrowDown step the number (Shift:
  ten steps) within the range; `Stepper` `grid`; maud `Field::step`, `Field::range_hint`, loading
  `/aba/aba-number.js` (`theme::NUMBER_PATH`, `defer`, like the chart script);
  `aba_core::format::range`; `aba_ui::form::step_text`, `aba_ui::stepper::step_on_grid`.
- Fixtures `widgets/row-lead`, `row-link`, `row-link-external`, `row-button` (the last Leptos
  only), `widgets/chips-highlighted`, `widgets/disclosure-count-label`, `existing/field-number-step`,
  `buttons/button-face`, `button-face-named`, `button-autofocus`.
- `FloatingButton` and `Dock` (aba-ui, maud twins, `DockSide`): a round action button and a docked
  panel that stay in a corner of the window, placed by the theme above the phone tab bar and beside
  the 900 px side bar, under the toasts (which stand above the button), lifted by a discard bar; the
  page keeps room for the button. New text `widgets.dock_label`. They replace the hand-made `.dock`
  classes an app wrote around a `Button` and a `Disclosure`. Fixtures `dock/fab`, `fab-extended`,
  `fab-link`, `fab-submit-disabled`, `dock`, `dock-start`; gallery page `widgets/floating-dock`.
  A disabled link button leaves the tab order (`tabindex="-1"`, `aria-disabled`) and does not
  navigate; the toasts rise with a discard bar; a full-screen shell has no side-bar room at the
  start corner; a dock is not printed.
- `aba_kit::pwa` (`Manifest`, `Pwa`, `Push`): the manifest, the head tags, one service worker
  (offline page after 3.5 s without the network, "not saved" for a form sent offline, a versioned
  cache, Web Push by kind word), its register script (`window.AbaPwa`) and the offline page in
  German and English, as a router or as the plain files in `assets/pwa/`. `serde_json` is now a
  normal dependency of aba-kit. A worker without a version asks the network first for its shell
  files; a tap on a notification opens a new window when the open one cannot be navigated;
  `AbaPwa.push.enable` replaces a subscription of another server key and drops its own when the
  post to the app fails. The worker's logic is tested against fake events
  (tests/pwa_worker_logic.rs). Guide: docs/pwa.md; gallery page `flows/pwa-offline`.
- Markdown options for an app that renders its own files (both twins, one renderer in
  `aba_core::markdown`): an address hook (`Markdown` `address_hook`, maud `Markdown::address_hook`,
  `aba_core::markdown::{AddressHook, to_html_with_address}`) that checks and rewrites the address of
  every link and picture, `None` keeping a link's text only (a picture's alt text), the kit's
  `safe_url` rule applying before it and again to what it returns; `footnotes`
  (`MarkdownOptions::footnotes`, `Markdown` `footnotes`, maud `.footnotes()`): `text[^a]` and
  `[^a]: the note`, written as `sup.footnote-reference` and `div.footnote-definition` with ids
  `md-fn-1`, `md-fn-2`, ... (a label never takes an id of the page), no inline style, themed in
  `65-markdown.css`; `drop_html_comments` (`MarkdownOptions::drop_html_comments`, maud
  `.drop_html_comments()`): `<!-- .. -->` (inline, a block, several lines) leaves nothing instead
  of showing as text. All off by default. Fixtures `flows/markdown-heading-links`,
  `markdown-footnotes`, `markdown-html-comments`, `markdown-address-hook`.

### Fixed

- An `AppFrame` replaced by another `AppFrame` on a client-side navigation (one route drawing both
  pages) no longer aborts the page: the new frame does not take the toasts of the frame that was
  just torn down as the app's own.

### Changed

- `Segmented` `options`, `IconButton` `icon` and `Button`, `LinkButton` `icon` accept signals (see
  Breaking for the two inference cases).
- `ProgressBar`, `Meter`, `Chips`, `Disclosure` and `NumberField` take the new props listed under
  Added; a call without them draws what 0.6.0 drew.
- `serde_json` is a normal dependency of aba-kit (the pwa module writes the manifest with it).

### Texts

- German and English: `widgets.dock_label`, `widgets.highlighted`, `existing.range_between`,
  `range_at_least`, `range_at_most` and the maud keys `offline_title`, `offline_tailnet`,
  `offline_public`, `not_saved`, `reload`.

### Tests and docs

- Browser tests `v070_rows.rs`, `v070_sheets.rs`, `v070_buttons.rs`, `v070_shown.rs`, `v070_dock.rs`,
  `v070_frames.rs`, `number_input.rs`, `pwa_worker.rs` (the worker's logic runs against fake events
  too), and the Markdown states in `v05_blocks.rs`; fixtures for every new widget in `tests/contract/`.
- docs/adopt-v0.7.md (per widget: what an app deletes and what it calls), docs/pwa.md,
  docs/markup-contract.md (the new rows).

## 0.6.0 (2026-12-16)

The data release: charts and data widgets in both twins, built on one geometry core, with money
and number formatting, series and heat colours, tables that sort on the server, file input,
a navigation with sections and a More tab, ten icons, and the kit's own `ok` and `info` blocks
on the status tokens. Moving an app: docs/adopt-v0.6.md. Every widget has fixtures that both
twins compare (docs/markup-contract.md, docs/charts.md).

**Breaking:**

- `Icon` has ten more variants and is not `#[non_exhaustive]`: an exhaustive `match` over it needs
  the new arms, and a type that names `[Icon; 60]` becomes `[Icon; 70]` (`Icon::ALL`).
- `ok` and `info` badges and `ok` notices change what a person sees in every app that shows
  them: they use `--ok`, `--ok-bg`, `--ok-text` and `--info`, `--info-bg`, `--info-text` instead
  of the accent's tint and the second surface. An `ok` badge in Ember is no longer orange; an
  `info` badge has a 1 px `--info` ring. `aba_core::tokens::FOR_THE_APP` is now empty (its type
  is `[&str; 0]`): the kit draws all six status tokens itself, so an app that listed them as its own
  drops them.
- `aba_core::texts::AREAS` has 8 entries (its array type changed) and `Texts` has three more
  fields (`charts`, `data`, `value`); an app's own completeness test over the areas needs no change
  but a type that names the old length does.
- `aba_core::tokens::Tokens` has a new field `data` (the series, sequential and diverging
  colours) and `Tokens::entries()` returns 21 more pairs: a struct literal of `Tokens` needs it
  (an app that only reads tokens is unaffected).
- A table's frame (`.table-wrap`) is a size container (`container-type: inline-size`) and its
  caption is `position: sticky` at the frame's width, so a caption wraps at the frame width and
  stays in view while a wide table scrolls. A side effect of the containment: a frame that is an
  item with an automatic width in a flex row or a grid has no intrinsic width of its own, so give
  that item a width.

### Added: charts (aba-core, aba-kit, aba-ui)

- `aba_core::chart`: the geometry both twins share, pure Rust with no new dependency: linear
  scales and nice ticks, `Day` (calendar days with their own civil maths) and date ticks (day,
  week, month, year steps), label crowding, `coord` (the one way a coordinate is written: a tenth
  at most, never `-0`), paths with gaps, line and bar layouts, `moving_average`, sparkline, dot
  pair, share bar and heat steps. A value that is not finite counts as missing. Both twins write
  the same SVG byte for byte.
- Widgets, each in both twins: `LineChart` (up to 8 colour slots and neutral context lines for
  more, end labels, legend toggles that work without script, hover read-out, crosshair, area, gaps,
  a time axis or a label axis, a Values table in a disclosure), `BarChart` (grouped and ranked,
  negatives, a marker), `Sparkline`, `DotPair`, `ShareBar` and `HeatTiles`. Charts name
  themselves for a screen reader with a summary sentence, keys work on a focused figure, and
  the text of every chart is German or English. The maud twin is `aba_kit::ui::{LineChart,
  BarChart, sparkline, DotPair, ShareBar, HeatTiles, Legend, Part, Heat}`; the Leptos twin is
  `aba_ui::{LineChart, BarChart, Sparkline, DotPair, ShareBar, HeatTiles}`.
- `/aba/aba-chart.js` (`aba_kit::theme::CHART_JS`, `CHART_PATH`, served by `theme::router`): the
  hover, tap and drag read-out and the keys of the server-rendered charts. Plain JavaScript, no
  `innerHTML`, positions only through CSSOM custom properties (`--tip-x`, `--tip-y`), so the strict
  CSP holds. Without it every chart still works (legend toggles, band titles). A static app copies
  it next to the stylesheet. The Leptos twin does the same in Rust and loads no script.
- Colour (docs/themes.md, docs/charts.md): 21 new tokens, `--series-0` (the neutral context
  line) and `--series-1` to `--series-8` in every palette and
  scheme (3:1 on the page, the surface and the second surface; adjacent series at least 15 apart in
  OKLab distance and at least 8 apart for protan, deutan and tritan eyes; the `contrast` palette has deeper
  sets), sequential `--seq-0` to `--seq-4` and diverging `--div-m3` to `--div-p3` steps for heat
  tiles and cells (body text 4.5:1 on every step, 7:1 in `contrast`). The gates are tests, and a
  test checks that the gate rejects a known bad reference.

### Added: data widgets

- `aba_core::format`: `Money { cents, currency }` (integer cents, never a float), `money`,
  `parse_money` (German and English, `1.234,56`, `-0,05`, `EUR`, the euro sign; overflow and a part
  of a cent are refused), `number`, `signed`, `percent`, `signed_percent`, `duration`, `clock`,
  and the shared part of `Delta`. A real minus (U+2212) is written, never `-0`, and a value that
  is not finite is an en dash.
- `Delta` (an arrow, a sign and a text for a screen reader; `Better::{Higher, Lower}` says which way is
  good) and `MoneyText` in both twins.
- `Stat` and `Stats` (a label, a value, a delta, a note and a `Sparkline`), `FilterBar` (optionally
  sticky), `MonthStepper` and `Month`, `RangePresets` (`range_presets` in maud), all in both twins
  as links, so the month or range is part of the address; `DayGroups` (maud) and `DayGroupList`
  (Leptos): rows under day headings that stick, empty days left out.
- Compact density: `Shell::density(Density::Compact)` (maud) and `AppFrame`'s `density` prop write
  `data-density="compact"` on `<html>`: 14 px base text, 33 px table rows, 32 px chips, a narrower side
  navigation. Touch targets stay 44 px.
- Tables: `Table::sort_column` and `numeric_sort_column` (maud: a header whose sort is a link
  with `aria-sort`, so the server sorts), `Cell` and `Table::row_cells` and `footer_cells` (a cell
  that spans columns, a tone), `Table::row_header` (a column whose cells are `th[scope=row]`);
  `Column::span_when`, `Column::row_header` and `Column::signed` with `CellTone` on `DataTable`;
  `td.up`, `td.down` and `td.flat` take the status tokens; `Table::hidden_caption()` drops the
  padded band of a caption that only a screen reader reads.
- Files: `FileDrop` (pick or drop, reads bytes not text, so a cp1252 bank file arrives intact; 1 to
  n files, `max_bytes`, `accept` also held against dropped files, keyboard operable, a busy
  state, refused files named in an alert while the rest go through), `FileButton` (the same
  control as a button: `DataSection`'s import is one now, its markup unchanged) and `PickedFile`;
  `download_bytes` and `try_download_bytes` next to `download_text`. aba-ui's web-sys feature
  `DragEvent` is on.
- Navigation: `NavLink::in_more`, `current_under` and `current_when` (aba-ui) and `NavItem` with
  `Shell::menu` (maud: sections, separators, a More tab) show every entry in the side navigation
  from 900 px and put the entries that do not fit the phone's bar behind a More tab (a `details`
  menu without script; the Leptos list closes on Escape and after a navigation); the maud menu
  does not close on Escape or an outside tap. `Page` takes `wide`. An `AppFrame` without a title
  names the document after the current entry (an explicit title wins). `existing.nav_more` is
  the built-in text.
- Icons: Trophy, Flame, VolumeOff, SkipForward, Timer, Lock, Download, Scale, Gear and Gem, on the
  24 px grid (`Icon::ALL` is `[Icon; 70]`).
- `aba_kit::http`: `CONTENT_SECURITY_POLICY_STRICT` (the standard policy without
  `'wasm-unsafe-eval'`) and `security_headers_strict` for an app that runs no WebAssembly;
  `STATIC_APP_FILES` and `check_static_copy(dir)` for a static app's copy check (now also the chart
  script).
- Texts: German and English for everything above (`aba_core::texts` areas `charts`, `data`,
  `value`, one key `existing.nav_more`, eight keys of the file drop).

### Changed

- The kit's `ok` and `info` badges and `ok` notices are on the status tokens (see Breaking).
- `AppFrame` without a `title` sets the document title from the current navigation entry.
- `DataSection`'s import button is a `FileButton`; the markup is the same.
- The browser-test harness (`aba-browser-tests`) times a page load out after 30 s and says which
  load of the session it was, instead of hanging: a headless Chrome tab that stopped answering after
  about fifty loads hung a whole run. `Session::loads()` returns the count and
  `Session::set_load_timeout` changes the limit. Its crate depends on aba-core now.

### Tests and docs

- 23 chart fixtures and the data, table, file and navigation fixtures in `tests/contract/`, each
  compared by both twins (a test fails when a fixture file has no test); the contract and
  coverage tests list them.
- Gallery pages for every state of every new widget (`/charts`, `/data`, `/widgets/files`) and the
  maud pages for the same, German and English, compact and comfortable, with and without the chart
  script (`?script=off`); every state has an address (`#state-<name>`).
- Browser tests (`v060_charts.rs`, `v060_data.rs`, `v060_files.rs`, `v060_nav.rs`): hover,
  tap, keys, legend toggles, no overflow at 320, 390 and 1280 px, zero CSP violations,
  a picked and a dropped file, seven entries at 1280 px and a More tab at 320 px.
- docs/charts.md (the chart and data markup, colour tokens, behaviour), docs/adopt-v0.6.md (per
  widget: what an app deletes and what it calls), docs/markup-contract.md (the new rows),
  docs/themes.md (the new tokens).

## 0.5.3 (2026-12-05)

The Ember palette becomes an app's former look, the data section works without export
and import, and the theme gains status tokens for an app's own good and information colours
Compatible: an app on 0.5.2 builds unchanged and moves with the tag line and
`cargo update -p aba-kit -p aba-ui -p aba-core` (a static app copies the two `/aba/` files
again). What a person sees changes only where they picked Ember.

### Themes

- **Ember is an app's former look** in both schemes, so every app's theme picker offers
  it (its name and value stay `Ember` and `ember`: a saved `palette=ember` keeps working; the
  former app called its two sets "dark" and "light", which are schemes, not a look).
  - **Dark** already had the old page, surfaces, text and accent; the rest now takes the old
    values: the edge of a control is the old text-faint `#5f6c7b` (was `#5b6a7c`; the old
    border-strong `#3b4756` is 2.03:1 on the page, below the 3:1 a control's edge needs), the
    focus ring the accent `#ff7a45` (the old app's focus ring; was a blue `#7fb2ff`), the text on
    a danger button the old text on the accent `#1a0b04` (was `#1f0606`), the warning text the
    old warning `#fbbf24` (was `#fbd58a`), and each tint the old colour at 16 % on `--surface`:
    `--primary-soft` `#3a2928` (was `#3a2219`), `--danger-soft` `#38282f` (was `#3a1a1d`),
    `--warn-bg` `#393422` (the old look had no warning tint; the warning at 16 % the same way, was
    `#3a2c10`). The control edge is the one value here taken on purpose as the nearest old value
    rather than stepped as in light: border-strong lightened in 0.5 % steps would stop at
    `#56677d` (3.03:1 on `--surface`), which is 2.15:1 on the warning tint where text-faint has
    2.32:1.
  - **Light** changes from warm paper to the old cool grey with the orange accent, token by
    token: page `#f6f7f9`, cards `#ffffff`, `--surface-2` `#eef1f5`, dividers `#dfe4ea`, text
    `#111827`, muted `#5b6776`, the focus ring the old accent (stepped, below), the tints the old
    colours at 14 % on white (`--primary-soft` `#fce9e2`, `--danger-soft` at 12 % `#fbe5e5`,
    `--warn-bg` `#faecdc` made the same way). Where a kit check failed, only that token is
    darker, in HSL lightness steps of 0.5 % until its checks pass: `--control-border` `#c5ced9`
    to `#7d91aa` (23.5 %; 1.48:1 on the page, needs 3:1), `--primary` `#e8632f` to `#c64816`
    (11.5 %; 3.13:1 as a link on the page and 3.36:1 under white text, need 4.5:1),
    `--primary-strong` `#c94f1f` to `#b7481c` (4 %; 3.87:1 on `--primary-soft`), `--focus`
    `#e8632f` to `#e6571f` (3.5 %; 2.79:1 on `--danger-soft`, 2.86:1 on `--primary-soft`, 2.89:1
    on `--warn-bg`, 2.96:1 on `--surface-2`, needs 3:1 where the kit puts a focusable control;
    now 3.03:1 at the least), `--danger` `#dc2626` to `#cd2121` (4 %; 4.01:1 on `--danger-soft`,
    4.26:1 on `--surface-2`),
    `--warn-text` `#d97706` to `#a25904` (11 %; 2.75:1 on `--warn-bg`), `--ok` `#16a34a` to
    `#11813b` (7.5 %; 3.07:1 on the page), `--ok-text` `#16a34a` to `#117b38` (9 %; 2.82:1 on
    `--ok-bg`), `--info-text` `#2563eb` to `#1c5cea` (2 %; 4.24:1 on `--info-bg`). The browser
    bar (`theme-color`) of Ember light is the new accent `#c64816`.
- **Status tokens for an app's own colours**: `--ok`, `--ok-bg`, `--ok-text` and `--info`,
  `--info-bg`, `--info-text` in every palette and both schemes, built like the danger and warning
  tokens: the word colour (`--ok`, `--info`) for a word, a number or an icon on the page or a
  card, 4.5:1 on `--bg` and `--surface`; the tint (`-bg`) for a note or a box, with its text
  (`-text`) and body text (`--text`) 4.5:1 on it; 7:1 in the `contrast` palette. Ember takes the
  old app's success green and rest blue. So an app's good and information colours (a learning
  app's correct answer, a cooking app's fresh and cool tints, a chart's reference line) follow the
  person's palette instead of literals of its own. The kit's own `ok` and `info` badges and
  notices keep their 0.5.2 colours. In Rust: six new fields of `aba_core::tokens::Tokens`
  (`ok`, `ok_bg`, `ok_text`, `info`, `info_bg`, `info_text`), `TOKEN_COUNT` (24) and
  `FOR_THE_APP` (the six names); `Tokens::entries()` returns 24 pairs instead of 18. An app that
  built a `Tokens` itself or named the array's length would change that line; no app builds a
  `Tokens` or names the array's length, and an app's test that reads the table's fields builds
  unchanged (checked read-only). New fields on a public struct are kept out of a patch
  otherwise; they are here because no app constructs the struct.
- **The focus ring on the second surface and the tints**: `CHECKS` has four more rows, `--focus`
  3:1 on `--surface-2`, `--primary-soft`, `--warn-bg` and `--danger-soft` (4.5:1 in `contrast`),
  where the kit puts focusable controls (a pressed segmented option and the current tab, a
  warning, the error box's retry, an armed `ConfirmInline`, the first confirmation of delete
  everything). Every set but Ember light passed them already (4.8:1 at the least); Ember light's
  focus ring is stepped for them (above). With the eight status checks, `CHECKS` has twelve
  more rows than in 0.5.2.
- The gallery's palettes page shows a good and an information word and note in every palette
  times scheme, and the browser test measures them (`w5_themes.rs`).

### Flows

- **`DataSection` without export and import** (an app keeps its data on its own server, and a new phone loads the server's copy): `on_export` and
  `on_import` are optional props. Without both the section keeps its heading, its line (`text`)
  and its children (what the server keeps, and the app's own warning), with no button row and no
  file input; with one of them the row holds that one button. Such an app gives its
  `DeleteEverything` no `safety_copy`, so the wipe asks twice and takes no copy, and it gives both
  its own `text`: the section's default line speaks of a file to keep or move, and the wipe's
  default says "on this device", where the server's copy goes as well (the gallery state's wipe
  says so). Every existing call compiles unchanged and renders the same markup
  (`flows/settings-data` and `settings-data-options` unchanged). Fixture
  `flows/settings-data-server`, a gallery state `data-on-server` on `/flows/settings`, a contract
  test for it and for each button alone.

### Browser tests

- `v053.rs`: every page of the gallery and of the maud gallery in Ember light and dark at 320,
  390 and 1280 px (clean, no horizontal overflow, Ember on `<html>`), every Ember token drawn as
  the table says and every check as the browser draws it at each width, the picker's Ember
  swatch, and the data section without export and import (no buttons, no file input, its region
  named, its delete without a copy and with a line that names the server). It opens one browser
  per view: in a single tab with the theme cookie set, the 51st page load (a tab keeps 50 history
  entries) never finished on Windows, twice at the same count on different pages
  (docs/conventions.md, section 10).

### Docs

- docs/themes.md: the Ember line, the status tokens' rows and what they are for, how Ember was
  taken from the old look, a new token's steps (`NAMES`, `TOKEN_COUNT`), the control edge on a
  tint now 2.32:1 at the least (Ember dark on its warning tint), the focus ring's rule on the
  second surface and the tints, why Ember dark's control edge is not stepped.
  docs/markup-contract.md: `flows/settings-data-server` and the 0.5.0 settings fixtures in the
  fixture column. docs/conventions.md: a `Session` under 50 page loads (section 10).
  docs/adopt-v0.4.md: the pins are v0.5.3, a server-data app's settings and its own texts, the
  status tokens for an app's own colours. README: the Ember line, the status tokens,
  `DataSection`'s optional props and a server-data app's own texts, `v053.rs`.

## 0.5.2 (2026-12-04)

Fixes from the four app moves onto 0.5.1 (four apps), and the radio option's own words and quiet state. Compatible: nothing an app
on 0.5.1 uses changed its name, type or markup, so an app moves with the tag line and
`cargo update -p aba-kit -p aba-ui -p aba-core` (a static app copies the two `/aba/` files again);
the additions are new optional props, a new builder and new harness helpers. Each fix has a test
that fails without it (crates/aba-browser-tests/tests/v052.rs, the contract tests).

### Accessibility

- **The keyboard's focus never ends under the tab bar** (WCAG 2.4.11, Focus Not Obscured; found
  live in an app at 390 px: 9 of its 69 Tab stops ended under the bar, and every kit app with a
  tab bar had the gap). Below 900 px the document has `scroll-padding-bottom: calc(var(--nav-h) +
  var(--safe-b) + 8px)`, so the browser scrolls a control that gets the focus until it ends above
  the bar (it stopped at the window's bottom edge, under the bar); from 900 px, with the side
  navigation, the padding is 0. A text area is scrolled until the line with its caret is above the
  bar (Chrome reveals the caret, not the whole box). A test tabs through a long form at 390 and
  320 px and at a 640 px high window and checks every Tab stop (20-shell.css).
- **The focus never ends behind the discard bar either** (the one review of 0.5.2: in a long
  editor with unsaved changes the sticky discard bar sits exactly where the tab bar's padding
  ends, so every 5th Tab stop at 390 x 640 px ended fully behind it; on a page without a tab bar
  0.5.1 had left such a field visible below the bar). While a `.discard-bar` is in the page the
  document's scroll padding also keeps the bar's height and 8 px free
  (`html:has(.discard-bar)`; from 900 px 16 px plus the bar). aba-ui's `DiscardBar` writes its
  height to `--discard-h` on `<html>` through CSSOM (a ResizeObserver: the asking bar and a line
  that wraps on a narrow phone are taller) and removes it when it goes; without it the theme
  takes 64 px, one line of the bar. A new gallery page `/flows/editor-long` (twenty fields in the
  app frame) is tabbed through at 390 x 800, 390 x 640, 320 and 1280 px, once with the bar and
  once with it asking: every field ends above the bar and the point at its centre is its own
  (60-flows.css, aba-ui's editor.rs).
- **A radio option can say its own words and be quiet** (an app's check-in, whose "–" for
  "no entry" was read as a bare sign and filled like an answer since its move onto 0.5.1).
  aba-ui's `RadioGroup` takes `option_spoken: Callback<T, String>` (the option's words for a
  screen reader, read in place of its title: the title is `aria-hidden` and a `span.sr-only` with
  the words follows it), `option_quiet: Callback<T, bool>` (a choice that is no answer:
  `label.radio-card.quiet`, which chosen is drawn on the quieter surface with muted words and a
  2 px muted edge instead of the primary fill; in forced colours a thick selection-coloured edge
  without the fill) and `option_class: Callback<T, String>` (the app's class on the option's
  `label.radio-card`), each asked per value as on the chips (`RadioOption`'s fields are public,
  so a new field would have broken an app's struct literal). The maud twin has a new builder
  `aba_kit::ui::RadioOption` (`new(value, title)`, `.hint(..)`, `.spoken(..)`, `.quiet()`,
  `.class(..)`) and `RadioGroup::choice(option)`; `RadioGroup::option(value, title, hint)` is
  unchanged. A blank text is none. Fixture `widgets/radio-group-quiet`, compared with both twins.

### Layout (aba-theme.css)

- **A radio group in a stack of fields keeps 12 px from the field above** (an app: a scale or
  yes/no field after a text or number field sat 0 px under it, an order its person can set). In
  `.fields`, a settings section and a sheet's body every `.field-group` or `fieldset` (a radio
  group, chips) after another one starts 12 px down
  (`:is(.field-group, fieldset) + :is(.field-group, fieldset)`); a radio group's own bottom margin
  collapses with it (block flow), so two of them stay 12 px apart (35-forms.css).
- **The flash notice folds from its own height** (an app's "Saved" strip): the fold animates
  `height` from `auto` to 0 (`interpolate-size: allow-keywords`), so what follows moves up through
  the whole fold. It folded `max-height` from 20rem, so a 50 to 70 px notice kept its height until
  about 89 % of the fold and then jumped away in about 40 ms, after some 0.3 s of empty space. The
  animation keeps its name (`aba-notice-fold`), timing and the hover, focus and reduced-motion
  rules. A browser without `interpolate-size` drops the height part-way through the fold
  (55-blocks.css).
- **A badge keeps its words whole** (an app: "Superset" broke in the middle at 320 px
  in a flex row of its own). `.badge` has `overflow-wrap: break-word` (no break inside a word
  counts for its narrowest width, so a group of badges in a flex row is never squeezed to one
  letter; its words still wrap between them), `max-width: 100%` and `overflow-x: clip` (a single
  word wider than the badge's place, a long address, is cut at its edge rather than make the page
  wider than the phone) (30-blocks.css). An app's own `flex: none` around its badges can go.
- **A badge that may hold an address can break it instead** (the one review of 0.5.2: the cut
  end of an address, an e-mail or a long user tag cannot be read): `.badge.breaks`
  (`overflow-wrap: anywhere`, `overflow-x: visible`), set by aba-ui's `Badge` prop `breaks` and
  the maud `Badge::breaks()`. Opt-in: such a badge's narrowest width is one letter, so an app's
  own flex row can squeeze it. Fixture `widgets/badge-breaks`, compared with both twins.
- **The way back in the eyebrow line is a 44 px target** (an app's `.back-link`):
  `.eyebrow > a` (not a button-like link) gets the tap target `.card-head > a` has had since 0.4.1;
  its negative margins keep the line's height and the text's place (30-blocks.css).

### maud twins

- `Field::number(..).maxlength(n)` writes `maxlength` (an app took a text field with the decimal
  keypad for a number with a limit): the number is a text input, where the limit works. aba-ui's
  `NumberField` takes the same optional `maxlength` (the one review of 0.5.2: only the maud twin
  had it); fixture `existing/field-number-maxlength`, compared with both twins.

### The browser-test harness (aba-browser-tests)

- `Session::screenshot` keeps the page's view (an app; its review measured a
  1264 px wide page on a 320 px view after one screenshot): chromiumoxide's whole-page capture ends
  by clearing the emulated size, which the harness now puts back right after the shot.
- `Session::click` on a form control also accepts a hit inside the control's own label that is
  not another control (an app: a kit switch's track covers its input, and the click
  was refused as covered).
- `Session::assert_clean_except_loads(&["/api/savefile"])` (an app): skips only the
  browser's "Failed to load resource" line for one of the paths; a CSP violation, an exception or
  a console error that names the same path still fails, which `assert_clean_except` lets through.
- The browser test of the disclosure (`w2_widgets.rs`) waits for the first toggle event before it
  clicks again: the browser folds two toggle events that are still queued into one, and on the
  new scroll padding the two clicks came fast enough for that.
- The feedback test of the maud pages (`w4_maud.rs`) waits for a new document after its retry, a
  link to the same page (`wait_loaded` with a marker on the old page): under load its next click
  went to the page that was being left, and that link never led on.

### Scripts

- `scripts/measure-layout.ps1`'s fixture has a sixth row of an app's own: a group of badges
  beside the long sentence with no remedy, whose words must stay whole.
- It reports cut badges (`CutBadges`: each badge in main whose text is wider than the badge, with
  the start of its text) and fails a `.badge.breaks` that is cut; its fixture has one beside the
  plain badge with the 60-letter word.

### Docs

- docs/adopt-v0.4.md: the pins are v0.5.2; a static app links `/aba/...?v=0.5.2`, the version
  without the `v` (an app: the doc said `?v=v0.5.1`, a value the kit-bump tool does not move);
  an app's "no entry" option row names `RadioOption::spoken` and `quiet`.
- docs/conventions.md: the focus above the tab bar and the discard bar (section 5); the harness's
  new helpers, and that a service worker which stores its shell while it installs reads each
  answer's body as it comes (an app: its worker held six unread answers over the
  test server's HTTP/1.1 and its install never ended) (section 10).
- docs/markup-contract.md: `widgets/radio-group-quiet`, `widgets/badge-breaks` and
  `existing/field-number-maxlength` (sections 1, 2 and 6). docs/themes.md: `--discard-h`, the
  second token the theme reads and never declares. README: the new props, the maud
  `RadioOption`, the focus above the tab bar and the discard bar, the badges and `breaks`, the
  harness helpers.

## 0.5.1 (2026-12-04)

Fixes from the app rewrites onto 0.4.1 and 0.5.0: no public Rust API
changes, so an app moves with the tag line and `cargo update -p aba-kit -p aba-ui -p aba-core`
(a static app copies the two `/aba/` files again). Each fix has a test that fails without it
(crates/aba-browser-tests/tests/v051.rs).

### Layout (aba-theme.css)

- **The segmented bar keeps every word whole.** A column is at least as wide as its longest word
  (`grid-auto-columns: minmax(min-content, 1fr)`, the buttons `overflow-wrap: normal`, no
  automatic hyphens): a choice with a long word takes the room it needs and the others share the
  rest; columns stay equal where the words fit. In a bar of four, "Wahnsinnig" broke as
  "Wahnsinni" / "g" at 320 and 390 px and the chosen "Medium" as "Mediu" / "m" in a card. On a
  phone a bar of four or more choices has 4 px beside each word (was 6) and smaller type
  (0.875rem, 0.75rem below 360 px), so those four German words sit side by side in a card at
  320 px also in Linux's wider fonts. Its chosen one's check mark is followed by a space where the
  line may break, so it goes on a line of its own above a label that has no room for both;
  choosing never widens a column. Only when the words of all choices together are wider than the
  place does the bar scroll sideways (`overflow-x: auto`) rather than cut a choice off (a gallery
  state of six long words checks it).
- **The bottom tab bar keeps every word whole.** A tab is at least as wide as its label's longest
  word (`minmax(min-content, 1fr)`, `.nav-label` `overflow-wrap: normal`, no automatic hyphens);
  "Einstellungen" broke as "Einstellung" / "en" at 320 and 360 px in a German bar of five. The
  labels of all tabs together must fit the phone (five tabs with one word of 13 letters fit at
  320 px); measure-layout.ps1 fails a bar whose tabs do not. A tab's icon does not set its
  minimum: the pill beside the 24 px drawing (12 px a side, 8 px below 360 px) narrows first in
  a narrow tab (`padding-inline: min(12px, calc((100% - 24px) / 2))`), so seven tabs with icons
  and short words fit from 320 px (a fixed pill made every tab at least 52 px wide from 360 px,
  and seven of them ran off a 360 px phone). The side navigation from 900 px still breaks a word
  longer than its 232 px.
- **The radio row keeps every word whole.** A card is at least as wide as its longest word (the
  flex item's automatic minimum; `.radio-card-text` `overflow-wrap: normal`), so a hint longer
  than a sixth of a phone's card ("großartig" with six choices) or a seven-letter hint in
  Linux's wider fonts takes the room it needs; the row wraps onto a second line only when the
  words of all choices do not fit side by side (a gallery state of six long hints, in both
  twins, checks it).
- `.table-wrap` is `position: relative`: a `.sr-only` text in a cell (a sort state in a header)
  is placed in the scrolling frame, no longer on the page, so a cell scrolled out of view does
  not make the page wider than the phone (seen at 390 px: a 434 px page).

### The browser-test harness (aba-browser-tests)

- `Session::click` clicks only the topmost element: one that something else covers (a phone's
  fixed tab bar) is scrolled to the middle of the window first, and when it is still covered the
  test fails naming the cover (it clicked whatever was on top, and a tile above the tab bar
  navigated away). A hit on an element around it counts only when that is the nearest control
  it sits in (an icon's button, a hidden input's label): a hit on the page, `main` or a scrolling
  frame means the element is clipped (a frame scrolled away from it) or takes no pointer, so it
  is scrolled into view first as well.
- A page's service worker starts: the harness no longer lets the page's new targets wait for a
  debugger that never resumed them (`register()` stayed pending for ever). `offline(on)` takes the
  page off the network (the worker still answers).
- `wait_loaded(condition)`: waits until the page is parsed to the end as well. `posted()` and
  `wait_posted(rows)` (the maud gallery's posted state) moved into the harness and use it: a
  server's answer to a form could show its first part while a later one was still parsed, the
  Linux CI's race of 0.5.0.
- `open_url(url, view)`: any address in a view's size and scheme (a deployed copy of an app,
  without opening a local page first); `assert_clean_except(&["/api/"])` for a test bed without
  the app's backend; `broken_words(selector)`, the layout check's word probe.

### Scripts

- `scripts/measure-layout.ps1` runs on Linux too (PowerShell 7): it finds Chrome by itself
  (`-Chrome`, `ABA_CHROME`, Chrome's place on Windows, the PATH) and stops it with
  `Process.Kill($true)` instead of `taskkill.exe`; its `-OpenDetails` browser test runs on the
  Linux CI. A break right after a hyphen ("line-up", "Wochen-Ende", a soft hyphen) is no longer
  a broken word (it made a page of ordinary prose fail at every width); the breaks are counted in
  an `AtHyphen` column. It also checks the bottom tab bar's labels, measures at 360 px by default,
  and its fixture has the four-choice segmented bar, a six-choice radio row and a German tab bar
  of five with icons.

### Docs

- docs/adopt-v0.4.md: the pins are v0.5.1; `index.html` gets `<link rel="icon" href="data:,">`
  (without an icon link Chrome asks for `/favicon.ico` and its 404 fails a clean-page check); a
  static app copies the two `/aba/` files from the tag, never from a kit working tree.
- docs/conventions.md: aba-core's `markdown` feature (it said "no dependencies"); the harness's
  new helpers.

### Already in 0.5.0

Five more things were fixed in the 0.5.0 review before that tag (fb88398): a
kept Leptos `Notice flash` starts its fade again when its text or title changes; a Markdown task
item's checkbox is `aria-hidden` with its state as a word; an empty stacked-table cell stays in the
accessibility tree; README's line on aba-core's dependencies; the two leftover
`allow(unused_imports)` in aba-ui.

## 0.5.0 (2026-12-04)

New props and variants the first app rewrites onto 0.4 asked for,
and aba-kit without its C build (a feature split). Additive apart from the **Breaking:** lines
below, which touch only an exhaustive `match` over `Icon` or `AvatarSize` and two rare call forms:
an app that moves from 0.4.1 changes the tag line and runs
`cargo update -p aba-kit -p aba-ui -p aba-core`; a static app copies the two `/aba/` files again.
Every addition has its contract fixture where it has markup (the Leptos widget and its maud twin
compared with the same one), its states in the gallery (Leptos and maud), host tests and browser
tests.

### Breaking

- **Breaking:** `Icon` gains 16 variants (`Info` and the 15 below) and is not
  `#[non_exhaustive]`: an app's exhaustive `match` over it needs the new arms (or a `_` arm), and
  `Icon::ALL` is `[Icon; 60]` (a type that names `[Icon; 44]` changes). No app of the kit matches
  over `Icon` (checked read-only 2026-12-04).
- **Breaking:** `aba_ui::AvatarSize` has two more variants, `XLarge` (96 px) and `Fill` (as wide
  as its box). An app that `match`es over `AvatarSize` without a `_` arm adds the two arms; an app
  that only passes a size changes nothing.
- **Breaking (rare):** the maud `button_form`'s button and the maud chips' legend are generic now
  (`impl FormButton`, `impl Into<ChipsLegend>`). Every call with a `Button`, a `&str`, a `&String`
  or a `String` compiles unchanged; a legend of another string type (`&Cow<str>`, `&Box<str>`)
  needs `.as_ref()`, and `button_form` can no longer be named as a `fn` pointer with `Button` in
  its type. No app does either (checked read-only 2026-12-04).
- `aba_core::texts::Widgets` and `Flows` gain fields (`widgets.rating_clear_hint`,
  `flows.opens_in_new_tab`, `flows.take_photo`, `flows.task_done`, `flows.task_open`): an app
  that builds these structs itself (none does; they come from `texts(lang)`) adds them.

### aba-kit features

- aba-kit has its first Cargo feature, `sqlite`, on by default: the data layer (`aba_kit::sqlite`,
  rusqlite with its bundled SQLite, the one C build of the crate) and the tokio runtime only it
  uses. An app that names no feature builds as before. With `default-features = false` the crate
  is pure Rust and builds for `x86_64-unknown-linux-musl` without a C toolchain (CI builds it on a
  runner without musl-gcc): identity (the id rule, `AbaUser`), http (security headers, the CSRF
  guard, the health routes, `VersionInfo`), theme (stylesheet, boot script, maud `Shell`,
  `ThemeCookie`), the maud twins, telemetry, time and the language stay. tokio stays in the tree
  through axum's default features, which a server needs for `axum::serve`.
- The example `hello` and the test `db_panic` need the feature (`required-features`).

### The crates

- aba-core has a feature `markdown`: `aba_core::markdown::{to_html, safe_url}`, the one Markdown
  renderer of aba-ui's `Markdown` flow and of aba-kit's maud twin, so both twins show the same
  HTML. It moved from aba-ui unchanged (`aba_ui::flows::markdown::{to_html, safe_url}` stay);
  pulldown-cmark is now aba-core's optional dependency instead of aba-ui's direct one (the same
  version, nothing new in an app's lock).
- 16 new icons, named by what is drawn: `Info` (an i in a circle), `Camera`, `Spark`,
  `Microphone`, `SoundFile`, `ArrowRightToBar`, `Branch`, `Speaker`, `Pen`, `ChevronsRight`,
  `DotsHorizontal`, `DotsVertical`, `Bulb`, `ArrowDownToLines`, `Broom`, `RefreshCheck`. Info,
  camera, microphone, speaker (volume-2), branch (git-branch), pen (edit-3), chevrons right and the
  two dot icons are Feather's drawings; the outline of `SoundFile` is Feather's file and the turn
  of `RefreshCheck` Feather's rotate-cw; the others are drawn in the set's style. `Icon::ALL` has
  60 icons; a test keeps every new drawing on the 24 px grid.

### Buttons and links (aba-ui and the maud twins)

- `Button` takes `aria_label` (an accessible name longer than its text, "Replace Tomato soup" for
  a row's "Replace"; written as `aria-label` only when it differs from `label`, and it should
  start with the visible text, WCAG 2.5.3) and `title` (a tooltip). `LinkButton` takes the same two
  and `on_click: Option<Callback<()>>`, which runs on a click or Enter before the browser or the
  router follows the link and does not stop it (a link that closes its sheet first, or remembers
  where the person came from). Fixtures `widgets/button-named`, `widgets/link-button-named`.
- maud: `Button::aria_label` and `Button::title` (on a button and on a link, `Button::href`);
  `button_form` takes any `FormButton`, a `Button` (as before) or an `IconButton` (an up and down
  pair, "Move Mood up"). `FormButton` is a new trait with `into_submit`. Fixture
  `maud/button-form-icon`.

### Form fields (aba-ui and the maud `Field`)

- `TextField` takes `min` and `max` (a `Date` or `Time` field's earliest and latest value; the
  browser's picker offers nothing outside them; the app still checks), `inputmode` and
  `enterkeyhint` (a phone keyboard and its Enter key's label), `autofocus` and `label_aside`.
  The maud `Field` has the same: `min`, `max`, `inputmode`, `enterkeyhint`, `autofocus()`,
  `maxlength(n)` (the Leptos fields had it), `label_aside(markup)`. Fixtures
  `existing/field-date-range`, `existing/field-text-keyboard`.
- A commit hook: `on_change: Option<Callback<String>>` on `TextField`, `NumberField` and
  `TextArea` runs with the text when the person commits it (the native `change` event: the field
  loses the focus, Enter in a one-line field, a day picked). The `Bind` is still set on every key;
  normalise or save in the hook instead of rewriting the field while the person types. With
  `on_enter` too, Enter's default is prevented, so the text is committed when the field loses
  the focus.
- `autofocus` on `TextField`, `NumberField`, `TextArea`, `Select` and `Checkbox`: the attribute,
  and the focus once the control is in the page (a browser honours the attribute only when it
  loads the page, not for a control a client-side app adds later). One per view: of two that
  mount at once, the last wins.
- An opt-in native `required` for a form that posts and is answered with a redirect (it cannot
  hand the typed values back): `native_required` on `TextField`, `NumberField`, `TextArea`,
  `Select` and `Checkbox`, `Field::native_required()` in maud. It implies `required` (the star,
  `aria-required`). `required` alone stays `aria-required` only (no validation bubble). Fixture
  `existing/field-text-native-required`.
- `Select` takes `groups` (`Vec<OptionGroup<T>>`, `OptionGroup<T> = (String, Vec<(T, String)>)`,
  new at the crate root): option groups after `options`, each an `<optgroup label>`; a value
  inside a group is never listed again in front. maud: `Field::select(..).group(label, options)`.
  Fixture `existing/field-select-groups`.
- `Select` takes `hide_label` (the label in `.sr-only`, for a row of selects under a heading that
  names them); maud `Field::hide_label()`. `Field` (the frame) takes `hide_label` too. Fixture
  `existing/field-select-hidden-label`.
- `Checkbox` takes its label as children (markup: a formula with a subscript) in place of
  `label`, which became optional (a checkbox with neither has no accessible name); maud
  `Field::label_markup(markup)` (any field's label). Fixture `existing/field-checkbox-label-view`.
- `label_aside`: a small control of the app's beside the label (a row editor's remove button),
  on `Field`, `TextField`, `NumberField`, `TextArea` and `Select` (`label_aside=|| view! { .. }`);
  the label and the aside share `div.field-head > label.field + div.field-aside`. Fixture
  `existing/field-label-aside`.
- maud `Field::file(name, label)` with `.accept(types)` and `.multiple()`: a native
  `input.input[type=file]` in the field frame (label `for`, help and error lines,
  `native_required`), for a form with `enctype="multipart/form-data"`. Fixture `maud/field-file`.
- maud checkbox and switch: `required()` now writes `aria-required="true"` and `error(..)`
  `aria-invalid="true"` on the input, as aba-ui's `Checkbox` always did (before, the maud twin
  wrote neither). A maud page with such a checkbox renders these two attributes more.

### Choice widgets, progress and meter (aba-ui and the maud twins)

- `CheckChips` and `RadioChips` take `show_label` (the legend shows above the chips, as a field's
  label), `option_disabled: Callback<T, bool>`, `option_class: Callback<T, String>` (the app's
  class on an option's `label.chip`) and `option_title: Callback<T, String>` (the option's
  tooltip, on its input, so a screen reader reads it as the chip's description). Each is
  optional; the callbacks are asked per value and follow the signals they read. maud:
  `ChoiceChip::disabled`, `ChoiceChip::class` and `ChoiceChip::title`; `ChipsLegend` (a bare text
  is the screen-reader-only legend of 0.4, `ChipsLegend::shown(text)` shows it). Fixtures
  `widgets/chips-check-options`, `widgets/chips-radio-options`.
- `Badge` takes `title` (a tooltip: what the word or number means); maud: a `Badge` builder beside
  `badge` (which stays and draws the same), `Badge::new(text)` with `kind`, `icon`, `title` and
  `class`. Fixture `widgets/badge-title`.
- `StarRating` takes `clearable`: a click, a tap or Space on the chosen star sets the rating back
  to 0; the stars are then described by a hint (`clear_hint`, built in: the new text
  `widgets.rating_clear_hint`). Leptos only. Fixture `widgets/star-rating-clearable`.
- `RadioGroup` takes `row` (maud `RadioGroup::row()`): the row form, up to six short choices side
  by side with equal widths on one line that never wraps, each at least 44 px high, its hint
  under its title, the legend shown (`fieldset.radio-group.inline`). For a scale of 1 to 5 with
  "low" and "high", or Yes / No. Six fit whole at 320 px even inside a card when each title is at
  most two digits and each hint at most about seven letters ("niedrig"; fewer choices leave room
  for longer ones; a longer word still breaks rather than overlap its neighbour). The chosen card
  is filled with the primary colour (its text on-primary), as a chosen chip is. Fixture
  `widgets/radio-group-row`.
- `ProgressBar` and `Meter` take `hide_label` (the label in `.sr-only`: a cell whose column header
  names it; the bar keeps its name), `decorative` (`aria-hidden` on the whole row and no
  `aria-labelledby` on the bar: inside a link whose text already says the numbers) and `announce`
  (`aria-live="polite"` on the label, so "4 of 11 done" is read when it changes). `ProgressBar`
  also takes `tone: ProgressTone` (`Primary`, the default; `Neutral`, a quiet grey; `Warn`) and
  `thin` (a 4 px line). `ProgressTone` is new at the crate root of aba-ui and in `aba_kit::ui`. The
  maud twins have the same as builder methods (`neutral()`, `warn()`, `thin()`). Fixtures
  `widgets/progress-warn`, `progress-thin`, `progress-decorative`, `progress-announced`,
  `meter-hidden-label`.

### Rows, disclosure, table, notice, avatar and image (aba-ui and the maud twins)

- `Row` takes `actions` (a `ViewFn`: buttons or forms in `div.row-actions` after the value; they
  wrap as one group, under the text when they do not fit), `below` (a `ViewFn`: a fold the row
  wide, `div.row-below`, for an edit form in a `Disclosure`), `current` (`Signal<bool>`:
  `aria-current="step"`, an edge on the start side and a bold title: today in a plan) and `quiet`
  (`Signal<bool>`: `li.row.quiet`, a muted title and value: a done day). maud: `Row::titled(title)`
  (a row without a value), `Row::actions`, `Row::below`, `Row::current`, `Row::quiet`. Fixtures
  `widgets/row-list-actions`, `widgets/row-list-current`, `widgets/row-list-quiet`.
- `Disclosure` takes `heading` (`Option<u8>`, 2 to 6, anything else 2: the title as `h2` to `h6`
  inside the summary, looking like the summary's text), `id` (on the `details`, an anchor) and
  `bind` (`Bind<bool>`, an `RwSignal<bool>` converts: the open state the app holds and the
  person's toggle writes back; `on_toggle` still reports only the person's changes). maud: a
  `Disclosure::new(summary, body)` builder with `.open(bool)`, `.heading(level)`, `.id(..)`,
  `.class(..)`; `disclosure(summary, open, body)` is unchanged. Fixture
  `widgets/disclosure-heading`.
- `DataTable` takes `footer` (`Signal<Vec<R>>`: rows in a `tfoot`, drawn by the same columns,
  never sorted), `row_class` (`Callback<R, String>`: a class on a body row, an empty text is none)
  and `stacked` (`bool`: below 700 px each row is a block of its cells, each `td[data-label]` with
  its column's title above it; the table and its parts carry their ARIA roles, which a browser may
  drop when their `display` changes; a header of sort buttons stays as a bar, one without is read,
  not shown). maud: `Table::footer_row(cells)`, `Table::row_with_class(class, cells)` and
  `Table::stacked()`. Fixtures `widgets/table-footer`, `widgets/table-row-class`,
  `widgets/table-stacked`.
- `Notice` takes `flash` (`bool`, maud `Notice::flash()`): the sign of what just happened, in its
  place; after 3 s it fades and folds its height away (CSS only), waits while hovered, shows in
  full while the focus is in it, stays in the accessibility tree (height 0, never hidden) and
  under reduced motion stays as it is. A Leptos flash that stays mounted starts over (shows again,
  then folds) whenever its `text` or `title` changes, so an app may keep one notice for a second
  "Saved" or mount a new one per event. Fixture `widgets/notice-flash`.
- `NoticeKind::Info` draws `Icon::Info` (an i in a circle) in both twins, no longer the speech
  bubble (`MessageCircle`). Fixture `widgets/notice-info`.
- `Avatar` takes `colour` (the app's own colour behind the initials or the picture, set through
  CSSOM, never a style attribute; the initials black or white by WCAG contrast when the colour is
  hex, `aba_ui::widgets::avatar::text_on`), `whole` (the whole picture in its own shape, rounded
  corners, not cut to a circle: `img.avatar.whole`), `crop` (`Signal<AvatarCrop>`: the picture in
  the avatar's frame, `span.avatar.crop[role=img] > img.avatar-picture`, its `object-position` and
  zoom set through CSSOM) and `on_load` (`Callback<(u32, u32)>`: the picture's natural size, to
  choose the crop by its shape); sizes `XLarge` (96 px) and `Fill`. New type `aba_ui::AvatarCrop`
  (`new(x %, y %, scale)`, clamped to the picture and 1 to 4; `CENTRE`). Leptos only. Fixtures
  `widgets/avatar-fill`, `widgets/avatar-whole`, `widgets/avatar-crop`.
- `ImageWithFallback` takes `fill` (`bool`): `.img.fill` covers a framed parent and
  `.img-fallback.fill` takes its whole place, with no minimum height, shape or edge of its own.
  Fixtures `widgets/image-fill`, `widgets/image-fallback-fill`.

### Markdown (aba-core, aba-ui and the new maud twin)

- `aba_core::markdown::MarkdownOptions` (`new()` = the rules of 0.4, `all()`, `heading_ids`,
  `external_links`, `task_lists`, `lang`), `to_html_with(src, options, text_hook)`, `TextHook`
  and `heading_id` (GitHub's id of a heading's text); `aba_ui::flows::markdown` re-exports them.
  `to_html` gives the same bytes as in 0.4 (a test compares it with the renderer of 0.4).
  - Heading ids: lower case, a space is `-`, letters, digits, `-` and `_` stay, the rest goes;
    unique per document with `-1`, `-2`; taken from the text as written (before the hook); a
    heading without a letter or digit gets none. A heading never takes an id of the shell
    (`aba_core::markdown::RESERVED_IDS`, today `main`, the skip link's target): `# Main` is
    `main-1`.
  - Outside links (`http:`, `https:` in any case, `//`): `target="_blank"
    rel="noopener noreferrer"` and, at the end of the link, `span.sr-only` with
    `texts.flows.opens_in_new_tab` in the page's language. `mailto:` and the app's own addresses
    stay as they are.
  - Task lists: `input.md-task[type=checkbox][disabled][aria-hidden=true]` (`[checked]` when
    done) at the start of the item, then `span.sr-only` with the state for a screen reader in the
    page's language (`texts.flows.task_done` "Done: ", `task_open` "Open: "), so the item is no
    unlabelled control.
  - The text hook gets each run of text joined and unescaped, and returns HTML to put in its place
    or `None`; it is not called for code blocks, inline code, a picture's alt text or raw HTML
    (which stays text, so the hook cannot turn a person's HTML into markup by mistake).
- aba-ui's `Markdown` takes `heading_ids`, `external_links` and `task_lists` (`bool`s, all off by
  default: the HTML of 0.4) and `text_hook` (`Callback<String, Option<String>>`).
- The maud twin: `aba_kit::ui::markdown(source)` (the rules of 0.4) and
  `aba_kit::ui::Markdown::new(lang, source)` with `.heading_ids()`, `.external_links()`,
  `.task_lists()`, `.text_hook(&fn)`, `.content_lang(..)`, `.class(..)`: the same renderer as
  aba-ui, compared with the same fixtures `flows/markdown`, `flows/markdown-heading-ids`,
  `flows/markdown-external-links`, `flows/markdown-task-lists`, `flows/markdown-text-hook`.

### Flows (aba-ui and the maud twins)

- `MessagePage` takes a second way out (`secondary_href` and `secondary_label`: an `a.btn`, not
  primary, after the start page's link), `no_home` (no link to the start page, for a page that is
  itself the start page; without a second link or actions the row of ways out is left out),
  `extra` (a closure with more content under the line) and `icon` (another icon than the kind's,
  `Icon::Info` for an information page that is no fault). maud: `MessagePage::secondary(href,
  label)`, `::no_home()`, `::extra(Markup)` and `::icon(Icon)`. `MessageKind` keeps its three
  kinds. Fixtures `flows/message-secondary`, `flows/message-no-home-extra`.
- `LoadView` takes `retry_label` (the retry button's text, "Try again" by default) and `actions`
  (a closure with the app's own ways on: after the error box's retry, and under the not-found
  block's line). Fixtures `flows/load-failed-actions`, `flows/load-not-found-actions`.
- `LoadView` over an error type without `Failure`: `described(load, |e| Described::new(..))`
  turns the app's `Load<T, E>` into a `Load<T, Described>` (`Described { message, details,
  not_found }` implements `Failure`; builders `with_details`, `with_not_found`). For an error of
  another of the app's crates, where the orphan rule forbids `impl Failure`. The impls for
  `String`, `&'static str` and an app's own types are unchanged.
- `OfflineNote` takes `retry_on_visible` (runs `on_retry` each time the page comes back to the
  front, online or not: a stored copy is refreshed) and `retry_every_ms` (while the note shows and
  the device counts as online, i.e. the app's `offline` says the server does not answer, runs
  `on_retry` every so many milliseconds; 0, the default, never).
- `SettingsSection` takes `class` (layout classes after its own) and `hidden` (a signal: the
  `hidden` attribute while true). `DataSection` takes children: the import's options (merge or
  replace) between the line and the buttons. Fixtures `flows/settings-section`,
  `flows/settings-section-hidden`, `flows/settings-data-options`.
- `try_download_text(file, mime, text) -> bool`: `download_text` that tells whether the browser
  got the file (false when the Blob or its address failed, and on the host). `download_text` is
  unchanged (it returns `()`).
- maud: `settings_section(heading, body)` and `theme_section(lang, back, look)`, the twins of
  `SettingsSection` and `ThemeSection` (the theme picker under "Theme", posting to `/aba/theme` and
  coming back to `back`; no script). Fixtures `flows/settings-section`, `flows/settings-theme`,
  `maud/settings-theme-german`.
- `AppFrame` takes `full_screen: Signal<bool>`: a view with its own composer (a chat). The shell
  carries `.full-screen` while true: no tab bar on a phone, the shell one screen high (`100dvh`)
  with no document scroll, `main` that high and scrolling by itself (the view fills it with
  `height: 100%`), the tab bar's room gone; from 900 px the side navigation stays. The toasts keep
  their place above the tab bar's room, so they do not cover a composer. Fixture
  `flows/app-frame-full-screen`.
- `AppFrame` shows the `Toasts` an app provided above it (`provide_context(Toasts::new())` before
  its own services, which then reach them with `use_toasts` although they are set up before the
  frame) instead of making new ones; its `toasts` prop still wins, and without either it makes new
  ones as before. (Before, such a service's toasts went to a `Toasts` without an area and never
  showed.)
- `EditorFrame` takes `bar_when: BarWhen` (`Dirty`, the default: the bar the whole time the form
  holds changes; `Asking`: only once a way out was held back, for a form with its own Save and
  Cancel). The guard itself is the same. Fixture `flows/editor-asking-quiet`.
- `ImagePicker` takes `capture: Option<CameraSide>` (a second button, "Take a photo" with the
  Camera icon, whose input has `capture="user"` or `"environment"`; its text `capture_label`, built
  in: `flows.take_photo`), `busy: Signal<bool>` (inputs and Remove disabled, `aria-busy`, a small
  spinner in place of the first button's icon) and `preview: bool` (true by default; false hands a
  picked file to `on_file` at once without a `FileReader` and leaves `bind` to the app, which
  uploads it and shows the server's copy). Fixtures `flows/image-picker-capture`,
  `flows/image-picker-busy`.
- New crate-root names of aba-ui: `BarWhen`, `CameraSide`, `Described`, `described`,
  `try_download_text`, `ProgressTone`, `OptionGroup`, `AvatarCrop`.

### Page and toasts

- `Page` takes `class` (`<Page class="recipes">`: `div.page.recipes`), for one screen's own
  styles. Leptos only (the maud shell writes its page frame). Fixture `existing/page-class`.
- The toasts at the top (`ToastPlace::Top`, and the new maud `toasts_top(&[Toast])`,
  `div.toasts.top`) start below an app's own sticky header: the app sets the header's height as
  `--toasts-top` on `:root` (for example `--toasts-top: 56px;` in its stylesheet). The theme reads
  it with a fallback of 0 and never declares it, so the app's value wins wherever it is set.
  Fixture `maud/toast-flash-top`.

### aba-kit (maud): the person's look on every page

- `theme::with_look` (middleware: `.layer(middleware::from_fn_with_state(LOOK,
  theme::with_look))`) knows the person's look for the whole request (the `aba_theme` cookie over
  the app's default `LOOK`); `theme::current_look()` reads it (`None` outside the layer) and
  `Shell::page_current(language, title, path, content)` writes it, as `page_themed` does. So a
  page built where no request is at hand (an error or a refusal in `IntoResponse`, an extractor's
  rejection, the router's fallback) shows the person's theme too. Outside the layer
  `page_current` is `page_in` (the boot script applies the theme in the browser). Pure Rust, no
  tokio needed: it builds with `default-features = false`. `current_look()` answers while the
  request's own future runs, not in a task the handler spawns nor in a `Db` closure (a blocking
  thread). `Shell::page`, `page_in`, `page_themed` and `ThemeCookie` are unchanged. The example
  `hello` uses it (its 404 and its database-error page are built in `IntoResponse`).

### Layout (aba-theme.css)

- In a stack of fields (`.fields`, a settings section, a sheet's body) a field's help line no
  longer keeps its own bottom margin: the next field starts 12 px below the field's last line
  (control, help line or error line), as below a field without lines; before, a help line put
  it 24 px down. Outside a stack the help line keeps its `0.75rem`.
- New rules: `label.field.sr-only`, `.field-head`, `.field-aside`, the file input and its
  `::file-selector-button` (35-forms.css); `--toasts-top` in the two `.toasts.top` rules
  (40-existing.css).
- `.progress.neutral` and `.progress.warn` colour the fill of a bar with a value (the muted text
  colour, 4.5:1 on the track by the token table's check, and the warning text colour);
  `.progress.thin` is 4 px high. In forced colours the neutral fill is `CanvasText`, the warn
  fill Highlight stripes (a shape, not only a colour), and a thin bar 6 px, so its fill shows
  inside its border.
- `.radio-group.inline`: the row form of the radio group (flex row, no wrap, equal widths, gap
  6 px, 3 px under 360 px, cards at least 48 px high with no side padding, the hint 0.7rem and
  0.65rem under 360 px, the radio circle not drawn: the input covers the card as on a chip; the
  chosen card filled with `--primary`, its title and hint `--on-primary`). In forced colours the
  chosen card takes the selection colours.
- 55-blocks.css: `.row-actions`, `.row-below`, `.row[aria-current]` (3 px `--primary` edge,
  `Highlight` in forced colours), `.row.quiet`; the heading inside a disclosure's summary;
  `.notice.flash` and its `aba-notice-fold` animation (none under reduced motion);
  `.avatar.xlarge`, `.avatar.fill`, `img.avatar.whole`, `.avatar.crop`, `.avatar-picture`;
  `.img.fill`, `.img-fallback.fill`; `.table tfoot td`; `.table-wrap.stacked` below 700 px (rows as
  a grid of labelled cells; a header without sort buttons read, not shown; a header with them a
  bar of only the sortable columns; an empty cell hidden as `.sr-only` hides, so it stays a cell
  and every later cell of its row keeps its column header).
- 65-markdown.css: task items (`.md-task`, no bullet), `scroll-margin-top` on a heading with an
  id.
- 20-shell.css: `.shell.full-screen` (one screen high, `100vh` then `100dvh`, no overflow, no tab
  bar below 900 px, `main` at the shell's height with its own scroll and
  `overscroll-behavior: contain`, its bottom padding `16px` plus the safe area instead of the tab
  bar's room; from 900 px the side navigation at the shell's height).

### Texts

- `widgets.rating_clear_hint`: "Choose the same star again to clear the rating." / "Denselben
  Stern noch einmal wählen, um die Bewertung zu entfernen."
- `flows.take_photo`: "Take a photo" / "Foto aufnehmen".
- `flows.opens_in_new_tab`: "(opens in a new tab)" / "(öffnet in einem neuen Tab)", the hint at
  the end of an outside link in Markdown.
- `flows.task_done` and `flows.task_open`: "Done:" / "Erledigt:" and "Open:" / "Offen:", what a
  screen reader hears before a Markdown task item.

### Scripts

- `scripts/measure-layout.ps1 -OpenDetails` opens every `details` element before it measures
  (what is in a closed one is not laid out, so a squeezed row in it was not seen); the fixture has
  a row with `.row-actions` and a closed disclosure in `.row-below`; the table shows
  `DetailsOpened`. The script ends Chrome with `taskkill.exe`, so it runs on Windows only.

### Inside the repo (no change for an app)

- The maud badge moved to `src/ui/badge.rs` and the maud notice to `src/ui/notice.rs`; every name
  under `aba_kit::ui` is where it was.
- `50-widgets.css` was split into `50-widgets.css` and `55-blocks.css`, and the Markdown rules
  out of `60-flows.css` into `65-markdown.css`; no rule changed, `aba-theme.css` has the same
  rules (the order of some blocks of different widgets changed, which no selector depends on).
- docs/conventions.md section 13: parallel work: one file per area, one target folder per clone.
- The gallery has the new states (Leptos pages `/existing/fields-more`, `/existing/toasts-top`,
  `/widgets/choice-*`, `/widgets/rows-more`, `disclosure-more`, `table-more`, `notice-more`,
  `avatar-more`, `/flows/markdown-options`, `/flows/app-frame-full-screen`,
  `/flows/app-frame-toasts`; maud pages `/maud/fields-*`, `/maud/choice-*`, `/maud/blocks-*`,
  `/maud/flows-*`), and the browser tests have four new files (`v05_fields.rs`, `v05_choice.rs`,
  `v05_blocks.rs`, `v05_flows.rs`). The test server has the `theme::with_look` layer.
- The forced-colors test of `src/theme.rs` also names the new rules (neutral and warn bars, the
  chosen card of a radio row, the current row).

### Docs

- README: every new prop, twin and function in its table; "Every page in the person's look" and
  "Tokens an app sets" in the theme section; the icons list (60); `-OpenDetails`; the tag lines
  name v0.5.0.
- docs/markup-contract.md: the new fixtures in sections 1, 2, 3 and 5, and section 6 names every
  fixture the maud twins are compared with (the maud coverage test reads it).
- docs/adopt-v0.4.md: the recipe moves an app onto v0.5.0; the gaps 0.5.0 closes are named; the no-own-widgets check
  knows the new twin functions (`markdown`, `settings_section`, `theme_section`, `toasts_top`).
- docs/themes.md: the layer `theme::with_look` for a maud app, and `--toasts-top` as a token the
  app sets.

## 0.4.1 (2026-12-04)

Fixes the first app rewrites onto 0.4.0 found in the kit. **No public Rust API changed:** no prop,
function, type or variant was added, removed or changed. The changes are CSS rules, markup,
behaviour, accessibility and docs; the only new items are one built-in text
(`texts.existing.whole_number`, German and English) that the number field shows and one CSS
class an app may put on its markup (`.fields`, a stack of fields one under the other). An app moves
with the tag line and `cargo update -p aba-kit -p aba-ui -p aba-core`; a static app copies the
two `/aba/` files again.

### Layout (aba-theme.css)

- A `Meter` or `ProgressBar` in a `DataTable` cell no longer collapses and breaks its label
  letter by letter: the label's column is at least as wide as its longest word
  (`minmax(min-content, 1fr)`), and a `.progress-row` is at least 6rem wide.
- `.row` wraps: a value too long to stand beside the title goes onto a line of its own (and may
  wrap there) instead of squeezing the title apart letter by letter (`.row-main` takes
  `flex: 1 1 10rem`, `.row-value` may shrink).
- A heading (`h2` to `h4`, or a `.card-head`) right after `.rows` or `.kv` keeps 1.25rem from the
  row above instead of touching it.
- Markdown tables (`.md th`, `.md td`): words stay whole (`overflow-wrap: break-word`; the table
  scrolls in its frame instead of squeezing a column to a letter per line), and every cell is at
  least 2.5em wide, so a one-letter column (T, F, X) stays readable.
- The tab bar: `grid-auto-columns: minmax(0, 1fr)`, and a long label wraps (or breaks a long
  word) inside its tab (`.nav-label`), so one long label can no longer widen the bar past the
  screen at 320 px or make the tabs uneven.
- Fields one under the other are 12 px apart instead of about 4, inside a stack that is block
  flow for sure: the new opt-in class `.fields` (a form, or the part of one, that stacks its
  fields: `form class="fields"`), a `SettingsSection` and a `Sheet`'s body
  (`:where(.fields, .settings-section, .sheet-body) > .field-group + .field-group`). Fields in an
  app's own grid or flex row are not touched: a margin there would add to the row's gap and push
  a field beside another one 12 px down.
- `.btn` centres every line of a wrapped label (`text-align: center`; a `LinkButton`, which is
  a link, kept its lines left-aligned).
- `.sr-only` text is not selectable, so words only a screen reader hears are not copied along
  with the visible text.
- A text link in a `.card-head` (its "All"; `.card-head > a` that is not a `.btn` or an
  `.icon-btn`) is a 44 px tap target; negative margins keep the heading's line as high as before.
  A `LinkButton` there keeps its own frame.
- `Segmented` stays one row: equal columns, as wide as the longest choice needs and never wider
  than their place; on a small phone the columns share the width and a long choice wraps inside
  its column (smaller padding and text below 360 px). Before, five choices broke into two rows
  without a line between them.
- `Segmented`'s chosen option shows a check mark (drawn, not read: `content: "✓" / ""`) besides
  its tint and bar, so the choice never rests on colour alone. The theme picker's schemes get
  it too. The mark takes no room of its own: every option keeps 1em of padding for it (half on
  each side of its label; the chosen one has all of it in front), so the bar is as wide
  whichever option is chosen. On a phone, a bar of four or more options keeps no such room: it
  fills its place, so its columns stay one width, and the mark stands in the first line of the
  chosen label.

### Behaviour and accessibility (aba-ui)

- `ImageWithFallback` with an empty `alt` (a decorative picture): the fallback frame is
  `aria-hidden="true"` with no role and no name, instead of an unnamed `role="img"` (fixture
  `widgets/image-fallback-decorative`). The maud side has no image fallback (it needs a script).
- `AppFrame` without `title` passes no title to its `Shell`, which then leaves `document.title`
  alone; before, it passed an empty title and overwrote the title a page had set with the app's
  name. With a `title` nothing changed.
- `SearchField`: Enter never submits a form around the field (with or without `on_enter`).
- `Stepper` (`stepper::step`) rounds to the decimals of the value and the step, at most nine, so
  an `f32` handed over as `f64` loses its binary noise (2.6 - 1 is 1.6, not 1.5999999).
- `NumberField` without `decimal` keeps a typed separator ("7,5" no longer becomes "75") and
  shows itself invalid (`aria-invalid`, the error line) with the built-in text "Enter a whole
  number, without a comma or point." / "Bitte eine ganze Zahl eingeben, ohne Komma oder Punkt.";
  the app's own `error` wins. The app's value is the text as typed, so its parse fails as it
  should instead of reading 75. The error follows the typed text too, so it also shows when the
  app's setter ignores a text it cannot parse and keeps its old value.
- `ThemePicker`: the scheme buttons are one Tab stop with a roving `tabindex` (the chosen
  scheme), and the arrow keys, Home and End choose, as in `Segmented`. The `tabindex` is written
  in the browser only, so the no-script markup (fixture `themes/theme-picker`) and the maud twin,
  whose scheme buttons stay submit buttons and Tab stops of their own, are unchanged.

### aba-kit (maud)

- `Shell::page`, `page_in` and `page_themed` write `<link rel="icon" href="data:,">` when the
  app's `head` names no icon (`rel` with the token `icon`), and the `/aba/theme` page always
  does: Chrome no longer asks for `/favicon.ico` (no route of a maud app) and logs no 404 as a
  console error.

### Docs and licence

- docs/adopt-v0.4.md: one look for every app, the default palette `aba` (the section 3 example, the AppFrame example and the boot script tag no longer name another
  palette); every screen that shows a stored copy passes `OfflineNote`'s `offline` prop; a
  static app whose service worker answers `/aba/` from its cache links the two files with
  `?v=<tag>`; the section 4 check no longer flags a generic word of aba-theme.css (`.on`, `.ok`,
  `.warn`, `.info`, `.num`, `.small`, `.short`, `.big`, `.planned`, `.icon`, `.hint`) in a
  selector that also names a class of the app's own, nor a method that shares a twin's name
  (`fn tiles(&self)`), and names the stylesheet folder as a setting (`STYLES`).
- The Feather icons' MIT notice in crates/aba-core/src/icon.rs now carries the copyright line
  that the licence requires, exactly as Feather's LICENSE states it; the README's licence
  paragraph points to it.

## 0.4.0 (2026-12-04)

The widget library: every widget and every repeating flow the apps need lives
in the kit, with a maud twin for every widget a server-rendered page can use, themes a person
picks once for every app, a gallery of every state and browser tests in headless Chrome under the
production CSP. An app keeps no widget of its own, so a UI bug fixed here is fixed in every app.
[docs/adopt-v0.4.md](docs/adopt-v0.4.md) is the recipe that moves one app onto this release in
one change. Breaking changes were allowed in this release; every one is a **Breaking:** line
below.

### The crates

- **aba-core**, a new crate (no dependencies, host and wasm32) that aba-kit and aba-ui both
  depend on: `Lang` (German, the default, and English), the `strings!` macro with
  `check_entries`, `fill` and `plural`, the built-in German and English texts of every widget and
  flow (`aba_core::texts(lang)`), the icon drawings (`Icon`, moved from aba-ui), the palettes and
  schemes, the token table (`tokens`) and the contrast ratio (`contrast`).
- **Breaking:** `aba_kit::Language` is now `aba_core::Lang` (the same variants `German` and
  `English`; also exported as `aba_kit::Lang`); its six texts stay as they were.
- **Breaking:** `aba_ui::Icon` is `aba_core::icon::Icon` re-exported (the same variants and
  `paths()`); `aba_ui::icon()` is unchanged. The icon file carries Feather's licence text for the
  drawings that follow it.
- The repo also holds `crates/aba-gallery` (every widget and flow in every state),
  `crates/aba-browser-tests` (headless Chrome over the DevTools protocol, the production CSP and
  CSRF guard, a free port per run), `crates/aba-contract` (the markup contract's compare) and
  `crates/xtask` (`cargo xtask css`); `rust-toolchain.toml` pins Rust 1.97.1.

### Language

- aba-ui has a language context: `provide_lang` (a constant or a signal), `use_lang`, `lang`,
  `texts`, `text`, `text_or`, `in_lang`. Every text a widget writes itself has a built-in German
  and English version, so an app provides its language once and passes no labels.
- **Breaking:** without `provide_lang` the built-in texts are German (they were English in 0.3).
  An English app calls `provide_lang(Lang::English)`; `AppFrame` does it.
- **Breaking:** the label props that have a built-in text are `MaybeProp<String>` (they were
  `Signal<String>` with an English default): `Spinner.label`, `ErrorBox.retry_label`,
  `Sheet.close_label`, `ConfirmSheet.{confirm,cancel,close}_label`, `SearchField.clear_label`,
  `Stepper.{less,more}_label`, `Shell.{skip,nav}_label`, `ThemeSwitch.{label,system_label,
  light_label,dark_label}`. A `&str`, a `String` or a `Signal<String>` still converts; an app that
  built a signal only to pass a German word drops the prop.
- `aba_ui::strings!` (and `aba_kit::strings!`) is the table macro two apps had byte-identical, for
  an app's own texts, with `check_entries` for its test.
- The maud twins read the same tables with the page's `Lang`.

### The widgets of 0.3, reworked (aba-ui)

- **Tabs** are the ARIA tabs pattern: each tab has an id, `aria-controls` and a roving
  `tabindex`; the panel (`div.tab-panel[role=tabpanel]`) is named by the chosen tab;
  ArrowLeft and ArrowRight choose and wrap, Home and End go to the ends. The marked dot is a ring
  that fills and says "(marked)" to a screen reader (`marked_label`). New `on_change`.
- **Breaking:** `Tabs` takes the panel's content as children (`<Tabs ..>{move || ...}</Tabs>`);
  the app no longer renders the panel below it.
- **Segmented** is one Tab stop with a roving `tabindex`; the four arrow keys, Home and End
  choose. New `option_class` (a class per option), `disabled`, `class`. The chosen segment also
  has a bar under its text (not colour alone). `Segmented.value` and `Tabs.value` take a
  `Bind<T>` (an `RwSignal` converts as before).
- **Fields:** the error line is announced (`p.field-error[role=alert]`), the control is
  `aria-invalid` and its `aria-describedby` names the unit, help and error lines that show
  (`form::{help_id, error_id, unit_id, described_by}` are public, `Bind::new` exists). Every field
  takes `name`, `id`, `disabled` and `class`; text fields and text areas also `readonly` and
  `maxlength`; TextField, NumberField and SearchField `on_enter` (not while an input method
  composes). NumberField: `negative` keeps a minus, `unit` puts a unit after the field
  (`div.input-unit > input + span.unit`). Select: `disabled`, `name`. Checkbox: `error`,
  `required`. Values, `checked` and `selected` are attributes too, a text area's value is its
  text, so the maud twins render the same. A disabled switch no longer shows its native checkbox
  over the track.
- **Breaking:** `Select` takes `bind: Bind<Option<T>>` (was `value: RwSignal<Option<T>>`), as every
  other field: `<Select bind=place ..>`.
- **Breaking:** `TextKind` gained `Email`, `Password`, `NewPassword`, `Url`, `Tel`, `Date` and
  `Time` (a `match` over it needs the new arms); `TextField.autocomplete` overrides it.
- **Toasts:** the time stands still while the pointer is over a toast or the focus is in it and
  runs on with at least 1.5 s left (`toast::rules::Countdown`); a toast of 0 ms stays until it is
  dismissed; an error toast is `role="alert"`; the x has a `title`; dismissing by key hands the
  focus to the neighbouring toast. `ToastAction` is exported at the crate root.
- **Breaking (small):** the toasts' x is named with the built-in "Dismiss" / "Ausblenden" in the
  app's language; `with_dismiss_label` still overrides it.
- **Sheet and ConfirmSheet:** ConfirmSheet opens with the focus on Cancel and is described by its
  question; any `autofocus` element in a sheet gets the focus; the focus goes back to the opener
  when a sheet closes; a press that starts in the sheet and ends on the backdrop no longer closes
  it. New `Sheet.described_by`; the confirm button is `aria-busy` while busy.
- **Shell:** sets `<html lang>` from the language context and, with the new `title` prop,
  `document.title` as `<title> · <app>`; after a navigation (a change of `path`) the focus goes to
  `main#main`, and the skip link focuses `main` itself. `NavLink::with_heading(text)` and
  `NavLink::with_separator()` add a section heading (`li.nav-section > span.nav-heading`) and a
  separator (`li.nav-sep`) to the side navigation (from 900 px). From 900 px the page's column
  is `minmax(0, 1fr)`, so a wide table scrolls in its frame instead of widening the page (both
  shells).
- **Breaking:** the Leptos `NavLink` has two more public fields (`heading`, `separator`): a struct
  literal needs them (`NavLink::new` and the builders are unchanged).
- **Stepper:** at the end of its range a button is `aria-disabled` and keeps the focus; the step
  rounds to nine decimals (steps finer than 0.01 move); the buttons have a `title`.
- **Breaking (small):** `Stepper.decimals` is an `Option<usize>` prop that defaults to the step's
  decimals; `decimals=1` still works.

### New widgets (aba-ui, `crates/aba-ui/src/widgets/`)

- `Button`, `IconButton`, `LinkButton` (`ButtonKind::{Default, Primary, Danger, Ghost,
  DangerText}`, `ButtonSize::{Normal, Big}`, an icon, `busy` with a spinner and `aria-busy`,
  `pressed` for a toggle, `submit`).
- `ProgressBar` (native `<progress>`, indeterminate without a value) and `Meter` (native
  `<meter>` with `low`, `high`, `optimum`).
- Chips: `Chips` (shown), `CheckChips`, `RadioChips` (native inputs), `LinkChips` (`aria-current`),
  `RemovableChips` (the x named "Remove <text>"; the focus goes to a neighbour after a removal).
- `Disclosure` (native `<details>`), `EmptyState`, `Notice` (`NoticeKind::{Info, Ok, Warn,
  Error}`, `announce` for `role="status"` or `"alert"`).
- `CardHead`, `RowList` with `Row`, `Tiles` with `Tile` (a link or a planned tile).
- `Avatar` (initials, or a picture that falls back to them) and `ImageWithFallback` (lazy, a calm
  named frame after a failure).
- `Slider` (native range input, `aria-valuetext` with the unit), `RadioGroup` with
  `RadioOption` (large radio cards).
- `StarRating` (editable, radio inputs), `Stars` (a shown rating, one image "4 of 5 stars"),
  `Heart` (a favourite toggle).
- `Badge` (`BadgeKind::{Default, Ok, Warn, Danger, Info}`) and `Badges`.
- `DataTable` with `Column` (`Column::text`, `Column::new`, `.numeric()`, `.sortable(..)`,
  `.sortable_by(..)`): a caption that names the scrolling frame, sortable headers with
  `aria-sort`, a line for no rows; the theme has table rules for the first time.
- The new class names an app's own stylesheet may already define, and then wins at equal
  specificity: `.chips`, `.chip`, `.chip-remove`, `.rows`, `.row`, `.row-*`, `.tiles`, `.tile`,
  `.card-head`, `.progress*`, `.meter`, `.notice*`, `.disclosure*`, `.avatar`, `.img`,
  `.img-fallback`, `.slider*`, `.radio-card*`, `.stars`, `.star`, `.heart`, `.table*`, `.th-sort`,
  `.empty-title`, `.empty-text`. An app that moves to the widget deletes its own rules for them.
- `.btn[aria-pressed="true"]` also gets an inset ring (not colour alone); a `.spinner` inside a
  `.btn` takes the button's text colour; the `.badge` kinds are classes of the badge. There is no
  `.btn.small`: a control is at least 44 px high.

### Flows (aba-ui, `crates/aba-ui/src/flows/`)

- `AppFrame`: provides the app's language (`lang`), its theme (`provide_theme` with the app's
  default `palette` and `scheme`) and its toasts, draws the `Shell` (which keeps `document.title`
  and `<html lang>` in step and moves the focus to `main` after a navigation) and the toast area,
  and installs the page-wide keyboard listeners.
- Settings sections: `SettingsSection`, `ThemeSection` (`<ThemePicker/>` under "Theme"),
  `LanguageSection` (`bind: Bind<Lang>`), `DataSection` (`on_export`, `on_import` with an
  `ImportedFile`), `AboutSection` (`version`, `build_id`) and `download_text`.
- `DeleteEverything`: two separate confirmations (the first in place with the focus on Cancel,
  the second a sheet that asks to type a word, "DELETE" / "LÖSCHEN"); with a `SafetyCopy` it
  offers a safety copy first, and a failed copy stops the wipe. Cancel, Escape, the sheet's x and
  the back gesture keep the data, also while the safety copy is still running.
- `ConfirmInline`: a button that asks "Sure?" in place; it disarms itself 6 s after the focus left
  it, never while the focus is in it (`timeout_ms` 0: never).
- `EditorFrame`, `DiscardBar` and `LeaveGuard`: the unsaved-changes guard (links, the back gesture
  of the layer it sits in, Escape, a sheet's close and closing the tab).
- `LoadView` with the `Failure` trait (loading, error with retry, not found, the content),
  `MessagePage` (`MessageKind::{NotFound, Fault, NoAccess}`), `OfflineNote` (a retry when the
  device is back online).
- `KeyboardShortcuts`, `KeyHint`, `Shortcut`, `Keys` (never in a field, never with Ctrl, Alt or
  Meta, never under a modal dialog, never on key repeats; `enabled` switches them off, for the
  setting an app with one-key shortcuts offers, WCAG 2.1.4).
- `ImagePicker` (a `data:` URL preview, `max_bytes`, refusals with an error line), `Markdown`
  (pulldown-cmark; raw HTML shown as text; only safe links and pictures; table alignment as
  classes, because the CSP refuses style attributes), `debounced(signal, ms)` and `Debounce`.

### Themes

- A theme is a palette (`aba`, the green look of 0.3 and the default; `ember`; `ocean`; `plum`;
  `contrast`) times a scheme (system, light, dark): `data-palette` and `data-theme` on `<html>`,
  or on any element for a block in another theme. [docs/themes.md](docs/themes.md) is the whole
  system.
- One source for the token values: the table in `aba_core::tokens`; `cargo xtask css` generates
  `assets/theme/00-tokens.css` and then `aba-theme.css` from the ordered partials in
  `assets/theme/`; a test fails when a committed file differs from the generator. Every palette
  times scheme passes a contrast test (text 4.5:1, the `contrast` palette 7:1; focus ring and
  control edges 3:1), on the host and as Chrome draws it.
- New token `--control-border`, the edge of a control (at least 3:1). The fields, selects,
  buttons, segmented controls, stepper buttons, switch tracks, chips, radio cards and the heart
  draw their edge with it now, so their edges are darker than in 0.3; `--border` stays for
  dividers and card edges.
- Forced-colours rules (`@media (forced-colors: active)`) for every state drawn by a colour
  alone: focus ring, switch, pressed buttons and segments, the chosen tab and its dot, the current
  navigation entry, checked chips, progress and meter fill, spinner, swatches.
- The person's choice is the `aba_theme` cookie (`scheme=dark&palette=ember`), shared by every app
  under abaserver.net (`Domain=abaserver.net`; host-only elsewhere; `SameSite=Lax`, `Secure` on
  https, a year).
- `assets/aba-boot.js`, served at `/aba/aba-boot.js`: puts the cookie's theme on `<html>` before
  the first paint (optional `data-palette`, `data-scheme`, `data-legacy-key` on its tag;
  `window.abaTheme` for a page's own script).
- aba-kit: `theme::router()` answers `POST /aba/theme` (the theme picker's form without a script:
  stores the cookie, `303` back to a path of the app; the CSRF guard applies) and `GET /aba/theme`
  (a theme page every app gets). `theme::ThemeCookie` (an extractor that never fails) and
  `Shell::page_themed(lang, look, title, path, content)` write the theme onto the page on the
  server: no script, no flash.
- **Breaking:** `Shell::page` and `Shell::page_in` load `/aba/aba-boot.js` in `<head>`, so a maud
  app shows the person's theme with no change of its own. An app that serves the stylesheet
  without `theme::router()` serves the boot script as well, and an app test that forbids every
  `<script` allows this external one (or the app moves to `page_themed`).
- aba-ui: `ThemePicker` (every prop optional), `provide_theme`, `use_theme`, `ThemeState`,
  `apply_look`, `document_look`, `read_theme_cookie`, `write_theme_cookie`,
  `migrate_legacy_theme`; `Look`, `Palette`, `Scheme`, `ThemeChoice` at the crate root. `Theme` is
  a type alias of `Scheme`, so 0.3 code compiles.
- **Breaking:** `ThemeSwitch`, `init_theme`, `store_theme` and `stored_theme` keep their
  signatures but keep the scheme in the shared `aba_theme` cookie instead of the app's
  `localStorage` key, which is read once and moved (and used only when the browser refuses
  cookies). A 0.3 app that wants its own per-app scheme no longer gets one.

### Maud twins (aba-kit, `aba_kit::ui`)

- The maud twin of every widget a server-rendered page can use, with the same markup and classes
  as its aba-ui twin (both are compared with the same fixture): `spinner`, `ErrorBox` (the retry
  is a link), `Notice`, `EmptyState`, `MessagePage`, `Toast` and `toasts` (a CSS-only flash toast
  after a form post; it fades and stays in the accessibility tree, and a screen reader reads it in
  page order), `Button`, `IconButton`, `button_form` (one POST button in its own form),
  `ProgressBar`, `Meter`, `card_head`, `rows`, `tiles`, `badge`, `chips`, `disclosure`, `Table`,
  `stars`, `link_chips`, `check_chips`, `radio_chips`, `RadioGroup`, `Field` (text, number with a
  unit, textarea, select, checkbox, switch, custom) and `theme_picker` (the form that posts to
  `/aba/theme`; aba-kit's theme page uses it too). `aba_kit::ui::THEME_PATH` is the same constant
  as `aba_kit::theme::THEME_PATH`.
- What needs a script has no twin: sheets, tabs, the stepper, sortable headers, removable chips,
  the slider's live value, the heart, the image fallback, confirm in place and the settings flows.

### Tests and CI

- The markup contract (`docs/markup-contract.md`, the fixtures in `tests/contract/`): every
  widget, flow and twin is compared with its fixture on the host, together with a CSP check and a
  check that every class it renders has a rule.
- The gallery (`crates/aba-gallery`, `/existing`, `/widgets`, `/flows`, `/themes`) and the maud
  gallery (`/maud`) show every state in German and English, every palette and scheme.
- Browser tests (`crates/aba-browser-tests/tests/`): every page at 320, 390 and 1280 px in light
  and dark (no console error, no CSP violation, no horizontal overflow, a screenshot), the keyboard
  paths, the focus after each step, names and roles in Chrome's accessibility tree, timers, the
  history layer, forced colours and reduced motion. CI runs them in their own job.

## 0.3.0 (2026-11-30)

No public item of aba-kit was removed or changed, and no class or token of `aba-theme.css`: an
app on 0.2.0 builds unchanged, and a page that uses only the 0.2.0 classes looks the same. The
stylesheet grew, hence the minor version.

- **aba-ui**, a new crate in `crates/aba-ui` (Leptos 0.8, builds for wasm32, nothing of aba-kit's
  server crates): toasts with an action and swipe (`Toasts`, `ToastArea`), the sheet on a native
  `<dialog>` with an optional back gesture (`Sheet`, `ConfirmSheet`, `back_closes`, `BackGuard`,
  `close_then`), `Spinner`, `ErrorBox`, one icon set of 44 (`Icon`, `icon`), `Segmented`, `Tabs`,
  `Stepper`, `ThemeSwitch`, `SearchField`, form fields (`Field`, `TextField`, `NumberField`,
  `TextArea`, `Select`, `Checkbox` with a switch look) and the Leptos twin of the maud shell
  (`Shell`, `NavLink`, `Page`). Taken out of two Leptos apps' own copies and unified; English
  default texts, every text a prop. Markup tests render them on the host; the shell's body equals
  the maud shell's for the same input.
- **theme:** `aba-theme.css` holds the classes of those widgets, and `data-theme="light"` or
  `data-theme="dark"` on `<html>` picks a theme over the system's preference (the token values of
  the two schemes, repeated exactly; a test compares them). Without the attribute nothing changes.
- The repo root is a workspace with aba-ui as a member; a git dependency on `aba-kit` resolves to
  the same package as before.
- CI: format over both crates, and a job for aba-ui (the wasm32 build and clippy, clippy and the
  tests on the host).

## 0.2.0 (2026-11-29)

No public item was removed or changed in a way that breaks a caller: an app on 0.1.0 builds
unchanged. Three rules are stricter, so an app's tests may need new fixtures.

- **identity:** a user id follows the sign-on proxy's rule: 1 to 64 characters of
  lower-case ASCII letters and digits, with `-`, `_`, `.` and `@` allowed after the first one. So
  `.`, `..`, `.anna`, `-anna` and `Anna` are refused with 400 (as `X-Aba-User`) and as
  `ABA_DEV_USER`.
- **identity:** two `X-Aba-Name` headers in one trusted request are refused with 400, as two
  `X-Aba-User` or two `X-Aba-Apps` headers already were.
- **http:** `security_headers` also sends `Cross-Origin-Resource-Policy: same-origin` and
  `Cross-Origin-Opener-Policy: same-origin`.
- **http:** `health_router` takes any `Serialize + Clone` version body, so an app that adds a
  field (`personal_data`) flattens `VersionInfo` into its own struct instead of keeping a copy of
  the router. A `VersionInfo` works as before.
- README: a panic in a `Db` closure answered as the app's own JSON 500 (tower-http's
  `CatchPanicLayer::custom`, tested in `tests/db_panic.rs`); trusted peers, the fallback user and
  where to merge the health routes, as an app's switch found them.
- CI on GitHub Actions: format, clippy with `-D warnings` and the tests on Linux, clippy and the
  tests on Windows.
- `scripts/measure-layout.ps1` lets its own Chrome pick a free DevTools port.

## 0.1.0 (2026-11-29)

The first tag. Taken out of an app's server, not redesigned:

- **identity:** `AbaUser` and `Option<AbaUser>` from `X-Aba-User`, `X-Aba-Name` and `X-Aba-Apps`
  of a trusted peer (`ABA_TRUSTED_PEERS`, default loopback), `ABA_DEV_USER` for local runs.
- **http:** the security headers, the guard against cross-site writes (every path, no off switch),
  `/healthz` and `/api/version`, the `--healthcheck` probe.
- **theme:** `aba-theme.css` at `/aba/aba-theme.css` and the maud page shell.
- **telemetry:** the `tracing` setup.
- **sqlite:** open and migrate, the `Db` handle, `backup_to`, `restore_from` and
  `restore_over_damaged`.
- **time:** instants as UTC RFC 3339 text, calendar days as `YYYY-MM-DD`.
- `Language`: German (the default) or English for the six texts the crate writes itself.
- Licence `MIT OR Apache-2.0`.
