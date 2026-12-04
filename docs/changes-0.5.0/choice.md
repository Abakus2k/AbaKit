# 0.5.0 changes of the choice worker

Owner: choice (docs/conventions.md, section 13). This worker writes here what the shared files
need, which it does not edit itself; the integrator folds it in and deletes this folder.

Tasks: T46 (buttons and links), T48 (choice widgets), T49 (progress and meter), the new icons of
T57 (issue 86). Written 2026-12-04.

## CHANGELOG.md

Lines for `## 0.5.0 (unreleased)`, grouped as the 0.4.1 section is (Layout, Behaviour and
accessibility, aba-kit (maud), Docs). A breaking change starts with **Breaking:** and says what an
app changes.

### New props and variants (aba-ui)

- `Button` takes `aria_label` (an accessible name longer than its text, "Replace Tomato soup" for
  a row's "Replace"; written as `aria-label` only when it differs from `label`) and `title` (a
  tooltip). `LinkButton` takes the same two and `on_click: Option<Callback<()>>`, which runs on a
  click or Enter before the browser or the router follows the link and does not stop it (a link
  that closes its sheet first, or remembers where the person came from).
- `CheckChips` and `RadioChips` take `show_label` (the legend shows above the chips, as a field's
  label), `option_disabled: Callback<T, bool>`, `option_class: Callback<T, String>` (the app's
  class on an option's `label.chip`) and `option_title: Callback<T, String>` (the option's
  tooltip, on its input, so a screen reader reads it as the chip's description). Each is
  optional; the callbacks are asked per value and follow the signals they read.
- `Badge` takes `title` (a tooltip: what the word or number means).
- `StarRating` takes `clearable`: a click, a tap or Space on the chosen star sets the rating back
  to 0; the stars are then described by a hint (`clear_hint`, built in: the new text
  `widgets.rating_clear_hint`, German and English).
- `RadioGroup` takes `row`: the row form, up to six short choices side by side with equal widths
  on one line that never wraps (six fit at 320 px), each at least 44 px high, its hint under its
  title, the legend shown (`fieldset.radio-group.inline`). For a scale of 1 to 5 with "low" and
  "high", or Yes / No.
- `ProgressBar` and `Meter` take `hide_label` (the label in `.sr-only`: a cell whose column header
  names it; the bar keeps its name), `decorative` (`aria-hidden` on the whole row and no
  `aria-labelledby` on the bar: inside a link whose text already says the numbers) and `announce` (`aria-live="polite"` on the label, so "4 of
  11 done" is read when it changes). `ProgressBar` also takes `tone: ProgressTone` (`Primary`,
  the default; `Neutral`, a quiet grey; `Warn`) and `thin` (a 4 px line). `ProgressTone` is new at
  the crate root.
- 15 new icons, named by what is drawn: `Camera`, `Spark`, `Microphone`, `SoundFile`,
  `ArrowRightToBar`, `Branch`, `Speaker`, `Pen`, `ChevronsRight`, `DotsHorizontal`,
  `DotsVertical`, `Bulb`, `ArrowDownToLines`, `Broom`, `RefreshCheck`. Camera, microphone, speaker
  (volume-2), branch (git-branch), pen (edit-3), chevrons right and the two dot icons are
  Feather's drawings; the outline of `SoundFile` is Feather's file and the turn of `RefreshCheck`
  Feather's rotate-cw; the others are drawn in the set's style. `Icon::ALL` has 60 icons.
- **Breaking:** `Icon` is not `#[non_exhaustive]`: an app's exhaustive `match` over it needs the
  15 new arms (or a `_` arm), and `Icon::ALL` is `[Icon; 60]` (a type that names `[Icon; 45]`
  changes). No app of the kit matches over `Icon` (checked read-only 2026-12-04).

### Layout (aba-theme.css)

- `.progress.neutral` and `.progress.warn` colour the fill of a bar with a value (the muted text
  colour, 4.5:1 on the track by the token table's check, and the warning text colour);
  `.progress.thin` is 4 px high. In forced colours the neutral fill is `CanvasText`, the warn
  fill Highlight stripes (a shape, not only a colour), and a thin bar 6 px, so its fill shows
  inside its border.
- `.radio-group.inline`: the row form of the radio group (flex row, no wrap, equal widths, gap
  6 px, 4 px under 360 px, cards at least 48 px high, the radio circle not drawn: the input
  covers the card as on a chip). In forced colours the chosen card takes the selection colours.

### aba-kit (maud)

- `Button::aria_label` and `Button::title` (on a button and on a link, `Button::href`), as on
  aba-ui's `Button` and `LinkButton`.
- `button_form` takes any `FormButton`: a `Button` (as before) or an `IconButton` (an up and down
  pair, "Move Mood up"). `FormButton` is a new trait with `into_submit`.
- `ChoiceChip::disabled`, `ChoiceChip::class` and `ChoiceChip::title`; `ChipsLegend` (a bare text
  is the screen-reader-only legend of 0.4, `ChipsLegend::shown(text)` shows it). `check_chips`
  and `radio_chips` take `impl Into<ChipsLegend>` as their legend.
- `Badge`, a builder beside `badge` (which stays and draws the same): `Badge::new(text)` with
  `kind`, `icon`, `title` and `class`.
- `RadioGroup::row` (the row form).
- `ProgressBar::hide_label`, `decorative`, `announce`, `tone(ProgressTone)` (`neutral()`,
  `warn()`) and `thin()`; `Meter::hide_label`, `decorative` and `announce`. `ProgressTone` is new.
- **Breaking (rare):** `button_form`'s button and the chips' legend are generic now (`impl
  FormButton`, `impl Into<ChipsLegend>`). Every call with a `Button`, a `&str`, a `&String` or a
  `String` compiles unchanged; a legend of another string type (`&Cow<str>`, `&Box<str>`) needs
  `.as_ref()`, and `button_form` can no longer be named as a `fn` pointer with `Button` in its
  type. No app does either (checked read-only 2026-12-04).

### Texts

- `widgets.rating_clear_hint`: "Choose the same star again to clear the rating." / "Denselben
  Stern noch einmal wählen, um die Bewertung zu entfernen." (the struct `aba_core::texts::Widgets`
  gains the field).

## README.md

- The buttons part: `aria_label` and `title` on `Button`, `LinkButton` and the maud `Button`;
  `LinkButton`'s `on_click` (runs first, does not stop the navigation); `button_form` takes an
  `IconButton` too.
- The chips part: `show_label`, `option_disabled`, `option_class`, `option_title`; maud
  `ChipsLegend::shown` and `ChoiceChip::disabled`, `class`, `title`.
- The badge: `title` on aba-ui's `Badge`; the maud builder `Badge`.
- The rating: `StarRating clearable` (and `clear_hint`).
- The radio group: `row` (aba-ui) and `RadioGroup::row` (maud): the class is
  `.radio-group.inline`.
- Progress and meter: `hide_label`, `decorative`, `announce` on both, `tone` and `thin` on the
  progress bar, in both twins.
- The icons list (README "The icons", `Icon::ALL`, line 973 of the base): the 15 new names in
  their places (ArrowDownToLines (an arrow down onto two lines), ArrowRightToBar, Branch, Broom,
  Bulb, Camera, ChevronsRight, DotsHorizontal, DotsVertical, Microphone, Pen (a pen on a line;
  Edit is the pencil), RefreshCheck (the refresh turn around a check), SoundFile, Spark, Speaker);
  Info is in the list too (the foundation's). "Eight follow Feather Icons" becomes "Seventeen
  follow Feather Icons (MIT), two more take a Feather outline (SoundFile, RefreshCheck)": heart,
  star, check, close, warning, external, refresh, image, info and the eight of 0.5.0.

## docs/markup-contract.md

New rows or notes in section 2:

| Widget | New fixtures | Notes |
|---|---|---|
| Button | `widgets/button-named` | `aria-label` only when it differs from the label's text; `title` for a tooltip |
| LinkButton | `widgets/link-button-named` | the same two attributes; `on_click` leaves no mark in the markup |
| ProgressBar | `widgets/progress-warn`, `progress-thin`, `progress-decorative`, `progress-announced` | a tone (`neutral`, `warn`) and `thin` are second classes of `progress.progress`; decorative: `div.progress-row[aria-hidden=true]` and no `aria-labelledby` on the bar (Chrome puts a referenced hidden label into the name of a link around it); announced: `span.progress-label[aria-live=polite]` |
| Meter | `widgets/meter-hidden-label` | hidden label: `span.progress-label.sr-only` (the meter keeps its `aria-labelledby`); `decorative` and `announce` as on the progress bar |
| CheckChips / RadioChips | `widgets/chips-check-options`, `chips-radio-options` | a shown legend has no class; an option's state: `input[disabled]`, `input[title]` (tooltip and description), the app's class on `label.chip` |
| Badge | `widgets/badge-title` | `span.badge[title]` |
| StarRating | `widgets/star-rating-clearable` | clearable: `span.sr-only[id]` with the hint after the legend, every input `aria-describedby` it; a click or Space on the chosen star sets 0 (Leptos only) |
| RadioGroup | `widgets/radio-group-row` | the row form `fieldset.radio-group.inline` (the legend shown); the same cards |

Section 5 (maud only): `maud/button-form-icon`: `form.btn-form > button.icon-btn[type=submit]
[aria-label][title]` (the one-button form with an icon button).

Section 6 (which fixture each maud twin matches), added to the existing lines:

| Twin | Fixtures |
|---|---|
| progress, meter | `widgets/progress-warn`, `widgets/progress-thin`, `widgets/progress-decorative`, `widgets/progress-announced`, `widgets/meter-hidden-label` |
| badge | `widgets/badge-title` |
| button form | `maud/button-form-icon` |
| buttons | `widgets/button-named`, `widgets/link-button-named` |
| chips that act | `widgets/chips-check-options`, `widgets/chips-radio-options` |
| radio group | `widgets/radio-group-row` |

(tests/contract_maud/choice.rs compares each of them; the section-6 test of `contract_maud.rs`
needs every line it reads there to be in some `TESTED`.)

## docs/adopt-v0.4.md

Gaps this closes (section 5 and the apps' own gap notes):

- AbaKitchen: `FilterChips` in its powder page becomes `CheckChips` with `show_label`,
  `option_disabled` (locked by the variant), `option_class` (its `pf-off` mark, the one allowed
  kind of app rule) and `option_title`; the hand-written `chips-label` lines above its chips go
  (`show_label`); the per-chip descriptions and the Shake's full names come back as
  `option_title`, the health badge's tooltip as `Badge title`; the "Bewertung entfernen" button
  goes (`StarRating clearable`, its `bind` gets 0); the replace sheet's raw "Ersetzen" buttons
  become `Button` with `aria_label`; the two hand-typed `.btn` links (to the plan, the dish card's
  recipe link) become `LinkButton` with `on_click`; the shopping page's own sr-only live line
  goes (`ProgressBar announce`).
- AbaDay: `choice()` and its `.choice*` rules go (`RadioGroup::row`; its "no entry" option keeps
  a visible "–", see the kit issues below); `move_form` and `later_form` become `button_form`
  with a `Button` (`aria_label`, `title`) or an `IconButton`; the goal bars take `decorative`
  inside their link, and the time bar `ProgressBar::thin().neutral()`, `warn()` once the target
  passed.
- AbaLearn: a `Meter` in a table cell takes `hide_label`.
- The second app: its own chat icon file goes: continue → `ArrowRightToBar`, branch → `Branch`,
  read aloud → `Speaker`, write for me → `Pen`, one more → `ChevronsRight`, the menus →
  `DotsHorizontal` and `DotsVertical`, memory → `Bulb`, delete below → `ArrowDownToLines`, clear
  → `Broom`, rewritten → `RefreshCheck`; `Camera`, `Spark`, `Microphone` and `SoundFile` for its
  other places.

Section 4 (`kit_owns_widgets.rs`): no new component or twin function names (the maud `Badge` is a
type, `FormButton` and `ChipsLegend` too).

## Kit issues and questions

1. **The shared target folder hands one clone another clone's build** (for the integrator before
   anything else). Cargo's unit hashes of path packages are the same in every clone (the path
   is hashed relative to the workspace root) and freshness is by file times, so a build in clone
   A after clone B's last edit makes B's next build reuse A's artifacts, compiled from A's
   sources and with A's `env!("CARGO_MANIFEST_DIR")` baked in. Seen here: `cargo xtask css` from
   this clone ran the flows clone's xtask (it said "up to date" about the flows clone's
   stylesheet), and the first `cargo test` compiled this clone's tests against aba-core built
   from the flows clone (no `Icon::Camera`, no `rating_clear_hint`); `aba_contract::repo_root()`
   and the browser harness's `repo_root()` are baked the same way (fixtures and the gallery's
   `dist` of another clone). The choice worker built with a TEMPORARY block in its clone's
   `.cargo/config.toml` (`[profile.dev.package.<each workspace crate>] codegen-units = 255`),
   which gives its workspace crates their own unit hashes in the same target folder (external
   dependencies stay shared); the block is removed again and not copied back. The integrator
   should not trust a worker's green run that did not do something like it, and should run its
   own checks with fresh mtimes (touch the tree) or such a block. The gallery has a second race
   that no block avoids: trunk writes its wasm-bindgen output to the shared
   `<target>/wasm-bindgen/debug/aba-gallery.js` and `aba-gallery_bg.wasm` (and cargo uplifts
   `<target>/wasm32-unknown-unknown/debug/aba-gallery.wasm` without a hash), so two clones'
   trunk builds at once can leave a `dist` whose JS and wasm do not belong together. Seen once
   here: every gallery page failed with `LinkError: WebAssembly.instantiate(): Import #163
   "./aba-gallery_bg.js" "__wbg_naturalWidth_..." function import requires a callable` (another
   clone's code: this tree has no `natural_width`); a rebuild fixed it. For the next wave: a target folder per
   clone for the wasm build, or one gallery build at a time.
2. AbaDay's check-in shows "no entry" as a visible "–" with an sr-only "no entry", drawn quietly
   when chosen (`.choice-opt.is-none`). `RadioOption` has no per-option class or screen-reader
   text, so with the row form "–" is read as it is written. A later `RadioOption::class` and an
   accessible text (or the app's own word as the title) would close it; not done here (not in
   the task).
3. `src/theme.rs`'s test `controls_drawn_by_colour_alone_have_forced_colors_rules` (frozen) does
   not list the new forced-colors selectors (`.progress.warn::-webkit-progress-value`,
   `.radio-group.inline .radio-card:has(input:checked)`); this worker's
   `the_new_bar_classes_have_their_rules_and_forced_colours` in
   `crates/aba-ui/tests/contract_widgets/choice.rs` checks them. The integrator may add them to
   the frozen list.
4. The fixture `widgets/chips-check-options` carries an app class (`struck`) that has no rule in
   the theme, so its two tests check `assert_styled` with that class allowed; `check()` of
   `contract_widgets.rs` and `contract_maud.rs` has no way to allow one.

## Decisions where the task left a choice

- **The row form's class is `inline`, not `row`** (`fieldset.radio-group.inline`): the brief's
  `.radio-group.row` would also match the row list's block rule `.row` (55-blocks.css: wrap,
  `justify-content: space-between`, padding, a bottom border, a 44 px minimum), so every rule of
  the rows would have to be undone on the fieldset and any later `.row` rule would leak into it.
  The prop and the maud builder keep the name the apps asked for: `row` / `RadioGroup::row()`.
  No app uses a class `inline` (checked: AbaKitchen has `.inline-form` and `.inline-field` only).
- **StarRating clearable:** the chosen star again (a click, a tap, Space) sets 0, as AbaKitchen's
  old "tap again" did; no extra button. For a screen reader the stars are described by the hint
  text (`aria-describedby`), so the way back is told, not hidden. A click goes through the radio's
  own click event (it comes before the change, so the old rating is still known); Space needs a
  key handler of its own, because Chrome sends no click for Space on a checked radio (found in
  the browser test).
- **The accessible-name prop is `aria_label`** on `Button` and `LinkButton` (and
  `Button::aria_label` in maud), as issue 47 named it; `name` would clash with a form field's
  `name` (conventions section 2). It is written only when it differs from the text, and the docs
  ask that it start with the visible text (WCAG 2.5.3).
- **`option_title` goes on the chip's input**, not its label: the input covers the chip, so the
  tooltip shows the same, and a screen reader reads it as the chip's description.
- **`decorative` hides the whole row** (`aria-hidden` on `div.progress-row`), label and value
  included: inside a link the link's text says the numbers.
- **The tones colour only a bar with a value**; an indeterminate bar runs in the accent colour in
  every tone. Neutral is `--muted` (the token table checks it at 4.5:1 on `--surface-2`, the
  track), warn is `--warn-text` (the meter's sub-optimum colour already).
- **The maud legend is a type `ChipsLegend`** with `From<&str>`, `From<&String>`, `From<String>`,
  so 0.4 calls compile, instead of two new functions per chip kind.
- **`button_form` takes `impl FormButton`** (implemented for `Button` and `IconButton`) instead of
  a second function.
- **The maud badge builder is named `Badge`** (aba-kit's `ui` has no other `Badge`); `badge()` now
  renders through it, with the same markup (a test compares both).
- **Icon names**: `ArrowRightToBar` (continue), `ArrowDownToLines` (delete below), `Bulb`
  (memory), `Broom` (clear), `RefreshCheck` (rewritten), `ChevronsRight` (Feather's name, beside
  `ChevronRight`), `DotsHorizontal`, `DotsVertical`, `SoundFile`, `Spark`, `Speaker`, `Pen`
  (Feather's edit-3, since `Edit` is already the pencil). A unit test checks every new drawing
  stays on the 24 px grid.

## Tests (for the integrator)

- Host: `crates/aba-ui/tests/contract_widgets/choice.rs` (12 fixtures, plus the CSS rules and
  their forced-colors rules), `tests/contract_maud/choice.rs` (12 fixtures, one of them
  `maud/button-form-icon`, plus the new icons in the maud twin), unit tests in each changed
  module and doctests of the maud builders, `crates/aba-core/src/icon.rs`
  (`the_icons_of_0_5_are_in_the_set_and_on_the_grid`, `the_grid_check_reads_paths`, the Feather
  list in the doc).
- Browser: `crates/aba-browser-tests/tests/v05_choice.rs`, 10 tests; the Leptos pages
  `/widgets/choice-buttons`, `/widgets/choice-chips`, `/widgets/choice-rating-radio`,
  `/widgets/choice-progress` and the maud pages `/maud/choice-buttons`, `/maud/choice-chips`,
  `/maud/choice-radio-row`, `/maud/choice-progress` go through `check_page` (the maud ones in
  the six views and English on a phone); `/existing/icons` is checked for the 60 icons.
- Proven to fail without the change (2026-12-04, in the clone): with the behaviour set aside and
  the API kept, every new host test failed (7 in aba-kit's lib, 7 in `contract_maud`, 7 in
  aba-ui's lib, 12 in `contract_widgets`, 7 doctests) and 9 of the 10 browser tests failed (the
  icon test passed, as the icons were not set aside); with `icon.rs` and `50-widgets.css` of the
  base commit, `contract_maud` did not compile (the new icons), three `contract_widgets` tests
  failed (no rule for `.inline`, `.neutral`, `.thin`), and the browser tests for the icons (45 of
  60), the tones (one colour for all three) and the row form (stacked, not one row) failed.
