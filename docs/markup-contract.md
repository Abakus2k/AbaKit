# The markup contract (0.5.0, 0.5.2, 0.5.3, 0.6.0, 0.7.0, 0.8.0, 0.9.0, 0.10.0)

What each widget, flow and maud twin renders: elements, classes, ARIA and data attributes for its
main states. The fixtures in `tests/contract/<area>/<name>.html` are the exact form (each starts
with a comment saying what it shows); this document says what they mean and what the widget does
around them. Rules for every widget are in docs/conventions.md.

How a fixture is compared (`aba_contract::assert_fixture(name, rendered_html)`): both sides are
normalised (comments and Leptos' `<!>` markers go, whitespace between tags goes and a text's
whitespace collapses, attributes and class names are sorted, `x=""` is `x`, entities are written
one way). `{{name}}` in a fixture is a generated id (the same value wherever the same name
appears); `{{*}}` is anything up to the next literal part (an icon's paths). `ICON` below stands
for `<svg class="icon" viewBox="0 0 24 24" aria-hidden="true" focusable="false">{{*}}</svg>`.

Fixtures written in English are rendered in `in_lang(Lang::English, ...)` (Leptos) or with
`Lang::English` (maud). The Leptos side sets an input's value, a checkbox's `checked` and an
option's `selected` as attributes as well as properties, so the server-rendered twin and the
Leptos widget agree.

Folders by area: `existing/` (the widgets of 0.3), `widgets/` (the new widgets), `flows/`, `charts/` and `data/` (0.6.0, section 5b),
`themes/`, `maud/` (markup only a server-rendered page has). A changed fixture changes the Leptos
widget and its maud twin in the same commit; section 6 says which fixture each twin matches.

## 1. The widgets of 0.3

| Widget | Fixture | Notes |
|---|---|---|
| Spinner | `existing/spinner` | `role="status"`; the text is the built-in `existing.loading` unless the app passes one |
| ErrorBox | `existing/error-box`, `existing/error-box-details-retry` | `role="alert"`; the retry is a `button.btn` with the Refresh icon and `existing.retry`; the maud twin's retry is a link (`maud/error-box-link`) |
| ToastArea and toasts | `existing/toast-area` | the area `div.toasts[role=status][aria-live=polite]` (`.top` for the top place); an error toast carries `role="alert"`; the x is `button.icon-btn[aria-label][title]` with `existing.dismiss`; the action `button.toast-action`. Behaviour: the timer pauses while the pointer is over a toast or the focus is in it, and runs on after; a swipe sideways dismisses |
| TextField | `existing/field-text` | label `for` the control, the required star `span.req[aria-hidden]`, `aria-required` (the native `required` only with `native_required`), `aria-invalid` with an error, `aria-describedby` = help id and error id of the lines that show, the error line `p.field-error[role=alert]`, `name` and `value` attributes |
| TextField (day limits) | `existing/field-date-range` | `min` and `max` on a `type=date` (or `time`) input (0.5.0) |
| TextField (keyboard) | `existing/field-text-keyboard` | `maxlength`, `inputmode`, `enterkeyhint`, `autofocus` (the Leptos field also moves the focus there once mounted) (0.5.0) |
| TextArea (keyboard) | `existing/field-textarea-keyboard` | `inputmode`, `enterkeyhint` on the `textarea` (a chat composer wants `send`) |
| TextField (native required) | `existing/field-text-native-required` | `native_required`: the native `required` next to `aria-required` and the star (0.5.0) |
| NumberField | `existing/field-number-unit` | a negative value is kept (`-`), a unit suffix sits in `div.input-unit` as `span.unit` named by `aria-describedby` |
| NumberField with a limit (0.5.2) | `existing/field-number-maxlength` | `input[maxlength]`, as on a text field |
| NumberField with a width (0.9.0) | `existing/field-number-width` | the input's class `w-narrow` (8 characters) or `w-medium` (16); `input` alone is the whole line |
| Select | `existing/field-select` | `option[selected]` for the value; the empty choice `option[value=""]` with the app's text |
| Select (groups) | `existing/field-select-groups` | `optgroup[label]` after the plain options; the chosen option is marked in its group (0.5.0) |
| Select (hidden label) | `existing/field-select-hidden-label` | `label.field.sr-only` (0.5.0) |
| TextArea | `existing/field-textarea` | the value as its text |
| Checkbox / switch | `existing/field-switch` | the input stays (keyboard, screen reader), `role="switch"` for the switch look, `span.toggle-track[aria-hidden]`; the label's words are the box's only name, so a box without them (Leptos `Checkbox` without `label` and children: an empty `span`) has none |
| Checkbox (label markup) | `existing/field-checkbox-label-view` | the children in the label's `span` in place of the text; `required` with the native check, an error (0.5.0) |
| Field (label aside) | `existing/field-label-aside` | `div.field-head > label.field + div.field-aside > (the app's control)` before the control (0.5.0) |
| Page | `existing/page-class` | `div.page` plus the app's class (Leptos only: the maud shell writes its page frame) (0.5.0) |

Behaviour without a fixture of its own (tested in the browser):
- Tabs: the ARIA tabs pattern: `div.tabs[role=tablist][aria-label]`, each `button.tab[role=tab]`
  with an id, `aria-selected`, `aria-controls` = its panel's id and `tabindex="0"` on the selected
  tab, `"-1"` on the others; the panel `div[role=tabpanel][aria-labelledby=tab id][tabindex=0]`;
  ArrowLeft/ArrowRight move and select (wrapping), Home and End go to the ends. The "marked" dot
  also says so in text (`span.sr-only`), not by colour alone.
- Segmented: as in 0.3 (`fieldset.segmented > legend + div.segmented-options > button[aria-pressed]`),
  each option button may carry an extra class (`class` per option).
  0.7.0: the options may be data (a signal) and one option may be switched off (`option_disabled`): its
  button is `disabled`, is never the Tab stop (the chosen option, else the first one that is on) and the
  arrow keys, Home and End skip it.
- ConfirmSheet: opens with the focus on the safe button (cancel); Escape and the back gesture
  cancel.
- Sheet footer (0.7.0, Leptos only; a maud page cannot have a sheet): `div.sheet-foot` after
  `div.sheet-body` inside `div.sheet-inner`, outside the scrolling body, built only while the sheet
  is open; absent without a `footer`. ChoiceSheet: the question is `p#sheet-text-N` in the body
  (it describes the dialog), the answers are `div.sheet-foot > div.btn-row.choices > button.btn`
  (`primary` or `danger` per kind, the safe one `autofocus`); while busy every one but the safe
  one is `disabled` with `aria-busy="true"`. Tested in `crates/aba-ui/tests/sheet_footer.rs` and
  the browser (`v070_sheets.rs`).
- Leptos Shell: sets `document.title` (`<title> · <app>`, the maud shell's form) and
  `<html lang>`, moves the focus to `main#main` after a navigation; the navigation may hold section
  headings and separators: `li.nav-section > span.nav-heading` (a heading text, not a link) and
  `li.nav-sep[role=separator][aria-hidden=true]`, shown from 900 px. Since 0.6.0 the maud shell has
  them too (`Shell::menu` with `NavItem`, section 5b); the shell without sections is the same in
  both, which `markup.rs` checks in German and English.

## 2. New widgets

| Widget | Fixtures | Notes |
|---|---|---|
| Button | `widgets/button-practice`, `widgets/button`, `button-primary-icon`, `button-busy`, `button-submit-danger`, `button-pressed` | `button.btn` + kind class (`primary`, `danger`, `ghost`, `danger-text`, from 0.11.0 `practice`; size `big` or from 0.11.0 `huge`); the label in a `span`, an optional icon before it; `type="button"` unless it submits; busy: `aria-disabled="true" aria-busy="true"` (0.11.0: not `disabled`, the focus stays and a press does nothing) and `span.spinner.small` in place of the icon; a toggle has `aria-pressed`. 0.7.0 (`widgets/button-face`, `button-face-named`, `button-autofocus`): the app's own face (aba-ui children, maud `label_markup`) sits in the same `span` and the button gets the class `face`; the face has no text, so `aria-label` is always written (the `aria_label`, else the label); `autofocus` is the attribute (one per page; a link may have it, only a button is a toggle) |
| IconButton | `widgets/icon-button`, `widgets/icon-button-badge`, `icon-button-badge-many`, `icon-button-pressed`, `icon-button-busy` | `button.icon-btn` with `aria-label` and the same `title`. 0.11.0: a count is `span.icon-badge[aria-hidden=true]` after the icon ("99+" above 99, nothing at 0) and `aria-label` is the label, ", " and the words with the number; a `description` is the `title` in place of the name; busy as a Button (the spinner in place of the icon); maud `badge(lang, n)`, `badge_label`, `description`, `pressed`, `class` |
| LinkButton | `widgets/link-button`, `widgets/link-button-face`, `button-link-off` | `a.btn` + kind class, `href`; the same inside as a Button. 0.11.0: with a face of its own (aba-ui children, maud `label_markup`) the class `face` and `aria-label` always; the `span` is running text. A maud link button that is `disabled` is `span.btn[role=link][aria-disabled=true]` without `href` |
| ProgressBar | `widgets/progress`, `progress-indeterminate` | `div.progress-row > span.progress-label[id] + progress.progress[max][value][aria-labelledby] + span.progress-value[aria-hidden]`; without a value: no `value` attribute and no value text. The native element: the maud twin needs no style |
| Meter | `widgets/meter` | the same row with `meter.meter[min][max][low][high][optimum][value]` |
| CheckChips / RadioChips | `widgets/chips-check`, `chips-radio` | `fieldset.chips > legend(.sr-only) + label.chip > input.chip-input + span`; the native inputs give the keyboard (Space; arrows in a radio group); the look comes from `:checked` and `:focus-visible` on the input (`.chip:has(...)`) |
| LinkChips | `widgets/chips-link` | `nav.chips[aria-label] > a.chip`, the current one `aria-current="page"` |
| RemovableChips | `widgets/chips-removable` | `ul.chips > li.chip.removable > span + button.chip-remove[aria-label="Remove <text>"][title]` (the title the same text); after a removal the focus goes to the next chip's x, else the previous, else the list's owner |
| Chips (static) | `widgets/chips-static` | `ul.chips > li.chip` |
| Disclosure | `widgets/disclosure`, `disclosure-open` | `details.disclosure > summary + div.disclosure-body`; `open` attribute; the body is rendered in both states |
| EmptyState | `widgets/empty-state` | `div.empty > ICON + p.empty-title + p.empty-text + the action (children)` |
| Notice | `widgets/notice-warn`, `notice-error-announced` | `div.notice.<kind>` (`info`, `ok`, `warn`, `error`) `> ICON + div.notice-body (p.notice-title?, p) + div.notice-actions?`; static by default; announced: `role="status"`, or `role="alert"` for `error` |
| CardHead | `widgets/card-head` | `div.card-head > h2 (level 2 default, 3 possible) + aside content`; the heading wraps, the aside keeps its width |
| RowList with Row | `widgets/row-list` | `ul.rows > li.row > div.row-main (span.row-title + span.row-meta?) + span.row-value` (tabular numbers, right) |
| Tiles with Tile | `widgets/tiles` | `ul.tiles > li > a.tile (span.tile-name + span.tile-about)`; a planned tile is `span.tile.planned` |
| Avatar | `widgets/avatar-initials`, `avatar-image` | initials `span.avatar[role=img][aria-label]` (decorative: `aria-hidden` instead); a picture `img.avatar[alt][width][height]` (any `src`, `{{*}}` in the fixture) |
| ImageWithFallback | `widgets/image`, `image-fallback`, `image-fallback-decorative` | `img.img[alt][loading=lazy]` (any `src`); after an error `span.img-fallback[role=img][aria-label=alt]` with the Image icon; with an empty `alt` (decorative) `span.img-fallback[aria-hidden=true]`, no role and no label |
| Slider | `widgets/slider` | in a `div.field-group`: `label.field[for]` + `div.slider-row > input.slider[type=range][min][max][step][value][aria-valuetext] + output.slider-value[for]` |
| RadioGroup | `widgets/radio-group` | `fieldset.radio-group > legend + label.radio-card > input[type=radio][name][value] + span.radio-card-text (span.radio-card-title + span.radio-card-hint?)` |
| StarRating, Stars | `widgets/star-rating`, `star-rating-readonly` | editable (`StarRating`): `fieldset.stars > legend.sr-only + 5 × label.star(.on) > input.sr-only[type=radio] + span.sr-only("n stars") + ICON`; read-only (`Stars`): `span.stars.readonly[role=img][aria-label="4 of 5 stars"] > 5 × span.star(.on) > ICON` |
| Heart | `widgets/heart` | `button.icon-btn.heart[aria-pressed][aria-label][title]` with the Heart icon |
| Badge, Badges | `widgets/badge`, `badge-ok-icon` | `span.badge` (+ kind `ok`, `warn`, `danger`, `info`), an optional icon before the text; several in `div.badges` (`Badges`) |
| DataTable | `widgets/table`, `table-sorted` | `div.table-wrap[role=region][aria-labelledby=caption id][tabindex=0] > table.table > caption[id] + thead (th[scope=col]) + tbody`; numeric cells `.num`; a sortable header `th[aria-sort] > button.th-sort` (text + ICON); the theme's table rules are in `55-blocks.css` |

Added in 0.5.0:

| Widget | Fixtures | Notes |
|---|---|---|
| Button | `widgets/button-named` | `aria-label` only when it differs from the label's text; `title` for a tooltip |
| LinkButton | `widgets/link-button-named` | the same two attributes; `on_click` leaves no mark in the markup |
| LinkButton (download) | `widgets/link-button-download` | `download` on the `a.btn`, written only when set (an empty one keeps the server's file name); maud `Button::href(..).download(..)` |
| ProgressBar | `widgets/progress-warn`, `progress-thin`, `progress-decorative`, `progress-announced` | a tone (`neutral`, `warn`) and `thin` are second classes of `progress.progress`; decorative: `div.progress-row[aria-hidden=true]` and no `aria-labelledby` on the bar (Chrome puts a referenced hidden label into the name of a link around it); announced: `span.progress-label[aria-live=polite]` |
| Meter | `widgets/meter-hidden-label` | hidden label: `span.progress-label.sr-only` (the meter keeps its `aria-labelledby`); `decorative` and `announce` as on the progress bar |
| CheckChips / RadioChips | `widgets/chips-check-options`, `chips-radio-options` | a shown legend has no class; an option's state: `input[disabled]`, `input[title]` (tooltip and description), the app's class on `label.chip` |
| Badge | `widgets/badge-title` | `span.badge[title]` |
| Badge that breaks a long word (0.5.2) | `widgets/badge-breaks` | `span.badge.breaks` |
| StarRating | `widgets/star-rating-clearable` | clearable: `span.sr-only[id]` with the hint after the legend, every input `aria-describedby` it; a click or Space on the chosen star sets 0 (Leptos only) |
| RadioGroup | `widgets/radio-group-row` | the row form `fieldset.radio-group.inline` (the legend shown); the same cards |
| RowList with Row | `widgets/row-list-actions`, `row-list-current`, `row-list-quiet` | after `row-main` and the value: `div.row-actions` (the row's buttons or forms) and `div.row-below` (a fold the row wide); the current row `li.row[aria-current=step]`, a quiet one `li.row.quiet`; maud: `Row::titled` has no `span.row-value` |
| Disclosure | `widgets/disclosure-heading` | `details.disclosure[id]` with `summary > h2..h6` (the title as a heading; no class) |
| Disclosure with a count label (0.7.0) | `widgets/disclosure-count-label` | `span.badge > span[aria-hidden=true] + span.sr-only`: the number is for the eye, the app's text with `{n}` filled in ("2 active filters") is for a screen reader; a count without a label stays the bare `span.badge` |
| Chips with a highlighted set (0.7.0) | `widgets/chips-highlighted` | a highlighted `li.chip.highlighted` ends with `span.sr-only` holding a space and one word (the app's, or the built-in "highlighted" / "hervorgehoben"); the look is a heavier border and weight, never colour alone |
| FloatingButton (0.7.0) | `dock/fab`, `fab-extended`, `fab-link`, `fab-submit-disabled` | `button.fab` (or `a.fab[href]`, no type) with the icon; icon only it has `aria-label` and the same `title`; with `.extended` the label is a `span` after the icon and names the button (no `aria-label`, no `title`); `.start` is the start corner (nothing for the end corner); `type="button"` unless it submits; `disabled` (a link: `aria-disabled="true"` and `tabindex="-1"`; the Leptos widget does not navigate either). Placement is the theme's, never the markup's: fixed above the tab bar (`--nav-h`, `--safe-b`) below 900 px, at the bottom edge from 900 px (the start corner beside the side bar), layer 30 (under the toasts, 40), a discard bar lifts it, the toasts stand above it, `main` and the scroll padding keep its room |
| Dock (0.7.0) | `dock/dock`, `dock-start` | `section.dock[aria-label]` holding the app's content (a named region); `aria-label` is the app's `label` or the built-in `widgets.dock_label` ("Pinned panel" / "Angeheftetes Panel"); `.start` is the start corner; it stands above a floating button of its corner, is 20 rem wide (22 rem from 900 px), at most 42 % (60 %) of the window high and scrolls inside |
| DataTable | `widgets/table-footer`, `table-row-class`, `table-stacked` | `tfoot` rows drawn by the same columns; a body `tr` may carry the app's class; stacked: `div.table-wrap.stacked`, `role` on `table`, `thead`/`tbody`/`tfoot` (`rowgroup`), `tr` (`row`), `th` (`columnheader`), `td` (`cell`), every data cell `td[data-label=<column title>]` |
| Notice | `widgets/notice-flash`, `notice-info` | `div.notice.<kind>.flash`; Info draws the Info icon (the fixture writes its paths out) |
| Notice (0.11.0) | `widgets/notice-big` | `div.notice.<kind>.big[.flash]`: `.big` follows the kind (one urgent prompt read at arm's length); the same content and roles |
| Avatar | `widgets/avatar-fill`, `avatar-whole`, `avatar-crop` | sizes `.xlarge` (96 px) and `.fill`; `img.avatar.whole`; a crop is `span.avatar.crop[role=img][aria-label] > img.avatar-picture[alt=""][width][height]` (position and zoom through CSSOM, no markup); a colour is CSSOM only (no markup) |
| ImageWithFallback | `widgets/image-fill`, `image-fallback-fill` | `img.img.fill`, `span.img-fallback.fill` |

Added in 0.5.2:

| Widget | Fixtures | Notes |
|---|---|---|
| RadioGroup | `widgets/radio-group-quiet` | per option: its own words for a screen reader (`span.radio-card-title[aria-hidden=true]` followed by `span.sr-only` with the words, so a "–" is read as "no entry"; the hint, if any, after them), a quiet chosen state (`label.radio-card.quiet`: chosen, the quieter surface and a 2 px muted edge instead of the primary fill), the app's class on `label.radio-card`. Leptos: `option_spoken`, `option_quiet`, `option_class` (asked per value); maud: `RadioOption::spoken`, `::quiet`, `::class` with `RadioGroup::choice`. A blank text is none |

## 3. Flows

| Flow | Fixtures | Notes |
|---|---|---|
| AppFrame | `flows/app-frame-full-screen` (+ the shell's markup and the toast area's) | `provide_lang`, `provide_theme` (the person's choice over the app's default `palette` and `scheme`, on `<html>`), the toasts (`Toasts` + `ToastArea`: the frame shows the `Toasts` of its prop, else the ones provided above it, else new ones), the `Shell` (which sets `document.title` and `<html lang>` and moves the focus to `main` after a navigation), the page-wide keyboard listeners; with `full_screen` the shell is `div.shell.full-screen` (the app's own classes before it); with a `strip` (0.10.0) the shell holds `div.shell-body > (div.shell-strip + main)`, section 5h |
| ConfirmInline | `flows/confirm-inline`, `confirm-inline-armed` | `span.confirm-inline`; armed: `.armed[role=group][aria-label=<action>]` with `span.confirm-inline-q` (`flows.sure`), the confirm button (danger) and cancel; the focus goes to cancel; Escape or cancel go back and return the focus to the first button; it disarms itself 6 s after the focus left it without an answer, never while the focus is in it |
| MessagePage | `flows/message-not-found`, `message-fault`, `message-no-access`, `message-secondary`, `message-no-home-extra` | `div.message-page.<kind> > ICON + h1 + p + (extra) + div.btn-row > a.btn.primary[href] + a.btn[href]?`; built-in texts per kind; `icon` draws another icon; with `no_home` the primary link goes, and the row goes too when nothing else is in it |
| LoadView | `flows/load-not-found`, `load-failed-actions`, `load-not-found-actions` (+ `existing/spinner`, `existing/error-box-details-retry`) | loading = Spinner, failed = ErrorBox with retry (its text `retry_label`), not found = the empty block, ready = the children; `actions` go after the retry and under the not-found line; `described` turns an error without `Failure` into one |
| OfflineNote | `flows/offline-note` | `div.offline-note[role=status] > ICON(CloudOff) + span + button.btn`; filled while `navigator.onLine` is false (or the app's `offline` says so); while online the region stays in the page, empty and without a box, so a screen reader hears it when it fills; on `online` it runs the app's retry once; `retry_on_visible` retries on `visibilitychange` to visible, `retry_every_ms` while the note shows and the device counts as online |
| KeyboardShortcuts / KeyHint | `flows/shortcuts`, `key-hint` | `dl.shortcuts > div > dt > kbd + dd`; `p.key-hint` with `kbd`, hidden under `(hover: none) and (pointer: coarse)`; keys never fire while the focus is in a text entry (0.11.0: a checkbox, a radio and a slider keep only the keys they use themselves), with Ctrl, Alt or Meta held, under a modal dialog or on a key repeat |
| Settings sections | `flows/settings-theme`, `settings-language`, `settings-about`, `settings-data`, `settings-delete`, `settings-delete-armed`, `settings-section`, `settings-section-hidden`, `settings-data-options`, `settings-data-server` | `section.settings-section[aria-labelledby=h2 id]`; the theme section holds the `ThemePicker` (`{{*}}` in its fixture); Delete everything is `.danger-zone`: the first confirmation in place (`div.notice.error[role=alert]` with Continue and Cancel), the second a `Sheet` (closed: `dialog.sheet`, `{{*}}` in the fixtures) with a form that asks to type a word (`flows.delete_all_word`, any case) before its delete button works; before deleting, the safety-copy hook runs when its box is ticked; import is `label.btn.file-btn > ICON + span + input.sr-only[type=file]`. 0.5.0: `flows/settings-section`, `settings-section-hidden`, `settings-data-options`: a section's `class` follows its own (`settings-section danger-zone <app>`), `hidden` is the attribute; the data section's children sit between its line and its buttons. 0.5.3: `flows/settings-data-server`: the data section without `on_export` and `on_import` (an app whose data lives on its own server) has no `div.btn-row` and no file input, only its heading, its line and its children; with one of them the row holds that one button |
| EditorFrame / DiscardBar | `flows/editor-dirty`, `discard-bar`, `editor-asking-quiet` | `form.editor[novalidate]`; while dirty `div.discard-bar[role=region][aria-label]` with Discard and Save (submit); leaving with unsaved changes (link, back gesture, closing the tab) asks first: the bar then holds `p.discard-ask[role=alert]`; with `bar_when=BarWhen::Asking` the bar shows only while a way out is held back |
| ImagePicker | `flows/image-picker`, `image-picker-chosen`, `image-picker-capture`, `image-picker-busy`, `image-picker-contain` | the preview is `img.image-picker-preview` with a `data:` URL (never `blob:`, the CSP), empty: `div.image-picker-preview.empty`; `capture` adds a second `label.btn.file-btn` (the Camera icon) whose input has `capture` (`user`, `environment`); `busy`: the inputs `disabled aria-busy="true"`, Remove disabled, `span.spinner.small` in place of the first label's icon; `preview=false` changes no markup; `fit=PreviewFit::Contain` adds `.contain` to the preview, `aspect` adds `.shaped` and sets `aspect-ratio` through CSSOM |
| Markdown | `flows/markdown`, `markdown-heading-ids`, `markdown-heading-links`, `markdown-external-links`, `markdown-task-lists`, `markdown-text-hook`, `markdown-footnotes`, `markdown-html-comments`, `markdown-address-hook` | `div.md` with pulldown-cmark's HTML (`aba_core::markdown`, one renderer for both twins); raw HTML in the source is shown as text; a table column's alignment is a class (`md-left`, `md-center`, `md-right`), never a `style` attribute (the CSP). Options (0.5.0, all off by default): `h2[id]` (`md-` and GitHub's id, `-1`, `-2`: `md-steps`, `md-steps-1`; the prefix since 0.7.0, and a link in the text to `#steps` points at `#md-steps`, fixture `markdown-heading-links`); an outside link `a[href][target=_blank][rel="noopener noreferrer"]` ending in `span.sr-only` (`flows.opens_in_new_tab`); a task item `li > input.md-task[type=checkbox][disabled][aria-hidden=true]` (`[checked]`) `+ span.sr-only` (`flows.task_done` or `task_open`, the state for a screen reader); a heading never takes an id of the page (the `md-` prefix; before 0.7.0 `RESERVED_IDS` made `main` into `main-1`); the text hook's HTML in place of a run of text. 0.7.0, all off by default: `footnotes`: a reference `sup.footnote-reference > a[href=#md-fn-N]` with the note's number, a note `div.footnote-definition#md-fn-N > sup.footnote-definition-label + p` (N counts the labels in the order they appear, so no label meets an id of the page; no `style` attribute); `drop_html_comments`: an HTML comment leaves nothing (no empty `p` for a block of comments), other raw HTML stays text; the address hook rewrites `a[href]` and `img[src]` (a refused link keeps its text, a refused picture its alt text) |
| debounced / Debounce | (no markup) | the crate-root helper is `debounced` (`leptos::prelude` has a `debounce` of its own) |

## 4. Themes

| Widget | Fixture | Notes |
|---|---|---|
| ThemePicker | `themes/theme-picker`, `theme-picker-own`, `theme-picker-plain` | one form for both sides: `form.theme-picker[method=post][action=/aba/theme]` with `input[type=hidden][name=back]` (the page to go back to), the scheme as `fieldset.segmented` of submit buttons `name=scheme` with `aria-pressed`, the palettes as `fieldset.swatches` of submit buttons `button.swatch[name=palette][data-palette][aria-pressed]` with `span.swatch-colors[aria-hidden]` and the palette's name. Without a script each button posts (aba-kit's endpoint sets the cookie and redirects back); the Leptos picker handles the submit in place (cookie, attributes on `<html>`, no reload) and, in the browser only, gives the scheme buttons a roving `tabindex` (one Tab stop, the arrow keys choose), which the fixture (the no-script form) does not hold. `GET /aba/theme` is a theme page every app gets (aba-kit's router), rendered on the server in the person's theme: its picker comes back to the theme page itself, its link (`a.btn`) to `?back=`. Last in the form, `div.theme-own`: `input[type=hidden][name=shown]` (the look the page shows, as the cookie writes it), the switch `button.theme-own-switch[type=submit][name=own][role=switch][aria-checked][aria-describedby]` whose `value` is what a press does (`on` while it is off), with `span.toggle-track[aria-hidden]` and its words, and `p.theme-own-note` with the line that counts now (`span[role=status]`) and, in the same place and unseen, the other one (`span.theme-own-room[aria-hidden]`), which keeps the room. The maud switch's id is `theme-own`, where the endpoint comes back to. `theme-picker-own` is the switch on, `theme-picker-plain` the picker without it (`own_switch=false`, `theme_picker_with(.., None)`) |

## 5. Maud-only markup

| Piece | Fixture | Notes |
|---|---|---|
| One-button form | `maud/button-form` | `form.btn-form[method=post][action] > button.btn[type=submit]` (+ kind); inline in a row |
| Flash toast | `maud/toast-flash`, `toast-flash-error` | a toast after a form post with no script: `.toast.flash` fades by CSS after a while and is then clipped to nothing (not while hovered or focused; the focus on its link shows it again). The area keeps the Leptos side's roles (`role=status`, the error one `role=alert`), but a toast sent with the page is read in page order, not announced (a live region speaks only of later changes): it stays in the accessibility tree after it faded, and the area goes first in the page's content |
| ErrorBox with a link | `maud/error-box-link` | the retry as `a.btn[href]` |
| One-button form with an icon button | `maud/button-form-icon` | `form.btn-form > button.icon-btn[type=submit][aria-label][title]` (0.5.0) |
| File field | `maud/field-file` | `Field::file`: `input.input[type=file][accept]` in the field frame (label `for`, help, error, `required` with `native_required`) (0.5.0) |
| Flash toast at the top | `maud/toast-flash-top` | `toasts_top`: `div.toasts.top`, the same toasts; below an app's own header with `--toasts-top` (0.5.0) |
| Theme section, whole | `maud/settings-theme-german` | `theme_section` in German: the section and the picker's form in full (`flows/settings-theme` leaves the picker open) (0.5.0) |

## 5b. Added in 0.6.0

The chart family and the data widgets have their own contract in [charts.md](charts.md) (markup
per widget, colour tokens, behaviour); the fixtures are in `tests/contract/charts/` and
`tests/contract/data/`, and both twins compare each of them (a test fails when a fixture file has
no test). The rest:

| Piece | Fixtures | Notes |
|---|---|---|
| LineChart | `charts/line-two-series`, `line-german`, `line-legend-off`, `line-one-series-area`, `line-one-point`, `line-gaps-negative`, `line-empty`, `line-twelve-series`, `line-long-labels` | `figure.chart.chart-line`: legend `fieldset.chart-legend` (a checkbox per series for the first 16), `svg.chart-lines` with one `g.chart-series.s-N` per series and one `g.chart-hit` per x (band with `<title>`, crosshair, dots), `div.chart-tip[hidden]`, a `<template data-i>` per x for the script's read-out, `div.chart-live`, and the Values table in `details.disclosure.chart-values`. An empty chart is the caption and `p.chart-empty` |
| BarChart | `charts/bars-ranked`, `bars-ranked-german`, `bars-grouped`, `bars-grouped-negative`, `bars-empty` | `figure.chart.chart-bars`; ranked (horizontal from zero, an optional marker) or grouped (vertical); a bar's data end is rounded |
| Sparkline, DotPair, ShareBar, HeatTiles | `charts/spark-line`, `spark-one-point`, `spark-empty`, `dot-pair`, `dot-pair-empty`, `share-bar`, `share-empty`, `heat-signed`, `heat-level` | `svg.spark` is decorative (`aria-hidden`: the value is text beside it); the others are `figure.chart` with a text legend or the value as text, never colour alone |
| Delta, MoneyText | `data/value-delta-up-pct`, `value-delta-down-pct`, `value-delta-flat`, `value-delta-cost-down`, `value-delta-money`, `value-delta-german`, `value-money`, `value-money-signed`, `value-money-negative-german` | `span.delta.up\|down\|flat[.ok\|.danger] > svg.icon + span[aria-hidden] + span.sr-only` (the sign and the arrow carry the meaning, the colour follows `Better`); `span.money[.neg]` |
| Stat, Stats | `data/stat`, `stat-full`, `stats` | a tile: label, value, optional delta, note and sparkline; `Stats` is the wrapping row of tiles |
| FilterBar | `data/filter-bar`, `filter-bar-sticky` | a labelled group of the page's filters; sticky below the shell's top (`--sticky-top`) |
| MonthStepper, RangePresets | `data/month-stepper`, `month-stepper-max`, `range-presets` | links (the month or range is in the address); the step past the limit is clamped and the limit is not a link |
| DayGroups, DayGroupList | `maud/day-groups` | rows under day headings that stick; a day without rows is left out |
| DataTable, Table | `widgets/table-span`, `table-row-header`, `table-signed`, `table-hidden-caption`, `maud/table-sort-link` | a spanning cell is `td[colspan]` (stacked: the whole row); a row header is `th[scope=row]` (stacked: `role=rowheader`); a tone is `td.up`, `td.down` or `td.flat`; a hidden caption is `caption.sr-only` without a padded band; a server-sorted header is `th[aria-sort] > a.th-sort` (text and the arrow icon) |
| FileButton, FileDrop | `widgets/file-button`, `file-button-icon`, `file-drop`, `file-drop-multiple`, `file-drop-busy` | a label around a hidden `input[type=file]` (a drop zone or a button look); `aria-busy` while reading; a refusal is named in `role=alert` under the control |
| Shell navigation | `existing/shell-nav-sections`, `shell-nav-more`, `shell-nav-current` | entries behind More are listed twice: in place as `li.nav-extra` (the side navigation, from 900 px) and in the last tab `li.nav-more > details.nav-more-menu > summary.nav-link + ul.nav-more-list` (the phone's bar); the stylesheet shows one of them; the More summary is `aria-current` while one of its entries is. `Page` with `wide` is `div.page.wide` |

Behaviour that the fixtures do not show (tested in the browser, `v060_*.rs`): the chart script's
hover, tap and drag read-out and its keys, the legend toggles, the file input's pick and drop, the
More list closing on Escape (Leptos), and a page at 320, 390 and 1280 px with no overflow.

## 5c. Added in 0.8.0

The chart tips and lead colours are in [charts.md](charts.md) (fixtures `charts/dot-pair-lead`,
`bars-ranked-tips`, `heat-tiles-tips`). The rest:

| Piece | Fixtures | Notes |
|---|---|---|
| Tooltip | `widgets/tooltip`, `tooltip-focusable`, `tooltip-below` | `span.tip-anchor[.tip-below]` holds the trigger and `span.tip[role=tooltip][id]`; `focusable` adds `tabindex="0"` and `aria-describedby` to the anchor; a control inside the trigger is described at run time (Leptos) or by the app (maud `Tooltip::id`); the maud twin shows the tip by CSS (hover, focus-within), the Leptos twin by `.open` and `hidden` (the markup on the host is the same) |
| FactList | `widgets/fact-list` | `ul.fact-list > li.fact-item[.tone-ok\|.tone-warn\|.tone-danger\|.tone-info][title=LABEL]` > icon, `span.sr-only "LABEL: "`, `span.fact-text` |
| Row tone | `widgets/row-tone` | `li.row.tone-ok\|tone-warn\|tone-danger\|tone-info`; no tone is the plain row |
| CheckChips icons | `widgets/chips-icons`, `chips-icons-only` | `label.chip > input.chip-input + svg.icon + span`; icons only: `label.chip.icon-only` with `input[title]`, the icon and `span.sr-only` (0.9.0: the maud `ChoiceChips` and `ChoiceChip::icon` write the same, fixtures compared by both twins) |
| ImageWithFallback icon | `widgets/image-fallback-icon` | the failed frame `span.img-fallback[role=img][aria-label]` holds the named icon |
| Sheet pager | `flows/sheet-pager` | `dialog.sheet.sheet-paged`, in the header `div.sheet-pager` with two `button.icon-btn` (`aria-disabled` at an end) around `span.sheet-position`; a `role=status` live region for the title and the position (Leptos only) |

Not a fixture of the 0.8.0 widget (no state-independent markup): `ScrollMore` is `div.scroll-more >
button.btn.ghost.scroll-more-btn + span.sr-only[role=status]` (empty unless a load failed) (`aria-busy` and `aria-disabled` while a load runs; nothing when
done), asserted by the browser tests in `v080_browse.rs`; from 0.9.0 its idle and busy states are
the fixtures `widgets/scroll-more` and `widgets/scroll-more-busy` (Leptos host test
`contract_widgets/v090_maud.rs`), and the maud twin is section 5f. Behaviour the fixtures do not
show is tested in `v080_tips.rs`, `v080_charts.rs` and `v080_browse.rs`.

## 5d. Added in 0.9.0: buttons that open something, the icon link, the file picker, the action menu

The fixtures are in `tests/contract/widgets/` (and `maud/action-menu`); aba-ui's
`tests/contract_widgets/buttons.rs` and aba-kit's `tests/contract_maud/buttons.rs` compare each with its twin.

| Piece | Fixtures | Notes |
|---|---|---|
| Button, IconButton that open something | `widgets/button-expanded`, `button-expanded-open`, `button-disclosure`, `icon-button-menu` | `aria-haspopup` (`menu`, `listbox` or `dialog`) and `aria-expanded` (`true` or `false`) on the button, each written only when the app sets it; a button that only shows a panel has `aria-expanded` and no popup; the page owns the state (aba-ui `expanded` takes a signal). The maud twins: `Button::haspopup(..).expanded(..)`, the same on `IconButton`; a link (`Button::href`) writes neither |
| IconLinkButton | `widgets/icon-link-button` | `a.icon-btn[href][aria-label][title]` with an icon, the name and the tooltip the same text, as the icon button; Leptos `on_click` leaves no mark; maud `IconLinkButton::new(icon, label, href)` |
| FilePicker | `widgets/file-picker`, `file-picker-camera`, `file-picker-busy` | `label.btn.file-btn > icon? + span + input.sr-only[type=file]`; `accept`, `capture` (`user` or `environment`) and `multiple` only when set, a kind class (`primary`) before `file-btn`; disabled: the input is `disabled aria-busy="true"`; busy (0.11.0, `widgets/file-picker-waiting`): `aria-disabled="true" aria-busy="true"`, the focus stays and no chooser opens; the label looks it in both (`.file-btn:has(input:disabled)`, `[aria-disabled=true]`). Tab reaches the input, the ring is drawn on the label. The Leptos picker clears the input after a pick (the same file twice fires twice) and gives `on_files` the `web_sys::File`s; the maud one takes `.name(..)` for the form that carries the file |
| ActionMenu (Leptos) | `widgets/action-menu-closed`, `action-menu-open` | `div.menu > button.icon-btn.menu-trigger[aria-haspopup=menu][aria-expanded] + div.menu-list[role=menu][aria-labelledby=trigger id][hidden while closed] > button.menu-item[role=menuitem][tabindex=-1]` (`.danger`; `disabled` for an item that is off; an icon before the `span`). Behaviour (browser tests, `v090_menu.rs`): the focus goes to the first item when it opens (the last one for ArrowUp on the trigger), ArrowDown, ArrowUp, Home and End move (wrapping, skipping a disabled item), Escape (the keydown is stopped, so a sheet or a field around does not also close), a press outside, Tab and a choice close it, the focus goes back to the trigger before the app's callback runs, a press outside leaves it where it was pressed (0.11.0: its click is given again once the menu's history step is taken); the list flips above when there is no room below and is moved into the viewport with an 8 px margin (`--menu-x`, `.above`) |
| ActionMenu items (0.11.0) | `widgets/action-menu-choices`, `menu-maud-choices` | a link item is `a.menu-item[role=menuitem][href][tabindex=-1]` (off: `span.menu-item[role=menuitem][aria-disabled=true]`); one choice of several is `[role=menuitemradio][aria-checked]` with `span.menu-check[aria-hidden=true]` last, the Check icon in it when chosen (maud: the same span, and `aria-current="true"` on the chosen one). Behaviour (`v0110_buttons.rs`): an open menu is a history layer (back closes it), the focus leaving the frame closes it, a callback runs after the step back unless `at_once`, Space follows a link item |
| ActionMenu (maud) | `maud/action-menu` | `details.menu > summary.icon-btn.menu-trigger[aria-label][title] + div.menu-list > a.menu-item[href] \| form.btn-form > button.menu-item[type=submit] \| span.menu-item[aria-disabled=true]`; no `role=menu` (the keys would not work without a script: plain links and buttons in a list), `.menu.start` for a trigger at the start of a row |

## 5e. 0.9.0: avatars, tiles and rows

| Piece | Fixtures | Notes |
|---|---|---|
| Avatar `lazy` | `widgets/avatar-lazy` | `loading="lazy" decoding="async"` on `img.avatar` (and on the `img.avatar-picture` of a crop); initials write nothing; without `lazy` no attribute |
| Avatar small sizes | `widgets/avatar-small-sizes` | `.xsmall` (24 px) and `.compact` (36 px) beside `.avatar`, picture and initials; the maud `Avatar` twin is new (no fallback to initials, no colour, no crop: those are script and CSSOM) |
| AvatarStack | `widgets/avatar-stack` | `span.avatar-stack[role=group][aria-label]` (the role and the name only with a label) holding the avatars and, for the people left out, `span.avatar.<size>.avatar-more[role=img][aria-label="n more"]` with the text `+n`; a `span`, so it fits a row's `lead` |
| CoverTiles, CoverTile | `widgets/cover-tile`, `cover-tile-portrait` | `ul.tiles.covers > li > a.tile.with-cover > span.tile-cover (the picture) + span.tile-body (span.tile-name + span.tile-about? + span.tile-badges? of `span.badge`)`; the app's `tint` is CSSOM on `span.tile-cover` (Leptos only, no markup); `CoverTiles label` and the maud `cover_tiles_labelled(label, ..)` write `aria-label` on the `ul`; `CoverShape::Portrait` (maud `cover_tiles_shaped`) adds `.portrait-covers` to the `ul` |
| KeyValueList | `widgets/key-value`, `widgets/key-value-columns` | the kit's `dl.kv > div > dt + dd`; `columns` 2 to 4 adds `.cols-2` to `.cols-4` (a grid of pairs at least 12 rem wide; more than 4 is 4, 0 and 1 the plain list) |
| Row end icon | `widgets/row-end-icon` | `span.row-value` holds the value's text, then ICON, then `span.sr-only` with `end_label` (none without a label); a row with an icon and no text still has its `span.row-value`; the stretched `a.row-main` of a row that is one link covers the value, so the icon never takes the tap |

## 5f. 0.9.0: the maud twins of the browse widgets

| Piece | Fixtures | Notes |
|---|---|---|
| Chips with an icon, icon-only chips | `widgets/chips-icons`, `widgets/chips-icons-only` | the Leptos fixtures of 0.8.0, now compared by the maud `ChoiceChips` too: `label.chip[.icon-only] > input.chip-input + svg.icon + span` (icon-only: `span.sr-only`, and the input's `title` is the chip's own title or its text); a form posts them, no script |
| ScrollMore after a failed load (0.11.0) | `widgets/scroll-more-failed` | the button's text is "Try again" / "Erneut versuchen"; nothing is asked for by itself, and the `span[role=status]` after the button says that loading more did not work. Leptos only: the maud script follows the link when a fetch fails, it has no retry |
| ScrollMore (maud) | `maud/scroll-more`, `maud/scroll-more-busy` | `div.scroll-more[data-list][data-loading][data-margin] > a.btn.ghost.scroll-more-btn[href]`: an `a` to the next page where the Leptos widget (`widgets/scroll-more`, `scroll-more-busy`) has a `button`, the rest the same (the classes, the texts, `aria-busy` and `aria-disabled` and the small spinner while busy). `data-list` is the id of the list's container, `data-loading` the text while a page loads, `data-margin` only when set. `/aba/aba-more.js` fetches the next page; without it the link is a plain link |
| Pager (maud) | `maud/pager`, `maud/pager-first` | `div.sheet-pager` (`role=group` and `aria-label` only with a name) around `a.icon-btn[rel=prev]`, `span.sheet-position` and `a.icon-btn[rel=next]`, each arrow named and titled; at an end `a.icon-btn[role=link][aria-disabled=true]` with no `href` and no `rel`; no live region (the page loads in full) and no dialog: the Sheet's pager is `flows/sheet-pager`. `/aba/aba-pager.js` adds the arrow keys and the swipe |

A maud `Sheet` does not exist and is not built. Behaviour the fixtures do not show is tested in
`crates/aba-browser-tests/tests/v090_maud.rs`: the 44 px chips and their form post, the list
growing by the next page (once per approach, never while busy, the focus kept, the link
followed when the request fails or the page has no such list, the request stopped on `pagehide`)
and the pager's keys and swipe (and what they leave alone).

## 5g. Added in 0.9.0: fields and forms

The fixtures are in `tests/contract/fields/` (and the changed `flows/sheet-pager`); aba-ui's
`tests/contract_fields.rs` and aba-kit's `tests/contract_fields.rs` compare each with its twin.

| Piece | Fixtures | Notes |
|---|---|---|
| ColorField, `Field::color` | `fields/field-color`, `field-color-automatic`, `field-color-plain` | `div.field-group.color-field > label.field[for] + div.color-row > input.color-input[type=color][value=#rrggbb][name] + (label.check-line.color-auto > input[type=checkbox][id=<id>-auto][name=<name>_auto] + span)? ` and the help and error lines; the value is lower case with six digits (a colour the input cannot take is the fallback, black without one); the box is ticked while there is no colour, and it is there only when the app asks for it (the built-in `existing.color_automatic` or its own text) |
| TextField (hidden label) | `fields/field-text-hidden-label` | `label.field.sr-only`, as the select's (the maud field's `hide_label()` was there before) |
| RadioGroup with a control beside an option | `fields/radio-group-trailing` | `div.radio-option > label.radio-card + span.radio-option-trailing > (the app's control)`; without `option_trailing` / `RadioOption::trailing` (and in the row form) the card is written as before, no wrapper |
| EditorFrame, DiscardBar with Save held (Leptos only) | `fields/editor-save-held` | `button.btn.primary[type=submit][aria-disabled=true][aria-describedby]` (no `disabled`: it stays in the Tab order and a press is refused) and `p.discard-hold[role=status]` before `div.btn-row`; nothing of it is written while Save is free, so `flows/editor-dirty` and `flows/discard-bar` are unchanged |
| Sheet with a pager | `flows/sheet-pager` | **changed**: `dialog.sheet.sheet-paged[tabindex=-1]`; the opening focus is the dialog itself |

Behaviour (browser tests, `v090_fields.rs`): picking a colour sets the bind and unticks the box,
ticking it sets `None`, unticking gives the colour picked last; Escape in a `TextField` with
`on_escape` runs it and neither closes a sheet around it nor reaches a window listener; a control
beside a radio option presses nothing but itself and the card chooses nothing but its own option;
a held Save does nothing on a press, on Enter in a field and on a click, and `ask_leave` asks the
bar's question first and runs its callback after Discard.

## 5h. Added in 0.10.0: live displays

The fixtures are in `tests/contract/live/`; aba-ui's `tests/contract_live.rs` and aba-kit's
`tests/contract_maud/live.rs` compare each with its twin. A maud page shows the values it was rendered
with. The states are `aba_core::live::LiveState`: normal (no class), `caution`, `warning`,
`stale`, `no-data`; each but the normal one has a word and an icon.

| Piece | Fixtures | Notes |
|---|---|---|
| Readout, Readouts | `live/readout`, `readout-full`, `readout-fill`, `readout-stale`, `readouts` | `div.readout[.big\|.fill\|.compact][.STATE][role=group][aria-labelledby] > p.live-label + p.live-value + p.live-range? + p.live-state`; `p.live-value > span.live-number > (span.live-size[aria-hidden] + span.live-digits)`, then `span.live-unit?` and `span.live-trend?` (an arrow and its word, `.sr-only`). `.live-size` holds the widest text, hidden, in the same grid place as the digits: it keeps the width. `p.live-state` is empty and as high in the normal state. A missing value or one that is not finite is a dash and `no-data` whatever state is given. Leptos `announce` adds `span.sr-only[role=status]` at the end, empty until a state changed for a second. A `note` is `span.live-note` at the end of the label. `p.live-value` has a class `n-1` to `n-24` (`aba_core::live::room_class`): how many digits wide its text is, by which the stylesheet makes a number smaller that would run out of its place. `.fill` is as high as its box, `.compact` two lines whose state is an icon and a word for a screen reader |
| StatusStrip | `live/strip` | `div.strip[.sticky][role=region][aria-label] > div.strip-values (the compact readouts) + div.strip-end?`. One line from 700 px of its own width; below, two (three for seven or eight values under 340 px). `.sticky` (maud) keeps it at the top of its page; the Leptos frame's slot is `div.shell-body > (div.shell-strip + main)`, and `--strip-h` on `<html>` is its height, which a sticky bar and the toasts at the top stand under (a maud page that has those beside a `.sticky` strip sets `--strip-h` on `:root` itself) |
| LiveChart | `live/chart`, `chart-empty` | docs/charts.md, section 2 |
| GroundTrack | `live/track`, `track-origin`, `track-none`, `track-areas`, `track-moving` | `figure.track[aria-labelledby] > figcaption.track-title + p.sr-only + div.track-plot > svg[role=img] + div.track-zoom?` (two `.icon-btn`, Leptos only; `aria-disabled` at their ends) or `p.track-none[aria-hidden]` while the origin is unknown. With areas, `ul.track-key` follows the plot: `li.track-key-item[.old] > svg.track-key-sample[aria-hidden] (path.track-area.STROKE) + span.track-key-name + span.track-key-old?`. The geometry is `aba_core::track`, in this order: `circle.track-ring`, `circle.track-doubt`, `path.track-dots` (one path for the whole cloud, 300 at most), `path.track-area.STROKE[.old]` (`strong`, `thin`, `dashed`; six at most), `path.track-path`, `path.track-origin`, `path.track-marker.KIND[.old]` (`place` a square, `position` a dot in a ring, `target` a diamond, `moving` an arrow head turned to its course or a hexagon without one; the moving ones first), `path.track-edge.KIND[.old]` (the arrow toward a marker outside the picture), `circle.track-head` (the newest point), `text.track-range`, `text.track-name[.old]` (a marker's, then the origin's, then the arrows'; a moving mark's or an arrow's is left out where it has no room), `path.track-north`, `path.track-scale`. The Leptos one draws at the size it has, so its texts keep their size; the maud one at 320 px and scales. A tile of the Leptos map that did not load has `data-failed` until it did |
| BearingPointer | `live/pointer`, `pointer-arrived`, `pointer-no-target`, `pointer-no-position`, `pointer-big`, `pointer-fill` (0.11.0) | `div.pointer[.big\|.fill][.arrived\|.no-target\|.no-position][role=group][aria-labelledby] > div.pointer-dial[aria-hidden] (svg > circle.pointer-rim + g.pointer-north + g.pointer-arrow, each with a `transform`; an icon in their place in the other states) + div.pointer-words > p.pointer-label + p.pointer-from? + p.pointer-main (span.pointer-state? + span.pointer-way? + span.pointer-far?) + p.pointer-turn`, empty and as high where it does not point. The Leptos one turns by a CSS transform the script sets and the class `turns`; `announce` adds a `span.sr-only[role=status]`. `.big` and `.fill` (0.11.0) add to `p.pointer-main` the class `n-1` to `n-24` (`aba_core::bearing::pointer_room`): how many digits wide its widest unbroken piece is, by which the stylesheet makes the words fit their column. `.fill` is as high as its box (give it a height; 16 rem without one), its words under the dial in a box higher than wide and beside it in a wide one |
| Gauge | `live/gauge`, `gauge-arc`, `gauge-no-data` | `div.gauge[.arc][.STATE][role=group][aria-labelledby] > p.live-label + p.live-value + div.gauge-dial[role=meter][aria-labelledby][aria-valuemin][aria-valuemax][aria-valuenow][aria-valuetext] > svg[aria-hidden]`, then `p.gauge-ends[aria-hidden]` and `p.live-state`. The drawing (`aba_core::gauge`) is SVG attributes only: percentages for the bar, paths and a `rotate(..)` for the arc; `.gauge-track`, `.gauge-zone[.caution\|.warning]` (thicker the stronger, the stronger on top), `.gauge-needle`. The state is the strongest zone's at the value unless the app gives one. Beyond the range the marker and `aria-valuenow` stay at the end, the number says the value. Without a value: no marker and `role=img` in the place of the meter |
| StatusLight, Annunciator | `live/lamps` | `div.lamps[role=group][aria-label] > div.lamp.STATE > span.lamp-light[aria-hidden] (an icon per state) + span.lamp-name + span.lamp-state + span.lamp-age?`; STATE is `off`, `ok`, `caution`, `warning` or `unknown` (`aba_core::live::LampState`). The Leptos panel ends with one empty `span.sr-only[role=status]` for all its lamps (not with `announce=false`); a lamp alone has none. The Leptos lamp counts its time on, from `changed_at` or from the change it saw itself; the maud one shows `.age(seconds)` |
| EventTimeline | `live/timeline`, `timeline-problem` | `div.timeline > ol.timeline-steps[aria-label] > li.timeline-step.STATE[aria-current=step]? > span.timeline-mark[aria-hidden] (an icon per state) + span.timeline-name + span.timeline-time? + span.timeline-plan? + span.timeline-state`; STATE is `waiting`, `current`, `done`, `overdue`, `skipped` or `problem` (0.11.0, fixture `live/timeline-problem`: its mark is square and filled; it is never `aria-current`) (`aba_core::timeline`). `aria-current` is on the first open step, whether current or overdue. A time is `T−0:10` or `T+1:05` (`aba_core::format::relative_time`). Upright below 700 px of its own width, along the line from there. With `announce` the Leptos one ends with two `span.sr-only[role=status]`: the first says the step that became current or overdue (and the last one done when nothing is open any more), the second each step that became a problem, with its time |
| HoldButton (Leptos only: it needs a script) | `press/hold-button`, from 0.11.0 `hold-button-huge`, `hold-button-busy` | `div.hold > button.btn.hold-btn.long-press[aria-describedby] (icon? + span + span.hold-bar[aria-hidden]) + span.hold-hint + dialog.sheet` (the second step, a ConfirmSheet). `holding` on the button while it is held, with `hold-gap` while it is let go within the gap; `again` on the hint after a press that was too short. The bar's time is the custom property `--hold-time`, the part it waits at in a gap `--hold-part`, both set by the script. 0.11.0: with `detail` the `span` ends with `span.hold-detail[id]`, named first in `aria-describedby`; with `holding_label` the label is `span.hold-says > span.hold-label + span.hold-keep`, one on the other, of which the stylesheet shows one; with either the name is `aria-label`, the label. `hold_key` writes `aria-keyshortcuts`. Only busy: `aria-disabled`, not `disabled` |
| Button, IconButton with `on_long_press` (Leptos only) | `press/button-long-press`, `press/icon-button-long-press` | the button of section 2 with the class `long-press` and `aria-keyshortcuts="Shift+F10"` |
| PictureViewer (Leptos only) | `pictures/picture-viewer`, `picture-viewer-one` | `div.photos[role=group][aria-label] > button.photos-open[aria-haspopup=dialog] (the picture, or its fallback, + span.sr-only) + div.photos-bar? (two `.icon-btn` around `p.photos-count[role=status]`) + p.photos-caption? + dialog.photos-full[aria-label]`. The dialog is filled while it is open: `div.photos-top` (zoom out, zoom in, `a.icon-btn.photos-save[download]?`, `.photos-close`), `div.photos-stage[.zoomed][.held] > div.photos-move` (the script sets its `transform`; in it `img.img`, with a larger version also `img.img.photos-large[.coming]` and `span.spinner.photos-wait` until it has loaded, or `span.img-fallback`), `div.photos-foot` (the arrows, the caption, `div.photos-extra?` for the app's footer), then `div.toasts` when the app has toasts. An arrow at the end of the row and a zoom button at its limit are `aria-disabled`, not `disabled`: the focus stays |
| PictureViewer `strip` (Leptos only) | `pictures/picture-strip` | `div.photos[role=group][aria-label] > div.photos-frame (div.photos-strip > button.photos-place[aria-haspopup=dialog][tabindex] per picture (the picture, with `width` and `height` when known, + span.sr-only) + span.photos-side + span.photos-side.next, each an `.icon-btn`) + div.photos-dots (span.photos-dot[.now][aria-hidden] per picture + span.sr-only[role=status])`, above five pictures `p.photos-count.photos-tag[role=status]` in the frame instead of the dots, `+ p.photos-caption? + dialog.photos-full[aria-label]`. The one picture shown is the Tab stop |
| FullScreenPictures (Leptos only) | (the dialog of the two above) | `dialog.photos-full[aria-label]`, empty and without `tabindex` while closed |
| PictureStrip (maud only) | `maud/picture-strip` | `div.photo-strip[role=group][aria-label] > figure.photo-strip-item > a[href] > img.img`, then `figcaption (span.photos-count + span?)`: a row that snaps to one picture at a time, each a link to its larger version |

Behaviour (browser tests, `v0100_live.rs`): over thirty values at ten a second no piece of a readout
moves or changes its size (of a gauge only the marker moves) and no live region changes; a state that lasts less than a second is not
said, one that lasts is said once. The
changes of a panel's lamps within a second are one sentence, a lamp that is back where it was says
nothing.

The held button (`v0110_hold.rs`): after every `on_start` comes exactly one `on_hold` or one `on_release`,
whatever is pressed, switched, scrolled or removed in between. A page-wide key ends with the key, on
Escape and when the window loses the focus or the tab goes to the background, and with nothing else.
The class `practice-area` on an element of the app's is the frame around a rehearsal (`.btn.practice`).

## 5i. Added in 0.10.0: tools around live values

The fixtures are in `tests/contract/tools/` (aba-ui's `tests/contract_tools.rs`); the maud twins that
differ have theirs in `tests/contract/maud/` (aba-kit's `tests/contract_maud/tools.rs`). The CSS is
`assets/theme/59-tools.css`. What needs a script (a cursor, a slider's marks, a sensor, a sound, the
screen) has no maud twin.

| Piece | Fixtures | Notes |
|---|---|---|
| GroundTrack with `map` | `tools/track-map`, `maud/track-map` | `div.track-plot.map` holds `g.track-map > image.track-tile[href]` first, and `p.track-credit` (a link with an address) stands under the plot. The Leptos plot is also `role=group`, `tabindex=0` and `aria-describedby` a `p.sr-only` that names the keys, has a third button ("Show everything", `aria-disabled` while nothing was moved) and the class `held` while a finger is on it. Without `map` the markup is that of section 5h. A missing tile draws nothing: the plot's ground shows |
| LiveChart with `cursor` | `tools/chart-cursor` | docs/charts.md, section 2 |
| ChartZoomBar | `tools/chart-cursor` | `div.chart-zoom[role=group][aria-label]` with five `.icon-btn` (earlier, zoom out, zoom in, later, everything; `aria-disabled` at their ends; with `follow` a sixth, "stay at the newest", with `aria-pressed`), `span.chart-zoom-range` and `span.sr-only[role=status]`, which a press writes |
| Scrubber | `tools/scrubber`, `scrubber-plain` | `div.field-group.scrub > div.scrub-head (label.field + output.slider-value) + div.scrub-track > svg.scrub-marks[aria-hidden] (rect.scrub-band?, line.chart-mark and text.chart-note per mark) + input.slider[type=range][aria-valuetext] + div.scrub-tools`: two `.icon-btn` when there are marks; with `range` two `.btn`, a third `.icon-btn` and `span.scrub-range[role=status]`. The marks keep half a thumb (8 px) free on both sides, so a mark stands over the thumb that is at it |
| AccessButton | `tools/access` | `div.access.STATE > button.btn[aria-pressed] + p.access-state[role=status] (icon? + span)`; STATE is `not-asked`, `asking`, `granted`, `refused`, `unavailable` or `not-secure`; pressed while it listens, so also while a position is `unavailable` for the moment |
| KeepAwake | `tools/keep-awake` | `div.awake.STATE > the switch? + p.access-state[role=status]`; STATE is `off`, `held`, `refused` or `unavailable` |
| FullScreenButton | `tools/full-screen` | `div.access.full-screen > button.btn[aria-pressed] + p.access-state[role=status]`, empty and as high until the browser refuses |
| SoundControls | `tools/sound` | `div.sound[role=group][aria-label] > the switch + the slider + button.btn + p.access-state[role=status]` |
| LogTail | `tools/log`, `log-empty`, `maud/log` | `div.log[role=group][aria-label] > div.log-tools (the search field? + .icon-btn) + div.log-lines[role=log][aria-live=off][aria-label][tabindex=0] > div.log-line* or p.log-none`, then `div.log-foot (span.log-state + button.btn?)`. The maud one is `div.log > div.log-lines.from-end > div`, which starts at its end without a script |
| CheckList | `tools/check-list`, `maud/check-list`, `maud/check-list-shown` | `div.checks[role=group][aria-label] > p.checks-left[role=status] + ol.checks-list > li > button.check-item[role=checkbox][aria-checked] (span.check-box[aria-hidden] + span.check-name + span.check-time)`, then the reset as a confirm-in-place. An item whose turn it is not is `aria-disabled` (maud: `disabled`). The maud one is a form with `method=post`: an item posts `item=NUMBER` (from 0), the reset button `reset=1`; without an address every item is `disabled` |
| QrCode | `tools/qr-code`, `qr-code-too-long` (twins), `tools/qr-code-copy`, `maud/qr-code` | `figure.qr > svg.qr-code[role=img][aria-label] (rect + path, `fill` attributes black on white in every theme) + figcaption.qr-caption? + div.qr-text? (code, and in Leptos button.btn + p.qr-said[role=status], the button's label kept at the room of "Copied", 0.12.0)`, or `p.qr-none` in the picture's place. The quiet zone of four modules is in the picture; a module is at least 3 px where there is room |
| LegibilitySwitch | `tools/legibility-switch` | a switch; it puts the class `legible` on `<html>` (docs/themes.md, section 7) |

Behaviour (browser tests, `v0100_map.rs` and `v0100_tools.rs`): a sensor is asked by a press only;
two sound cues never overlap; a log that somebody scrolled up stays where it is; a pointer on one
chart reads all that share its cursor and nothing moves.

## 5j. 0.11.0: a thing drawn to scale from the side

The fixtures are in `tests/contract/sideview/`; aba-ui's `tests/contract_sideview.rs` and aba-kit's
`tests/contract_maud/sideview.rs` compare each with its twin. The geometry, the places of the labels
and the sentence are `aba_core::sideview`; both twins write attributes and percentages only, so the
maud one needs no script. The CSS is `assets/theme/59-sideview.css`.

| Piece | Fixtures | Notes |
|---|---|---|
| SideView | `sideview/sideview`, `sideview-lying`, `sideview-standing`, `sideview-empty` | `figure.sideview.auto\|lying\|standing > figcaption.live-label + div.sideview-draw.lying[aria-hidden]? + div.sideview-draw.standing[aria-hidden]? + p.sr-only`. `auto` (no direction given) holds both drawings and the stylesheet shows the standing one where the figure is narrower than 500 px. Lying: `svg.sideview-flags?` (the labels above) `+ div.sideview-plot (svg.sideview-shape[viewBox] > path.sideview-line.outside\|inside\|highlighted[.closed], and over it svg.sideview-over: line.sideview-leader, svg.sideview-mark[x][y] > path.sideview-ring + path.sideview-ink?) + svg.sideview-flags?` (below) `+ svg.sideview-ruler`. Standing: `div.sideview-stand > svg.sideview-ruler + div.sideview-plot + svg.sideview-flags`. The viewBox has one unit for both directions. `p.sr-only` is the sentence: the title, the length, each mark's place from the tip and the distance between neighbours. Without anything to draw, `p.sideview-empty.muted` takes the drawings' place |

## 5k. 0.11.0: rows, disclosures, tiles, a colour key, two fields

| Widget | Fixtures | Notes |
|---|---|---|
| Row body | `widgets/row-body` | `div.row-body` inside `.row-main`, after `span.row-title` and before `span.row-meta`, so the stretched target of a whole-row link or button covers it; blocks, nothing to click |
| Row value in the description | `widgets/row-link`, `row-end-icon`, `row-button` | a whole-row `a.row-main` or `button.row-main` has `aria-describedby` to the `id` of its `span.row-value`, when the value has text or its icon a label; other rows have neither |
| Disclosure line | `widgets/disclosure-line` | `summary > (title or h2..h6) + span.badge? + span.disclosure-line`, outside the heading; an empty line is none |
| Tile as a card | `widgets/tile-detailed` | with a heading, markup for the name, badges or content: `a.tile.detailed[aria-labelledby][aria-describedby]` (planned: `div.tile.detailed.planned`), `h2..h6.tile-name` or `span.tile-name`, then `div.tile-more` (`span.tile-about?`, `div.tile-badges?`, the content); markup for the name is `span[aria-hidden=true] + span.sr-only` |
| Stat link and button | `data/stat-link`, `widgets/stat-button` | with an href `a.stat`, with a click `button.stat` (Leptos only); the parts are then `span`s with the same classes |
| ColorKey | `widgets/color-key` | `ul.color-key[aria-label?] > li > span.key-mark.<s-N\|key-ok\|key-warn\|key-danger\|key-info>.<solid\|dashed\|outline>[aria-hidden=true] + span.key-text` |
| FieldPair, field_pair | `widgets/field-pair` | `div.field-pair` around the two fields |

## 5l. 0.11.0: rows that keep their record, meter texts, Markdown tables

| Piece | Fixtures | Notes |
|---|---|---|
| DataTable, DayGroupList with `key` | `widgets/table`, `table-sorted`, `maud/day-groups` | the same markup; the key decides which element a record keeps, nothing shows it |
| DataTable, Table without rows | `widgets/table-empty` | `tbody > tr > td.table-empty[colspan=<columns>]` ("Nothing to show" or the app's words); stacked: the row and cell with their roles |
| ProgressBar, Meter | `widgets/meter-plain`, `meter-label-view` | without a value text the bar says the percentage and the meter the number (the language's decimal separator, at most two decimals) as `.progress-value` and `aria-valuetext`; a label with markup is `span.progress-label > span[aria-hidden=true]` (the markup) `+ span.sr-only` (the plain label, so it names the bar) |
| Markdown | `flows/markdown-row-headers`, `markdown-id-prefix` | `row_headers`: the first cell of each body row is `th[scope=row]` (an alignment class stays); `id_prefix`: every heading and footnote id, and the block's links to them, carry it after `md-` |

## 5m. Added in 0.12.0

| Piece | Fixtures | Notes |
|---|---|---|
| Notice over everything | `widgets/notice-over`, `maud/notice-over` | written: `span[hidden] > div.notice.<kind>[.big].over` (the notice of section 2, without a role). Mounted, the inner element is moved into the page's one `div.over-layer[popover=manual][.legible] > span.sr-only[role=alert] + span.sr-only[role=status] + div.notice.over...`, the last child of the topmost open dialog of the kit, else of the element that is full screen, else of `body`; the first such notice makes the layer, the last one removes it; without popovers in the browser it has no `popover` attribute. The two regions are empty but for what is being said. The maud twin is `div.over-layer > div.notice.<kind>.over[role]` in its place in the page, without a script; a page has one such layer, so several go into one with `over_layer`. CSS: `assets/theme/61-over.css`, moved with `--over-top`, `--over-bottom` and `--over-width` on `:root` |
| Readout with `on_click` (Leptos only) or `href` | `live/readout-press`, `readout-press-compact`, `readout-link`, `readout-link-state` (note, trend and state in the name) | `div.readout.pressable[.SIZE][.STATE] > button.readout-press[type=button][aria-label][aria-haspopup]?` or `a.readout-press[href][aria-label]`, and in it the parts of a readout with the same classes as `span`s: `span.live-label + span.live-value + span.live-range? + span.live-state`. The `div` has no role and no name; `aria-label` is `aba_core::live::press_name`. With `announce` the `span.sr-only[role=status]` is the second child of the `div`, never in the button. The focus ring is the `div`'s outline |
| Readout with `widest_of`, `widest_unit` | `live/readout-words`, `readout-unit-room` | in `span.live-number` one `span.live-size[aria-hidden]` per word that is not blank, then one for the widest number when there is one, then `span.live-digits`. `.live-value` has the class `words` while a text is shown: it begins at the start and is cut with an ellipsis. The room class counts the widest word by its letters' width (`words_room_class`), never the shown one. The unit is `span.live-unit.kept > span.live-size[aria-hidden] + span.live-unit-now`, which is empty while there is none |
| LiveChart `fill`, `head` | `live/chart-fill` (Leptos only), `live/chart-no-head` (twins) | `.chart.chart-now.fill` adds `div.chart-least[aria-hidden]` in the grid; without its head the caption and legend carry `.sr-only` (docs/charts.md, section 2) |
| DataTable, Table with widths | `widgets/table-fixed` | with a width on any column: `table.table.fixed.least-N` and, after the caption, `colgroup` with one `col` per column, `col.ch-N` for a column with a width (1 to 40) and no class for one without; `least-N` is `least-16` to `least-200` in steps of 8 (`aba_core::table`). A cell of a one-line column is `.one-line` (the row header's `th` too), and a text cell carries its whole text as `title` (not an empty one, not one of markup). Without widths and `one_line` the markup is as before. The stacked phone layout hides the `colgroup` and still cuts the lines |
| AnswerLight | `live/lamp-answer`, `lamp-big` | `div.lamp.answer.STATE[.big]` with `span.lamp-light[aria-hidden]` (a tick, a cross or the sign of the unknown), `span.lamp-name`, `span.lamp-state > span.lamp-words > span.lamp-size[aria-hidden]` (yes, no, not known) `+ span.lamp-word`, and `span.lamp-age`, always there and empty without a time. STATE is what the answer means (`yes`, `no`; none is `unknown`). In an Annunciator a change is said with the word that shows |
| StatusLight in the big size | `live/lamp-big` | the lamp of section 5h with the class `big` |
| Badge, Button with `widest_of` | `widgets/badge-widest`, `widgets/button-widest`, `widgets/button-widest-busy` (Leptos only) | `span.kept > span.kept-size[aria-hidden]* + span.kept-now` in the badge after its icon, or as the button's label `span`; empty and blank words are skipped, and without a word the markup is as without the prop. All in one grid place (CSS), the present word centred. A busy button without an icon: `span.kept.kept-busy > ... + span.spinner.small`, the word at opacity 0 |
| QrCode with `size` | `tools/qr-code-size`, `tools/qr-code-size-empty` (twins) | `svg.qr-code` with that `width` and `height`; without a code `div.qr-square > svg.qr-blank[aria-hidden] (the same width and height, a dashed edge) + p.qr-none` over it |

Behaviour (browser tests, `v0120_over.rs`): nothing in the page moves and the focus stays when the notice
comes; its buttons work over a sheet, over a second one and over the pictures' full screen; a press on it
closes no sheet; it is said once, also when a sheet opens or closes under it (a sentence that stood
for less than half a second before is said again in the new place); the focus goes back where it came
from when it goes with the focus in it.

## 5n. Added in 0.13.0

| Piece | Fixtures | Notes |
|---|---|---|
| `ui` on Button, IconButton, LinkButton, IconLinkButton (maud: Button, IconButton, IconLinkButton) | `widgets/button-ui-name` (both twins) | `data-ui="NAME.CHECK"` on the button or link itself (also the disabled `span[role=link]`), written last; no attribute without it. NAME: `a-z`, `0-9`, `-`, 1 to 24 characters; CHECK: four hex digits (`Word::from_mark`). The accessible name does not change |
| Navigation: the settings entry, five places, icons | `existing/shell-nav-settings`, `shell-nav-five`, `shell-nav-icons` (both twins) | the settings entry is drawn last, whatever its place in the app's list, with `li.nav-sep` above it; it has the gear and the word of the frame's (maud: the page's) language. `aba_core::nav` decides for both twins which entries are `li.nav-extra` and listed again behind More: the app's own marks, with five places (`five_places(links)`, `.five_places()`) every entry after the first four of the others when there are more than five places, and the settings entry whenever anything else is behind More. An entry with an icon has `svg.icon` before `span.nav-label`; with any icon the More summary has `Icon::DotsHorizontal`; `brand_icon` puts `svg.icon` in `a.brand` before the app's name |
| LivePart (maud only) | `maud/live-part` | `div.live-part[data-live=KEY][data-say?] > content`: a piece of a server page that `/aba/aba-live.js` puts in again when the server's version of it changed (only its children; the `div` stays). The key is a short word, unique on the page; `data-say` only with words (`.say`). Not inside a `p` or another part |
| LivePage (maud only) | `maud/live-page` | `div.live-page[data-made][data-every][data-stale][data-stale-text] > p.live-page-line (svg.icon + span.live-page-text) + span.sr-only[role=status]`, once per page: when the page was made (Unix seconds), the seconds between rounds (30, at least 5), the age from which it says it is old (180, at least 120) and the line's words with `{n}` for the minutes. The line has its room from the start; its sign is unseen and its words empty while the page is fresh; when old, the script fills the words and sets `.stale` on the `div`. The script's status region says a part's `data-say` when it changes and the line once when it begins |
| PageHead | `widgets/page-head`, `page-head-title`, `page-head-beside`, `page-head-hidden`, `page-head-german` (twins) | `div.page-head.with-line[.beside][.no-title] > a.page-head-back[href][aria-label="Back to NAME"]? > (ICON + span NAME)`, then `div.page-head-line > h1[.sr-only]? + div.page-head-actions?`, then `p.sub?`. The actions' `div` is there whenever the app gives actions, also empty; `p.sub` whenever it gives a line, also blank. Always one `h1`. `.page-head` with a `h1` and a `.sub` by hand is as before |
| OfflineNote with `one_line` (Leptos only) | `flows/offline-line` | `div.offline-note.one-line[role=status]`, 44 px high also while empty; offline: `ICON + span[title] TEXT + button.icon-btn[aria-label][title]` (the button only with a retry). For 5 s after the line goes: `span.sr-only` "You are online again." |
| AppFrame with `offline_note` | `flows/offline-line-frame` | `div.frame-note > div.offline-note.one-line`, the first child of `main`; not in a `full_screen` view |
| AppFrame with `one_screen` | `flows/app-frame-one-screen` | the class `one-screen` on the shell, not beside `full-screen`; no other change |
| The start | (README, "The start") | `div#aba-start.frame-start[role=status]` in the app's `index.html`, inside it the spinner's two spans; AppFrame removes it. With `ready` false `main` holds `existing/spinner` in place of the children |
| StatusLight, AnswerLight with `href` | `live/lamp-link` | the root is `a.lamp[.answer].STATE[.big][href][aria-label]` with the spans of a lamp inside; `aria-label` is "label, shown word" (`aba_core::live::press_name`), without the time. A Leptos lamp with `announce` and no panel around it: `div.lamp-row > a.lamp + span.sr-only[role=status]`, never the region in the link (without `href` the region is the block's last child). The name stands still while the link holds the focus |
| StatusLight, AnswerLight `bare` | `live/lamp-bare` | `span.lamp[.answer].bare.STATE` with the spans of a lamp, its `span.lamp-age` `aria-hidden`; no size class, no role, no region. `href` wins over `bare` |
| Disclosure with a lamp as its line | `widgets/disclosure-lamp` | `details.disclosure > summary > [h2 to h6 >] span.lamp.bare...`: phrasing content only (Leptos `title_view`; maud `Disclosure::new` takes any `Render`) |
| The usage log's page `/aba/log` (`aba_kit::uilog`, server only) | none: a whole page, checked by `tests/uilog.rs` and `v0130_uilog_page.rs` | `main#main.main > div.page > h1 + p + form[method=post][action="/aba/log/on" or "/aba/log/off"] > button.btn` then `p.muted` (where), `p` (today), `p > a.btn[href="/aba/log/mine"][download]`, `details.disclosure` with `pre.log-lines.log-line`, and `details.disclosure` with a form of `button.btn.danger[name=what]` per delete. No script; the person's look and language as `/aba/theme` |
| Row with `meta_lines` | `widgets/row-lines` | `span.row-meta.lines-N[title]`, N from 1 to 4, there also without a text (then without a `title`); the title is the text of the markup |
| UiLogSection (Leptos only) | `flows/usage-log`, `usage-log-on`, `usage-log-elsewhere` | `section.settings-section > h2 + p (what) + div.btn-row > button.btn + p (where) + p.lines-2 (numbers) + div.btn-row > a.btn[href="/aba/log"][rel=external] + div.btn-row.uilog-send > button.btn? + p.lines-2[role=status][tabindex=-1]`. Elsewhere: `h2 + p + p.lines-2 + div.btn-row.uilog-send + p.lines-2[role=status]`. The send row keeps 44 px without a button |
| `ui_log_section(lang, page)` (maud only; `UiLogSection` without its switch) | `maud/usage-log`; without `page`, the start of `flows/usage-log-elsewhere` | `section.settings-section[aria-labelledby] > h2 + div.btn-row > a.btn[href="/aba/log"]` with `page`; `h2 + p` without it, and nothing at all while the device does not record |
| `ui::quiet(content)` | none: a unit test | `div.ui-quiet` (`display: contents`) round the content |
| A `Shell` page while the device records (`theme::with_look`, `log_asks`) | none: `src/theme.rs` | `html[data-route]` and, last in `head`, `script[src="/aba/aba-log.js"][defer][data-kit]` (`[data-asks]` behind `log_asks`); without the mark the page is unchanged |
| Row, Sheet with `ui` (Leptos only) | none: `contract_flows/v0130_uilog.rs` | `data-ui="name.check"` on `a.row-main` or `button.row-main`, and on `dialog.sheet`; without the prop no attribute |
| DataTable, Table with `lines` | `widgets/table-lines` | `td` (or the row header's `th`) `> span.lines-N[title]`; the cell keeps its class, role and `data-label`. A text cell has the `title`, an empty one and a Leptos view column's none; a maud cell of markup has its text. `one_line` and `lines` take each other's place, and `lines-1` looks as `.one-line` |
| HoldButton with `control` (Leptos only) | `press/hold-button-control` | `span.hold-hint.with-room > span.hold-room[aria-hidden] + span.hold-now`, then `span.sr-only[role=alert]`, empty. `hold-room` is the usual hint in bold, unseen: it makes the room, two lines at least; `hold-now` is what is read. Ended by the program: `said` on the hint, the reason in `hold-now` with the same `title`, and in the alert (not when the sign says it). `--hold-lines` on the hint is set by the script. Without `control` the hint is as before |
| The sign of a key held over a sheet (Leptos only) | (browser test) | `div.notice.error.big.over.hold-over` in the layer, `info` for a kind without danger, with `practice-area` for a rehearsal: the label as title, `hold_over` as text, then `span.hold-bar.runs[aria-hidden]` (`hold-gap` in a gap; without `runs` once the hold is over). Only while a dialog covers a button that is held with `hold_key_over_sheets`, and for the time its hint or its reason stands. Its `--hold-part` and `--hold-time` are set by the script |
| Quiet, the Leptos side of `ui::quiet` | none: a test in `uilog/mod.rs` | `div.ui-quiet > content`, `display: contents`: the usage log records nothing that starts in it. |
| AppFrame with `ui_routes`, `ui_log`, `ui_log_asks` | none | no change of the markup |

Behaviour (browser tests, `v0130_head.rs`, `v0130_one_screen.rs`): the actions stand in the same column
whatever the title's length, and nothing moves when an action, the line below or the offline line comes;
the offline line and the return are said once each and a navigation says neither; a focus on its button
goes to `main` when it goes. One screen high on a phone: the document does not scroll, `main` stands
between strip and bar and starts at its top after a navigation.

## 6. Which fixture each maud twin matches

| Twin | Fixtures |
|---|---|
| toast (CSS-only) | `maud/toast-flash`, `maud/toast-flash-error`, `maud/toast-flash-top` |
| error box | `existing/error-box`, `maud/error-box-link` |
| spinner | `existing/spinner` |
| progress, meter | `widgets/progress`, `widgets/progress-indeterminate`, `widgets/meter`, `widgets/progress-warn`, `widgets/progress-thin`, `widgets/progress-decorative`, `widgets/progress-announced`, `widgets/meter-hidden-label`, `widgets/meter-plain`, `widgets/meter-label-view` |
| page head (0.13.0) | `widgets/page-head`, `widgets/page-head-title`, `widgets/page-head-beside`, `widgets/page-head-hidden`, `widgets/page-head-german` |
| card head, row list, tiles | `widgets/card-head`, `widgets/row-list`, `widgets/row-list-actions`, `widgets/row-list-current`, `widgets/row-list-quiet`, `widgets/tiles`, `widgets/row-end-icon` |
| avatar, avatar stack (0.9.0) | `widgets/avatar-initials`, `widgets/avatar-image`, `widgets/avatar-fill`, `widgets/avatar-whole`, `widgets/avatar-lazy`, `widgets/avatar-small-sizes`, `widgets/avatar-stack` |
| cards with a cover, key and value list (0.9.0) | `widgets/cover-tile`, `widgets/key-value`, `widgets/key-value-columns` |
| notice | `widgets/notice-warn`, `widgets/notice-error-announced`, `widgets/notice-flash`, `widgets/notice-info`, `maud/notice-over` |
| empty state | `widgets/empty-state` |
| disclosure | `widgets/disclosure`, `widgets/disclosure-open`, `widgets/disclosure-heading`, `widgets/disclosure-count-label` |
| badge | `widgets/badge`, `widgets/badge-ok-icon`, `widgets/badge-title`, `widgets/badge-breaks`, `widgets/badge-widest` |
| chips (static) | `widgets/chips-static`, `widgets/chips-highlighted` |
| chips that act | `widgets/chips-check-options`, `widgets/chips-radio-options`, `widgets/chips-icons`, `widgets/chips-icons-only` |
| radio group | `widgets/radio-group-row`, `widgets/radio-group-quiet` |
| buttons | `widgets/button-widest`, `widgets/button-link-off`, `widgets/icon-button-badge`, `widgets/icon-button-badge-many`, `widgets/icon-button-pressed`, `widgets/link-button-face`, `widgets/menu-maud-choices`, `widgets/button-named`, `widgets/link-button-named`, `widgets/link-button-download`, `widgets/button-autofocus`, `widgets/button-disclosure`, `widgets/button-expanded`, `widgets/button-expanded-open`, `widgets/button-face`, `widgets/button-face-named`, `widgets/button-practice`, `widgets/file-picker`, `widgets/file-picker-busy`, `widgets/file-picker-camera`, `widgets/icon-button-menu`, `widgets/icon-link-button` |
| button form | `maud/button-form`, `maud/button-form-icon` |
| field rows | `existing/field-text`, `existing/field-number-unit`, `existing/field-number-maxlength`, `existing/field-number-width`, `existing/field-select`, `existing/field-textarea`, `existing/field-switch`, `existing/field-date-range`, `existing/field-text-keyboard`, `existing/field-textarea-keyboard`, `existing/field-text-native-required`, `existing/field-select-groups`, `existing/field-select-hidden-label`, `existing/field-checkbox-label-view`, `existing/field-label-aside`, `maud/field-file` |
| message page | `flows/message-not-found`, `flows/message-fault`, `flows/message-no-access`, `flows/message-secondary`, `flows/message-no-home-extra` |
| table | `widgets/table`, `widgets/table-footer`, `widgets/table-row-class`, `widgets/table-stacked`, `widgets/table-empty`, `widgets/table-fixed` (0.12.0) |
| rating (shown) | `widgets/star-rating-readonly` |
| Markdown | `flows/markdown`, `flows/markdown-heading-ids`, `flows/markdown-heading-links`, `flows/markdown-external-links`, `flows/markdown-task-lists`, `flows/markdown-text-hook`, `flows/markdown-footnotes`, `flows/markdown-html-comments`, `flows/markdown-address-hook`, `flows/markdown-row-headers`, `flows/markdown-id-prefix` |
| settings section, theme section | `flows/settings-section`, `flows/settings-theme`, `maud/settings-theme-german` |
| action menu | `maud/action-menu` |
| parts that refresh in place (0.13.0, maud only) | `maud/live-page`, `maud/live-part` |
| end-of-list link, pager (0.9.0) | `maud/scroll-more`, `maud/scroll-more-busy`, `maud/pager`, `maud/pager-first` (and the Leptos `widgets/scroll-more`, `widgets/scroll-more-busy`) |
| colour field, hidden text label, radio option with a control | `fields/field-color`, `fields/field-color-automatic`, `fields/field-color-plain`, `fields/field-text-hidden-label`, `fields/radio-group-trailing` |
| ThemePicker form | `themes/theme-picker`, `themes/theme-picker-own`, `themes/theme-picker-plain` |
| ground track on a map, QR code, log, check list (0.10.0) | `maud/track-map`; `tools/qr-code`, `tools/qr-code-too-long`, `tools/qr-code-size`, `tools/qr-code-size-empty`, `maud/qr-code`; `maud/log`; `maud/check-list`, `maud/check-list-shown` |
| picture strip (0.10.0, maud only) | `maud/picture-strip` |
| event timeline (0.10.0) | `live/timeline` |
| status light, annunciator (0.10.0), answer light and the big size (0.12.0) | `live/lamps`, `live/lamp-answer`, `live/lamp-big` |
| lamps as links and without a box, a lamp as the line of a fold, rows and cells of fixed lines (0.13.0) | `live/lamp-link`, `live/lamp-bare`, `widgets/disclosure-lamp`, `widgets/row-lines`, `widgets/table-lines` |
| gauge (0.10.0) | `live/gauge`, `live/gauge-arc`, `live/gauge-no-data` |
| row body, disclosure line, card without a cover, Stat link, colour key, field pair (0.11.0) | `widgets/row-body`, `widgets/disclosure-line`, `widgets/tile-detailed`, `data/stat-link`, `widgets/color-key`, `widgets/field-pair` |
| side view (0.11.0) | `sideview/sideview`, `sideview/sideview-lying`, `sideview/sideview-standing`, `sideview/sideview-empty` |
| status strip (0.10.0) | `live/strip` |
| live chart, ground track, bearing pointer (0.10.0) | `live/chart`, `live/chart-empty`, `live/chart-no-head` (0.12.0); `live/track`, `live/track-origin`, `live/track-none`; `live/pointer`, `live/pointer-arrived`, `live/pointer-no-target`, `live/pointer-no-position` |
| readout, readouts (0.10.0) | `live/readout`, `live/readout-fill`, `live/readout-full`, `live/readout-stale`, `live/readouts`, from 0.12.0 `live/readout-link`, `live/readout-link-state`, `live/readout-words`, `live/readout-unit-room` |

