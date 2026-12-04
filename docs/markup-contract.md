# The markup contract (0.4.0)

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

Folders by area: `existing/` (the widgets of 0.3), `widgets/` (the new widgets), `flows/`,
`themes/`, `maud/` (markup only a server-rendered page has). A changed fixture changes the Leptos
widget and its maud twin in the same commit; section 6 says which fixture each twin matches.

## 1. The widgets of 0.3

| Widget | Fixture | Notes |
|---|---|---|
| Spinner | `existing/spinner` | `role="status"`; the text is the built-in `existing.loading` unless the app passes one |
| ErrorBox | `existing/error-box`, `existing/error-box-details-retry` | `role="alert"`; the retry is a `button.btn` with the Refresh icon and `existing.retry`; the maud twin's retry is a link (`maud/error-box-link`) |
| ToastArea and toasts | `existing/toast-area` | the area `div.toasts[role=status][aria-live=polite]` (`.top` for the top place); an error toast carries `role="alert"`; the x is `button.icon-btn[aria-label][title]` with `existing.dismiss`; the action `button.toast-action`. Behaviour: the timer pauses while the pointer is over a toast or the focus is in it, and runs on after; a swipe sideways dismisses |
| TextField | `existing/field-text` | label `for` the control, the required star `span.req[aria-hidden]`, `aria-required` (never the native `required`), `aria-invalid` with an error, `aria-describedby` = help id and error id of the lines that show, the error line `p.field-error[role=alert]`, `name` and `value` attributes |
| NumberField | `existing/field-number-unit` | a negative value is kept (`-`), a unit suffix sits in `div.input-unit` as `span.unit` named by `aria-describedby` |
| Select | `existing/field-select` | `option[selected]` for the value; the empty choice `option[value=""]` with the app's text |
| TextArea | `existing/field-textarea` | the value as its text |
| Checkbox / switch | `existing/field-switch` | the input stays (keyboard, screen reader), `role="switch"` for the switch look, `span.toggle-track[aria-hidden]` |

Behaviour without a fixture of its own (tested in the browser):
- Tabs: the ARIA tabs pattern: `div.tabs[role=tablist][aria-label]`, each `button.tab[role=tab]`
  with an id, `aria-selected`, `aria-controls` = its panel's id and `tabindex="0"` on the selected
  tab, `"-1"` on the others; the panel `div[role=tabpanel][aria-labelledby=tab id][tabindex=0]`;
  ArrowLeft/ArrowRight move and select (wrapping), Home and End go to the ends. The "marked" dot
  also says so in text (`span.sr-only`), not by colour alone.
- Segmented: as in 0.3 (`fieldset.segmented > legend + div.segmented-options > button[aria-pressed]`),
  each option button may carry an extra class (`class` per option).
- ConfirmSheet: opens with the focus on the safe button (cancel); Escape and the back gesture
  cancel.
- Leptos Shell: sets `document.title` (`<title> · <app>`, the maud shell's form) and
  `<html lang>`, moves the focus to `main#main` after a navigation; the navigation may hold section
  headings and separators: `li.nav-section > span.nav-heading` (a heading text, not a link) and
  `li.nav-sep[role=separator][aria-hidden=true]`, shown from 900 px. The maud shell has no
  sections yet (its `NavLink` is a plain struct of `href` and `label`); the shell without
  sections is the same in both, which `markup.rs` checks in German and English.

## 2. New widgets

| Widget | Fixtures | Notes |
|---|---|---|
| Button | `widgets/button`, `button-primary-icon`, `button-busy`, `button-submit-danger`, `button-pressed` | `button.btn` + kind class (`primary`, `danger`, `ghost`, `danger-text`, size `big`); the label in a `span`, an optional icon before it; `type="button"` unless it submits; busy: `disabled aria-busy="true"` and `span.spinner.small` in place of the icon; a toggle has `aria-pressed` |
| IconButton | `widgets/icon-button` | `button.icon-btn` with `aria-label` and the same `title` |
| LinkButton | `widgets/link-button` | `a.btn` + kind class, `href`; the same inside as a Button |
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
| DataTable | `widgets/table`, `table-sorted` | `div.table-wrap[role=region][aria-labelledby=caption id][tabindex=0] > table.table > caption[id] + thead (th[scope=col]) + tbody`; numeric cells `.num`; a sortable header `th[aria-sort] > button.th-sort` (text + ICON); the theme gets table rules in `50-widgets.css` |

## 3. Flows

| Flow | Fixtures | Notes |
|---|---|---|
| AppFrame | (the shell's markup and the toast area's) | `provide_lang`, `provide_theme` (the person's choice over the app's default `palette` and `scheme`, on `<html>`), the toasts (`Toasts` + `ToastArea`), the `Shell` (which sets `document.title` and `<html lang>` and moves the focus to `main` after a navigation), the page-wide keyboard listeners |
| ConfirmInline | `flows/confirm-inline`, `confirm-inline-armed` | `span.confirm-inline`; armed: `.armed[role=group][aria-label=<action>]` with `span.confirm-inline-q` (`flows.sure`), the confirm button (danger) and cancel; the focus goes to cancel; Escape or cancel go back and return the focus to the first button; it disarms itself 6 s after the focus left it without an answer, never while the focus is in it |
| MessagePage | `flows/message-not-found`, `message-fault`, `message-no-access` | `div.message-page.<kind> > ICON + h1 + p + div.btn-row > a.btn.primary[href]`; built-in texts per kind |
| LoadView | `flows/load-not-found` (+ `existing/spinner`, `existing/error-box-details-retry`) | loading = Spinner, failed = ErrorBox with retry, not found = the empty block, ready = the children |
| OfflineNote | `flows/offline-note` | `div.offline-note[role=status] > ICON(CloudOff) + span + button.btn`; filled while `navigator.onLine` is false (or the app's `offline` says so); while online the region stays in the page, empty and without a box, so a screen reader hears it when it fills; on `online` it runs the app's retry once |
| KeyboardShortcuts / KeyHint | `flows/shortcuts`, `key-hint` | `dl.shortcuts > div > dt > kbd + dd`; `p.key-hint` with `kbd`, hidden under `(hover: none) and (pointer: coarse)`; keys never fire while the focus is in a field, with Ctrl, Alt or Meta held, under a modal dialog or on a key repeat |
| Settings sections | `flows/settings-theme`, `settings-language`, `settings-about`, `settings-data`, `settings-delete`, `settings-delete-armed` | `section.settings-section[aria-labelledby=h2 id]`; the theme section holds the `ThemePicker` (`{{*}}` in its fixture); Delete everything is `.danger-zone`: the first confirmation in place (`div.notice.error[role=alert]` with Continue and Cancel), the second a `Sheet` (closed: `dialog.sheet`, `{{*}}` in the fixtures) with a form that asks to type a word (`flows.delete_all_word`, any case) before its delete button works; before deleting, the safety-copy hook runs when its box is ticked; import is `label.btn.file-btn > ICON + span + input.sr-only[type=file]` |
| EditorFrame / DiscardBar | `flows/editor-dirty`, `discard-bar` | `form.editor[novalidate]`; while dirty `div.discard-bar[role=region][aria-label]` with Discard and Save (submit); leaving with unsaved changes (link, back gesture, closing the tab) asks first: the bar then holds `p.discard-ask[role=alert]` |
| ImagePicker | `flows/image-picker`, `image-picker-chosen` | the preview is `img.image-picker-preview` with a `data:` URL (never `blob:`, the CSP), empty: `div.image-picker-preview.empty` |
| Markdown | `flows/markdown` | `div.md` with pulldown-cmark's HTML; raw HTML in the source is shown as text; a table column's alignment is a class (`md-left`, `md-center`, `md-right`), never a `style` attribute (the CSP) |
| debounced / Debounce | (no markup) | the crate-root helper is `debounced` (`leptos::prelude` has a `debounce` of its own) |

## 4. Themes

| Widget | Fixture | Notes |
|---|---|---|
| ThemePicker | `themes/theme-picker` | one form for both sides: `form.theme-picker[method=post][action=/aba/theme]` with `input[type=hidden][name=back]` (the page to go back to), the scheme as `fieldset.segmented` of submit buttons `name=scheme` with `aria-pressed`, the palettes as `fieldset.swatches` of submit buttons `button.swatch[name=palette][data-palette][aria-pressed]` with `span.swatch-colors[aria-hidden]` and the palette's name. Without a script each button posts (aba-kit's endpoint sets the cookie and redirects back); the Leptos picker handles the submit in place (cookie, attributes on `<html>`, no reload) and, in the browser only, gives the scheme buttons a roving `tabindex` (one Tab stop, the arrow keys choose), which the fixture (the no-script form) does not hold. `GET /aba/theme` is a theme page every app gets (aba-kit's router), rendered on the server in the person's theme: its picker comes back to the theme page itself, its link (`a.btn`) to `?back=` |

## 5. Maud-only markup

| Piece | Fixture | Notes |
|---|---|---|
| One-button form | `maud/button-form` | `form.btn-form[method=post][action] > button.btn[type=submit]` (+ kind); inline in a row |
| Flash toast | `maud/toast-flash`, `toast-flash-error` | a toast after a form post with no script: `.toast.flash` fades by CSS after a while and is then clipped to nothing (not while hovered or focused; the focus on its link shows it again). The area keeps the Leptos side's roles (`role=status`, the error one `role=alert`), but a toast sent with the page is read in page order, not announced (a live region speaks only of later changes): it stays in the accessibility tree after it faded, and the area goes first in the page's content |
| ErrorBox with a link | `maud/error-box-link` | the retry as `a.btn[href]` |

## 6. Which fixture each maud twin matches

| Twin | Fixtures |
|---|---|
| toast (CSS-only) | `maud/toast-flash`, `maud/toast-flash-error` |
| error box | `existing/error-box`, `maud/error-box-link` |
| spinner | `existing/spinner` |
| progress, meter | `widgets/progress`, `widgets/progress-indeterminate`, `widgets/meter` |
| card head, row list, tiles | `widgets/card-head`, `widgets/row-list`, `widgets/tiles` |
| notice | `widgets/notice-warn`, `widgets/notice-error-announced` |
| empty state | `widgets/empty-state` |
| disclosure | `widgets/disclosure`, `widgets/disclosure-open` |
| badge | `widgets/badge`, `widgets/badge-ok-icon` |
| chips (static) | `widgets/chips-static` |
| button form | `maud/button-form` |
| field rows | `existing/field-text`, `existing/field-number-unit`, `existing/field-select`, `existing/field-textarea`, `existing/field-switch` |
| message page | `flows/message-not-found`, `flows/message-fault`, `flows/message-no-access` |
| table | `widgets/table` |
| rating (shown) | `widgets/star-rating-readonly` |
| ThemePicker form | `themes/theme-picker` |
