# AbaKit conventions (0.4.0)

The rule book for every widget, flow and maud twin in AbaKit. Goal (AbaRoot decision 22): every
widget and repeating workflow the apps need lives here, modular and tested; apps own no widget
of their own, so a UI bug fixed here is fixed in every app. docs/markup-contract.md fixes the
markup; docs/themes.md (W5) the theme system.

## 1. Crates and who owns what

| Crate | Builds for | Holds |
|---|---|---|
| `aba-kit` (repo root) | host | server side: identity, http (CSP, CSRF guard), theme (stylesheet, boot script, maud `Shell`), `ui` (maud twins), sqlite, time |
| `crates/aba-core` | host and wasm32 | data both sides share, no dependencies: `Lang` and `strings!`, the built-in texts (`texts`), the icon drawings (`Icon`), palettes and schemes (`theme`), the token table (`tokens`), `contrast` |
| `crates/aba-ui` | wasm32 (tests on the host with `ssr`) | the Leptos widgets and flows, the language context |
| `crates/aba-gallery` | wasm32 (trunk) | every widget and flow in every state |
| `crates/aba-browser-tests` | host | the test server and the headless-Chrome harness, the maud gallery pages |
| `crates/aba-contract` | host (tests only) | the HTML normaliser and the fixture compare |
| `crates/xtask` | host | `cargo xtask css` |

The files of each worker of the 0.4.0 wave are listed in section 12. A worker edits only its own
files; every shared file (manifests, `lib.rs`, the CSS bundle, the gallery registry, the test
harness) is finished by the foundation.

## 2. Props and bindings (one style for every widget)

| What | Prop | Example |
|---|---|---|
| A value the widget edits | `#[prop(into)] bind: Bind<T>`; an `RwSignal<T>` converts, `bind(signal, get, set)` edits one part of a bigger value | `<TextField label="Name" bind=name />` |
| A choice that may be empty | `Bind<Option<T>>` | `Select` |
| A text the widget cannot do without and has no built-in version of | `#[prop(into)] label: Signal<String>` (a `&str`, a `String` or a signal) | `label`, `title`, `message` |
| A text with a built-in version, or an optional text | `#[prop(optional, into)] x: MaybeProp<String>`, read through `text_or(x, \|t\| t.area.key)` | `close_label`, `help`, `error`, `placeholder` |
| State that changes while shown | `#[prop(optional, into)] disabled: Signal<bool>` (`busy`, `open`, `invalid`, ...) | `<Button busy=saving />` |
| Fixed configuration | a plain type with `#[prop(optional)]` (its `Default`) or `#[prop(default = ...)]` | `rows: u32`, `min: f64` |
| A variant | a `Copy` enum with a `Default`, `#[prop(optional)] kind: ButtonKind` | `ButtonKind::Primary` |
| An event | `on_<verb>: Callback<T>`; optional: `#[prop(optional)] on_<verb>: Option<Callback<T>>` | `on_confirm`, `on_change`, `on_retry` |
| Choices | `Vec<(T, Signal<String>)>` when fixed; `Signal<Vec<(T, String)>>` when the app's data changes them | `Segmented`, `Select` |
| An id the app needs | `#[prop(optional, into)] id: MaybeProp<String>`; otherwise `uid("prefix")` | |
| A form field's name (maud twin, form post) | `#[prop(optional, into)] name: MaybeProp<String>` | |
| Content | `children: Children` (built once) or `ChildrenFn` (built again, e.g. while open) | |
| Extra classes on the root | `#[prop(optional, into)] class: MaybeProp<String>`, for layout only (margins, grid place), never to restyle | |

- Generic values: `T: Copy + PartialEq + Send + Sync + 'static` for a choice;
  `T: Clone + PartialEq + ToString + FromStr + Send + Sync + 'static` for a select.
- `Callback` belongs to the owner that made it; an action that must outlive its component (an
  undo after the row is gone) is an `Arc<dyn Fn() + Send + Sync>` (as `ToastAction`).
- Every widget renders on the host (the markup tests) and touches the document, timers, history
  and storage only in a browser: `aba_ui::util::{in_browser, after, root_element}` (crate-private
  helpers; a worker needing more writes them in its own files).
- A breaking change of a 0.3 API is allowed in 0.4.0; each one is a line in the worker's
  `changelog.d/<worker>.md` (section 11).

## 3. Names and files

- Components are nouns in PascalCase (`Button`, `ConfirmInline`, `ThemePicker`); props and
  functions snake_case; texts that are an accessible name end in `_label`; events start `on_`.
- One file per group of widgets, named by the group (`widgets/chips.rs`), with a module doc that
  says what it holds and names its section of the markup contract. A worker declares a new file in
  its own `mod.rs` (`widgets/mod.rs`, `flows/mod.rs`, `theme.rs`) and puts its crate-root names in
  its own `src/api/<area>.rs`.
- Icons are named by what is drawn, never by an app's use. A new icon goes into
  `aba_core::icon` (W1's file) only through the integrator in this wave.
- CSS classes are kebab-case: a block (`.chips`), its parts (`.chip`, `.chip-remove`), a variant
  as a second class (`.btn.primary`, `.notice.warn`, `.toast.error`). A state is an ARIA or
  native attribute (`[aria-pressed="true"]`, `[aria-current="page"]`, `[aria-invalid="true"]`,
  `[open]`, `:checked`, `:disabled`), not a class; where no attribute exists, a class of the
  block (`.armed`, `.on`).

## 4. Texts and the language

- `aba_core::Lang` is German (the default, as aba-kit always was) or English. aba-kit re-exports
  it as `Lang` and as `Language` (the name of 0.3); aba-ui as `Lang`.
- An app provides its language once: `provide_lang(Lang::English)` or a signal
  (`provide_lang(lang_signal)`); `AppFrame` does it. Without a provider a widget speaks German.
- Every text a widget writes itself has a built-in German and English version in
  `crates/aba-core/src/texts/<area>.rs`, declared with `strings!`:
  `key: "English", "Deutsch";`. Keys are snake_case; a placeholder is `{name}` (`fill`); a count
  is two keys `x_one` and `x_other` (`plural`). The table's test (`check_entries`) refuses a key
  twice, an empty text and placeholders that differ between the languages.
- In a widget: `let close = text_or(close_label, |t| t.existing.close);` then
  `aria-label=move || close.get()`. Reactive: the text follows a language switch. Never a German
  or English literal for a person in widget code: it is a key.
- A maud twin reads the same key: `aba_core::texts(lang).existing.close`, with the `Lang` the
  page is rendered in (a parameter of the twin).
- An app's own texts use the same macro: `aba_ui::strings!` (or `aba_kit::strings!`, the same
  macro) and test with `aba_ui::check_entries`.
- Content in another language than the page carries its `lang` attribute.

## 5. Accessibility (every widget)

- Keyboard: everything a pointer does, a keyboard does. Native elements first (`button`, `a`,
  `input`, `select`, `details`, `dialog`, `fieldset`); the Tab order is the DOM order; no positive
  `tabindex`. A composite widget (tabs, a radio-like row of buttons) has one Tab stop and moves
  with the arrow keys, Home and End (roving `tabindex`). Escape closes what it opened and gives
  the focus back to the control that opened it.
- Names: every control has an accessible name: its visible label (`<label for>`, `aria-labelledby`)
  or, for an icon-only control, `aria-label` plus the same `title` as a tooltip. Icons are
  decorative (`aria-hidden="true" focusable="false"`).
- Roles: the native role first; ARIA roles only for a pattern: `tablist`/`tab`/`tabpanel`,
  `switch`, `group` with a name, `region` with a name, `status`, `alert`, `img` with a name.
- States are attributes a screen reader reads (`aria-pressed`, `aria-selected`, `aria-expanded`,
  `aria-current`, `aria-invalid`, `aria-required`, `aria-busy`, `disabled`, `checked`), and the
  stylesheet styles those attributes, so look and announcement cannot differ.
- Live regions: a status that appears is `role="status"` (polite), an error that appears
  `role="alert"`; a region that stays in the page and changes its text is better than one that
  is inserted with its text.
- Focus: always visible (`:focus-visible`, the `--focus` token, 3 px); after a dialog or a
  confirm-in-place closes the focus returns to its trigger; a control that goes away while it
  has the focus hands it to its neighbour; after a navigation the focus goes to the new page's
  `main` (AppFrame).
- Size: a control is at least 44 by 44 px to tap.
- Motion: every animation and transition stops under `prefers-reduced-motion: reduce`.
- Colour: never colour alone (an icon, a word or a shape too). Widgets use tokens only (no
  literal colour), so W5's contrast test covers them. A control drawn by background colour only
  (a switch track, a chip's checked state, a progress fill, a swatch) gets an
  `@media (forced-colors: active)` rule in its owner's partial; W5 checks them all.

## 6. The CSP rule

The apps' CSP is `aba_kit::http::CONTENT_SECURITY_POLICY` (`default-src 'self'; script-src 'self'
'wasm-unsafe-eval'; style-src 'self'; img-src 'self' data:; ...`). So:

- no `style` attribute, no `<style>` element, no inline `<script>`, no `on*` attribute, no
  `javascript:` URL, nothing from another origin;
- dynamic geometry only through Leptos `style:` properties (CSSOM, which `style-src 'self'`
  allows) or classes; a maud twin uses classes only (or a native element's own attribute:
  `<progress value>`, `<meter value>`);
- images are same-origin or `data:` URLs: a preview of a picked file is a data URL
  (FileReader), never `blob:`;
- a script a static page needs is an external file (`/aba/aba-boot.js`).

Checked by `aba_contract::assert_csp_clean` in every markup test and by the browser harness, which
fails a test on any CSP violation of the page.

## 7. CSS

- `assets/aba-theme.css` is GENERATED: `cargo xtask css` puts the partials of `assets/theme/`
  together in file-name order (and, once W5's token table generates it, writes
  `00-tokens.css`). Never edit `aba-theme.css` by hand; `crates/xtask/tests/committed.rs` fails
  when it differs from its partials. It stays served at `/aba/aba-theme.css` and every 0.3 class
  keeps working.

  | Partial | Owner | Holds |
  |---|---|---|
  | `00-tokens.css` | W5 | the tokens (generated from `aba_core::tokens` once W5 builds the table) |
  | `10-base.css` | foundation, frozen | box sizing, body, headings, links, focus ring, `.sr-only`, `.muted`, `.icon` |
  | `20-shell.css` | W1 | skip link, shell, main, page, navigation |
  | `30-blocks.css` | W2 | `.card`, `.page-head`, `.eyebrow`, `.btn*`, `.btn-row`, `.icon-btn`, `.badges`/`.badge`, `.note`, `.kv`, `.empty` |
  | `35-forms.css` | W1 | `.input`, `select`, `textarea.input`, `label.field`, `.field-group`, `fieldset`, `legend`, `.hint`, `.error-box` |
  | `40-existing.css` | W1 | the widgets of 0.3 |
  | `50-widgets.css` | W2 | the new widgets |
  | `60-flows.css` | W3 | the flows |
  | `70-themes.css` | W5 | theme picker and swatches, palette rules, cross-cutting forced-colors rules |
  | `80-maud.css` | W4 | rules only a server-rendered page needs (flash toast, one-button form) |

- A later partial wins at equal specificity: a worker changes a rule of another owner only by
  asking the integrator (say it in the final report), never by overriding it in its own partial.
- Every partial starts with `/* Owner: ... */`; nothing from another origin (`url(`, `@import`,
  `@font-face`, `//`); no `!important` (the one in `[hidden]` stays).
- Colours only as tokens (`var(--primary)`); a widget never selects `[data-theme]` or
  `[data-palette]` (W5 alone does). New rules prefer logical properties (`margin-inline`,
  `padding-block`, `inset-inline-end`). Mobile first; the breakpoints are 360, 700 and 900 px.
- Every class a widget renders has a rule (`aba_contract::assert_styled` in its markup test),
  every rule a widget's selector starts with its block class.
- After a change to a partial: `cargo xtask css`, then the tests (aba-kit compiles the bundle in).

## 8. The markup contract

docs/markup-contract.md and the fixtures in `tests/contract/<area>/*.html`. A Leptos widget and its
maud twin render the same elements, classes, ARIA and data attributes for the same input; both
are compared with the same fixture by `aba_contract::assert_fixture` (normalised: attribute order,
class order, whitespace between tags and Leptos' markers do not count; `{{name}}` stands for a
generated id, `{{*}}` for an icon's drawing). Whitespace between elements is never significant in
our widgets (use `gap`, not a space). The fixture folder's owner keeps its fixtures; a changed
fixture is listed in that worker's final report so the twin follows.

## 9. Tests: what "done" means for a widget

1. Host markup test (`crates/aba-ui/tests/<file>.rs`, Leptos `ssr` on the host): every state
   against its fixture, `assert_csp_clean`, `assert_styled`, and `assert_every_fixture_tested`
   for the folder.
2. Unit tests for every pure rule (a step, a parser, a stack rule) next to the code.
3. A gallery page (`crates/aba-gallery/src/pages/<area>.rs`): every state of the widget in a
   `state("<name>", view)` section, in both languages through the gallery's switch.
4. Browser tests (`crates/aba-browser-tests/tests/<worker>.rs`): `check_page` for each page (320,
   390 and 1280 px, light and dark: no console error, no CSP violation, no horizontal overflow, a
   screenshot each), then the behaviour: keyboard paths, focus after each step, names and roles
   in the accessibility tree, timers, the history layer.
5. Its texts in its table with `check_entries` passing, and its classes in its partial.

## 10. Browser tests

The harness (`aba_browser_tests`): `Session::new()` starts a headless Chrome (scratch profile,
no window, killed when the session drops) and the test server (gallery `dist`, `/aba/`, `/maud`,
behind aba-kit's `security_headers` and `reject_cross_site_writes`) on 127.0.0.1 with a free port.
At most `ABA_BROWSERS` (default 2) Chromes per test binary run at once.

| Helper | Does |
|---|---|
| `open(path, view)` / `open_page(path, view)` / `open_raw(path)` | a gallery page (waits for `data-gallery-ready`, checks the build is this checkout's), any page with the view's query, a path as it is |
| `View::phone()`, `small_phone()`, `desktop()`, `.dark()`, `.light()`, `.system()`, `.palette("ember")`, `.lang("en")`, `View::all()` | width 320/390/1280, scheme, palette, language |
| `check_page(path)` | every view of `View::all()`: clean, no overflow, a screenshot |
| `click`, `focus`, `press("Shift+Tab")`, `type_text`, `drag(sel, dx, dy)` | input as a person makes it (CDP Input) |
| `focused()`, `text`, `attr`, `count`, `exists`, `outer_html`, `eval`, `wait_for`, `wait_until`, `sleep_ms` | reading the page |
| `ax_tree()`, `ax_of(sel)`, `assert_ax(role, name)` | the accessibility tree as Chrome computes it |
| `problems()`, `assert_clean()`, `assert_no_overflow()` | console errors, exceptions and CSP violations since the page opened; `scrollWidth > clientWidth` with the elements that stick out |
| `forced_colors(on)`, `reduced_motion(on)`, `cookies()`, `reload()` | emulation and state |
| `screenshot(name)` | `<target>/aba-screens/<checkout>/<test>/<name>.png` |

Screenshots are for looking at, not compared: pixel baselines differ between Windows and Linux
fonts and would not be stable on one platform either (font hinting, GPU); none is committed.

The gallery's `dist` (`crates/aba-gallery/dist`, git-ignored) is built by the harness with
`trunk build` when it is missing or older than its sources (aba-ui, aba-core, the gallery); the
build waits for the shared target folder's lock like any build. CI builds it in a step of its own
and sets `ABA_GALLERY_DIST`.

## 11. Dependencies and the changelog

- Every dependency a worker needs is in the manifests already: aba-ui has `pulldown-cmark`
  (Markdown, raw HTML shown as text), `wasm-bindgen-futures`, `js-sys` and a broad `web-sys`
  feature list (File, FileReader, Url, Navigator, MediaQueryList, HtmlDocument for cookies, ...).
  A worker does not edit a `Cargo.toml`; a missing web-sys feature goes into its final report
  and is added by the integrator (work around it with `js_sys::Reflect` meanwhile).
- No leptos-use: the hooks the widgets need (media queries, online state, window events, storage,
  cookies) are a few lines of web-sys each (`leptos::prelude::window_event_listener` exists), and
  its tree is large for that.
- Each worker writes its user-facing changes, above all every breaking change of a 0.3 API, into
  `changelog.d/<worker>.md`; the integrator folds them into CHANGELOG.md and the README.

## 12. Files of the 0.4.0 wave

| Owner | Files |
|---|---|
| foundation (frozen; changes through the integrator) | `Cargo.toml`, `crates/*/Cargo.toml`, `rust-toolchain.toml`, `.cargo/config.toml`, `.github/workflows/ci.yml`, `crates/aba-core/src/{lib.rs,lang.rs,texts/mod.rs}`, `crates/aba-ui/src/{lib.rs,lang.rs,api/mod.rs}`, `crates/aba-contract/**`, `crates/xtask/**`, `crates/aba-gallery/{Trunk.toml,index.html,boot.js,style/gallery.css,src/main.rs,src/app.rs,src/pages/mod.rs}`, `crates/aba-browser-tests/{src/lib.rs,src/server.rs,src/bin/**,tests/smoke.rs}`, `assets/theme/10-base.css`, `assets/aba-theme.css` (generated), `src/{lib.rs,language.rs,http.rs,identity.rs,sqlite.rs,time.rs,telemetry.rs}`, `docs/conventions.md`, `docs/markup-contract.md`, `CHANGELOG.md`, `README.md` |
| W1 existing widgets | `crates/aba-ui/src/{choice,feedback,form,icon,layer,search,sheet,shell,stepper,toast,util}.rs`, `crates/aba-ui/src/api/existing.rs`, `crates/aba-ui/tests/markup.rs`, `crates/aba-core/src/icon.rs`, `crates/aba-core/src/texts/existing.rs`, `assets/theme/{20-shell,35-forms,40-existing}.css`, `tests/contract/existing/*`, `crates/aba-gallery/src/pages/existing.rs`, `crates/aba-browser-tests/tests/w1_existing.rs`, `changelog.d/w1-existing.md` |
| W2 new widgets | `crates/aba-ui/src/widgets/**`, `crates/aba-ui/src/api/widgets.rs`, `crates/aba-ui/tests/contract_widgets.rs`, `crates/aba-core/src/texts/widgets.rs`, `assets/theme/{30-blocks,50-widgets}.css`, `tests/contract/widgets/*`, `crates/aba-gallery/src/pages/widgets.rs`, `crates/aba-browser-tests/tests/w2_widgets.rs`, `changelog.d/w2-widgets.md` |
| W3 flows | `crates/aba-ui/src/flows/**`, `crates/aba-ui/src/api/flows.rs`, `crates/aba-ui/tests/contract_flows.rs`, `crates/aba-core/src/texts/flows.rs`, `assets/theme/60-flows.css`, `tests/contract/flows/*`, `crates/aba-gallery/src/pages/flows.rs`, `crates/aba-browser-tests/tests/w3_flows.rs`, `changelog.d/w3-flows.md` |
| W4 maud twins | `src/ui/**`, `tests/contract_maud.rs`, `crates/aba-core/src/texts/maud.rs`, `assets/theme/80-maud.css`, `tests/contract/maud/*`, `crates/aba-browser-tests/src/maud_pages.rs`, `crates/aba-browser-tests/tests/w4_maud.rs`, `changelog.d/w4-maud.md` |
| W5 themes | `crates/aba-core/src/{theme,tokens,contrast}.rs`, `crates/aba-core/src/texts/themes.rs`, `crates/aba-ui/src/theme.rs`, `crates/aba-ui/src/theme/**`, `crates/aba-ui/src/api/themes.rs`, `crates/aba-ui/tests/contract_themes.rs`, `src/theme.rs`, `assets/aba-boot.js`, `assets/theme/{00-tokens,70-themes}.css`, `tests/contract/themes/*`, `crates/aba-gallery/src/pages/themes.rs`, `crates/aba-browser-tests/tests/w5_themes.rs`, `docs/themes.md`, `changelog.d/w5-themes.md` |

Cross-worker rules:
- A worker never waits for another worker's widget: when a flow needs a button or a notice, it
  writes the contract's markup itself (the same classes); the integrator may switch it to the
  widget later.
- Names the other workers' code calls stay stable: W1 keeps `Spinner`, `ErrorBox`, `Sheet`,
  `ConfirmSheet`, `Segmented`, `Toasts::new()`, `ToastArea`, `Shell`, `Page`, `NavLink::new`,
  `icon()`, `uid()`, `Bind`, `bind()` callable as in 0.3 (new props optional), and the keys
  `skip_to_content` and `main_navigation` in its texts table (aba-kit's language test compares
  them with the maud shell). W5 keeps `aba_core::theme::{Scheme, Palette}` with `ALL`, `as_str`,
  `name`, `parse` (the gallery's switches use them) and `aba_kit::theme::{router, CSS, CSS_PATH,
  Shell, NavLink}` callable as in 0.3.
