# Moving an app onto AbaKit v0.14.0

**An app on 0.12.x does [adopt-v0.13.md](adopt-v0.13.md) first**, in the same change if it likes, and sets the tag to
v0.14.0 there. This page holds only what 0.14.0 adds. Read the 0.14.0 entry of [CHANGELOG.md](../CHANGELOG.md) too.

No Breaking line: no signature changed. What is new for an app is a switch in the theme picker, links to the
stylesheet and the boot script that carry a version, and API answers that are kept nowhere unless they say so.
The release also repairs the upgrade copies of `sqlite::open` and who the usage log records; neither needs a change.

## 1. Dependencies

| Kind | Change |
|---|---|
| Leptos client | `aba-ui` and its server crate's `aba-kit` on `tag = "v0.14.0"`; then `cargo update -p aba-kit -p aba-ui -p aba-core` |
| maud server | `aba-kit` (and `aba-core` where the page names its types) on `tag = "v0.14.0"` |
| an app that carries copies of `aba-boot.js` and `aba-theme.css` | copy both from the tag again, always together; `aba_kit::http::check_static_copy(dir)` tests that they equal the tag's |
| an app with browser tests of its own | `aba-browser-tests` on the same tag |

```rust
// In the tests of an app that carries copies (here in the folder `static`).
aba_kit::http::check_static_copy("static").unwrap();
```

With an old copy of the boot script an app that has its own theme shows the shared one until its own code has
run.

## 2. A theme for one app: the switch

The picker has the switch "Override the Aba theme", off by default. It comes with the tag: in `ThemePicker`,
`ThemeSection`, `theme_picker`, `theme_section` and on `/aba/theme`, with and without JavaScript. How it stores the
choice: [themes.md](themes.md), section 4.

| Only when the app | Do |
|---|---|
| says beside the picker that a pick counts for every app | take the sentence out, and its test: it is wrong while the switch is on, and the picker says it |
| must not have the switch | Leptos: `own_switch=false`. maud: `theme_picker_with(.., None)` in place of `theme_section` |
| counts the picker's buttons in a test | one more |
| changes the theme with its own script (a static app) | nothing: `window.abaTheme.read` and `set` mean the theme that counts here; `own()` and `setOwn(true)` are there for a switch |

```rust
// Leptos, only for an app that must not have the switch:
view! { <ThemeSection own_switch=false /> }
```

```rust
// maud, only for an app that must not have the switch (`look`: what the page is rendered with):
settings_section(texts(lang).themes.theme, theme_picker_with(lang, "/settings", look, None))
```

The page `/aba/theme` always has the switch, so such an app does not link to it.

A maud page answered outside `http::reject_cross_site_writes` and `theme::with_look` shows the picker without the
switch.

## 3. The links to the stylesheet and the boot script carry a version

A `Shell` links `/aba/aba-theme.css?v=<16 hex digits>` and the boot script the same way, so the first page after a
deploy does not get the previous build's stylesheet from the service worker.

A test that names the plain link takes the version in:

```rust
let link = format!("/aba/aba-theme.css?v={}", aba_kit::theme::files_version());
assert!(html.contains(&format!(r#"href="{link}""#)), "{html}");
```

An app with an `index.html` of its own and a service worker writes it into both links when it serves the page:

```rust
let v = aba_kit::theme::files_version();
let page = index
    .replace("\"/aba/aba-boot.js\"", &format!("\"/aba/aba-boot.js?v={v}\""))
    .replace("\"/aba/aba-theme.css\"", &format!("\"/aba/aba-theme.css?v={v}\""));
```

An app that did this with a function of its own gets the same digits, and drops the function.

## 4. API answers are not stored

`http::security_headers` and `security_headers_strict` add `Cache-Control: private, no-store` to an answer under
`/api`, or with a JSON body, that has none of `Cache-Control`, `ETag` and `Last-Modified`. An answer that should be
kept says so:

```rust
async fn units() -> impl IntoResponse {
    ([(header::CACHE_CONTROL, "private, max-age=3600")], Json(["g", "ml"]))
}
```

Pages get no default. A layer of the app's own that only added `no-store` to API answers can go.

## 5. Check before the promote

The app's own tests and its browser tests, and besides:

- the switch on and off once: on, a pick here changes this app only; off, the shared theme is back;
- the first page after the deploy, on a device that had the app open before: it has the new stylesheet;
- an answer the app's service worker or its client relies on keeping: it names its `Cache-Control`.
