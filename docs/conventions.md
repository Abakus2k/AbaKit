# AbaKit conventions (0.4.0 to 0.10.0)

The rule book for every widget, flow and maud twin in AbaKit. Goal: every
widget and repeating workflow the apps need lives here, modular and tested; apps own no widget
of their own, so a UI bug fixed here is fixed in every app. docs/markup-contract.md fixes the
markup; docs/themes.md the theme system; docs/adopt-v0.4.md how an app moves onto the kit.

## 1. Crates and who owns what

| Crate | Builds for | Holds |
|---|---|---|
| `aba-kit` (repo root) | host | server side: identity, http (CSP, CSRF guard), theme (stylesheet, boot script, maud `Shell`), `ui` (maud twins), sqlite, time |
| `crates/aba-core` | host and wasm32 | data both sides share, no dependencies without features: `Lang` and `strings!`, the built-in texts (`texts`), the icon drawings (`Icon`), palettes and schemes (`theme`), the token table (`tokens`), `contrast`; the feature `markdown` adds `markdown` and pulldown-cmark (pure Rust), which aba-kit and aba-ui turn on |
| `crates/aba-ui` | wasm32 (tests on the host with `ssr`) | the Leptos widgets and flows, the language context |
| `crates/aba-gallery` | wasm32 (trunk) | every widget and flow in every state |
| `crates/aba-browser-tests` | host | the test server and the headless-Chrome harness, the maud gallery pages |
| `crates/aba-contract` | host (tests only) | the HTML normaliser and the fixture compare |
| `crates/xtask` | host | `cargo xtask css`, `cargo xtask browser-tests` |

Section 12 maps each area (the widgets of 0.3, the new widgets, the flows, the maud twins, the
themes) to its files. A change to one widget touches the files of its area: its code, its texts,
its partial, its fixtures, its gallery page and its browser tests.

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
  and storage only in a browser, through the crate-private helpers of `aba_ui::util`
  (`in_browser`, `after`, `after_cancellable`, `now_ms`, `root_element`, `document_of_page`,
  `element_by_id`, `focus_id`, `active_element`) and the public `roving_target` (the arrow-key
  rule of a composite widget).
- A breaking change of a released API is a **Breaking:** line in CHANGELOG.md under the coming
  version (section 11).

## 3. Names and files

- Components are nouns in PascalCase (`Button`, `ConfirmInline`, `ThemePicker`); props and
  functions snake_case; texts that are an accessible name end in `_label`; events start `on_`.
- One file per group of widgets, named by the group (`widgets/chips.rs`), with a module doc that
  says what it holds and names its section of the markup contract. A new file is declared in its
  area's `mod.rs` (`widgets/mod.rs`, `flows/mod.rs`, `theme.rs`) and its crate-root names go into
  the area's `src/api/<area>.rs` (lib.rs re-exports each with a glob, so a name two areas export
  is a compile error).
- Icons are named by what is drawn, never by an app's use. A new icon goes into
  `aba_core::icon`, so aba-ui and the maud twins draw the same.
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
  `main` (AppFrame). Below 900 px a focused control is never hidden under the fixed tab bar
  (WCAG 2.4.11): the document's `scroll-padding-bottom` keeps the bar's height free (0.5.2;
  a text area is scrolled until its caret's line is above the bar). Something else an app fixes
  over the bottom of the window needs the same room. The kit's own sticky discard bar gets it:
  while a `.discard-bar` is in the page the padding adds its height (`--discard-h`, which aba-ui's
  `DiscardBar` writes on `<html>`; 64 px without it), at every width.
- Keyboard shortcuts on one character (a letter, a digit, `?`, Space: `KeyboardShortcuts`) can be
  pressed by accident with speech input (WCAG 2.1.4): an app with such keys offers a setting that
  switches them off and passes it to `KeyboardShortcuts` as `enabled` (or to
  `flows::keys::listen`).
- Size: a control is at least 44 by 44 px to tap.
- Motion: every animation and transition stops under `prefers-reduced-motion: reduce`.
- Colour: never colour alone (an icon, a word or a shape too). Widgets use tokens only (no
  literal colour), so the contrast test of the token table covers them; the edge of a control
  (field, select, button, segmented control, switch track, chip, radio card) is
  `--control-border` (at least 3:1 on `--bg` and `--surface`; on a tinted notice only a text
  button, which its label identifies, docs/themes.md), a divider or a card's edge `--border`. A
  control drawn by background colour only (a switch track, a chip's checked state, a progress
  fill, a swatch) gets
  an `@media (forced-colors: active)` rule in its partial (`70-themes.css` holds the ones that
  cut across areas); aba-kit's theme test lists them.
- Nothing moves as data comes in (0.12.0): what changes while somebody looks keeps the room of the
  widest it can hold, from the start. A number has `widest`, words have `widest_of` (one name on
  every widget: the whole list, in the language shown), a unit `widest_unit`, a table column
  `width_chars`. A widget builds it with a hidden text per word (`aria-hidden`, `visibility:
  hidden`) in the same grid place as the shown one, so the browser measures the real words and the
  maud twin does the same without a script; never with a `style`. A test watches the neighbours, and
  has a control that moves without the prop.
- A rehearsal of an action that matters (a dry run: the same steps, and nothing happens) wears
  `ButtonKind::Practice` on its buttons and the class `practice-area` on the bar or panel around them
  (0.11.0): stripes and a dashed edge, never the danger colour, so neither is taken for the other in
  sunlight or without colour. The app's own words say it too ("Practice: ..."). Nothing else takes
  this look.
- A new way to open or close a modal `<dialog>` in aba-ui tells the layer over everything
  (`over::modal_opened`, `over::modal_closed`, 0.12.0), or a notice with `over` stays behind it. A dialog
  that does not report itself also stops the keys that pass a sheet (0.13.0: `hold_key_over_sheets`,
  `Shortcut::over_sheets`), as an app's own does.
- A new control in a sheet that uses a letter, a digit from 1 to 9 or a function key takes it with
  `prevent_default` and is named in `flows::keys::passes_sheets`, the one function that says which keys pass a
  sheet (0.13.0).
- A lamp, a row's second line or a cell whose text changes keeps its room (0.13.0): `meta_lines`, `lines`, and a
  `bare` lamp on a line of its own. A screen has one head, `PageHead`, with the room of what comes later, and an
  action that cannot be used yet is there and disabled, never missing.
- A new widget that can be pressed, or that is a part of a page of its own, gets its line in the tables of
  `aba_core::uilog` (`ZONES`, `BLOCKS`, `KINDS`), which the script of server pages copies (0.13.0). One that waits
  or shows an error tells the usage log its kind through `uilog::told`, never its words. A name (`ui`) comes from
  `ui_name!` only. See [ui-log.md](ui-log.md).
- A maud twin that counts its ids (`ui::uid`) uses a prefix that `assets/aba-live.js` knows (`KIT_ID`; a host test
  compares them, 0.13.0), or every refresh of a live part draws it again.

### Tips: `title`, `Tooltip`, `FactList` and a row's tone (0.8.0)

- A tip only adds. What a person must know to use the page is in its text, a label or `aria-label`;
  a pointer-only hint is never the only place for it. (Colour alone is never a sign either: a tone
  comes with an icon, a badge or a word.)
- `title` (the browser's own tooltip) is for a short name of what a control or a badge already
  says in its text, a pointer shows it after a delay, and a touch screen and most keyboards do not
  show it at all: an icon-only control keeps `aria-label` plus the same `title` (above), a `Badge`
  may carry one. Nothing else goes into a `title`.
- `Tooltip` is for a short extra on text, an icon or a control (what a score means, the facts of
  a card): it shows on hover (after 150 ms), on keyboard focus and on a tap, and a screen reader
  hears it (`aria-describedby`). The tip holds text, badges or a `FactList`, nothing a person has
  to click. Give a trigger that is no control `focusable` so the keyboard reaches it. Keep tips
  short; an answer that needs a paragraph is a `Disclosure` or a sheet. The maud twin shows the
  tip by CSS alone and does not slide it into the viewport: keep its trigger away from the
  screen's edge, and set the anchor in a block (`div`), not in a `p`, when the tip holds a list (an
  HTML parser ends a `p` at a `ul`).
- `FactList` is a row of short facts (time, count, level), each with an icon and a label for the
  screen reader; it stands in a card, beside a title or inside a `Tooltip`. A tone (ok, warn,
  danger, info) colours the fact; the icon or the text still says what it is.
- A `Row` with a `tone` is for a row that carries a status of its own (a day that went well, a
  line that needs a look): the tint and the bar are the look, a `Badge` or an icon in the row is
  the sign. A current row keeps its own edge.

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

- `assets/aba-theme.css` is GENERATED: `cargo xtask css` writes `00-tokens.css` from the token
  table (`aba_core::tokens`) and then puts the partials of `assets/theme/` together in file-name
  order. Never edit `aba-theme.css` or `00-tokens.css` by hand;
  `crates/xtask/tests/committed.rs` fails when either differs from what the generator writes. It
  stays served at `/aba/aba-theme.css` and every 0.3 class keeps working.

  | Partial | Area | Holds |
  |---|---|---|
  | `00-tokens.css` | themes (generated) | the tokens of every palette times scheme |
  | `10-base.css` | base | box sizing, body, headings, links, focus ring, `.sr-only`, `.muted`, `.icon` |
  | `20-shell.css` | widgets of 0.3 | skip link, shell, main, page, navigation with sections |
  | `21-one-screen.css` | flows | the page one screen high that keeps the bar: `.shell.one-screen` (0.13.0) |
  | `30-blocks.css` | new widgets | `.card`, `.page-head`, `.eyebrow`, `.btn*`, `.btn-row`, `.icon-btn`, `.badges`/`.badge`, `.note`, `.kv`, `.empty` |
  | `31-page-head.css` | new widgets | the head of a screen: `.page-head.with-line`, `.page-head-back`, `.page-head-line`, `.page-head-actions` (0.13.0) |
  | `35-forms.css` | widgets of 0.3 | `.input`, `select`, `textarea.input`, `label.field`, `.field-group`, `.fields`, `fieldset`, `legend`, `.hint`, `.input-unit`, `.error-box` |
  | `40-existing.css` | widgets of 0.3 | the widgets of 0.3 |
  | `50-widgets.css` | new widgets | progress and meter, chips, slider, radio group, stars and heart |
  | `53-menu.css` | new widgets | the action menu: `.menu`, `.menu-list`, `.menu-item`, `.menu-trigger` (0.9.0) |
  | `55-blocks.css` | new widgets | disclosure, notice, card head, rows, tiles, avatar and image, the table (split out of `50-widgets.css` in 0.5.0, rules unchanged) |
  | `57-data.css` | data widgets | stat, delta, money, filter bar, month stepper, range presets, day groups, the compact density (0.6.0) |
  | `58-charts.css` | charts | the chart family on `aba_core::chart` (0.6.0, docs/charts.md) |
  | `59-live.css` | live displays | readout, status strip, ground track, bearing pointer, gauge, status lights, timeline, held buttons, pictures, and the parts the live displays share (0.10.0) |
  | `59-sideview.css` | live displays | the side view of a thing drawn to scale (0.11.0) |
  | `59-tools.css` | tools around live values | the chart cursor, scrubber, sensors, sounds, screen, log, check list, QR code, and the high legibility mode `.legible` (0.10.0) |
  | `59-yes-no.css` | live displays | the light for an answer and the big size of both lights, with their high legibility and forced-colours rules; after `59-tools.css`, whose legible rules it outweighs (0.12.0) |
  | `60-flows.css` | flows | the flows |
  | `61-over.css` | new widgets | the layer over everything and the notices in it (0.12.0) |
  | `65-markdown.css` | flows | the Markdown block `.md` (split out of `60-flows.css` in 0.5.0, rules unchanged) |
  | `70-themes.css` | themes | theme picker and swatches, the theme preview, cross-cutting forced-colors rules |
  | `80-maud.css` | maud twins | rules only a server-rendered page needs (flash toast, one-button form, the parts that refresh in place) |

- A rule lives in the partial of its widget's area. A later partial wins at equal specificity, so
  a rule is changed where it is, never overridden from a later partial.
- Every partial starts with `/* Owner: ... */`; nothing from another origin (`url(`, `@import`,
  `@font-face`, `//`); no `!important` (the one in `[hidden]` stays).
- Colours only as tokens (`var(--primary)`); a widget never selects `[data-theme]` or
  `[data-palette]` (only the generated token rules and `70-themes.css` do). New rules prefer
  logical properties (`margin-inline`, `padding-block`, `inset-inline-end`). Mobile first; the
  breakpoints are 360, 700 and 900 px.
- A piece that can hold text that wraps (a chip, a badge, a button, a tag a person writes) never
  takes `border-radius: 999px`: the round ends cut into the words of a second line. It takes
  `var(--pill-radius)` (half the one-line height, 0.9.0): one line still looks like a pill and
  wrapped text becomes a rounded box. A piece that never holds text (a track, a dot, a switch
  thumb, a bar) keeps its full round ends, and a square target that is meant to be a circle (the
  icon-only chip, the toast action) says `max(var(--pill-radius), 22px)`. The test
  `no_rule_that_can_hold_wrapping_text_has_a_999px_radius` in `src/theme.rs` fails on a new rule
  with the literal; a rule that never holds text is named in its `NEVER_TEXT` list.
- Every class a widget renders has a rule (`aba_contract::assert_styled` in its markup test),
  every rule a widget's selector starts with its block class.
- After a change to a partial: `cargo xtask css`, then the tests (aba-kit compiles the bundle in).

## 8. The markup contract

docs/markup-contract.md and the fixtures in `tests/contract/<area>/*.html`. A Leptos widget and its
maud twin render the same elements, classes, ARIA and data attributes for the same input; both
are compared with the same fixture by `aba_contract::assert_fixture` (normalised: attribute order,
class order, whitespace between tags and Leptos' markers do not count; `{{name}}` stands for a
generated id, `{{*}}` for an icon's drawing). Whitespace between elements is never significant in
our widgets (use `gap`, not a space). A changed fixture changes both twins in the same commit:
the Leptos widget and the maud twin are compared with it.

## 9. Tests: what "done" means for a widget

1. Host markup test (`crates/aba-ui/tests/<file>.rs`, Leptos `ssr` on the host): every state
   against its fixture, `assert_csp_clean`, `assert_styled`, and `assert_every_fixture_tested`
   for the folder.
2. Unit tests for every pure rule (a step, a parser, a stack rule) next to the code.
3. A gallery page (`crates/aba-gallery/src/pages/<area>.rs`): every state of the widget in a
   `state("<name>", view)` section, in both languages through the gallery's switch.
4. Browser tests (`crates/aba-browser-tests/tests/<area>.rs`, as `w2_widgets.rs`): `check_page` for each page (320,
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
| `open(path, view)` / `open_page(path, view)` / `open_raw(path)` / `open_url(url, view)` | a gallery page (waits for `data-gallery-ready`, checks the build is this checkout's), any page with the view's query, a path as it is, any address as it is in the view's size and scheme (a deployed copy; 0.5.1) |
| `View::phone()`, `small_phone()`, `desktop()`, `View::new(360)`, `.dark()`, `.light()`, `.system()`, `.palette("ember")`, `.lang("en")`, `View::all()` | width 320/390/1280 or any, scheme, palette, language |
| `check_page(path)` | every view of `View::all()`: clean, no overflow, a screenshot |
| `click`, `focus`, `press("Shift+Tab")`, `type_text`, `drag(sel, dx, dy)` | input as a person makes it (CDP Input). `click` clicks the middle of the element only when it is the topmost element there (or something inside it, the nearest control it sits in, or the control of its label; for a form control also anything inside its own label that is not another control, 0.5.2: a switch's track covers its input; never the page, `main` or a scrolling frame around it, which means it is clipped); a covered or clipped one is scrolled to the middle of the window first, and when it is still covered the test fails naming the cover (0.5.1: a phone's fixed tab bar took clicks meant for the page) |
| `hover(selector)`, `move_mouse(x, y)`, `tap(selector)`, `touch_click(selector)`, `swipe(selector, dx, dy, ms)`, `swipe_as(.., pointer_type)`, `middle(selector)`, `add_init_script(js)` | pointer helpers (0.9.0, one place for what the 0.8.0 tests copied): a hover (note: `screenshot` clears it, so take a shot of a tip that a focus shows), the mouse to a point, a synthesized touch tap (pointer and touch events; headless Chrome sends no `click` after it, so `touch_click` sends the touch pointer events and then the click), a touch swipe by pointer events, the middle of an element in the window, a script that runs before the page's own code in every page opened after |
| `focused()`, `text`, `attr`, `count`, `exists`, `outer_html`, `eval`, `wait_for`, `wait_until`, `wait_loaded`, `sleep_ms` | reading the page; `wait_loaded(condition)` also waits until the page is parsed to the end: use it for what a new page shows (a server's answer to a form can show its first part while a later one is still parsed) |
| `posted()`, `wait_posted(rows)` | the maud gallery's "posted" state: the `name=value` rows a form sent, and the wait for exactly those on a page parsed to the end |
| `broken_words(selector)` | the words of 16 characters or less inside the matching elements that break across two lines (measure-layout.ps1's probe; a break right after a hyphen is allowed) |
| `ax_tree()`, `ax_of(sel)`, `assert_ax(role, name)` | the accessibility tree as Chrome computes it |
| `problems()`, `assert_clean()`, `assert_clean_except(&["/api/"])`, `assert_clean_except_loads(&["/api/savefile"])`, `assert_no_overflow()` | console errors, exceptions and CSP violations since the page opened (all, or all but those containing one of the texts, or all but the browser's "Failed to load resource" line of one of the paths, 0.5.2: a CSP violation or a console error that names the path still fails); `scrollWidth > clientWidth` with the elements that stick out |
| `forced_colors(on)`, `reduced_motion(on)`, `offline(on)`, `cookies()`, `reload()` | emulation and state; a page's service worker starts and answers (0.5.1), and `offline(true)` takes the page off the network. A worker that stores its shell while it installs reads each answer's body as it comes (`cache.addAll`, or `put` right after each fetch): the test server speaks HTTP/1.1, so Chrome opens at most six connections to it, and a worker that holds six unread answers stalls its own install for ever (0.5.2, found by an app's worker) |
| `screenshot(name)` | `<target>/aba-screens/<checkout>/<test>/<name>.png`; the page keeps its view (0.5.2: the whole-page capture cleared the emulated size, so later checks ran at the headless window's width) |

A test that opens many pages keeps one `Session` under 50 page loads (0.5.3: `v053.rs` opens one
browser per view). In one tab with the `aba_theme` cookie set, the 51st load never finished on
Windows (a tab keeps 50 history entries; the page's renderer stopped answering, twice at the same
count on different pages), and `goto` has no timeout of its own, so the test hung instead of
failing.

Screenshots are for looking at, not compared: pixel baselines differ between Windows and Linux
fonts and would not be stable on one platform either (font hinting, GPU); none is committed.

The gallery's `dist` (`crates/aba-gallery/dist`, git-ignored) is built by the harness with
`trunk build` when it is missing or older than its sources (aba-ui, aba-core, the gallery); the
build waits for the shared target folder's lock like any build. Since 0.11.0 the harness also
holds a lock of its own (`crates/aba-gallery/.dist-lock`), so test programs started side by side
build once and never at the same time, notes what the sources were when its build began
(`.dist-stamp`: a source saved while trunk ran is built again), and serves each program a copy
of its own under `<target>/aba-dist/` (the copies of ended runs are removed by the next one). CI
builds the gallery in a step of its own and sets `ABA_GALLERY_DIST`, which is served as it is.

An app's own build is served with `Session::app(dist)` ([testing-an-app.md](testing-an-app.md)):
`server::Precedence::Dist`, a file of `dist` before any route of the test server.

Whether an app follows the layout every app shares ([layout.md](layout.md)) is checked by
`aba_browser_tests::layout::assert_layout` (`src/layout.rs`), which reads each page with
`aba_contract::layout` and adds what only a browser knows.

## 11. Dependencies and the changelog

- aba-ui has what its widgets need: `pulldown-cmark` (Markdown, raw HTML shown as text),
  `wasm-bindgen-futures`, `js-sys` and a broad `web-sys` feature list (File, FileReader, Url,
  Navigator, MediaQueryList, HtmlDocument for cookies, ...). A type web-sys lacks a feature for
  is reached through `js_sys::Reflect` (the `open` of a `<details>`), not with a new dependency.
  A new dependency or feature is a decision of its own, checked against the apps' locks.
- No leptos-use: the hooks the widgets need (media queries, online state, window events, storage,
  cookies) are a few lines of web-sys each (`leptos::prelude::window_event_listener` exists), and
  its tree is large for that.
- Every user-facing change, above all every breaking change of a released API, is a line in
  CHANGELOG.md under the coming version (a breaking one starts with **Breaking:** and says what an
  app changes); the README follows in the same commit.

## 12. Files by area

| Area | Files |
|---|---|
| shared | `Cargo.toml`, `crates/*/Cargo.toml`, `rust-toolchain.toml`, `.cargo/config.toml`, `.github/workflows/ci.yml`, `crates/aba-core/src/{lib.rs,lang.rs,texts/mod.rs}`, `crates/aba-ui/src/{lib.rs,lang.rs,api/mod.rs}`, `crates/aba-contract/**`, `crates/xtask/**`, `crates/aba-gallery/{Trunk.toml,index.html,boot.js,style/gallery.css,src/main.rs,src/app.rs,src/pages/mod.rs}`, `crates/aba-browser-tests/{src/lib.rs,src/server.rs,src/bin/**,tests/smoke.rs}`, `assets/theme/10-base.css`, `assets/aba-theme.css` (generated), `src/{lib.rs,language.rs,http.rs,identity.rs,sqlite.rs,time.rs,telemetry.rs}`, the docs, `CHANGELOG.md`, `README.md` |
| widgets of 0.3 | `crates/aba-ui/src/{choice,feedback,form,icon,layer,search,sheet,shell,stepper,toast,util}.rs`, `crates/aba-ui/src/api/existing.rs`, `crates/aba-ui/tests/markup.rs`, `crates/aba-core/src/icon.rs`, `crates/aba-core/src/texts/existing.rs`, `assets/theme/{20-shell,35-forms,40-existing}.css`, `tests/contract/existing/*`, `crates/aba-gallery/src/pages/existing.rs`, `crates/aba-browser-tests/tests/w1_existing.rs` |
| new widgets | `crates/aba-ui/src/widgets/**`, `crates/aba-ui/src/api/widgets.rs`, `crates/aba-ui/tests/contract_widgets.rs`, `crates/aba-core/src/texts/widgets.rs`, `assets/theme/{30-blocks,50-widgets,51-tips,53-menu,55-blocks}.css`, `tests/contract/widgets/*`, `crates/aba-gallery/src/pages/widgets.rs`, `crates/aba-browser-tests/tests/w2_widgets.rs` |
| flows | `crates/aba-ui/src/flows/**`, `crates/aba-core/src/markdown.rs`, `crates/aba-ui/src/api/flows.rs`, `crates/aba-ui/tests/contract_flows.rs`, `crates/aba-core/src/texts/flows.rs`, `assets/theme/{60-flows,65-markdown}.css`, `tests/contract/flows/*`, `crates/aba-gallery/src/pages/flows.rs`, `crates/aba-browser-tests/tests/w3_flows.rs` |
| maud twins | `src/ui/**`, `tests/contract_maud.rs`, `crates/aba-core/src/texts/maud.rs`, `assets/theme/80-maud.css`, `tests/contract/maud/*`, `crates/aba-browser-tests/src/maud_pages.rs`, `crates/aba-browser-tests/tests/w4_maud.rs` |
| themes | `crates/aba-core/src/{theme,tokens,contrast}.rs`, `crates/aba-core/src/texts/themes.rs`, `crates/aba-ui/src/theme.rs`, `crates/aba-ui/src/theme/**`, `crates/aba-ui/src/api/themes.rs`, `crates/aba-ui/tests/contract_themes.rs`, `src/theme.rs`, `assets/aba-boot.js`, `assets/theme/{00-tokens,70-themes}.css`, `tests/contract/themes/*`, `crates/aba-gallery/src/pages/themes.rs`, `crates/aba-browser-tests/tests/w5_themes.rs`, `docs/themes.md` |

The browser-test files of 0.4.0 are named `w1_existing.rs` to `w5_themes.rs` (one per area). A flow uses the widgets of its own crate where they render the contract's markup
(`AppFrame` the `Shell`, `ThemeSection` the `ThemePicker`, `DeleteEverything` the `Sheet`); some
flows still write a button or a notice by hand with the same classes (they were built in
parallel with the widgets), which the contract tests keep equal to the widgets' markup.

Names other code calls stay stable within a minor version: the 0.3 names (`Spinner`, `ErrorBox`,
`Sheet`, `ConfirmSheet`, `Segmented`, `Toasts::new()`, `ToastArea`, `Shell`, `Page`,
`NavLink::new`, `icon()`, `uid()`, `Bind`, `bind()`), the text keys `skip_to_content` and
`main_navigation` (aba-kit's language test compares them with the maud shell),
`aba_core::theme::{Scheme, Palette}` with `ALL`, `as_str`, `name`, `parse`, and
`aba_kit::theme::{router, CSS, CSS_PATH, BOOT_JS, BOOT_PATH, THEME_PATH, Shell, NavLink}`. A text
key is never renamed or deleted (an app or a twin may read it); its words may change.

## 13. Parallel work

Several people (or several agents) can work on the kit at once when no two of them edit the same
file. The kit is laid out for it: every area has its own files (section 12), and a list that
every area adds to is split into one file per area and joined by the code, not by hand.

### One file per area

| Joined list | Each area's own file | How it is joined |
|---|---|---|
| the crate-root names of aba-ui | `crates/aba-ui/src/api/<area>.rs` | lib.rs `pub use api::<file>::*` |
| the maud twins | one module per area under `src/ui/` | a glob re-export per module |
| the markup contract tests | `tests/contract_widgets/<area>.rs` and the like (child modules) | the coverage test joins each module's `TESTED` |
| the maud contract tests | `tests/contract_maud/<area>.rs` | `all_tested()`: the `maud/` folder coverage and the section-6 check |
| the gallery pages | `crates/aba-gallery/src/pages/<area>.rs`: `pages(area)` | `Area::pages()` appends them |
| the maud gallery pages | `crates/aba-browser-tests/src/maud_pages/<area>.rs`: `PAGES` | `all_pages()`: index and routes |
| the browser tests | `tests/v05_<area>.rs` | a test binary each; CI runs them all, in parts: a new file goes into one of `PARTS` in `crates/xtask/src/browser.rs` |

A change edits the files of its own area and creates new files only in its own folder. A change to
a shared file (section 12) is one commit of its own, made before the others start.

### Building in a clone

Give every clone its own target folder (`CARGO_TARGET_DIR`), with `CARGO_PROFILE_DEV_DEBUG=0` and
`CARGO_INCREMENTAL=0` (CI's settings: no debug info, no incremental state, so the folder stays
small). Registry crates still come from the shared `CARGO_HOME`. Never `cargo clean` a target
folder another build uses. A build that says "Blocking waiting for file lock" waits for another
build in the same folder.

Why not one target folder for several clones: cargo names a workspace crate's artifacts and
fingerprint by its path relative to the workspace root, so every clone shares one `aba-core`,
`aba-ui`, `aba-kit`, `aba-contract` and `xtask`, and judges freshness by file times, whichever
clone built last. A build in one clone after another clone's last edit then reuses the other
clone's crates, with its sources and its baked-in `env!("CARGO_MANIFEST_DIR")`
(`aba_contract::repo_root()` reads another clone's fixtures, `cargo xtask css` runs another
clone's xtask). Trunk also writes its wasm-bindgen output to one shared place, so two gallery
builds at once can leave a `dist` whose JS and wasm do not belong together.

Each clone runs the checks of section 9 and CI's steps (`.github/workflows/ci.yml`) on its own
changes: `rustfmt`, `cargo xtask css` (then `--check`), clippy on the host and for wasm32, the host
tests and the browser tests of its area. The whole suite runs once on the joined tree.
