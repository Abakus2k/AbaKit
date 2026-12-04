# 0.5.0 changes of the fields worker

Owner: fields (docs/conventions.md, section 13). This worker writes here what the shared files
need, which it does not edit itself; the integrator folds it in and deletes this folder.

Tasks: T47 (all), the Page class (T50, issue 6), the toasts' top offset (T55, issue 91), T56
(issue 51). Issue numbers are the lines of AbaRoot's `.claude/notes/kit-issues-2026-12-04.txt`.

## CHANGELOG.md

Lines for `## 0.5.0 (unreleased)`, grouped as the 0.4.1 section is (Layout, Behaviour and
accessibility, aba-kit (maud), Docs). A breaking change starts with **Breaking:** and says what an
app changes.

### Form fields (aba-ui and the maud `Field`)

- `TextField` takes `min` and `max` (a `Date` or `Time` field's earliest and latest value; the
  browser's picker offers nothing outside them; the app still checks), `inputmode` and
  `enterkeyhint` (a phone keyboard and its Enter key's label), `autofocus` and `label_aside`.
  The maud `Field` has the same: `min`, `max`, `inputmode`, `enterkeyhint`, `autofocus()`,
  `maxlength(n)` (the Leptos fields had it), `label_aside(markup)`.
- A commit hook: `on_change: Option<Callback<String>>` on `TextField`, `NumberField` and
  `TextArea` runs with the text when the person commits it (the native `change` event: the field
  loses the focus, Enter in a one-line field, a day picked). The `Bind` is still set on every key;
  normalise or save in the hook instead of rewriting the field while the person types.
- `autofocus` on `TextField`, `NumberField`, `TextArea`, `Select` and `Checkbox`: the attribute,
  and the focus once the control is in the page (a browser honours the attribute only when it
  loads the page, not for a control a client-side app adds later).
- An opt-in native `required` for a form that posts and is answered with a redirect (it cannot
  hand the typed values back): `native_required` on `TextField`, `NumberField`, `TextArea`,
  `Select` and `Checkbox`, `Field::native_required()` in maud. It implies `required` (the star,
  `aria-required`). `required` alone stays `aria-required` only (no validation bubble).
- `Select` takes `groups` (`Vec<OptionGroup<T>>`, `OptionGroup<T> = (String, Vec<(T, String)>)`):
  option groups after `options`, each an `<optgroup label>`; a value inside a group is never
  listed again in front. maud: `Field::select(..).group(label, options)`.
- `Select` takes `hide_label` (the label in `.sr-only`, for a row of selects under a heading that
  names them); maud `Field::hide_label()`. `Field` (the frame) takes `hide_label` too.
- `Checkbox` takes its label as children (markup: a formula with a subscript) in place of
  `label`, which became optional; maud `Field::label_markup(markup)` (any field's label).
- `label_aside`: a small control of the app's beside the label (a row editor's remove button),
  on `Field`, `TextField`, `NumberField`, `TextArea` and `Select` (`label_aside=|| view! { .. }`);
  the label and the aside share `div.field-head > label.field + div.field-aside`.
- maud `Field::file(name, label)` with `.accept(types)` and `.multiple()`: a native
  `input.input[type=file]` in the field frame (label `for`, help and error lines,
  `native_required`), for a form with `enctype="multipart/form-data"`.
- maud checkbox and switch: `required()` now writes `aria-required="true"` and `error(..)`
  `aria-invalid="true"` on the input, as aba-ui's `Checkbox` always did (before, the maud twin
  wrote neither).

### Page, toasts

- `Page` takes `class` (`<Page class="recipes">`: `div.page.recipes`), for one screen's own
  styles.
- The toasts at the top (`ToastPlace::Top`, and the new maud `toasts_top(&[Toast])`,
  `div.toasts.top`) start below an app's own sticky header: the app sets the header's height as
  `--toasts-top` on `:root` (for example `--toasts-top: 56px;` in its stylesheet). The theme reads
  it with a fallback of 0 and never declares it, so the app's value wins wherever it is set.

### aba-kit (maud): the person's look on every page

- `theme::with_look` (middleware: `.layer(middleware::from_fn_with_state(LOOK,
  theme::with_look))`) knows the person's look for the whole request (the `aba_theme` cookie over
  the app's default `LOOK`); `theme::current_look()` reads it (`None` outside the layer) and
  `Shell::page_current(language, title, path, content)` writes it, as `page_themed` does. So a
  page built where no request is at hand (an error or a refusal in `IntoResponse`, an extractor's
  rejection, the router's fallback) shows the person's theme too. Outside the layer
  `page_current` is `page_in` (the boot script applies the theme in the browser). Pure Rust, no
  tokio needed: it builds with `default-features = false`. `Shell::page`, `page_in`,
  `page_themed` and `ThemeCookie` are unchanged. The example `hello` uses it (its 404 and its
  database-error page are built in `IntoResponse`).

### Layout (aba-theme.css)

- In a stack of fields (`.fields`, a settings section, a sheet's body) a field's help line no
  longer keeps its own bottom margin: the next field starts 12 px below the field's last line
  (control, help line or error line), as below a field without lines; before, a help line put
  it 24 px down. An error line follows the help line at the group's 4 px.
- New rules: `label.field.sr-only`, `.field-head`, `.field-aside` (35-forms.css), the file input
  and its `::file-selector-button` (`.input[type="file"]`), and `--toasts-top` in the two
  `.toasts.top` rules (40-existing.css).

## README.md

- Section of the maud twins (`ui`): the field rows list gains `Field::file`, `maxlength`,
  `autofocus`, `min`/`max`, `inputmode`/`enterkeyhint`, `group`, `hide_label`, `label_markup`,
  `label_aside`, `native_required` (one line each, as in the CHANGELOG above); the toast line
  gains `toasts_top`.
- Section of the theme: a paragraph "Every page in the person's look":

      const LOOK: Look = Look::palette(Palette::Aba);
      let app = Router::new()
          .route(..)
          .layer(middleware::from_fn_with_state(LOOK, theme::with_look));
      // in a handler or in IntoResponse:
      SHELL.page_current(LANG, "Title", "/path", html! { .. })

  `current_look()` answers while the request's own future runs: not in a task the handler
  spawns, nor in a `Db` closure (a blocking thread).
- The aba-ui fields' prop list: `min`, `max`, `inputmode`, `enterkeyhint`, `autofocus`,
  `native_required`, `on_change`, `label_aside`, `Select`'s `groups` and `hide_label`,
  `Checkbox` children, `Page`'s `class`, and the `--toasts-top` token (theme section: "Tokens an
  app sets").

## docs/markup-contract.md

Section 1 (the widgets of 0.3), new rows or notes:

| Widget | Fixture | Notes |
|---|---|---|
| TextField (day limits) | `existing/field-date-range` | `min` and `max` on a `type=date` (or `time`) input |
| TextField (keyboard) | `existing/field-text-keyboard` | `maxlength`, `inputmode`, `enterkeyhint`, `autofocus` (the Leptos field also moves the focus there once mounted) |
| TextField (native required) | `existing/field-text-native-required` | `native_required`: the native `required` next to `aria-required` and the star |
| Select (groups) | `existing/field-select-groups` | `optgroup[label]` after the plain options; the chosen option is marked in its group |
| Select (hidden label) | `existing/field-select-hidden-label` | `label.field.sr-only` |
| Checkbox (label markup) | `existing/field-checkbox-label-view` | the children in the label's `span` in place of the text; `required` with the native check, an error |
| Field (label aside) | `existing/field-label-aside` | `div.field-head > label.field + div.field-aside > (the app's control)` before the control |
| Page | `existing/page-class` | `div.page` plus the app's class (Leptos only: the maud shell writes its page frame) |

Also change the TextField row's "(never the native `required`)" to "(the native `required` only
with `native_required`)".

Section 5 (maud-only markup), new rows:

| Piece | Fixture | Notes |
|---|---|---|
| File field | `maud/field-file` | `Field::file`: `input.input[type=file][accept]` in the field frame (label `for`, help, error, `required` with `native_required`) |
| Flash toast at the top | `maud/toast-flash-top` | `toasts_top`: `div.toasts.top`, the same toasts; below an app's own header with `--toasts-top` |

Section 6 (which fixture each maud twin matches): the field rows' line gains
`existing/field-date-range`, `existing/field-text-keyboard`, `existing/field-text-native-required`,
`existing/field-select-groups`, `existing/field-select-hidden-label`,
`existing/field-checkbox-label-view`, `existing/field-label-aside`, `maud/field-file`; the toast
line gains `maud/toast-flash-top`. (All of them are compared in `tests/contract_maud/fields.rs`,
whose `TESTED` lists them, so the section-6 check passes once they are added.)

## docs/adopt-v0.4.md

- Section 3 (a maud app), item 1: with 0.5.0 the pattern is `.layer(middleware::from_fn_with_state(
  LOOK, theme::with_look))` on the router and `SHELL.page_current(LANG, "Title", "/path",
  html! { .. })` in every handler and in `IntoResponse` (`ThemeCookie` and `page_themed` still
  work). AbaDay drops its own task-local middleware (`views::with_look`, `REQUEST_LOOK`) for it.
- Section 3, item 2: `Field` covers a file upload (`Field::file`), an answer form that needs the
  focus (`autofocus()`) and a post-redirect-get form (`native_required()`), so AbaDay's answer
  forms and AbaWorkout's `Field::custom` file input move onto it.
- Section 5, AbaDay rows: `Shell::page_in` → `Shell::page_current` with `theme::with_look`;
  "form rows | `Field`" now also covers its answer forms (autofocus, native required, maxlength).
- Section 5, AbaWorkout's server: its `Field::custom` with an own `input[type=file]` →
  `Field::file(..).accept(..).native_required()`.
- Section 5, AbaKitchen: `<div class="page <screen>">` by hand → `Page class`; the logbook's row
  of two selects → `Select hide_label`; 'Pausieren bis' and the body-values date → `TextField`
  with `min`/`max`.
- Section 5, AbaLearn: native checkboxes for written key points → `Checkbox` with children;
  normalising in Settings → `on_change`.
- Section 5, the second app: the voice picker → `Select groups`; TextRows' own field markup →
  `TextField label_aside`; the scene fields' `enterkeyhint=done` → `TextField enterkeyhint`; its
  toasts below its header → `--toasts-top` on `:root`.

## Kit issues and questions

1. **The shared target folder reuses another clone's build (important for the integrator).**
   Cargo's metadata hash and fingerprint of a path crate do not hold its absolute path, and its
   freshness check compares the clone's file times with the artifact's: a crate another clone
   built after this clone's files were last written is taken as it is. Seen in this clone:
   `aba_contract::repo_root()` (`env!("CARGO_MANIFEST_DIR")`) pointed at the flows clone (`no
   fixture existing/... (the flows clone's tests/contract/...)`); aba-ui's markup tests
   linked an aba-kit with another clone's stylesheet; the doctests of `--no-default-features`
   failed with E0460 (`found possibly newer version of crate aba_core`) because another clone
   rebuilt `aba_core` seconds after this one; the gallery's `dist` was built from another
   clone's wasm (the harness's own check, "another clone's build raced this one"). What this
   worker did: right before every cargo command, `touch` every `.rs`, `.css`, `.js`,
   `Cargo.toml` and `index.html` under `crates src tests examples assets` (not `dist`), so the
   workspace crates are rebuilt from this clone, and re-ran a check that failed with one of the
   race messages. The integrator should do the same in `D:\Workspaces\Git\AbaKit` before its
   final run (its unchanged files are older than the workers' last builds, so it would otherwise
   test some crates as a worker built them), or run its final checks only once the workers have
   stopped building.
2. `src/theme.rs`'s test `every_token_the_stylesheet_uses_is_declared` (this worker's file) now
   knows tokens an app sets itself (`SET_BY_THE_APP = ["--toasts-top"]`): used only as
   `var(--toasts-top, 0px)`, never declared. docs/themes.md (frozen) could name it in its token
   list as "set by the app".
3. docs/markup-contract.md section 6 must gain the fixtures listed above; the promise test in
   `tests/contract_maud.rs` then finds them in `fields::TESTED`.
4. The gallery's steps editor (label-aside state) writes its remove button by hand with an
   `aria-label`, because Button's accessible-name prop is the choice worker's (T46); once it is
   in, the gallery page can use `<Button>` there. The fixture `existing/field-label-aside` holds
   the app's own markup only as an example of an aside (any markup is allowed there).
5. `Checkbox`'s `label` is optional now (for the children); a checkbox with neither has no
   accessible name. No check refuses that (a debug assertion would be possible).
6. `on_change` and `on_enter` together: `on_enter` prevents Enter's default, so the browser
   commits that text only when the field loses the focus (documented on the prop).
7. Leptos `autofocus` moves the focus in an effect once mounted; two such fields mounting at
   once: the last one wins. One per view, as with the attribute.
8. No new text key was needed: none of the additions writes a text of its own.
9. `inputmode` and `enterkeyhint` are on `TextField` (and the maud text field) only, as issue
    96 asked; a chat composer's text area with `enterkeyhint="send"` (the second app has one of
    its own) would need them on `TextArea` too: a small follow-up with its fixture.
10. `examples/hello.rs` now uses `theme::with_look`, `Shell::page_current` and a `Problem` type
   built in `IntoResponse` (its 404 fallback and its database-error page); the README's hello
   section, if it quotes the example's router, should show the `with_look` layer.

## Decisions

- **Commit hook:** `on_change: Option<Callback<String>>` on `TextField`, `NumberField` and
  `TextArea` (the native `change` event), not a commit mode of `Bind`: one optional prop, the
  `Bind` keeps its per-key update, nothing else changes. Leptos only (a maud form commits by
  posting).
- **Native required:** a separate `native_required` (Leptos prop, maud method) that implies
  `required`; `required` keeps its meaning (star and `aria-required`, no bubble), so no app
  changes behaviour by moving up.
- **Autofocus (Leptos):** the attribute (so both twins render the same) plus an effect that
  focuses the control once mounted, because a browser applies the attribute only while it loads
  the page; on `TextField`, `NumberField`, `TextArea`, `Select` and `Checkbox`. maud: the
  attribute on every control but `custom`.
- **Option groups:** a `groups` prop after `options` (`Signal<Vec<OptionGroup<T>>>`, the alias
  exported from the crate root); `options` stays required (an empty `Vec` for a groups-only
  select). A value inside a group is not listed again in front; a value in neither still is.
- **Hidden label:** on `Field` and `Select` (what was asked); maud `hide_label()` on any field
  but the checkbox and switch (their label is the whole line). `label.field.sr-only` gets
  `margin: -1px` back from `label.field`'s bottom margin.
- **Checkbox label markup:** the children (`Option<Children>`) in the label's `span`, `label`
  made optional; maud `label_markup(impl Render)`, which any field's label may use.
- **Label aside:** `label_aside: Option<ViewFn>` (`label_aside=|| view! { .. }`) on `Field`,
  `TextField`, `NumberField`, `TextArea`, `Select`; markup only when given:
  `div.field-head > label.field + div.field-aside`. The label has `flex: 1 1 0` (its text wraps
  beside the aside, measured at 320 px with a long label), the aside `flex-shrink: 0`. To pass
  an `Option<ViewFn>` on, the fields now build their frame with a private `Frame` struct instead
  of the `<Field>` component inside them (the component macro's optional setter cannot take an
  `Option`); `Field` itself renders the same `Frame`. Every 0.4 fixture still matches.
- **File field:** maud only (`maud/field-file`): a Leptos app picks files with `ImagePicker` or
  the settings' import; `accept` and `multiple`; the native button styled through
  `::file-selector-button` (tokens, 44 px field).
- **Spacing in a stack:** 12 px from a field's last line to the next field, help line or not
  (`:where(.fields, .settings-section, .sheet-body) > .field-group > .hint { margin-bottom: 0 }`);
  outside a stack the help line keeps its `0.75rem` (an app's own layout may count on it).
- **Page class:** as `Shell`'s `class` (a blank one is ignored); Leptos only, since the maud
  shell writes its page frame itself and its `page*` signatures stay as they are.
- **Toast offset:** the token `--toasts-top` (an app sets it on `:root`), read with a fallback
  of 0 in both `.toasts.top` rules and never declared by the theme, so the app's value wins
  wherever it is set; no `ToastArea` prop (a CSSOM value would be a `style` attribute in a
  server render). A maud twin of the top place, `toasts_top`, so a maud app gets it too.
- **The look of every maud page:** `theme::with_look(State<Look>, Request, Next)` for
  `middleware::from_fn_with_state(LOOK, theme::with_look)`, the kit's pattern of
  `reject_cross_site_writes_in`; `current_look() -> Option<Look>`; `Shell::page_current` falls
  back to `page_in` outside the layer (the boot script then applies the cookie in the browser)
  rather than to a default look written by the server. The scope is a thread-local set on each
  poll of the request's future (a task-local without tokio, restored by a drop guard, also on a
  panic), because aba-kit's own tokio dependency belongs to the `sqlite` feature and the layer
  must build with `default-features = false`. The test server has the layer with
  `Look::default()` and a refusal at `/look/refused`.
- **maud checkbox parity:** `required()` and `error(..)` now mark the maud checkbox and switch
  (`aria-required`, `aria-invalid`), as aba-ui's `Checkbox` does; noted in the CHANGELOG lines.
