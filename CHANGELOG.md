# Changelog

Each release is a tag (`vX.Y.Z`) that is never moved. An app moves to a new one by changing the
`tag` in its `Cargo.toml` and running `cargo update -p aba-kit` (and `-p aba-ui` for a Leptos
client), then its own tests. From 0.3.0 the repo holds two crates with one version and one tag:
aba-kit and aba-ui; from 0.4.0 also aba-core, which both depend on.

## 0.5.0 (unreleased)

New props and variants the first app rewrites onto 0.4 asked for (the v0.5.0 tasks), and aba-kit
without its C build. Additive: an app that moves from 0.4.1 changes the tag line and runs
`cargo update -p aba-kit -p aba-ui -p aba-core`; a static app copies the two `/aba/` files again.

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
- A new icon, `Icon::Info` (an i in a circle, Feather's drawing). `Icon` is not
  `#[non_exhaustive]`: an app's exhaustive `match` over it needs the new arm.

### Inside the repo (no change for an app)

- The maud badge moved to `src/ui/badge.rs` and the maud notice to `src/ui/notice.rs`; every name
  under `aba_kit::ui` is where it was.
- `50-widgets.css` was split into `50-widgets.css` and `55-blocks.css`, and the Markdown rules
  out of `60-flows.css` into `65-markdown.css`; no rule changed, `aba-theme.css` has the same
  rules (the order of some blocks of different widgets changed, which no selector depends on).
- docs/conventions.md section 13: how the 0.5.0 wave's four workers share the repo.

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

- docs/adopt-v0.4.md: one look for every app, the default palette `aba` (the AbaWorkout row, the
  section 3 example, the AppFrame example and the boot script tag no longer name another
  palette); every screen that shows a stored copy passes `OfflineNote`'s `offline` prop; a
  static app whose service worker answers `/aba/` from its cache links the two files with
  `?v=<tag>`; the section 4 check no longer flags a generic word of aba-theme.css (`.on`, `.ok`,
  `.warn`, `.info`, `.num`, `.small`, `.short`, `.big`, `.planned`, `.icon`, `.hint`) in a
  selector that also names a class of the app's own, nor a method that shares a twin's name
  (`fn tiles(&self)`), and names the stylesheet folder as a setting (`STYLES`); the AbaLearn row
  lists `Button`, `LinkButton`, `Page` and `DataTable`.
- The Feather icons' MIT notice in crates/aba-core/src/icon.rs now carries the copyright line
  that the licence requires, exactly as Feather's LICENSE states it; the README's licence
  paragraph points to it.

## 0.4.0 (2026-12-04)

The widget library (AbaRoot decision 22): every widget and every repeating flow the apps need lives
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
- [docs/aba-ui-migration.md](docs/aba-ui-migration.md): what each Leptos app replaces with what.

## 0.2.0 (2026-11-29)

No public item was removed or changed in a way that breaks a caller: an app on 0.1.0 builds
unchanged. Three rules are stricter, so an app's tests may need new fixtures.

- **identity:** a user id follows the rule of AbaRoot TECHSTACK.md 3b: 1 to 64 characters of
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
  where to merge the health routes, as AbaCooking's switch found them.
- CI on GitHub Actions: format, clippy with `-D warnings` and the tests on Linux, clippy and the
  tests on Windows.
- `scripts/measure-layout.ps1` lets its own Chrome pick a free DevTools port.

## 0.1.0 (2026-11-29)

The first tag. Taken out of AbaCooking's server, not redesigned:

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
