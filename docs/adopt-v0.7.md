# Moving an app onto AbaKit v0.7.0

The recipe for the 0.7.0 widgets, per widget: what an app deletes and what it calls. It continues
[adopt-v0.6.md](adopt-v0.6.md) (and through it [adopt-v0.4.md](adopt-v0.4.md)) and assumes the app
is on 0.6.x already. Read the 0.7.0 entry of [CHANGELOG.md](../CHANGELOG.md) first (the
**Breaking** and **Changed** lines), then [markup-contract.md](markup-contract.md) for the markup
and [pwa.md](pwa.md) for the installable app. The gallery shows every new widget in every state
(the pages `rows-more`, `buttons-v070`, `floating-dock`, `markdown-options` and `pwa-offline`, the
new states `sheet-footer`, `choice-sheet` and `choice-busy` on `sheets`, and `number-step`,
`number-step-comma`, `number-step-whole` and `stepper-grid`; and the maud pages
`/maud/blocks-row-targets`, `/maud/shown-values`, `/maud/floating-dock` and
`/maud/number-steps`; every state has an address `#state-<name>`).

Rule of the move, as before: the app keeps no widget of its own and no CSS rule for a kit class.
When the kit lacks something, the change writes the gap into its report and keeps the old piece
for that one item, marked with a comment that names the gap.

## 1. Dependencies and the two things every app does

| Kind | Change |
|---|---|
| Leptos client | `aba-ui = { git = "https://github.com/Abakus2k/AbaKit", tag = "v0.7.0" }` and its server crate on the same tag; then `cargo update -p aba-kit -p aba-ui -p aba-core` |
| maud server | `aba-kit = { git = "...", tag = "v0.7.0" }` (and `aba-core` on the same tag where the page names its types) |
| static app | copy `assets/aba-theme.css` and `assets/aba-boot.js` from the tag, plus `assets/aba-chart.js` for a chart and `assets/aba-number.js` for a stepping number field; `aba_kit::http::check_static_copy(dir)` is the one-line test that the copies equal the tag's |

1. **Compile fixes.** `Segmented`'s `options` is a `Signal<Vec<..>>` now: `options=vec![..]` and a
   variable of a known type still work; a variable built by `.collect()` without a type needs
   `Vec<_>` (`let options: Vec<_> = ..collect();`). `IconButton`'s `icon` is a `MaybeProp<Icon>`:
   `icon=Icon::X` still works. `MarkdownOptions::all()` now also switches on footnotes and
   dropped HTML comments.
2. **A link to a Markdown heading names the prefix.** A heading id is `md-` plus GitHub's id
   (`## Next time (B2)` is `md-next-time-b2`). A link inside the same document is pointed at it
   for you. A link from another page, and every stored link (a bookmark, a row in a database, a
   note that links to a heading), must name it: `/log/b2#md-next-time-b2`. An app that stores
   such links rewrites them in the same change as the move, and changes its own tests that look
   for a heading by id. `heading_id()` still returns GitHub's id without the prefix.

## 2. Rows, buttons, sheets

| Instead of | Call (Leptos / maud) |
|---|---|
| a thumbnail or avatar placed by hand before a row's title | `<Row lead=..>` / `Row::lead(markup)`: a grid with the picture spanning title and second line |
| a row made clickable by a script or a stretched link of the app | `<Row link=href>` (the whole row is `a.row-main`), `external` for a new tab (the hint for a screen reader is built in), `on_click` (a `button.row-main`) / `Row::link(href)`, `Row::link_external(lang, href)`; a row that acts on a server page is `Row::actions(..)` |
| a footer bar of a sheet placed by hand under the scrolling body | `<Sheet footer=..>`: it stays in view while the body scrolls, and an `autofocus` element in it takes the opening focus |
| a question with three answers built from a `Sheet` and buttons | `<ChoiceSheet open title text choices safe busy back_closes>`: `choices` is a list of (label, `ButtonKind`, callback); `safe` is the index that takes the focus (default the first); while `busy` every other choice is disabled; Escape, the backdrop and the back gesture close without an answer (Leptos only: a server page has no sheet) |
| a toggle button drawn from a `button` and a span | `<Button pressed=..>` with children as its face (the face names the button: pass `aria_label` for long content) / `Button::pressed(bool)`, `Button::label_markup(markup)` |
| a button that swaps its icon by replacing the element (pause and resume) | `icon=Signal` / `MaybeProp<Icon>` on `Button`, `IconButton`, `LinkButton`: one element, the icon follows |
| focus on a button that opens a page | `autofocus` on `Button` (`Button::autofocus()`); on a page that the client renders after a navigation the browser honours it only on the first load, so call the focus helper there |
| a segmented bar rebuilt when its options change, or an option that cannot be chosen now | `options=Signal`, `option_disabled=Callback<T, bool>`: a disabled option is skipped by the arrow keys, Home and End and is never the Tab stop |

## 3. Values that show

| Instead of | Call |
|---|---|
| a progress bar or a meter rebuilt when its maximum changes (a daily goal) | `max=Signal<f64>` on `ProgressBar` and `Meter`; the percent text follows (the maud twins take numbers once) |
| a chip that is marked by an app's own class (the muscles of today) | `<Chips highlighted=Signal<Vec<String>> highlight_label>` (by item text; the marked chip is `li.chip.highlighted` with a hidden word for a screen reader) / the new `Chips::new(lang).chip(..).highlighted_chip(..)` builder |
| a count next to a disclosure's title with its own spoken text | `count_label="{n} active filters"` (maud `Disclosure::count(n)` and `.count_label(..)`): the badge shows the number and a screen reader hears the sentence |

## 4. Number input

| Instead of | Call |
|---|---|
| an app's key handler that steps a number up and down | `<NumberField step min max show_range>`: ArrowUp and ArrowDown step the number (Shift: ten steps) within the range, in the separator the person typed; `show_range` adds "Between 0 and 500." to the help line. A whole-number field wants a whole `step` |
| a stepper whose taps land between marks | `<Stepper grid=2.5>`: every result is a multiple of the grid, then clamped |
| a number field on a server-rendered page with steps | `Field::step(..)`, `.min(..)`, `.max(..)`, `.range_hint(lang)`, and in the page's head `<script src="/aba/aba-number.js" defer></script>` (`aba_kit::theme::NUMBER_PATH`; `theme::router()` serves it, a static app copies the file). Without the script the field is plain |

`aba_core::format::range(lang, min, max)` writes the range sentence for an app's own help line.

## 5. Floating button and dock

Delete the app's own `.dock`, `.fab` or `position: fixed` rules around a `Button` and a
`Disclosure`, and its `z-index` bookkeeping against the tab bar and the toasts.

| Instead of | Call (Leptos / maud) |
|---|---|
| a round action button that stays in a corner | `<FloatingButton label icon on_click extended side submit disabled href>` / `FloatingButton::new(label, icon)` with `.extended()`, `.start()`, `.href(..)`, `.submit()`, `.disabled()` |
| a panel that stays docked (a timer, a session bar) | `<Dock label side>` with the app's content / `Dock::new(lang, body)`, `.label(..)`, `.start()` |

The theme places both: above the phone tab bar, beside the side bar from 900 px, under the toasts
(which stand above the button), lifted by a discard bar; the page keeps room for the button at its
end; print hides the button. One dock per side: two docks in one corner overlap. An icon-only
button is named by `label`; an `extended` one shows it. A full-screen shell has no side-bar room at
the start corner. A toast covers the lower part of a dock while it shows.

## 6. Installable app: `aba_kit::pwa`

An app that carries its own manifest, `sw.js` and register script switches to the module and drops
its files:

| Instead of | Call |
|---|---|
| a hand-written manifest and head tags | `Manifest::new(name, short_name)?` (house defaults for id, scope, display, colours and the icon list; short name at most 12 letters), `Pwa::new(manifest).version(env!(..)).tailnet(true)`, `pwa.head()` in the shell's `head` |
| its own service worker and register script | `app.merge(pwa.router())`: `/manifest.webmanifest`, `/sw.js`, `/aba/pwa.js`, `/aba/offline.html`, all `no-cache`; a client-side app adds `.client_shell()`; a heavy page sets `.navigation_timeout_ms(..)` |
| a hand-made offline page and "not saved" notice | built in, German and English; a form sent offline is told "Not saved" and not retried |
| push notifications with the words in the push message | `Push::new(open_path).kind(word, title, body).fallback(..).tag(..)` and `pwa.push(..)`: the message carries only a kind word; a custom handler is `Pwa::push_script("/push-handler.js")` |
| its subscribe button's script | `window.AbaPwa.push.enable({ key, url })`, `disable({ url })`, `subscribed()`, `supported`; the server side (keys, encrypting, sending) stays the app's |

The version must change with every build (a commit hash) or the worker answers the network first.
The module serves no icons: the app serves `/icon.svg`, `/icon-192.png`, `/icon-512.png`,
`/icon-maskable-512.png` and `/apple-touch-icon.png`, or names the files it has with
`Pwa::shell_files`. A static site copies `assets/pwa/{sw.js, pwa.js, offline.html}` and edits only
the marked settings lines. Details: [pwa.md](pwa.md).

## 7. Markdown for an app that renders its own files

All options are off by default and work in both twins.

| Instead of | Call (Leptos / maud) |
|---|---|
| a pass over the rendered HTML that checks and rewrites addresses (a relative link to another file, a picture) | `address_hook=Callback<(String, bool), Option<String>>` / `.address_hook(&fn)`, and for plain strings `aba_core::markdown::to_html_with_address`: the hook gets the address and whether it is a picture, and returns the new address; `None` keeps a link's text (a picture's alt text). The kit's `safe_url` rule runs before the hook and again on its result, so a hook cannot let `javascript:` in. It also sees `#fragment` links: return them unchanged to keep them |
| a footnote renderer | `footnotes` / `.footnotes()`: `text[^a]` and `[^a]: the note`, written as `sup.footnote-reference` and `div.footnote-definition` with ids `md-fn-1`, `md-fn-2`; themed by the kit |
| a regex that strips `<!-- .. -->` before rendering | `drop_html_comments` / `.drop_html_comments()` (inline, one line and several lines; other raw HTML stays text) |

Heading ids and the stored-link rewrite are in section 1.

## 8. Fixes that need nothing from an app

An `AppFrame` replaced by another `AppFrame` on a client-side navigation (one route drawing both
pages) no longer aborts the page: delete a workaround that avoided the case (a key that forces a
full reload, a second route).

## 9. Checks before the push

The app's own tests and CI; in a kit checkout the browser tests (`v070_*.rs`, `number_input.rs`,
`pwa_worker.rs`, `v05_blocks.rs`) show the new widgets under the production CSP. In the app: no
`style=` attribute, no inline script, the app's no-own-widget check green, a headless screenshot at
390 and 1280 px of every page that got a row target, a dock, a floating button or a stepping number
field, and the app's route tests updated for the heading ids.
