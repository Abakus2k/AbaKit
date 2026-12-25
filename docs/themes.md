# Themes (0.4.0; 0.5.0 to 0.6.0 additions marked)

One look for every app, now with themes a person picks: a **palette** (the colours) times a
**scheme** (light, dark or the system's). The choice is made once and every app under
abaserver.net shows it. docs/conventions.md is the rule book for widgets; this document is the
theme system: where the values live, how they reach a page, and what each kind of app does.

## 1. Palettes and schemes

| Palette | `data-palette` | Look |
|---|---|---|
| Green | `aba` | the green look of 0.3, unchanged; the default |
| Ember | `ember` | an app's former look (0.5.3): orange on cool grey and white (light), orange on deep blue (dark) |
| Ocean | `ocean` | blue |
| Plum | `plum` | violet |
| High contrast | `contrast` | black on white with a dark blue accent, white on black with a yellow one; every text at least 7:1 |

| Scheme | `data-theme` | |
|---|---|---|
| System | none | `prefers-color-scheme` decides |
| Light | `light` | |
| Dark | `dark` | |

Both are attributes of `<html>`. `data-theme` is the attribute of 0.3, so a 0.3 app keeps
working; a page without `data-palette` shows `aba`. In code: `aba_core::theme::{Palette,
Scheme}`, and `Look` (what a page shows: a scheme and a palette). aba-kit re-exports them in
`aba_kit::theme`, aba-ui at its root (`aba_ui::Theme` is the 0.3 name of `Scheme`).

## 2. The token table: one source

Every value is written once, in `crates/aba-core/src/tokens.rs`: a `Tokens` set per palette
and variant (light, dark). `cargo xtask css` generates `assets/theme/00-tokens.css` from it
(`aba_core::tokens::generated_css()`) and then `assets/aba-theme.css`;
`crates/xtask/tests/committed.rs` fails when a committed file differs from what the generator
writes. Never edit `00-tokens.css` by hand.

| Token | Use | Contrast rule |
|---|---|---|
| `--bg` | the page | |
| `--surface` | cards, sheets, fields, the navigation | |
| `--surface-2` | hover, a badge, a switch's track | |
| `--text` | body text (a toast: `--text` behind `--bg`) | 4.5:1 on `--bg`, `--surface`, `--surface-2`, `--primary-soft`, `--danger-soft` |
| `--muted` | hints, meta lines, navigation labels | 4.5:1 on `--bg`, `--surface`, `--surface-2` |
| `--border` | dividers and card edges (decoration) | none |
| `--control-border` | the edge of a control: field, select, switch track, segmented control, swatch | 3:1 on `--bg` and `--surface` (not on the tinted notice backgrounds: see below) |
| `--primary` | links, primary buttons, the checked switch | 4.5:1 on `--bg` and `--surface` |
| `--primary-strong` | accent text on `--primary-soft` (pressed, current), hover | 4.5:1 on `--surface` and `--primary-soft` |
| `--on-primary` | text on `--primary` | 4.5:1 on `--primary` and `--primary-strong` |
| `--primary-soft` | pressed and current backgrounds | |
| `--focus` | the focus ring | 3:1 on `--bg` and `--surface`; from 0.5.3 also on `--surface-2`, `--primary-soft`, `--warn-bg` and `--danger-soft`, where the kit puts focusable controls (a pressed option, the current tab, a warning, the error box, an armed confirmation, the first confirmation of delete everything) |
| `--danger`, `--on-danger`, `--danger-soft` | errors, destructive buttons, the error box, a danger badge | `--danger` 4.5:1 on `--bg`, `--surface`, `--surface-2` (a danger-text button, hovered) and `--danger-soft` (a danger badge's text, the error icon); `--on-danger` 4.5:1 on `--danger` |
| `--warn-bg`, `--warn-text` | a warning (`.note`) | 4.5:1 |
| `--ok`, `--ok-bg`, `--ok-text` (0.5.3) | an app's own good state: `--ok` a word, a number or an icon on the page or a card (a correct answer, a gain), `--ok-bg` a good note's or box's background, `--ok-text` its text | `--ok` 4.5:1 on `--bg` and `--surface`; `--ok-text` and `--text` 4.5:1 on `--ok-bg` |
| `--info`, `--info-bg`, `--info-text` (0.5.3) | an app's own information, neither good nor bad (a hint, a rest, a reference line), the same three roles | `--info` 4.5:1 on `--bg` and `--surface`; `--info-text` and `--text` 4.5:1 on `--info-bg` |
| `--shadow` | cards, toasts, sheets | |
| `--scrim`, `--scrim-strong` (0.9.0) | the dim layer behind a popup that takes the page's place (a sheet's backdrop, a menu's, an image viewer's); `rgb(0 0 0 / a)` per scheme, not a hex colour | none |
| `--radius`, `--pill-radius`, `--nav-h`, `--safe-b` | the same in every palette | |

The rules are `aba_core::tokens::CHECKS`; the test `every_palette_passes_the_contrast_checks`
runs them over every palette times variant (WCAG 2.2: 1.4.3 for text, 1.4.11 for the focus ring
and the edges of controls). The `contrast` palette must reach 7:1 where the table says 4.5 and
4.5:1 where it says 3. The browser test measures the same pairs as Chrome draws them (section 8).

A widget uses tokens only, never a literal colour, so the test covers it; the edge of a control
is `--control-border` (dividers stay `--border`).

**Status tokens for the app (0.5.3).** `--ok`, `--ok-bg`, `--ok-text`, `--info`, `--info-bg` and
`--info-text` are declared in every palette and scheme for an app's own rules, so its good and
information colours follow the person's palette instead of literals of its own (a learning app's
correct answer, a cooking app's fresh and cool tints, a chart's up and reference lines). The
kit's own `ok` and `info` badges and notices kept their 0.5.2 colours (the accent's tint, the
second surface) in 0.5.x; from 0.6.0 they are drawn with these tokens (`.badge.ok`, `.notice.ok`,
`.badge.info` with a 1 px `--info` ring), so `aba_core::tokens::FOR_THE_APP`, the list of tokens
the theme declares and its own rules need not use, was empty from 0.6.0 to 0.8.0 (since 0.9.0 it names
`--scrim-strong`, below). Like `--danger`, the word colour is
for a word, a number or an icon (never colour alone: the word says it), the `-bg` and `-text`
pair for a note or a box.

**Scrims (0.9.0).** `--scrim` and `--scrim-strong` are the dim layer behind a popup that takes the
page's place: black at an alpha per scheme (`rgb(0 0 0 / 0.5)` and `0.8` in light, `0.6` and
`0.85` in dark, a deeper pair in `contrast`), so an app that draws its own backdrop (a menu, an
image viewer) takes them instead of a colour and an alpha of its own per scheme. The kit's own
Sheet draws `--scrim`; `--scrim-strong` is declared for the apps (a full-screen viewer, which
should hide the page almost completely) and is `aba_core::tokens::FOR_THE_APP`. They are
`rgb()` values with an alpha, so unlike the other colours they are not `#rrggbb`, and no contrast
check applies (a layer behind a popup is no text).

**The pill radius (0.9.0).** `--pill-radius` (16 px, the same in every palette) is half the height
of a one-line chip; a chip, a badge and a toast's action button take it instead of `999px`. One
line still looks like a pill (a radius above half the height is cut down to it), but a piece
that holds a sentence and wraps to two or more lines becomes a rounded box instead of a pill whose
round ends cut into the first and last words. Only pieces that never hold text (a switch track, the
progress and meter bars, the tab bar's icon pill, the round month step) keep a `999px` radius. The
test `no_rule_that_can_hold_wrapping_text_has_a_999px_radius` of aba-kit holds the stylesheet to
it, and an app can run the same check over its own: `aba_kit::theme::wrapping_pill_rules(css,
never_text)` returns the selectors of the rules with a pill radius that can hold wrapping text.

**The browser bar follows a change (0.9.0).** After a change at run time (`window.abaTheme.set`
or `apply` of `aba-boot.js`, a pick of aba-ui's `ThemeState`, `ThemePicker`, `ThemeSwitch`) both
`meta[name=theme-color]` entries are rewritten to the new look's bar colour, as the server writes
them (`aba_core::tokens::theme_color_metas`: the accent in light, the page in dark; one entry for a
picked scheme, a light and a dark one for the system's), so a phone's browser bar no longer keeps
the old colour until a reload. A page without such a meta keeps none, and the first paint leaves
the page's own metas as they are. `aba-boot.js` holds the colours in a small table that a test
holds to the token table.

**Chart and data colours (0.6.0).** `Tokens::data` holds 21 more tokens: `--series-0` (the neutral
context line: a ninth series and beyond, a reference line) and `--series-1` to `--series-8` (the
categorical colours of a chart, in the order the slots are used), `--seq-0` to `--seq-4` (a
sequential ramp, light to strong) and `--div-m3` to `--div-p3` (a diverging ramp around
`--div-0`). Each series is 3:1 on `--bg`, `--surface` and `--surface-2` (4.5:1 in `contrast`);
adjacent series are at least 15 apart in OKLab distance (times 100) and at least 8 apart as a
protan, deutan or tritan eye sees them; body text is 4.5:1 on every ramp step (7:1 in `contrast`,
which has deeper series and tints of its own). The four other palettes share one set per scheme,
so a chart keeps its colours when the person changes the palette. A new palette adds its `data:`
set. docs/charts.md section 3 lists the values and how a widget uses them.

A control on a tinted background (a button in a notice, the error box or a warning: `--warn-bg`,
`--danger-soft`, `--primary-soft`) is not covered by the edge checks: there its `--control-border`
is between 2.32:1 and 3.3:1 in the palettes other than `contrast`, and its `--surface` fill hardly
differs from the tint (measured 2026-12-04 over the table of 0.5.3; 2.45:1 at the least in 0.5.2). Such a control is a text button: its
label identifies it (WCAG 1.4.11 asks no edge of a control its text identifies), and the label's
contrast is checked. Do not put an icon-only control or a bare field on a tint.

**Tokens an app sets (0.5.0).** One token is never declared by the theme and is the app's to
set on `:root`: `--toasts-top`, the height of the app's own sticky header (`--toasts-top: 56px;`).
The toasts at the top read it as `var(--toasts-top, 0px)`, so without it the offset is 0.
aba-kit's token test lists it in `SET_BY_THE_APP`; a later token of this kind goes there too.
`--strip-h` (0.10.0) is of that kind but the frame's: `AppFrame` sets it to the height of its status
strip, so an app's own sticky element stands under the strip with `top: var(--strip-h, 0px)`; inside
a full-screen frame it is 0, because `main` scrolls below the strip there. A server-rendered page with
`StatusStrip::sticky` sets it on `:root` itself when it has a sticky bar too.
`--toasts-left` and `--toasts-right` (0.9.0) keep the toast stack inside the content column of an
app with a side rail: the stack's offsets are `12px + var(--toasts-left, 0px)` on the left and
`12px + var(--toasts-right, 0px)` on the right (24 px from 900 px, and its width gives way when the
column is narrower than 400 px); both are 0 without the app's value. `--discard-h` (0.5.2) is the second: aba-ui's `DiscardBar` writes its own height there on
`<html>` while it is in the page (through CSSOM, which the CSP allows), and the document's
scroll padding adds it, `var(--discard-h, 64px)`, so a focused field ends above the sticky bar.
A page that draws a `.discard-bar` of its own may set it the same way.

**A new token:** a field in `Tokens`, its value in all ten sets, its name in `NAMES` and
`Tokens::entries` (and `TOKEN_COUNT` one up), a check in `CHECKS` if a person reads it, then
`cargo xtask css`.

**Ember (0.5.3)** is an app's former look in both schemes (the name stays, so a saved
`palette=ember` keeps working). Dark takes its values token by token: its text-faint is the edge
of a control (its border-strong is 2.03:1 on the page, below 3:1; text-faint is the nearest old
value, taken on purpose instead of a stepped border-strong, which would stop at `#56677d` with
3.03:1 on cards but 2.15:1 on the warning tint), its accent the focus ring (as in that app), its
text on the accent `--on-danger`, and each tint its colour at 16 % (the rest's 18 %) on
`--surface`. Light takes its cool grey and white and its values token by token (tints at 12 to
14 % on white); where a check failed, only that token is darker in HSL lightness, in steps of
0.5 %, until its checks pass (CHANGELOG 0.5.3 lists each one; the focus ring, the old accent, is
seven steps darker so it reaches 3:1 on the second surface and the tints). **A new palette:** a `Palette`
variant, its two sets in `tokens()`, its names in `texts/themes.rs` (`palette_<name>`), its name
in the `PALETTES` list of `assets/aba-boot.js` (a host test compares the lists), then
`cargo xtask css`.

## 3. How the CSS applies a theme

For each palette the generated file has three rules, in this order: the light set; the dark set
inside `@media (prefers-color-scheme: dark)`; the dark set for a picked `data-theme="dark"`. The
light rule also carries the selectors of a picked `data-theme="light"`. A picked scheme has the
higher specificity, so it beats the system's; a palette comes later than `aba`, so it beats the
default (`:root` stands for `aba` as well).

The attributes work on any element, not only on `<html>`:

- an element with `data-palette` and `data-theme` shows that palette in that scheme, whatever
  the page shows (the gallery's side-by-side page);
- an element with `data-palette` alone shows that palette in the scheme of the `data-theme`
  above it, or in the system's (a swatch of the theme picker is drawn in its own palette);
- `.theme-preview` gives such an element its own page colour and text colour (`.theme-previews`
  lays several side by side).

One limit: with two `data-theme` ancestors of different schemes above an element that has
`data-palette` alone, the dark one wins. Give such an element its own `data-theme`.

## 4. The person's choice: the `aba_theme` cookie

| | |
|---|---|
| Name | `aba_theme` (`aba_core::theme::COOKIE_NAME`) |
| Value | `scheme=<system\|light\|dark>&palette=<name>`; a part the person never picked is left out (`scheme=dark`) |
| Attributes | `Path=/; Max-Age=31536000` (a year, renewed with every choice); `SameSite=Lax`; `Secure` when the page came over https; `Domain=abaserver.net` on `abaserver.net` and every host under it, so one choice applies to every app; host-only anywhere else (`127.0.0.1`, `localhost`) |
| Before a shared write | a line deleting a host-only `aba_theme` of the same host, which would shadow the shared one |
| Reading | lenient: the apps may run different kit versions, so an unknown word leaves its part unpicked and an unknown key is skipped |

The rules are written once in Rust (`aba_core::theme`: `ThemeChoice::parse`, `cookie_value`,
`cookie_domain`, `set_cookie_headers`, `find_cookie`) and once in JavaScript
(`assets/aba-boot.js`); a host test checks that the script's names, lifetime, domain and word
lists are the Rust ones, and a browser test (`theme_own.rs`) runs the script for many addresses and
compares every cookie line it writes with the Rust functions.

**The app's default.** An app has a default look (`Look::palette(Palette::Ember)`, or
`Look::default()`: the system's scheme and `aba`). A part the person never picked shows the
app's default; a picked part shows everywhere (a picked `system` overrides an app that is dark
by default).

### An app's own theme: "Override the Aba theme"

The picker has a switch, off by default. While it is on, this app has a theme of its own: a pick
here changes this app only, and a pick in another app does not change this one. Switched on, nothing
changes on the screen (the own theme starts as the look shown now); switched off, the shared theme
shows at once.

| | |
|---|---|
| Name | `aba_theme_app`, with a port in the address `aba_theme_app_<port>` (`aba_theme_app_8329` on `127.0.0.1:8329`). Cookies do not separate ports, so apps on several ports of one computer need it |
| Value | as `aba_theme`, always with both parts |
| Attributes | as `aba_theme`, but never a `Domain`: no other host sees it |
| Reading | before `aba_theme`, as leniently. A part it does not name (a word of a newer kit) shows the app's default; when nothing in it is readable, the shared one counts |
| Switched off | the cookie is deleted; `aba_theme` is not touched by the switch, on or off |

The port comes from the `Host` header on the server (behind a proxy that is the public name; for an
HTTP/2 request without the header, from its address) and from `location.host` in the script. Both
sides leave 80 and 443 out, because a browser does not name the usual port and a proxy may. A missing
or odd header gives the name without a port. An app with an older kit knows only `aba_theme` and sees
no difference. Two apps at the same host **and** port (under two paths) would share one own theme.

In Rust: `aba_core::theme::{own_cookie_name, own_cookie_header, StoredTheme}`; aba-kit re-exports
them in `aba_kit::theme`.

## 5. What each kind of app does

### A Leptos app

1. `index.html`, in `<head>`, before the stylesheet, without `async` or `defer`:

       <script src="/aba/aba-boot.js" data-palette="ember"></script>
       <link rel="stylesheet" href="/aba/aba-theme.css" />

   The boot script puts the cookie's look on `<html>` before the first paint (no flash). Its
   optional attributes: `data-palette` and `data-scheme` (the app's default, else what `<html>`
   already says), `data-legacy-key` (section 6). It changes only what the person picked or the
   tag names. Under `trunk serve` the `/aba/` paths need the `[[proxy]]` to the app's server, as
   the stylesheet does.
2. At the app's root, once: `let theme = aba_ui::provide_theme(Palette::Ember);` (`AppFrame`
   does it with its `palette` and `scheme` props). It reads the cookie, puts the look on `<html>`, gives
   every widget the `ThemeState` (`use_theme()`), and reads the cookie again when the window
   gets the focus back, so a choice made meanwhile in another app shows (not in an app with a
   theme of its own).
3. In the settings: `<ThemePicker/>`. Every prop is optional: `back`, `scheme_label`,
   `palette_label`, `schemes`, `palettes` (the ones offered, in order), `state` (another
   `ThemeState`), `on_change`, `own_switch` (`false` leaves out the switch "Override the Aba
   theme"; `ThemeSection` has the prop too). A tap stores the choice in the cookie, puts it on `<html>` and
   keeps the focus on the button; nothing reloads.

`ThemeState` offers `look()`, `choice()`, `pick_scheme`, `pick_palette`, `pick`, `is_own()`,
`set_own(on)`, `set_default`, `refresh`; `apply_look(look)` and `document_look()` act on `<html>`
directly; `read_theme_cookie()` and `write_theme_cookie(choice)` on the cookie that counts in this app
(its own one, else the shared one).

### A maud app

- `theme::router()` serves `/aba/aba-theme.css`, `/aba/aba-boot.js` and `/aba/theme`; the app's
  `reject_cross_site_writes` guards the POST like every other write.
- `Shell::page` and `Shell::page_in` load the boot script (a change of 0.4.0: a 0.3 app shows
  the person's theme with no change of its own).
- Better: the server writes the look itself, so the page needs no script for it.
  `ThemeCookie` is an extractor (it never fails) and `Shell::page_themed` writes `data-palette`,
  `data-theme`, the browser's `color-scheme` and a `theme-color` that follows a picked scheme:

       const LOOK: Look = Look::palette(Palette::Ember);

       async fn tasks(theme: ThemeCookie) -> Markup {
           SHELL.page_themed(Language::German, theme.look(LOOK), "Aufgaben", "/aufgaben", html! { ... })
       }

- From 0.5.0, also for a page built where no request is at hand (an error or a refusal in
  `IntoResponse`, the router's fallback): the layer `theme::with_look` (`.layer(
  middleware::from_fn_with_state(LOOK, theme::with_look))`) knows the person's look for the whole
  request, `theme::current_look()` reads it and `Shell::page_current` writes it as `page_themed`
  does. Outside the layer `page_current` is `page_in` (the boot script applies the look).

- The picker is a form (the markup contract's `themes/theme-picker`): each button posts its part
  to `POST /aba/theme` with the page to come back to in `back`. The endpoint keeps the other part
  of the cookie, stores the cookie and answers `303 See Other` to `back` (a path of the app; any
  other value goes to `/`). The switch posts `own=on` or `own=off` with the look the page shows in
  `shown` (the page knows the app's default, the endpoint does not), and comes back to the switch
  (`#theme-own`), so the focus stays on it. `ThemeCookie`, `with_look` and `current_look` answer the
  look that counts in this app; an app changes nothing. The twin of `ThemePicker`,
  `aba_kit::ui::theme_picker(lang, back, scheme, palette)`, renders it; aba-kit's theme page uses
  the same twin.
- The twin's switch needs to know whether the app has a theme of its own. It is there on every page
  answered inside `http::reject_cross_site_writes` or `theme::with_look` (`theme::current_own()`), so
  an app with a picker has it already; a page built outside both shows the picker without it.
  `theme_picker_with(lang, back, look, own)` says it (`None`: no switch). One picker with the switch per
  page: its id is `theme-own`.
- `GET /aba/theme?back=<path>&lang=de|en&default=<palette>` is a theme page every app gets: the
  picker, in the person's theme written by the server (no script), and a way back. Without
  `lang` it follows `Accept-Language`, else German.

### A static app (no server of the kit)

Copy `aba-boot.js` next to `aba-theme.css` (from the tag) and load both as in the Leptos case.
There is no `/aba/theme` endpoint, so its own script changes the theme through the boot
script's API, `window.abaTheme`:

| Call | What |
|---|---|
| `read()` | the choice that counts here (this app's own, else the shared one), or `null` |
| `set({ scheme: "dark" })` | picks: stores and applies, for this app only while it has its own theme; `true` when the browser kept the cookie |
| `own()` | whether this app has a theme of its own |
| `setOwn(true)`, `setOwn(false)` | gives it one (the look shown now) or takes it away (the shared one shows at once); `true` when the browser did it |
| `apply(look)`, `domain(host)`, `ownName(host)` | a look on `<html>` without storing it; the two rules of section 4 |

## 6. From 0.3

0.3's `ThemeSwitch` remembered the scheme in `localStorage` under a key of the app's
(`"myapp.theme"`). That word is read once, when no cookie exists yet, moved into the cookie (its
scheme picked, no palette) and the key removed when the browser kept the cookie:

- by `aba-boot.js` when its tag names the key: `data-legacy-key="myapp.theme"`;
- by `migrate_legacy_theme("myapp.theme")` before `provide_theme`;
- by 0.3's `ThemeSwitch`, `init_theme` and `store_theme`, which stay and now keep the scheme in
  the cookie (their key is the memory only when the browser refuses cookies).

The first app a person opens after the move decides the shared choice; a word under another
app's key is not read once a cookie exists.

## 7. Accessibility

- Contrast: section 2. The `contrast` palette is the high-contrast choice of the picker.
- Nothing moves: every swatch keeps the room of its check mark, and the line under the switch the room
  of the longer of its two texts.
- The switch is a `button[role=switch]` with `aria-checked`, described by the line under it
  (`role="status"`, so a change is announced); it is 44 px high and keeps the focus.
- Never colour alone: a picked swatch also has a thicker edge and a check mark; the picker's
  state is `aria-pressed`, read by a screen reader. Both fieldsets are named by their legends
  ("Scheme", "Colours").
- Forced colours (`@media (forced-colors: active)`, in each widget's partial and, for what cuts
  across, in `70-themes.css`): the browser replaces every colour, so the states drawn by a
  background colour alone get system colours: the focus ring
  (`Highlight`), the switch's track and knob (`CanvasText`, checked: `Highlight`), pressed
  buttons, segmented options and swatches, the selected tab and its dot, the current navigation
  link, checked chips, the progress and meter fill, the spinner's moving part.

**The high legibility mode (0.10.0)** is for reading live values in bright sun: the class `legible`
on `<html>`, or on any element around the widgets. It is not a palette and goes with each of them;
with `contrast` it is the strongest. The drawings (charts, ground track, the scrubber's marks) are
drawn 1.3 times larger, so their texts and lines grow together; the small type of the live displays
and tools is 1rem (0.875rem in the compact strip); lines and edges are thicker, and a caution has a
thick edge, a warning a double one, so no state is told by a tint alone. In aba-ui
`provide_legibility()` where the app starts keeps a person's choice in this browser
(`localStorage`, `aba_legible`) and `LegibilitySwitch` changes it; a maud page writes the class
itself. The rules are at the end of `assets/theme/59-tools.css`.

## 8. Tests

| Where | What |
|---|---|
| `aba-core` (`theme.rs`, `tokens.rs`, `contrast.rs`) | the cookie's value both ways and its leniency, the domain rule, the cookie lines, the 0.3 word; every palette times variant against `CHECKS`; the generated CSS holds each set once per place |
| `crates/xtask/tests/committed.rs` | the committed `00-tokens.css` and `aba-theme.css` are what the generator writes |
| `aba-kit` (`src/theme.rs`) | the stylesheet declares every token it uses and uses every token; forced-colors rules exist; the boot script knows the Rust lists; `POST /aba/theme` (host-only and shared cookie, Secure, the kept part, a foreign `back`, the CSRF guard's 403); `ThemeCookie`; `page_themed`; the theme page; the form against the fixture |
| the same, for an app's own theme | the name's table (ports, IPv6, odd headers), both cookies in one jar, the lines; `POST /aba/theme` on, pick, off (host-only and shared, cross-site refused), the look the server writes with and without `with_look`, the theme page |
| `crates/aba-ui/tests/contract_themes.rs` | `ThemePicker` against `themes/theme-picker` (switch off), `theme-picker-own` (on), `theme-picker-plain` (without it), its default, German, a subset, no props |
| `crates/aba-browser-tests/tests/theme_own.rs` | the script against the Rust rules, line by line; two apps on two ports and on two host names: one shared pick, one app of its own, a reload, the other app's pick, off; the focus of the window; the same without JavaScript; the keyboard's focus on the switch scrolls nothing; the offline page; keyboard and accessibility tree; nothing moves at 320, 390 and 1280 px, light and dark, German and English |
| `crates/aba-browser-tests/tests/w5_themes.rs` | the theme pages at 320, 390 and 1280 px in light and dark; a pick changes `<html>`, the computed colours and the cookie, keeps the focus, works by keyboard, and is named in the accessibility tree; the choice survives a reload and is on `<html>` in the first frame (gallery app, maud page, theme page), with no change after the first paint on the server-rendered pages; the form without a script; the 0.3 key moved once (aba-ui and the boot script); every palette times scheme measured in the browser, nested and on `<html>`, and the system's dark, with the status tokens' swatches (0.5.3); forced colours keep every state visible |
| `crates/aba-browser-tests/tests/v053.rs` | Ember (0.5.3): every page of the gallery and of the maud gallery in Ember light and dark at 320, 390 and 1280 px (clean, no overflow), every token as the table says and every check as the browser draws it |

The gallery's pages: `/themes/palettes` (every palette times scheme side by side, with a
good and an information word and note in each since 0.5.3),
`/themes/picker` (the switch off, on and left out), `/themes/app` (an app's frame, bare), `/themes/forced-colors`.
