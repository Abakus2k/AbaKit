# Moving an app onto AbaKit v0.5.3 (one rewrite agent per app)

The recipe one rewrite agent follows to move ONE app onto AbaKit v0.5.3 in one change. After the
move the app defines no widget of its own, no CSS rule for a kit class and no token: every widget
and every repeating workflow comes from the kit, so a UI bug fixed in the kit is fixed in the app
with the next tag (AbaRoot decision 22).

Read first: [README.md](../README.md) (aba-ui, the maud twins, the theme), the 0.4.0 and 0.5.0 sections of
[CHANGELOG.md](../CHANGELOG.md) (every **Breaking:** line), [docs/themes.md](themes.md) section 5
(what each kind of app does) and, for the markup a widget renders,
[docs/markup-contract.md](markup-contract.md). The gallery shows every widget and flow in every
state: `cargo run -p aba-browser-tests --bin aba-gallery-serve -- 0` in a kit checkout serves it
(look at it through the browser tests' screenshots or with `curl`; no window).

Rules for the change: one commit (or a short series) on the app's `main`, no branch; the app's own
tests and CI green before the push; nothing of the kit is copied into the app; when the kit lacks
something the app needs, the agent does not build it in the app: it writes the gap into its report
(a kit task), and keeps the app's old piece for that one item, marked with a comment that names
the gap.

## 1. Dependencies

| Kind | Change |
|---|---|
| Leptos client | its web crate: `aba-ui = { git = "https://github.com/Abakus2k/AbaKit", tag = "v0.5.3" }`, Leptos `0.8.23` with `csr`; its server crate: `aba-kit` on the same tag. Then `cargo update -p aba-kit -p aba-ui -p aba-core` (all three move together) |
| maud server | `aba-kit = { git = "https://github.com/Abakus2k/AbaKit", tag = "v0.5.3" }`, `cargo update -p aba-kit -p aba-core` |
| static app (no kit server) | copy `assets/aba-theme.css` and `assets/aba-boot.js` from the tag (an app that vendors them with a tool of its own runs that tool against the tag): `git show v0.5.3:assets/aba-theme.css`, or the files of cargo's checkout of the tag, never a kit working tree (it may hold CSS of the next release) |

An app that was on 0.1.0 or 0.2.0 reads the 0.2.0 and 0.3.0 entries of the CHANGELOG too
(stricter user ids, two `X-Aba-Name` headers a 400, CORP and COOP headers). The CI's and the
image build's `--locked` need the new `Cargo.lock` in the same commit. A later `v0.5.x` patch tag
changes no API an app uses (fixes, and additions only where they break nothing, as 0.5.2's and
0.5.3's): an app moves to it with the tag line and the same `cargo update`.

**One look.** Every app shows the kit's default palette, `aba` (AbaRoot decision 23: one look,
default aba): `Palette::Aba` (`Look::default()`), and `data-palette="aba"` on the boot script. The
person's own pick in the theme picker still wins over it.

## 2. A Leptos app

1. **`index.html`**, in `<head>`, before the app's own stylesheet, without `async` or `defer`:

       <script src="/aba/aba-boot.js" data-palette="aba" data-legacy-key="<its 0.3 ThemeSwitch key, if it had one>"></script>
       <link rel="stylesheet" href="/aba/aba-theme.css" />
       <link rel="icon" href="data:," />

   The empty icon link stays until the app links an icon of its own: without any icon link
   Chrome asks for `/favicon.ico`, and its 404 is a console error that fails a browser test's
   clean-page check (the maud shell writes the same empty link since 0.4.1).
   Drop any `data-theme` written into `<html>` and any own boot code that set the theme. Under
   `trunk serve` the `/aba/` paths need a `[[proxy]]` to the app's server; a service worker that
   keeps the app shell lists `/aba/aba-theme.css` and `/aba/aba-boot.js`. A static app serves the
   two copied files at the same paths.

   **A static app whose service worker answers `/aba/` from its cache first** links the two
   files with the kit's version, the tag without its `v`: `/aba/aba-theme.css?v=0.5.3` and
   `/aba/aba-boot.js?v=0.5.3` in `index.html` and in the worker's list, written (and checked)
   by the app's tool that copies the files. The tool that moves an app to a new kit tag changes
   only a value of that shape (`0.5.3`, not `v0.5.3`): a page that wrote `?v=v0.5.1`, as this doc
   said until 0.5.2, stays on the old value after a move, so write the version without the `v`.
   Without the version the first visit after a new kit tag draws
   the new page with the previous tag's stylesheet: the address stays the same, so the worker
   answers from its old store (listing the files in the worker does not prevent this).
2. **The root is `AppFrame`.** It replaces the app's own shell and navigation, skip link,
   `provide_context(Toasts::new())`, `ToastArea`, title and `<html lang>` code, focus handling
   after a navigation, theme init and keyboard listeners:

       <AppFrame app="…" nav=links path=location.pathname lang=lang_signal title=page_title
                 scheme=Scheme::System toasts=own_toasts_if_other_times>
           <Routes fallback=|| view! { <MessagePage /> }>…</Routes>
       </AppFrame>

   Side-navigation section headings and separators are `NavLink::with_heading(..)` and
   `NavLink::with_separator()`. The app's rule for the current entry goes into `current`.
   `palette` stays out (the default, `aba`: one look). Without `title` the frame leaves the
   document's title alone (since 0.4.1), so a page that names the document itself keeps its name.
   A view with its own composer (a chat) sets `full_screen` (0.5.0). Services that show toasts
   and are set up before the frame use `provide_context(Toasts::new())` first; the frame shows
   those toasts (0.5.0).
3. **Language.** `lang` is the app's language signal (its settings) or a constant. Every
   built-in widget text then follows it: delete every label prop the app passed only to say the
   kit's words ("Schließen", "Erneut versuchen", "Lädt …"). The app's own texts use
   `aba_ui::strings!` (delete the app's own copy of that macro) with `aba_ui::check_entries` in a
   test; a German-only app may keep plain constants.
4. **Theme.** Delete the app's own theme switch, its `localStorage` theme code and its copied
   token blocks. The settings page shows `<ThemeSection/>` (the `ThemePicker`). The 0.3 key moves
   by `data-legacy-key` (step 1) or `migrate_legacy_theme(key)` before the `AppFrame`.
5. **Settings.** Compose the settings page from `SettingsSection`, `ThemeSection`,
   `LanguageSection`, `DataSection` (export and import; `download_text`), `DeleteEverything`
   (with `SafetyCopy` when the app can write a copy first) and `AboutSection`. From 0.5.0
   `SettingsSection` takes `class` and `hidden`; `DataSection` takes the import's options (merge
   or replace) as children; `try_download_text` tells a refused download. From 0.5.3 an app
   whose data lives on its own server (nightly backups there, a new device loads the server's
   copy) gives `DataSection` neither `on_export` nor `on_import`: the section keeps its heading,
   the app's `text` and the app's own warning as children, and its `DeleteEverything` takes no
   `safety_copy`. Give both their own `text`: the section's default line speaks of a file to
   keep or move, and the wipe's default says "on this device"; the wipe's line names the
   server's copy.
6. **Widgets.** Replace each of the app's widgets with the kit's (section 5 has the map per app,
   the README's tables the props). Typical moves: hand-built confirm-twice blocks become
   `ConfirmInline` (in place) or `ConfirmSheet`; an unsaved-changes guard becomes `EditorFrame`;
   a loading/error/not-found switch becomes `LoadView` with `impl Failure for ApiError`
   (`message`, `details`, `is_not_found`) or, for an error type of another of the app's crates,
   `LoadView load=described(load, |e| ...)`; its retry text `retry_label`, a link back
   `actions`; a not-found page becomes `MessagePage`; raw
   `<select>`, checkboxes, text areas and radio rows become `Select`, `Checkbox`, `TextArea`,
   `RadioGroup` or `RadioChips`; `.chip` markup becomes `CheckChips`, `RadioChips`, `LinkChips` or
   `RemovableChips`; `<details>` becomes `Disclosure`; a progress bar `ProgressBar` or `Meter`; a
   table `DataTable`; Markdown `Markdown`; a debounce helper `debounced` or `Debounce`.

   **Every screen that can show a stored copy** (the app's offline data) has an `OfflineNote`
   and passes its `offline` prop: true while the screen shows the stored copy because the server
   did not answer. Without the prop the note follows only the browser's online flag, so a stored
   copy shown while the device is online but the server is out of reach (the tailnet is down)
   gets no note. With `retry_on_visible` and `retry_every_ms` (0.5.0) the note also retries when
   the app comes back to the front and while the server stays out of reach.
7. **Delete** every own widget file, every own component the kit has, every CSS rule for a kit
   class (the list is the kit's `aba-theme.css`: every class in it) and every token the kit
   defines. The app's stylesheet keeps its own tokens (names of its own, not the kit's) and its
   own screens. A kit class that the app colours with its own data (a level's colour through
   `Segmented`'s `option_class`) is the one allowed kind of rule: on a class the app named itself,
   only a colour from an app token. An app's own colour for a good state (a correct answer, a
   gain) or for information (a hint, a reference line) is the kit's `--ok`, `--ok-bg`,
   `--ok-text` or `--info`, `--info-bg`, `--info-text` (0.5.3, docs/themes.md section 2), not a
   literal: it then follows the person's palette and scheme.
8. **Tests.** Host tests of rules that moved (a toast stack, a back-gesture rule, a key rule) go;
   the kit tests them. Add the no-own-widgets check (section 4).

## 3. A maud app

1. **Pages** render with the person's theme written by the server:

       const LOOK: Look = Look::palette(Palette::Aba); // the default look of every app
       async fn page(theme: ThemeCookie, …) -> Markup {
           SHELL.page_themed(LANG, theme.look(LOOK), "Title", "/path", html! { … })
       }

   (`Shell::page` and `page_in` still work and load the boot script instead.) The router keeps
   `.merge(theme::router())`, which now also answers `/aba/aba-boot.js` and `/aba/theme`; the
   app's `reject_cross_site_writes` guards the theme POST like any write.

   From 0.5.0 the simpler pattern, which also covers the pages built where no request is at hand
   (an error or a refusal in `IntoResponse`, the router's fallback): the layer
   `.layer(middleware::from_fn_with_state(LOOK, theme::with_look))` on the router and
   `SHELL.page_current(LANG, "Title", "/path", html! { … })` in every handler and in
   `IntoResponse` (`ThemeCookie` and `page_themed` still work). An app's own task-local
   middleware for the look goes.
2. **Widgets.** Replace hand-typed markup with the twins of `aba_kit::ui` (README "ui: the maud
   twins"): `Notice`, `ErrorBox` (retry as a link), `MessagePage`, `EmptyState`, `spinner`,
   `Toast`/`toasts`/`toasts_top` (the flash after a form post), `Button`, `IconButton`,
   `button_form`, `ProgressBar`, `Meter`, `card_head`, `rows`, `tiles`, `badge`/`Badge`, `chips`,
   `disclosure`/`Disclosure`, `Table`, `stars`, `link_chips`, `check_chips`, `radio_chips`,
   `RadioGroup`, `Field`, `markdown`/`Markdown`, `settings_section`, `theme_section`. Their
   built-in words come from the page's `Lang`. A form (or the part of one) that stacks its
   fields one under the other carries the class `fields` (from 0.4.1: 12 px between them); a
   row of fields side by side is the app's own grid with its own `gap`. From 0.5.0 `Field`
   covers a file upload (`Field::file`), an answer form that needs the focus (`autofocus()`) and
   a post-redirect-get form (`native_required()`).
3. **Theme picker.** The settings page shows `theme_section(lang, path, look)` (0.5.0) or
   `theme_picker(lang, path, look.scheme, look.palette)` inside a `settings_section`, or links to
   `/aba/theme?back=<path>&lang=<de|en>&default=aba` (the theme page every app gets).
4. **Delete** the app's own CSS for kit classes and the theme's rules it repeats (`.main {
   overflow-wrap: anywhere }`, `.kv` rules), and every own builder of a twin. An app test that
   forbids every `<script` in a page allows `/aba/aba-boot.js` or the page moves to
   `page_themed` (no script at all).
5. **Tests.** Add the no-own-widgets check (section 4).

## 4. The CI check: the app defines no widget of its own

Add this test to the crate that depends on aba-kit (the server crate; a static app reads its
vendored `aba-theme.css` instead of `aba_kit::theme::CSS`). It needs no new dependency. Adapt
the two folders to the app's layout (`STYLES`: where its stylesheets are, `style` or `assets`;
`SOURCES`: its Rust sources) and set `MAUD_APP`; `ALLOWED` holds the classes the app names
itself for a kit hook (`option_class`), `OWN_FNS` the app's own free functions that only share a
twin's name, each with a comment. Comments in a stylesheet do not count (a comment that names
`main.css` is no rule for a class `.css`).

Two things are not flagged: a generic word of aba-theme.css (`GENERIC`: `.on`, `.ok`, `.warn`,
`.info`, `.num`, `.small`, `.short`, `.big`, `.planned`, `.icon`, `.hint`) in a selector that also
names a class of the app's own (`.budget.ok`, `.shop-hint.short`, `.ptable .num`: a modifier of
the app's own block), and a method that shares a twin's name (`fn tiles(&self)`): only free
functions count. A selector that names only kit classes (`.ok`, `.card .icon`) is still a rule
for the kit's class.

```rust
//! The kit owns every widget (AbaKit docs/adopt-v0.4.md, section 4): the app's stylesheets hold
//! no rule for a class of aba-theme.css and define none of its tokens, and its code defines no
//! component with the name of a kit widget (a maud app: no own builder of a maud twin).

use std::{collections::BTreeSet, fs, path::Path};

/// A maud app (its pages are built with aba_kit::ui); false for a Leptos client.
const MAUD_APP: bool = true;

/// The folder of the app's own stylesheets (`style`, `assets`, ...) and of its Rust sources.
const STYLES: &str = "style";
const SOURCES: &str = "src";

/// Classes the app names itself for a kit hook (none by default).
const ALLOWED: &[&str] = &[];

/// The app's own free functions that only share a maud twin's name (none by default).
const OWN_FNS: &[&str] = &[];

/// Generic words of aba-theme.css that an app may use as modifiers of its own blocks: a
/// selector that also names a class of the app's own may use them.
const GENERIC: &[&str] = &[
    "big", "hint", "icon", "info", "num", "ok", "on", "planned", "short", "small", "warn",
];

/// The maud twins that are functions (aba_kit::ui 0.5.0).
const KIT_TWINS: &[&str] = &[
    "badge", "button_form", "card_head", "card_head_level", "check_chips", "chips", "disclosure",
    "error_box", "icon", "link_chips", "markdown", "radio_chips", "rows", "settings_section",
    "spinner", "spinner_text", "stars", "theme_picker", "theme_section", "tiles", "toasts",
    "toasts_top",
];

/// The kit's widgets and flows (aba-ui 0.5.0; the same names as in 0.4.0).
const KIT_COMPONENTS: &[&str] = &[
    "AboutSection", "AppFrame", "Avatar", "Badge", "Badges", "Button", "CardHead", "CheckChips",
    "Checkbox", "Chips", "ConfirmInline", "ConfirmSheet", "DataSection", "DataTable",
    "DeleteEverything", "DiscardBar", "Disclosure", "EditorFrame", "EmptyState", "ErrorBox",
    "Field", "Heart", "IconButton", "ImagePicker", "ImageWithFallback", "KeyHint",
    "KeyboardShortcuts", "LanguageSection", "LinkButton", "LinkChips", "LoadView", "Markdown",
    "MessagePage", "Meter", "Notice", "NumberField", "OfflineNote", "Page", "ProgressBar",
    "RadioChips", "RadioGroup", "RemovableChips", "Row", "RowList", "SearchField", "Segmented",
    "Select", "SettingsSection", "Sheet", "Shell", "Slider", "Spinner", "StarRating", "Stars",
    "Stepper", "Tabs", "TextArea", "TextField", "ThemePicker", "ThemeSection", "ThemeSwitch",
    "Tile", "Tiles", "ToastArea",
];

fn files(dir: &Path, ext: &str, out: &mut Vec<std::path::PathBuf>) {
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            files(&path, ext, out);
        } else if path.extension().is_some_and(|e| e == ext) {
            out.push(path);
        }
    }
}

/// A stylesheet without its `/* ... */` comments.
fn without_comments(css: &str) -> String {
    let mut out = String::new();
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        rest = rest[start + 2..].find("*/").map_or("", |end| &rest[start + 2 + end + 2..]);
    }
    out.push_str(rest);
    out
}

/// `.name` class names in a stylesheet (outside its comments).
fn classes(css: &str) -> BTreeSet<String> {
    let css = without_comments(css);
    let mut out = BTreeSet::new();
    for (i, _) in css.match_indices('.') {
        let name: String = css[i + 1..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        if name.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) {
            out.insert(name);
        }
    }
    out
}

/// The selectors of a stylesheet's rules (outside its comments and at-rule preludes), one each.
fn selectors(css: &str) -> Vec<String> {
    let css = without_comments(css);
    let (mut out, mut prelude) = (Vec::new(), String::new());
    for c in css.chars() {
        match c {
            '{' => {
                let text = prelude.trim();
                if !text.starts_with('@') {
                    out.extend(text.split(',').map(|s| s.trim().to_string()));
                }
                prelude.clear();
            }
            '}' | ';' => prelude.clear(),
            _ => prelude.push(c),
        }
    }
    out
}

/// `--token:` definitions in a stylesheet (outside its comments).
fn tokens(css: &str) -> BTreeSet<String> {
    let css = without_comments(css);
    css.match_indices("--")
        .filter_map(|(i, _)| {
            let name: String = css[i..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
                .collect();
            css[i + name.len()..].trim_start().starts_with(':').then_some(name)
        })
        .collect()
}

/// Whether `code` defines a free function `name` (`fn name(`, `fn name<`); a method
/// (`fn name(&self`, `fn name(self`) does not count.
fn defines_fn(code: &str, name: &str) -> bool {
    let head = format!("fn {name}");
    code.match_indices(&head).any(|(at, _)| {
        let rest = &code[at + head.len()..];
        if !rest.starts_with('(') && !rest.starts_with('<') {
            return false;
        }
        let params = rest.find('(').map_or("", |open| rest[open + 1..].trim_start());
        !["self", "mut self", "&self", "&mut self", "&'"]
            .iter()
            .any(|receiver| params.starts_with(receiver))
    })
}

#[test]
fn the_kit_owns_every_widget() {
    let kit = aba_kit::theme::CSS;
    let (kit_classes, kit_tokens) = (classes(kit), tokens(kit));
    let mut problems = BTreeSet::new();
    let mut sheets = Vec::new();
    files(Path::new(STYLES), "css", &mut sheets);
    for sheet in sheets {
        let css = fs::read_to_string(&sheet).unwrap();
        for selector in selectors(&css) {
            let named = classes(&selector);
            let own_block = named.iter().any(|class| !kit_classes.contains(class));
            for class in named.intersection(&kit_classes) {
                let modifier = own_block && GENERIC.contains(&class.as_str());
                if !modifier && !ALLOWED.contains(&class.as_str()) {
                    problems.insert(format!("{}: a rule for the kit's class .{class}", sheet.display()));
                }
            }
        }
        for token in tokens(&css).intersection(&kit_tokens) {
            problems.insert(format!("{}: defines the kit's token {token}", sheet.display()));
        }
    }
    let mut sources = Vec::new();
    files(Path::new(SOURCES), "rs", &mut sources);
    for source in sources {
        let code = fs::read_to_string(&source).unwrap();
        for name in KIT_COMPONENTS {
            if defines_fn(&code, name) {
                problems.insert(format!("{}: defines {name}, a kit widget", source.display()));
            }
        }
        for name in KIT_TWINS.iter().filter(|n| MAUD_APP && !OWN_FNS.contains(*n)) {
            if defines_fn(&code, name) {
                problems.insert(format!("{}: defines {name}, a maud twin", source.display()));
            }
        }
    }
    let problems: Vec<String> = problems.into_iter().collect();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
```

A class the app uses only in its markup (`class="card"` on its own screen) is fine; a rule for it
in the app's stylesheet is not. When the check finds something the kit cannot do yet, the item
goes into the report as a kit gap and into `ALLOWED` with a comment naming the gap, never
silently.

## 5. Each app's widgets and their kit replacement

From the scan of 2026-12-04 (AbaRoot's widget survey). "stays" means the piece names the app's own
data or screens; it keeps using kit widgets inside.

**AbaKitchen** (Leptos client, aba-ui v0.3.0, German only)

| The app's piece | Kit |
|---|---|
| `Nav` (tab bar and side nav with section headings and separators), the app frame | `AppFrame` with `NavLink::with_heading` and `with_separator`, `current` for its rule |
| `NotFound` page | `MessagePage` (`MessageKind::NotFound`) |
| `Field` (number with unit suffix, decimal comma, inline error) | `NumberField` with `decimal`, `unit`, `error` |
| 16 raw `<select>`, 12 checkboxes, 4 text areas, 5 radio groups | `Select`, `Checkbox`, `TextArea`, `RadioGroup` or `RadioChips` |
| four inline confirm-twice blocks, `NeverConfirm` | `ConfirmInline`; a question with more text `ConfirmSheet` |
| chips (check, radio, link, removable), about 38 uses | `CheckChips`, `RadioChips`, `LinkChips`, `RemovableChips` |
| `.seg` rating bar (five levels, a colour each) | `Segmented` with `option_class` (its level classes, coloured by its own `--lvl-*` tokens: the one allowed kind of rule) |
| `StarRating`, `StarsShow`, `HeartButton`; the "Bewertung entfernen" button | `StarRating` (`clearable`: its `bind` gets 0), `Stars`, `Heart` |
| progress bar (`.bar`, `.bar-fill`); the shopping page's own sr-only live line | `ProgressBar` or `Meter`; `ProgressBar announce` |
| `OfflineNote`, sync note, `on_reconnect` | `OfflineNote` (`offline` from its store, `on_retry`, `retry_on_visible`, `retry_every_ms`) |
| `DishImage` (picture with calm fallback, srcset); the `frame-fill` override | `ImageWithFallback` (its server's sizes in `srcset`; `fill=true` in a frame) |
| `Debounce` (tickets and a pause) | `Debounce` / `debounced` |
| warn and info banners | `Notice` |
| `ApiErrorBox`, `ApiErrorToast` | `LoadView` with `impl Failure for ApiError`, `ErrorBox`, `toasts.error_with_details` |
| `HealthBadge` and its tooltip | `Badge` with a `BadgeKind` per range and `title` |
| its tables (`.nutr`, `.ptable`, `.nt`, ...); the powder tables | `DataTable`; the powder tables with `footer`, `row_class` and `stacked` |
| the pill-bar tabs of the dish picker | `Tabs` (the kit's look) |
| Markdown shown as server HTML in `.md`; the logbook (`infused_log.rs`) | `Markdown` when the source is Markdown (`heading_ids`, `external_links`, `task_lists` for the logbook); otherwise the kit's `.md` rules |
| `FilterChips` on the powder page, the hand-written `chips-label` lines, per-chip descriptions | `CheckChips` with `show_label`, `option_disabled`, `option_class` (its `pf-off` mark, the allowed kind of rule) and `option_title` |
| the replace sheet's raw "Ersetzen" buttons; the hand-typed `.btn` links to the plan and the recipe | `Button` with `aria_label`; `LinkButton` with `on_click` |
| `<div class="page <screen>">` by hand | `Page class` |
| the logbook's row of two selects; 'Pausieren bis' and the body-values date | `Select hide_label`; `TextField` with `min`/`max` |
| a `Disclosure` the app closes after a save | `Disclosure` with `bind`, `heading` and `id` |
| `MetaCtx`, `modes`, `ImageSearch`, calendar table, costs, dish cards, swap sheet | stays |

**AbaLearn** (Leptos static app, aba-ui v0.3.0, vendored theme)

| The app's piece | Kit |
|---|---|
| `Shell` + `ThemeSwitch` + `init_theme` | `AppFrame` (the default palette aba); `ThemeSection`; `aba-boot.js` with `data-legacy-key` (re-vendor `aba-theme.css` and add `aba-boot.js` with its theme tool, both linked with `?v=<version>`, the tag without its `v` (`?v=0.5.3`): its service worker answers `/aba/` from its cache, section 2 step 1) |
| hand-written `.btn` buttons and links, `div.page` | `Button`, `LinkButton`, `Page` |
| its progress tables | `DataTable` (a `Meter` or `ProgressBar` in a cell through `Column::new`; `hide_label` when the column header names it) |
| `Md` / `md_html` with its symbol pass | `Markdown` with `text_hook` (its `symbols_html` already has the hook's contract: unescaped text in, escaped HTML or `None` out) |
| `no_pack`'s retry and link back; its import options; the "download refused" toast | `LoadView` with `retry_label` and `actions`; `DataSection`'s children; `try_download_text` |
| native checkboxes for written key points; normalising in Settings | `Checkbox` with children; `on_change` |
| `keys.rs` and `KeyHint` | `KeyboardShortcuts`, `Shortcut`, `KeyHint` (the kit also resets the keyboard flag on a pointer press); its keys are single letters and digits, so its settings page gets a switch that turns them off, passed as `enabled` (docs/conventions.md section 5, WCAG 2.1.4) |
| `Share` (a `<meter>` with percent) | `Meter` |
| `no_pack` (loading line, error box with reload, not found), its own `Load` enum | `LoadView` over `aba_ui::Load` with `impl Failure` |
| `Notices` (in-page storage notices with actions) | `Notice` with `actions` |
| the not-found fallback | `MessagePage` |
| raw file input, checkboxes, text areas, `<details>`, `.field-group` in settings | `DataSection` (import), `Checkbox`, `TextArea`, `Disclosure`, `Field`; the settings page from the settings sections |
| its `strings!` macro | `aba_ui::strings!` |
| choice cards, written cards, step rows, the exam bar, the question grid, formulas | stays |

**The second app** (a private Leptos client): its rewrite agent works from
[aba-ui-migration.md](aba-ui-migration.md) "The second app" and the private repo's own notes.

**AbaDay** (maud, aba-kit v0.2.0)

| The app's piece | Kit |
|---|---|
| `Shell::page_in`; its own task-local look middleware (`views::with_look`, `REQUEST_LOOK`) | `Shell::page_current` with the layer `theme::with_look` and `LOOK = Look::palette(Palette::Aba)` (or `Shell::page_themed` with `ThemeCookie`) |
| goal bars (`<progress>`, four colour steps, pace word) | `Meter` (`low`, `high`, `optimum` give the colour steps) or `ProgressBar`; inside their link `decorative`; the time bar `ProgressBar::thin().neutral()`, `warn()` once the target passed |
| choice (a fieldset of large radio buttons), `.choice*` rules | `RadioGroup` (`RadioGroup::row()` for a short scale); its "no entry" option is `.choice(RadioOption::new("", "–").spoken("no entry").quiet())` (0.5.2: read as "no entry", not filled like an answer when chosen) |
| tiles, rows, card heads; its `has-actions` rows (tasks, check-in fields) | `tiles`, `rows`, `card_head`; `Row::titled(..).actions(..).below(disclosure(..))` |
| CSS-only toast, `error_box`, `done_strip` | `toasts`, `ErrorBox`, `Notice` (the strip: `Notice::new(NoticeKind::Ok, ..).announced().flash()`) |
| `button_form`, inline forms; `move_form`, `later_form` | `button_form` (with a `Button` with `aria_label` and `title`, or an `IconButton`) |
| count badges, nearness chips | `badge`, `chips` |
| `plain(heading, sentence)`, personal-off notice | `MessagePage` (`NoAccess`, its own words, `.secondary(..)` for its second link "Back to today"), `Notice` |
| form rows; its answer forms | `Field` (answer forms: `autofocus()`, `native_required()`, `maxlength(n)`) |
| its Markdown viewer page | `aba_kit::ui::markdown` / `Markdown` (the same `md-left`, `md-center`, `md-right` classes, so its `ALLOWED` exception goes) |
| month grid, question cards | stays |
| its copies of `.main` and `.kv` rules | go |

**AbaWorkout's server pages** (maud, aba-kit v0.2.0)

| The app's piece | Kit |
|---|---|
| `SHELL_EN`, `SHELL_DE`, `SHELL_OFF` with `page_in` | the same shells with `page_themed`, `LOOK = Look::palette(Palette::Aba)` (the default look of every app) |
| `.card-head`, entries, days and sessions rows; the plan list | `card_head`, `rows`; today `Row::current()`, done days `Row::quiet()` |
| summary rows in `<details>` | `disclosure` |
| `fault()`, `personal_off()`, upload notices | `MessagePage` (`Fault`; for `personal_off` its own title and text, `.icon(Icon::Info)`, `.extra(..)` for the second line and `.no_home()` on `/`), `Notice` |
| its settings card | `theme_section` |
| its `Field::custom` with an own `input[type=file]` | `Field::file(..).accept(..).native_required()` |
| today, plan and sessions cards | stay, built from the twins |

Its layout check runs `measure-layout.ps1 -NoFixture -OpenDetails` (0.5.0), so the rows in its
closed `<details>` are measured too.

**AbaWorkout's app** (Svelte; its Leptos rewrite comes later). Its components map one to one:
Stepper → `Stepper`, Sheet → `Sheet`, Tabs → `Tabs`, Dialog → `ConfirmSheet`, Slider → `Slider`,
Disclosure → `Disclosure`, Toggle → `Checkbox switch`, Button → `Button`, Chip → the chips, Icon →
`Icon`, TopBar → `.page-head` in `Page`, Select → `Select`, IconButton → `IconButton`, Card →
`.card` with `CardHead`, EmptyState → `EmptyState`, ProgressBar → `ProgressBar`, Toast →
`Toasts`, SectionTitle → `CardHead`, Screen → `Page`. It takes the default palette `aba`, as every
app does (one look); its former look is close to the kit's `ember`, which a person can still pick.

**abaserver.net (www)** keeps its own ink-and-paper brand (a deliberate look); **aba-gate's
refusal page** becomes the `MessagePage` twin (`NoAccess`) once the gate serves the kit's
stylesheet (a later task of its own).

## 6. Checks before the push

1. The app's own: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`
   (with the new no-own-widgets test), and for a Leptos client
   `cargo build --target wasm32-unknown-unknown` of its web crate and its `trunk build`.
2. Layout: start the app and run AbaKit's `scripts/measure-layout.ps1 -NoFixture` on its main
   pages at 320, 390, 900 and 1280 px (exit 0), and look at the screenshots in light and dark and
   in two palettes (`aba`, the look of every app, and `contrast`).
3. In a browser run of the app (headless): no console error, no CSP violation; the theme picker
   changes the look and the choice shows in another app under the same domain after a reload; the
   0.3 theme key moved once; the back gesture closes a sheet; the language switch changes the
   widgets' words.
4. The app's CI green after the push. Its deploy follows its own process.

The report names: the tag the app is on, every widget it deleted, every kit gap it found (with the
piece it kept), and the checks with their results.
