# AbaKit

The repo is AbaKit. It holds three crates that share one version and one tag, named as Rust
crates are named:

- `aba-kit` (the repo root, `aba_kit` in code): the server side, everything below up to
  [aba-ui](#aba-ui-the-leptos-widgets-and-flows), including the maud twins of the widgets
  ([ui](#ui-the-maud-twins)).
- `aba-core` (`crates/aba-core`): what both sides share: the language and the built-in German
  and English texts, the icon drawings, the palettes, the token table, the words, lines and rules
  of the usage log (`uilog`), and the one Markdown
  renderer. It has no dependencies without features; its feature `markdown` adds pulldown-cmark
  (pure Rust), which aba-kit and aba-ui turn on.
- `aba-ui` (`crates/aba-ui`, `aba_ui` in code): the Leptos widgets and flows of the client side,
  styled by aba-kit's `aba-theme.css`. It builds for wasm32 and needs nothing of aba-kit's server
  crates. See [aba-ui](#aba-ui-the-leptos-widgets-and-flows).

Four more crates are for working on the kit, not for apps: `crates/aba-gallery` (every widget and
flow in every state), `crates/aba-browser-tests` (the gallery in headless Chrome under the
production CSP), `crates/aba-contract` (the markup contract's compare) and `crates/xtask`
(`cargo xtask css`, and `cargo xtask browser-tests`).

The pieces a small Rust web app behind a sign-on proxy needs, so that the next app does not write
them again. The server side was taken out of an existing app's server (axum, maud, SQLite), not
redesigned.

| Module | What an app gets |
|---|---|
| `identity` | `AbaUser`: the user the sign-on proxy names in `X-Aba-User` |
| `http` | the security headers, the guard against cross-site writes, `/healthz` and `/api/version` |
| `theme` | `aba-theme.css`, the theme boot script and the theme endpoint under `/aba/`, the person's theme (`ThemeCookie`) and the page shell for maud |
| `ui` | the maud twins of the widgets: the same markup and classes as aba-ui, rendered on the server |
| `telemetry` | the `tracing` setup |
| `sqlite` | the data layer: open and migrate a database, the `Db` handle, backup and restore ([Data: one way](#data-one-way)); feature `sqlite`, on by default ([Features](#features-a-server-without-a-database-from-050)) |
| `time` | instants as UTC RFC 3339 text, calendar days as `YYYY-MM-DD` |
| `pwa` | the manifest, head tags, service worker and register script of an installable app ([docs/pwa.md](docs/pwa.md)) |
| `uilog` | the receiver of the usage log and its page `/aba/log` ([docs/ui-log.md](docs/ui-log.md)), 0.13.0 |
| `Language` / `Lang` (crate root) | German (the default) or English for the texts aba-kit writes itself |

**The rule for this repo:** an app owns no widget of its own. Every widget and every workflow that
repeats in the apps (settings, export and import, delete everything, confirm in place, the
unsaved-changes guard, loading and errors, message pages, ...) lives here, in aba-ui and as a maud
twin, tested in the gallery and in headless Chrome, so a UI bug fixed here is fixed in every app.
[docs/adopt-v0.4.md](docs/adopt-v0.4.md) moves an app onto the kit in one
change, [docs/adopt-v0.6.md](docs/adopt-v0.6.md) onto the 0.6.0 charts and data widgets,
[docs/adopt-v0.7.md](docs/adopt-v0.7.md) onto the 0.7.0 widgets and the pwa module,
[docs/adopt-v0.8.md](docs/adopt-v0.8.md) onto the 0.8.0 tips, facts and browse widgets,
[docs/adopt-v0.9.md](docs/adopt-v0.9.md) onto the 0.9.0 widgets,
[docs/adopt-v0.10.md](docs/adopt-v0.10.md) onto the 0.10.0 live displays and tools,
[docs/adopt-v0.11.md](docs/adopt-v0.11.md) onto 0.11.0, with what each of its Breaking lines means,
[docs/adopt-v0.12.md](docs/adopt-v0.12.md) onto 0.12.0, where nothing moves as data comes in,
[docs/adopt-v0.13.md](docs/adopt-v0.13.md) onto 0.13.0: one layout for every app, server pages that
refresh in place, and the usage log, and
[docs/adopt-v0.14.md](docs/adopt-v0.14.md) onto 0.14.0: an app's own theme
([docs/kit-requests.md](docs/kit-requests.md) says how an app asks for a kit change);
[docs/conventions.md](docs/conventions.md) is the rule book for a widget,
[docs/markup-contract.md](docs/markup-contract.md) its markup, [docs/themes.md](docs/themes.md)
the theme system, [docs/layout.md](docs/layout.md) the one layout and [docs/ui-log.md](docs/ui-log.md) the usage log.

Built and tested with stable Rust 1.97.1 (edition 2024; `rust-toolchain.toml`), Leptos 0.8 and
trunk 0.22.1.

**Licence:** `MIT OR Apache-2.0`: either [LICENSE-MIT](LICENSE-MIT) or [LICENSE-APACHE](LICENSE-APACHE),
at your option. Unless you explicitly state otherwise, any contribution intentionally submitted for
inclusion in this crate, as defined in the Apache-2.0 license, is dual licensed as above, without
any additional terms or conditions. The icon drawings that follow Feather Icons (heart, star,
check, close, warning, external, refresh, image, info, camera, microphone, speaker, branch, pen,
chevrons right, the two dot icons, and the outlines of the sound file and the refresh with a
check) are under Feather's MIT licence; its copyright line and permission notice are in
[crates/aba-core/src/icon.rs](crates/aba-core/src/icon.rs).

## Add it to an app

```toml
[dependencies]
aba-kit = { git = "https://github.com/Abakus2k/AbaKit", tag = "v0.14.0" }
```

A Leptos client takes `aba-ui` from the same tag in its own crate (see
[aba-ui](#aba-ui-the-leptos-widgets-and-flows)); keep every crate of the kit on one tag, because
the widgets' markup and the classes in `aba-theme.css` that the server serves belong together.

The tag names a release, and `Cargo.lock` pins the commit it points to. Every tag stays as it was
(`v0.1.0` keeps working); what each one brought is in [CHANGELOG.md](CHANGELOG.md). Until a
release is tagged, `branch = "main"` follows the newest `main` (`cargo update -p aba-kit` then
moves the lock); to pin one commit, write `rev = "<commit>"`. The repository is public, so this
needs no token and no key: a CI runner and an image build fetch it like any other git dependency.

To work on the crate next to an app, point the app at a checkout instead (a path dependency only
builds where that checkout is):

```toml
aba-kit = { path = "../AbaKit" }
```

The app must use the same minor versions of `axum` (0.8), `maud` (0.27), `rusqlite` (0.43) and,
when it uses `time`, `chrono` (0.4) as aba-kit, because their types cross the API.

### Features: a server without a database (from 0.5.0)

aba-kit has one Cargo feature, `sqlite`, on by default: the data layer (`aba_kit::sqlite`), which
compiles SQLite from C (rusqlite's `bundled`). An app that
names no feature gets everything, as before. A server that keeps no database, above all one built
for musl without a C toolchain (a gate, a static site's server), leaves it out:

```toml
aba-kit = { git = "https://github.com/Abakus2k/AbaKit", tag = "v0.14.0", default-features = false }
```

What stays is pure Rust: identity (the id rule, `AbaUser`), http (security headers, the CSRF
guard, `/healthz` and `/api/version` with `VersionInfo`), theme (stylesheet, boot script, maud
`Shell`, `ThemeCookie`), the maud twins (`ui`), the usage log's receiver (`uilog`), telemetry, time and
the language. CI builds this for
`x86_64-unknown-linux-musl` on a runner without a musl C compiler, and runs clippy and the tests
both with and without the feature.

## The whole thing in one file

`examples/hello.rs` is a complete small app with every piece: a themed page that shows who you
are and counts your greetings in SQLite, with the `backup` and `restore` subcommands. Every Rust
snippet below is taken from it, except the English one under "Language", which is the doc test of
`Language`. The example sets no language, so its texts are German.

```sh
cargo run --example hello
```

Then open <http://127.0.0.1:8080/>. Without a sign-on proxy the page says "Nicht angemeldet". To be
someone, start it with a dev user:

```sh
ABA_DEV_USER=aba cargo run --example hello
```

(in PowerShell: `$env:ABA_DEV_USER = 'aba'; cargo run --example hello`).

## identity: who is asking

No app stores passwords or a user table. A sign-on proxy in front of the app names the user in
request headers, and the app believes them only from that proxy:

- `X-Aba-User`: the stable user id, for example `aba`. 1 to 64 characters out of lower-case ASCII
  letters, digits and `-`, `_`, `.`, `@`, starting with a letter or a digit (the rule of the sign-on proxy). It keys the user's rows, the same in every app. Any other id is a 400, and
  `ABA_DEV_USER` follows the same rule: so `.` and `..` are never a user id (an app may put the id
  into a file name), and `Anna` cannot be a second person next to `anna` (one file on a file
  system that ignores case). An app that builds a file name from the id on Windows still refuses
  the reserved names (`con`, `nul`, `com1`) itself.
- `X-Aba-Name`: the display name, percent-encoded UTF-8. Optional; the id stands in for it.
- `X-Aba-Apps`: the app ids this person may use, separated by commas (`notes,photos,wiki`), as
  the proxy knows them. Optional. `AbaUser::apps` is `None` without it and for the dev user; an
  app that shows what a person may use (a start page with a tile per app) shows nothing then.
  One part that is not an app id (lower-case letters, digits, `-`, at most 32) drops the whole
  list to `Some(vec![])`, and two `X-Aba-Apps` headers are refused with 400, as two users are.

Put an `Identity` into the app's state and tell axum where it is:

```rust
use aba_kit::{AbaUser, Identity};
use axum::extract::FromRef;

#[derive(Clone)]
struct AppState {
    identity: Identity,
    // ...
}

impl FromRef<AppState> for Identity {
    fn from_ref(state: &AppState) -> Identity {
        state.identity.clone()
    }
}

let identity = Identity::from_env().map_err(anyhow::Error::msg)?;
```

Then a handler takes the user as an argument:

```rust
// 401 without a user, 400 for a malformed X-Aba-User.
async fn greet(State(state): State<AppState>, user: AbaUser) -> Result<Redirect, StatusCode> { /* user.id */ }

// None without a user: for pages that also answer strangers.
async fn start(State(state): State<AppState>, user: Option<AbaUser>) -> Result<Response, StatusCode> { /* ... */ }
```

The server must be started with the peer address, or nobody is trusted:

```rust
axum::serve(listener, app(state).into_make_service_with_connect_info::<SocketAddr>()).await?;
```

| Variable | Meaning | Default |
|---|---|---|
| `ABA_TRUSTED_PEERS` | The addresses whose identity headers count: exact IPs separated by commas. No ranges, no host names. Behind a proxy this is the address the proxy's connections arrive from, as the app sees it (in a container network, the proxy's container or the network's gateway). A list replaces the default: loopback counts only when it is listed too, and `127.0.0.2` (any other address of 127.0.0.0/8) counts only when it is listed itself | `127.0.0.1,::1` |
| `ABA_DEV_USER` | The user of every request without a trusted header: for local runs and demo builds. **Never set it on the server** | none |

A header from any other peer is ignored, so a client cannot name itself. Two `X-Aba-User`, two
`X-Aba-Name` or two `X-Aba-Apps` headers in one request are refused with 400: it means the proxy
appended its header instead of replacing the client's.

In tests, give the router a peer address with `axum::extract::connect_info::MockConnectInfo`.

`identity::USER_HEADER` (and `NAME_HEADER`, `APPS_HEADER`) are public on purpose: an app that asks
another app behind the same proxy for something on behalf of the person whose page it renders
sends the same `X-Aba-User`. The receiving app believes it for the same reason it believes the
proxy: the caller's address is one of its `ABA_TRUSTED_PEERS`. Whether that is enough or a shared
secret header should be added is still open.

## http: headers, the CSRF guard, health

```rust
use aba_kit::http::{self, VersionInfo};
use axum::{Router, middleware};

let version = VersionInfo::new(
    env!("CARGO_PKG_NAME"),
    env!("CARGO_PKG_VERSION"),
    option_env!("GIT_SHA"),
);
Router::new()
    .merge(http::health_router(version))
    .merge(logged) // the app's own routes
    // the person's look on every page, also on those built in IntoResponse (see "theme")
    .layer(middleware::from_fn_with_state(LOOK, theme::with_look))
    .layer(middleware::from_fn(http::reject_cross_site_writes))
    .layer(middleware::from_fn(http::security_headers))
```

- **`security_headers`** sets seven headers on every response: `Content-Security-Policy`
  (`http::CONTENT_SECURITY_POLICY`: own origin only, no inline script or style),
  `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer`, `X-Frame-Options: DENY`,
  `X-Robots-Tag: noindex, nofollow`, `Cross-Origin-Resource-Policy: same-origin` and
  `Cross-Origin-Opener-Policy: same-origin`. Put it outermost; it replaces what a handler set.
  The last two matter because the identity is ambient: the proxy names the user by the source
  address, not by a cookie, so without them another site's page could load an answer (a page, an
  API answer) as an `<img>` or `<script>` and learn from it, and a page it opens could reach back
  into it. An app that wants another app's page to embed one of its answers cannot do that with
  this layer; none does (each app's CSP allows its own origin only).
  An answer of the API (a path under `/api`, or a JSON body) that has none of `Cache-Control`, `ETag` and
  `Last-Modified` also gets `Cache-Control: private, no-store`: it is about one person. An app that
  wants one kept sets the header itself; a page (HTML) about one person sets its own `no-store`.
- **`reject_cross_site_writes`** is the CSRF guard. **It is a rule, not an option**, for every app
  that takes its user from `identity`: the identity comes from the network, so without the guard
  any web page the user opens could change the app's state. Every method but GET, HEAD and
  OPTIONS is a write, and what the browser itself says decides first: `Sec-Fetch-Site`
  `same-origin` or `none` passes whatever `Origin` says; `cross-site`, `same-site`, any other
  value and the header twice answer 403. Only a request without `Sec-Fetch-Site` (an old browser,
  curl) is judged by its `Origin`: none or the app's own host passes, another host, another port
  and `null` answer 403. `Origin` cannot decide for a browser: under `Referrer-Policy:
  no-referrer` a browser sends `Origin: null` with the app's own form POST (the doc comment of
  `reject_cross_site_writes` has the whole table and why it is safe). The other half of the rule
  is the app's: **a GET never changes state.**
- **`health_router`** serves `GET /healthz` (the text `ok`) and `GET /api/version`
  (`{"name", "version", "git_sha"}`), both `Cache-Control: no-store`. The commit is the `GIT_SHA`
  of the process environment, else the one baked in at build time (`GIT_SHA=... cargo build`).
  An app that says more in its version (since 0.2.0) passes its own `Serialize + Clone` body with
  the `VersionInfo` flattened into it, and keeps no router of its own:

```rust
#[derive(Clone, Serialize)]
struct Version {
    #[serde(flatten)]
    build: VersionInfo,
    personal_data: bool, // {"name", "version", "git_sha", "personal_data"}
}
let health = http::health_router(Version { build: version, personal_data });
```

  An app with its own answer for a wrong method (`method_not_allowed_fallback`, a JSON 405) gives
  the health routes the same fallback and merges them outside its request log, so a wrong method
  on them is that JSON 405 and the health check's calls stay out of the log:

```rust
let health = http::health_router(version).method_not_allowed_fallback(method_not_allowed);
Router::new()
    .merge(health)
    .merge(logged) // the app's routes: its own method_not_allowed_fallback, then its TraceLayer
```

- **`healthcheck(addr)`** is for an image's `HEALTHCHECK`. A minimal runtime image has no shell
  and no curl, so the binary asks itself:

```rust
Some("--healthcheck") => {
    return if http::healthcheck(addr) { ExitCode::SUCCESS } else { ExitCode::FAILURE };
}
```

An error this crate answers with (400, 401, 403) has one JSON body:
`{"code": "forbidden", "message": "...", "details": []}`. The message is German unless the app
sets a [language](#language-the-six-texts-aba-kit-writes-itself).

## theme: one look, five palettes

`aba-theme.css` holds the design tokens, the base rules, the shell with its navigation (bottom tab
bar on phones, side navigation from 900 px), the generic building blocks (`.card`, `.page-head`,
`.eyebrow`, `.btn` with `.primary`, `.danger`, `.ghost`, `.big`, `.btn-row`, `.icon-btn`, `.input`,
`label.field`, `.field-group`, `.fields`, `.badge`, `.note`, `.error-box`, `.kv`) and the classes of every
aba-ui widget and flow and of every maud twin. It needs nothing from another origin and no inline
style. It is generated (`cargo xtask css`) from the token table in `aba_core::tokens` and the
ordered partials in `assets/theme/`; a test fails when the committed file differs.

**Themes.** A theme is a palette times a scheme ([docs/themes.md](docs/themes.md) is the whole
system):

| Palette (`data-palette`) | Look |
|---|---|
| `aba` (the default) | the green look of 0.3, unchanged |
| `ember` | an app's former look (0.5.3): orange on deep blue (dark), orange on cool grey and white (light) |
| `ocean` | blue |
| `plum` | violet |
| `contrast` | high contrast, every text at least 7:1 |

The scheme is `data-theme="light"` or `"dark"` on `<html>` (the attribute of 0.3), none for the
system's preference. Every palette times scheme passes a contrast test (text 4.5:1, focus ring and
the edges of controls 3:1), on the host and as Chrome draws it. `--control-border` is the edge of
a control, `--border` a divider's. For an app's own good and information colours (a correct
answer, a gain, a hint) the theme declares `--ok`, `--ok-bg`, `--ok-text`, `--info`, `--info-bg`
and `--info-text` in every palette and scheme (0.5.3), checked like `--danger` and the warning
pair; the kit's own badges and notices keep their colours.

**The person's choice** is the `aba_theme` cookie (`scheme=dark&palette=ember`), shared by every
app under abaserver.net (`Domain=abaserver.net`; host-only on any other host, so a local run keeps
its own), `Path=/`, `SameSite=Lax`, `Secure` on https, a year. An app has a default look (its
palette and scheme); a part the person never picked shows the app's default. The picker's switch
"Override the Aba theme" gives one app a theme of its own (the cookie `aba_theme_app`, for that address
only): its picks change this app only, and the other apps' picks do not change it.

Serve it:

```rust
use aba_kit::theme;

let logged = Router::new()
    .route("/", get(start))
    .with_state(state)
    .merge(theme::router());
```

`theme::router()` answers:

| Path | What |
|---|---|
| `GET /aba/aba-theme.css` | the stylesheet (`Cache-Control: no-cache` with an ETag; with `?v=` and `theme::files_version()`, as a `Shell` links it, kept for a year) |
| `GET /aba/aba-boot.js` | the boot script: puts the cookie's look on `<html>` before the first paint (an external file, so the CSP needs no inline script); kept as the stylesheet is |
| `POST /aba/theme` | the theme picker's form without a script: the posted `scheme` or `palette` over the choice that counts in this app, or its switch (`own`), stored, `303` back to `back` (a path of the app; anything else goes to `/`). The app's `reject_cross_site_writes` guards it like any write |
| `GET /aba/theme` | a theme page every app gets (`?back=<path>&lang=de\|en&default=<palette>`), rendered on the server in the person's theme |

**A maud app** wraps every view in the shell, which also links the stylesheet:

```rust
use aba_kit::theme::{NavLink, Shell};
use maud::{PreEscaped, html};

const SHELL: Shell = Shell {
    app: "Hello",
    nav: &[NavLink { href: "/", label: "Start" }],
    // More for <head>, written as it is: manifest, icons, the app's own stylesheet. Without a
    // <link rel="icon"> here the page gets an empty one (data:,), so no /favicon.ico request.
    head: PreEscaped(""),
};

let content = html! {
    div class="page-head" { h1 { "Hallo" } }
    div class="card" {
        dl class="kv" {
            div { dt { "Benutzer" } dd { (user.id) } }
            div { dt { "Name" } dd { (user.name) } }
        }
    }
};
SHELL.page("Start", "/", content) // title "Start · Hello"; "/" is the request path
```

`page` and `page_in` (another language, see "Language" below) load the boot script, so the page
shows the person's theme with no change of the app's own. Better, the server writes the theme
itself, with no script and no flash: `ThemeCookie` is an extractor that never fails, and
`page_themed` writes `data-palette`, `data-theme`, the browser's `color-scheme` and a
`theme-color` onto the page:

```rust
use aba_kit::{Language, theme::{Look, Palette, ThemeCookie}};

const LOOK: Look = Look::palette(Palette::Ember); // the app's default look

async fn tasks(theme: ThemeCookie) -> Markup {
    SHELL.page_themed(Language::German, theme.look(LOOK), "Aufgaben", "/aufgaben", html! { ... })
}
```

**Every page in the person's look (0.5.0).** A page built where no request is at hand (an error
or a refusal in `IntoResponse`, an extractor's rejection, the router's fallback) has no
`ThemeCookie` to ask. The layer `theme::with_look` knows the person's look for the whole request
(the cookie over the app's default), and `Shell::page_current` writes it, as `page_themed` does:

```rust
use aba_kit::theme::{self, Look, Palette};
use axum::middleware;

const LOOK: Look = Look::palette(Palette::Aba);

let app = Router::new()
    .route("/", get(start))
    .layer(middleware::from_fn_with_state(LOOK, theme::with_look));

// in a handler or in IntoResponse:
SHELL.page_current(LANG, "Title", "/path", html! { ... })
```

`theme::current_look()` reads the look (`None` outside the layer, and then `page_current` is
`page_in`, whose boot script applies the cookie in the browser). It answers while the request's
own future runs: not in a task the handler spawns, nor in a `Db` closure (a blocking thread). The
layer needs no tokio of aba-kit's own, so it builds with `default-features = false`. The example
`hello` uses it for its 404 and its database-error page.

The picker of a maud page is the twin `aba_kit::ui::theme_picker(lang, back, scheme, palette)`, a
form that posts to `/aba/theme`, or the whole theme section `aba_kit::ui::theme_section(lang,
back, look)` (see [ui](#ui-the-maud-twins)). Its switch is there on a page answered inside
`reject_cross_site_writes` or `with_look`.

**Tokens an app sets.** One token is the app's to set, never the theme's: `--toasts-top`, the
height of an app's own sticky header, on `:root` (`--toasts-top: 56px;` in its stylesheet). The
toasts at the top (`ToastPlace::Top`, the maud `toasts_top`) start below it; without it the offset
is 0. Since 0.9.0 `--toasts-left` and `--toasts-right` are the same kind: an app with a side rail
or a narrow column sets them on `:root` and the toast stack stays inside its content column (0
without them: the full width).

**Scrims, the pill radius and the bar colour (0.9.0).** `--scrim` and `--scrim-strong` are the dim
layer behind a popup (a menu, an image viewer), per scheme; the Sheet draws `--scrim`.
`--pill-radius` is half a one-line chip's height: chips, badges and a toast's action button take
it, so a piece whose text wraps is a rounded box, not a pill that cuts into its words
(`aba_kit::theme::wrapping_pill_rules(css, never_text)` checks a stylesheet for the old
`999px`). After a change at run time (`window.abaTheme.set`, aba-ui's picker) both
`theme-color` metas follow the new look. docs/themes.md has the details.

**A Leptos app** loads the boot script and the stylesheet in its `index.html`, in front of its own
stylesheet (`data-palette` names the app's default palette; see
[aba-ui](#aba-ui-the-leptos-widgets-and-flows) for the rest):

```html
<script src="/aba/aba-boot.js" data-palette="aba"></script>
<link rel="stylesheet" href="/aba/aba-theme.css" />
```

With a service worker, the app's server writes `?v=` and `aba_kit::theme::files_version()` after both
addresses when it serves `index.html`. Otherwise the first page after a deploy gets the previous
stylesheet from the worker's cache.

**A static app** (no kit server) copies `aba-boot.js` and `aba-theme.css` from the tag and loads
them the same way; its own script changes the theme through `window.abaTheme.set({ scheme:
"dark" })`.

An app's own stylesheet may add tokens and classes. It does not redefine the kit's, and it holds
no rule for a kit widget: the widget's look is fixed here, for every app.

**Long words.** A text with one long unbroken word (a path, a web address, a long compound) breaks
inside the page; it does not make the page wider than the phone, which would also push the fixed
tab bar's right-hand tabs off the screen. `.main` has `overflow-wrap: anywhere`, which everything in
the shell's main element inherits (headings, paragraphs, list lines, labels). A `.kv` pair keeps a
label and its value on one line when they fit and puts them on two lines when they do not, so a
short label is never squeezed apart. Put your own markup in the shell and it follows the same rule.
Three bars of the kit keep every word whole instead (0.5.1): the bottom tab bar, the segmented bar
and the radio row's cards are each at least as wide as their longest word, so a long word
("Einstellungen", "Wahnsinnig") takes the room it needs and the others share the rest. Their words
together must fit the phone: five tabs with one word of 13 letters fit at 320 px. A tab's icon
sets no minimum beyond its 24 px drawing: the pill beside it (12 px a side, 8 px below 360 px)
narrows first, so seven tabs with icons and short words fit from 320 px. When the words do not
fit, the segmented bar scrolls sideways inside its place and the radio row wraps onto a second
line; the tab bar has no such way out, so keep its labels short. A badge keeps its words whole
too (0.5.2): its narrowest width is its longest word (`overflow-wrap: break-word`, which counts no
break inside a word for that width), so a group of badges in an app's flex row beside a long text
is never squeezed to one letter; a single word wider than the badge's place is cut at its edge.
A badge that may hold such a word (an address, an e-mail, a long user tag) takes `breaks`
(aba-ui's `<Badge breaks=true>`, the maud `Badge::new(..).breaks()`): it breaks the word anywhere
and shows all of it, and its narrowest width is one letter, so keep it out of a squeezed row.
measure-layout.ps1 counts cut badges in its CutBadges column.

**The focus above the tab bar (0.5.2).** Below 900 px the tab bar is fixed over the bottom of the
window, and a control that gets the keyboard's focus would be scrolled only to the window's
bottom edge, under the bar (WCAG 2.4.11). The document's `scroll-padding-bottom` is the bar's
height, its safe area and 8 px, so every focused control ends above the bar; a text area is
scrolled until the line with the caret is above it (the browser reveals the caret, not the whole
box). Nothing for an app to do: it comes with the stylesheet. While aba-ui's `DiscardBar` is in
the page (an editor with unsaved changes), the padding also keeps the bar's height free, which
the bar writes to `--discard-h` on `<html>`, so a focused field ends above the sticky bar too.

**Your own flex rows need one of two remedies.** `overflow-wrap: anywhere` lowers the minimum width
of every flex item in `.main` to one letter, not only of the items that hold a long word. In a row
of your own that does not wrap, a short label or a `.btn` next to an ordinary multi-word sentence is
squeezed until it breaks apart (measured at 320 and 390 px: "Gelesen" becomes G/el/es/e/n, and
"Bearbeiten" becomes Be/ar/bei/ten). Prevent it in one of two ways:

- `flex-wrap: wrap` on the row: the label and the text go onto two lines when they do not fit on one, or
- `flex-shrink: 0` on the label or button side: it keeps its width and the text gives way.

`min-width: 0` on the free-text side does **not** prevent it (measured: the label is still broken
apart); it is only the right rule for the value of a `.kv` pair, which also wraps. The alternative
`overflow-wrap: break-word` on `.main` would leave flex items alone, but then every flex item that
holds a long word needs its own `min-width: 0` or the page widens again, which is the problem this
rule solves, so the theme keeps `anywhere`. `scripts/measure-layout.ps1` has all three cases as
fixture rows (see "Checks"); for an app's own pages use `-NoFixture`.

## Language: the six texts aba-kit writes itself

aba-kit writes six short texts that a person or a client reads. `Language` (crate root; since
0.4.0 the same type as `aba_kit::Lang`, `aba_ui::Lang` and `aba_core::Lang`) is German or English
for these. The built-in texts of the maud twins and of aba-ui's widgets (`aba_core::texts(lang)`)
take the same `Lang`; every other text on a page is the app's.

| Where | German (the default) | English |
|---|---|---|
| `lang` attribute of `<html>` (page shell) | `de` | `en` |
| the skip link (page shell) | Zum Inhalt springen | Skip to content |
| `aria-label` of the navigation (page shell) | Hauptnavigation | Main navigation |
| 401 of `AbaUser`: `message` of the JSON error | Nicht angemeldet | Not signed in |
| 400 of `AbaUser`: `message` of the JSON error | Ungültiger Benutzer im X-Aba-User-Header | Invalid user in the X-Aba-User header |
| 403 of the cross-site guard: `message` of the JSON error | Änderungen nur aus der App selbst | Changes only from the app itself |

**The default is German, as it always was: an app that sets nothing is unchanged** (the status and
the `code` of an error are the same in both languages). An app that wants English sets it in the
three places that write these texts, with one constant:

```rust
use aba_kit::{Identity, Language, http, theme::Shell};
use axum::{Router, middleware};

const LANGUAGE: Language = Language::English;

// 1. The page shell: lang, skip link and navigation label.
SHELL.page_in(LANGUAGE, "Today", "/", content)

// 2. The identity's 401 and 400 (the identity lives in the app's state).
let identity = Identity::from_env().map_err(anyhow::Error::msg)?.with_language(LANGUAGE);

// 3. The guard against cross-site writes: the same guard, with the language as its state.
Router::new()
    .merge(logged)
    .layer(middleware::from_fn_with_state(LANGUAGE, http::reject_cross_site_writes_in))
    .layer(middleware::from_fn(http::security_headers))
```

`Shell::page`, `http::reject_cross_site_writes` and an `Identity` without `with_language` are the
German forms. `IdentityRejection` carries the language of its identity (`Missing(Language)`,
`Invalid(Language)`). A Leptos client's `Shell` writes the same `lang`, skip link and navigation
label in the language it is given (`provide_lang`).

## ui: the maud twins

`aba_kit::ui` is the maud twin of every widget a server-rendered page can use: the same elements,
classes and ARIA as the aba-ui widget (both are compared with the same fixture of
[docs/markup-contract.md](docs/markup-contract.md)), so a page of a maud app and a page of a
Leptos app look and read the same, and one fix in `aba-theme.css` fixes both. A twin that writes a
built-in text takes the page's `Lang` and reads the same table as aba-ui
(`aba_core::texts(lang)`); a twin with options is a small builder that implements `maud::Render`.
Nothing writes an inline style or script: every action is a link or a form.

```rust
use aba_kit::Lang;
use aba_kit::ui::{Button, ErrorBox, Field, Notice, NoticeKind, Row, button_form, rows, spinner};
use maud::html;

let lang = Lang::German;
html! {
    (Notice::new(NoticeKind::Warn, "Der Speicher ist fast voll.").title("Achtung"))
    (rows([Row::new("Brot", "2,40 €").meta("Bäckerei")]))
    form method="post" action="/tasks" {
        (Field::text("title", "Titel").value("Einkaufen").help("Erscheint in der Liste.").required())
        (Button::new("Speichern").primary().submit())
    }
    (button_form("/tasks/42/delete", &[], Button::new("Löschen").danger()))
    (ErrorBox::new("Die Liste konnte nicht geladen werden.").retry(lang, "/tasks"))
    (spinner(lang))
}
```

| Twin | aba-ui widget |
|---|---|
| `spinner(lang)`, `spinner_text(text)` | `Spinner` |
| `ErrorBox::new(message)` (`.details`, `.retry(lang, href)` as a link, `.retry_as`, `.extra`), `error_box` | `ErrorBox` |
| `Notice::new(kind, text)` (`.title`, `.actions`, `.announced()`, `.size(NoticeSize::Big)` (0.11.0), `.flash()`: fades and folds away after 3 s, CSS only, `.over()`: over the page, moves nothing, 0.12.0; for more than one, `over_layer([a, b])`), `NoticeKind` (Info draws the i in a circle) | `Notice` |
| `EmptyState::new(title)` (`.text`, `.icon`, `.action`) | `EmptyState` |
| `MessagePage::new(lang, kind)` (`.title`, `.text`, `.home(href, label)`, `.secondary(href, label)`, `.no_home()`, `.extra(markup)`, `.icon(icon)`), `MessageKind::{NotFound, Fault, NoAccess}` | `MessagePage` |
| `Toast` and `toasts(..)`, `toasts_top(..)` (the top place, below `--toasts-top`): the flash toast after a form post; it fades by CSS after 6 s (12 s for an error), not while hovered or focused, and stays in the accessibility tree. It comes with the page, so a screen reader reads it in page order instead of announcing it: put the area first in the page's content | `ToastArea` |
| `Button::new(label)` (`.primary()`, `.danger()`, `.ghost()`, `.danger_text()`, `.big()`, `.icon`, `.href` makes it a link, `.submit()`, `.named(name, value)`, `.disabled()` (on a link: no link, 0.11.0), `.aria_label(name)`, `.title(tip)`, `.widest_of([..])`, 0.12.0), `IconButton::new(icon, label)` (`.badge(lang, n)`, `.badge_label(words)`, `.description(text)`, `.pressed(on)`, `.class(..)`, 0.11.0), `button_form(action, hidden, button)` (one POST button in its own form; the button a `Button` or an `IconButton`, any `FormButton`) | `Button`, `LinkButton`, `IconButton` |
| `ProgressBar`, `Meter` (native `<progress>` and `<meter>`; `.hide_label()`, `.decorative()`, `.announce()`; the bar also `.tone(ProgressTone)`, `.neutral()`, `.warn()`, `.thin()`; `.label_markup(..)`, `.hide_value()`; without `.text(..)` the percentage or the number, `.lang(..)`) | `ProgressBar`, `Meter` |
| `PageHead::new(lang, title)` (`.back(label, href)`, `.sub(..)`, `.actions(markup)`, `.beside()`, `.hide_title()`, `.class(..)`) (0.13.0) | `PageHead` |
| `card_head(heading, aside)`, `card_head_level`, `rows([Row::new(title, value).meta(..)])` (`Row::titled(title)` without a value, `.meta_lines(n)` 0.13.0, `.actions(markup)`, `.below(markup)`, `.current()`, `.quiet()`), `tiles([Tile::link(name, href).about(..), Tile::planned(name)])`, `chips(items)`, `disclosure(summary, open, body)` and `Disclosure::new(summary, body)` (`.open(..)`, `.heading(level)`, `.id(..)`, `.class(..)`) | `CardHead`, `RowList`, `Tiles`, `Chips`, `Disclosure` |
| `Row::body(markup)`, `Disclosure::line(text)`, `Tile::heading(level)`, `.label_markup(..)`, `.badges(..)`, `.body(..)`, `field_pair(first, second)`, `Stat::href(url)`, `ColorKey::new([KeyEntry::new(text, KeyColor::Series(slot)).dashed()]).label(..)` (0.11.0) | `Row` `body`, `Disclosure` `summary_line`, `Tile` `heading`, `label_view`, `badges`, children; `FieldPair`, `Stat` `href`, `ColorKey` |
| `Avatar::new(name)` (`.src(..)`, `.size(AvatarSize)`, `.decorative()`, `.whole()`, `.lazy()`), `AvatarStack::new(lang)` (`.face(avatar)`, `.more(n)`, `.size(..)`, `.label(..)`), `cover_tiles([CoverTile::new(title, href, cover).about(..).badges(..)])`, `key_value_list(pairs, columns)`, `Row::end_icon(icon, label)` (0.9.0) | `Avatar`, `AvatarStack`, `CoverTiles`/`CoverTile`, `KeyValueList`, `Row` `end_icon` |
| `badge(kind, icon, text)` and `Badge::new(text)` (`.kind`, `.icon`, `.title`, `.class`, `.breaks()` 0.5.2, `.widest_of([..])` 0.12.0) | `Badge` |
| `link_chips(label, [LinkChip::new(text, href).current(..)])`, `check_chips`, `radio_chips` (`ChoiceChip` with `.disabled(..)`, `.class(..)`, `.title(..)`; the legend a text, screen-reader only, or `ChipsLegend::shown(text)`), `RadioGroup::new(legend, name).option(..)` (`.row()`: up to six short choices on one line; `.choice(RadioOption::new(value, title))` with `.hint(..)`, `.spoken(words)`: read in place of the title, `.quiet()`: not filled like an answer when chosen, `.class(..)`, 0.5.2), `stars(lang, value, max)`; since 0.9.0 `ChoiceChips::check(legend, name)` / `::radio` with `.chip(ChoiceChip::new(v, t).icon(Icon))` and `.icons_only()` | `LinkChips`, `CheckChips` (`option_icon`, `icons_only`), `RadioChips`, `RadioGroup`, `Stars` |
| `ScrollMore::new(lang, next_href)` (`.list(id)`, `.label(..)`, `.busy(..)`, `.margin_px(..)`; `/aba/aba-more.js`), `Pager::new(lang, previous, next)` (`.position(i, n)`, `.labels(..)`, `.label(..)`; `/aba/aba-pager.js`) (0.9.0) | `ScrollMore`, the pager of `Sheet` |
| `LivePage::new(lang, made_at)` (`.every(secs)`, `.stale_after(secs)`, `.class(..)`), `LivePart::new(key, content)` (`.say(words)`, `.class(..)`; `/aba/aba-live.js`) (0.13.0) | none: a Leptos app has signals |
| `Table::new(caption).column(..).numeric_column(..).row([..])` (`.row_with_class(class, [..])`, `.footer_row([..])`, `.stacked()`: labelled cells below 700 px; `.width_chars(n)` and `.one_line()` for the column added last, 0.12.0: columns that keep their width, cells cut with an ellipsis; `.lines(n)`, 0.13.0: cells of one to four lines whose room is kept; without rows `.empty(..)` or "Nothing to show", `.lang(..)`) | `DataTable` (without sorting) |
| `Field::text`, `::number` (`.unit`), `::textarea`, `::select` (`.group(label, options)`), `::checkbox`, `::switch`, `::file` (`.accept(types)`, `.multiple()`), `::custom` (`.id`, `.value`, `.checked`, `.help`, `.error`, `.required`, `.native_required()`, `.maxlength(n)` (a number's too since 0.5.2), `.width(NumberWidth)` (a number's, since 0.9.0), `.autofocus()`, `.min`, `.max`, `.inputmode`, `.enterkeyhint`, `.hide_label()`, `.label_markup(markup)`, `.label_aside(markup)`) | `TextField`, `NumberField`, `TextArea`, `Select`, `Checkbox`, `Field` |
| `markdown(source)` (the rules of 0.4) and `Markdown::new(lang, source)` (`.heading_ids()`, `.external_links()`, `.task_lists()`, `.text_hook(&fn)`, `.footnotes()`, `.drop_html_comments()`, `.address_hook(&fn)` (0.7.0), `.row_headers()`, `.id_prefix(..)`, `.content_lang(..)`, `.class(..)`): the same renderer as aba-ui (`aba_core::markdown`) | `Markdown` |
| `settings_section(heading, body)`, `theme_section(lang, back, look)` (the theme picker under "Theme") | `SettingsSection`, `ThemeSection` |
| `theme_picker(lang, back, scheme, palette)`: posts to `/aba/theme` (`THEME_PATH`); `theme_picker_with(lang, back, look, own)` says whether the switch "Override the Aba theme" is on, off or left out | `ThemePicker` |

Also there: `icon(Icon)`, `Icon`, `Palette`, `Scheme`, `texts(lang)` and `Texts` (the built-in
words, for a button of the page's own), `uid(prefix)` and `describedby`.

What needs a script has no twin: sheets, tabs, the stepper, sortable table headers, removable
chips, the slider's live value, held buttons, the picture viewer, the heart, the clearable
rating, the image fallback, the avatar's colour and crop, confirm in place and the settings
flows other than the plain section and the theme section (data, delete everything, language,
about). A server page does the same with a page of its own, a native `<details>` or a form.

## telemetry: logs

```rust
aba_kit::telemetry::init(); // once, first thing in main
```

Lines go to stdout, where a container runtime or a service manager collects them. `RUST_LOG` is
the filter (default `info`); `LOG_FORMAT=json` writes one JSON object per line.

Request spans are tower-http's layer around the app's routes, but not around `/healthz`, which a
container health check calls on a timer:

```rust
use tower_http::trace::{DefaultMakeSpan, DefaultOnResponse, TraceLayer};
use tracing::Level;

.layer(
    TraceLayer::new_for_http()
        .make_span_with(DefaultMakeSpan::new().level(Level::INFO))
        .on_response(DefaultOnResponse::new().level(Level::INFO)),
)
```

## sqlite: the app's own database

```rust
/// The schema: entry `i` takes the database from version `i` to `i + 1`. Append only;
/// never edit a shipped entry.
const MIGRATIONS: &[&str] = &["CREATE TABLE greetings (
       user_id  TEXT PRIMARY KEY,
       count    INTEGER NOT NULL
     );"];

let state = AppState {
    identity: identity.clone(),
    db: Db::open(&data_dir.join("hello.db"), MIGRATIONS)?,
};
```

`open` creates the file if needed, sets the pragmas (busy timeout 10 s, WAL, `synchronous =
NORMAL`, `foreign_keys = ON`) and runs the missing migrations, each in its own `IMMEDIATE`
transaction with its `PRAGMA user_version`. It refuses a database newer than the build, and one
where WAL does not take effect (an in-memory database, a network share). Before it upgrades an
existing database it writes a checked copy next to it (`hello.db.pre-v2`) and keeps the newest
three, so the previous build can still start after a rollback. When a later step of an upgrade fails
and the server restarts by itself, the copy from before the first step stays as well.

One connection writes. A server keeps it in a `Db` (`Db::open` is `open` plus the handle) and every
handler goes through it. Every row is keyed by `AbaUser::id`. How the handle, the copies and the
two subcommands work is the next section.

## Data: one way

**The rule:** every app opens, migrates, backs up and restores its SQLite database only through
`aba_kit::sqlite` and its `Db` handle, and stores time only as `aba_kit::time` writes it. Then a
bug fixed here is fixed in every app, and no app stores or copies its data another way.

| Function | What it does |
|---|---|
| `sqlite::open(path, MIGRATIONS)` | Opens (creates) the database with the house pragmas, WAL checked; migrates; a checked `.pre-v<N>` copy before an upgrade |
| `sqlite::open_existing(path)` | The same pragmas for an existing file; creates nothing, migrates nothing: for the `backup` and `restore` subcommands |
| `sqlite::Db` | The one connection of a server: `Db::open`, `Db::new(conn)`; `db.read(f)`, `db.write(f)`, `db.with(f)` run `f` on a blocking thread; `db.lock()` for start-up and tests |
| `sqlite::read(conn, f)` | `f` in a read transaction (one state across its queries) with writes refused |
| `sqlite::write(conn, f)` | `f` in an `IMMEDIATE` transaction: committed on `Ok`, rolled back on `Err` or a panic |
| `sqlite::refuse_writes(conn)` | `PRAGMA query_only`, read back: the lock of an app that runs without personal data |
| `sqlite::backup_to(conn, file)` | The one way to copy: SQLite's online backup, one self-contained file, `quick_check`, never overwrites. Returns `Backup { path, bytes, schema }` |
| `sqlite::restore_from(conn, file, MIGRATIONS)` | The one way to restore: checks the file, keeps a checked copy of the live database, restores through SQLite. Returns `Restore { schema, before }`. Refuses a damaged live database (its copy fails `quick_check`) and names the next row |
| `sqlite::restore_over_damaged(db, file, MIGRATIONS)` | The opt-in for a damaged live database (`restore --from <file> --replace-damaged`): works on the path, keeps the damaged files byte for byte, unchecked, restores into a fresh file and moves it into place. Returns `DamagedRestore { schema, kept }` |
| `sqlite::with_foreign_keys_off(conn, step)` | A table rebuild: foreign keys off around one `IMMEDIATE` transaction, `PRAGMA foreign_key_check` before the commit |
| `time::now()`, `time::format(t)`, `time::parse(s)` | An instant: UTC RFC 3339 text with milliseconds, `2026-11-28T13:05:09.120Z` (what `Date.toISOString()` writes; it sorts in time order) |
| `time::today()`, `time::day_of(t, zone)`, `time::format_day(d)`, `time::parse_day(s)` | A calendar day: `YYYY-MM-DD`, local (`TZ`), or in the app's zone |

### The handle in a server

The closure's error type is the closure's own (`rusqlite::Error`, `anyhow::Error`, the app's); the
app turns it into its answer once:

```rust
/// A database error as the answer: logged (the SQL problem, never a value of a row), 500.
fn failed(error: rusqlite::Error) -> StatusCode {
    tracing::error!(%error, "database error");
    StatusCode::INTERNAL_SERVER_ERROR
}

state
    .db
    .write(move |conn| {
        conn.execute(
            "INSERT INTO greetings (user_id, count) VALUES (?1, 1)
             ON CONFLICT (user_id) DO UPDATE SET count = count + 1",
            [user.id],
        )
    })
    .await
    .map_err(failed)?;
```

- `write` takes the write lock before the closure runs, so two writers never deadlock; another
  process's write is waited for (busy timeout 10 s), not failed.
- `read` refuses a write inside it (`PRAGMA query_only` for its length): a write belongs in `write`.
- A panic in the closure reaches the caller as the same panic; the transaction is rolled back and
  the next call uses the connection on. In a handler that means hyper drops the connection. An app
  that answers its own JSON 500 instead wraps its router in tower-http's `CatchPanicLayer`
  (feature `catch-panic`), which catches this panic like any other in a handler
  (`tests/db_panic.rs`):

```rust
.layer(tower_http::catch_panic::CatchPanicLayer::custom(json_500)) // fn(Box<dyn Any + Send>) -> Response
```

- **A second process that writes while the server runs** (a subcommand, a script) opens its own
  connection with `open_existing` and uses the same `sqlite::write` and `sqlite::read`. SQLite's
  locks and the busy timeout keep the two apart.
- **Personal data off:** `sqlite::refuse_writes(&conn)?` before `Db::new(conn)`. Every write then
  fails, a `read` does not lift it, and `restore_from` refuses the connection.

### Schema changes

`MIGRATIONS` is append only: entry `i` takes the database from version `i` to `i + 1`. An
`ALTER TABLE ... ADD COLUMN` is one step. A change SQLite cannot make in place (a new constraint,
another column type, a dropped column with a constraint) is a table rebuild, SQLite's twelve steps,
and **its first statement is `PRAGMA foreign_keys = OFF;`**:

```sql
PRAGMA foreign_keys = OFF;
CREATE TABLE plans_new (
  id      INTEGER PRIMARY KEY AUTOINCREMENT,
  user_id TEXT NOT NULL CHECK (user_id <> '')
);
INSERT INTO plans_new (id, user_id) SELECT id, user_id FROM plans;
DROP TABLE plans;
ALTER TABLE plans_new RENAME TO plans;
-- then the indexes, triggers and views of plans again
```

`open` runs such a step through `with_foreign_keys_off`: foreign keys off before its transaction,
`PRAGMA foreign_key_check` before the commit (a row that points nowhere fails the step and nothing
of it is kept), foreign keys on again after. Without it, `DROP TABLE plans` would delete every row
that points at a plan (`ON DELETE CASCADE`); a `PRAGMA foreign_keys` written inside a step does
nothing, because SQLite ignores it inside a transaction, so `open` refuses a step that sets it
anywhere but first.

### The two subcommands every app adds

```text
<app> backup --to <file>
<app> restore --from <file>
<app> restore --from <file> --replace-damaged
```

aba-kit takes no argument parser; the wiring is a match on the arguments, in `main` before the
server starts (from `examples/hello.rs`):

```rust
fn data_command(db: &Path, args: &[String]) -> anyhow::Result<String> {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    Ok(match args[..] {
        ["backup", "--to", file] => {
            let copy = sqlite::backup_to(&sqlite::open_existing(db)?, Path::new(file))?;
            format!("{file}: {} bytes, schema {}", copy.bytes, copy.schema)
        }
        ["restore", "--from", file] => {
            let mut conn = sqlite::open_existing(db)?;
            let done = sqlite::restore_from(&mut conn, Path::new(file), MIGRATIONS)?;
            format!("restored; before it: {}", done.before.path.display())
        }
        ["restore", "--from", file, "--replace-damaged"] => {
            let done = sqlite::restore_over_damaged(db, Path::new(file), MIGRATIONS)?;
            let kept: Vec<String> = done.kept.iter().map(|p| p.display().to_string()).collect();
            format!("restored; the damaged files as found: {}", kept.join(", "))
        }
        _ => anyhow::bail!(
            "usage: hello backup --to <file> | hello restore --from <file> [--replace-damaged]"
        ),
    })
}
```

`main` prints the line and exits 0 on `Ok`, prints the error (`{error:#}`) to stderr and exits 1
on `Err`. An app that can run without personal data checks that first and refuses `restore`.

### What the server's nightly copy expects from them

The server's timer runs the app's own `backup` subcommand (in its container, as the app's user),
so every copy anywhere is made by `backup_to`:

- **`backup --to <file>`** exits 0 only when `<file>` is there, one self-contained SQLite file
  (journal mode DELETE, no `-wal` or `-shm` beside it, so restic or a plain copy takes it whole)
  that passed `quick_check`; stdout has one line with its size and schema version. Any other exit
  code: no file at `<file>` (an unfinished `<file>.part` is removed), the reason on stderr.
- **It never overwrites.** An existing `<file>` is an error, so the timer gives each copy a new
  name (the date, or date and time for the copy before a deploy or a restore) and removes old ones
  itself. A missing folder is created. No database yet is an error too ("there is no database
  at ..."); a timer that may run before the app's first start checks for the file first.
- It runs while the server serves: the copy holds every committed row, those still in the `-wal`
  included, and the server's writes go on.
- **`restore --from <file>`** runs with the app stopped (the timer's restore stops it, takes its own
  copy with `backup --to`, restores, starts it). It exits 0 only when the database was replaced and
  passed `quick_check`; stdout names the copy of the database from before, which it leaves next to
  the database as `<db>.pre-restore-<UTC stamp>` (the newest three are kept). Any other exit code:
  the live database is as it was (or, should the check after the restore fail, put back from that
  copy; the message says which), the reason on stderr. It refuses a file that is not SQLite, one in
  WAL mode (rows may sit in a `-wal` beside it), one that fails `quick_check`, one with a newer
  schema than the binary or with no schema version, and one with another page size.
- A restored older copy is migrated by the app's next start, with its own `.pre-v<N>` copy.
- **A damaged live database** cannot be copied (its copy fails `quick_check`), so the plain
  `restore --from <file>` refuses it, and its message names the way over it; a file SQLite no
  longer takes for a database fails `backup` and `restore` already at opening, with the same
  pointer. **`restore --from <file> --replace-damaged`** (`sqlite::restore_over_damaged`, with the
  app stopped) is that way. It never opens the damaged database: it checks the source as above,
  restores it into a fresh file next to the database (`<db>.restore.part`, checked), keeps the
  damaged files byte for byte as `<db>.damaged-<UTC stamp>` plus `-wal`, `-shm` and `-journal` for
  each that is there (unchecked by design, never over an existing file, never removed by the
  tool), then sets the old side files aside and moves the fresh file into place, so no old `-wal`
  is replayed into it, and opens it with the house pragmas and `quick_check`. Exit 0 only then;
  stdout names the kept files. When it fails before the move, the live files are untouched and
  nothing of the attempt is left; when the move itself fails (on Windows: the app still holds the
  files), what was set aside is put back and the message says so. The plain `restore` that refused
  first has opened the database, and SQLite folds the `-wal` into the file when it closes; the kept
  copy is then the file alone, with the same rows.
- Fallback for a build without `--replace-damaged`: stop the app, move the database together with
  its `-wal` and `-shm` aside, start the app once (a fresh database), stop it and restore.

## What is different from the original code

For whoever moves the app this code was taken from onto the crate (a Leptos client and an axum
server):

| Piece | The original app | aba-kit |
|---|---|---|
| Trusted peers | A flag `TRUST_USER_HEADER` plus loopback (`is_loopback`, so all of 127.0.0.0/8) | The list `ABA_TRUSTED_PEERS`, default `127.0.0.1` and `::1`. Once it is set only the list counts: an app that keeps the old meaning (loopback plus the list) builds the list itself and passes it to `Identity::new`; `127.0.0.2` and the like count only when listed. `Identity::new(&[], Some("default"))` is the old "flag off" |
| No user | Always the user `default` | `Option<AbaUser>` is `None` and `AbaUser` answers 401, unless a dev user is set. An app that keeps the original's fallback user sets it in code, `Identity::new(&peers, Some("default"))`, never through `ABA_DEV_USER`, which a server never sets |
| Display name | Not read | `X-Aba-Name` in `AbaUser::name`; two `X-Aba-Name` headers are a 400, as two users are |
| The user id | 1 to 64 of ASCII letters, digits, `-`, `_`, `.`, `@` (so `.`, `..`, `.x` and capitals pass) | Lower-case letters and digits first, then also `-`, `_`, `.`, `@`; 1 to 64 (the sign-on proxy's rule). Any other `X-Aba-User` is a 400, and `Identity::new` refuses such a dev user |
| Two `X-Aba-User` headers | The first one counts | 400 |
| The person's apps | Not read | `X-Aba-Apps` in `AbaUser::apps` (the proxy's list) |
| CSRF guard | Only paths under `/api/` | Every path, so a maud app's form targets are covered |
| CSRF guard, `Sec-Fetch-Site` against `Origin` | A foreign `Origin` (`null` included) is refused whatever `Sec-Fetch-Site` says, so a plain form POST of its own page (`Origin: null` under `no-referrer`) would be refused; its client writes with `fetch()` in `cors` mode, which sends the real origin, so it is not hit | `Sec-Fetch-Site` decides first: `same-origin` and `none` pass whatever `Origin` says, `cross-site`, `same-site` and any other value are refused; only without `Sec-Fetch-Site` does `Origin` decide (`null` refused). Changed because the old rule refused every plain form POST of a maud app |
| `/healthz`, `/api/version` | `no-store` from the cache middleware | They set `no-store` themselves. Give `health_router` the app's `method_not_allowed_fallback` and merge it outside the request log, so a wrong method keeps its JSON 405 and `/healthz` is not logged (under http, `health_router`) |
| The version body | `VersionInfo` only | `health_router` takes any `Serialize + Clone` body, so an app with more to say (`personal_data`) flattens `VersionInfo` into its own struct instead of copying the router |
| Caching of API answers | `no-store` from the cache middleware | The header layer's default is `private, no-store`, for an answer that says nothing itself |
| Cross-origin headers | None | `Cross-Origin-Resource-Policy: same-origin` and `Cross-Origin-Opener-Policy: same-origin` on every response: another site's page cannot load an answer as a subresource or share a window with a page |
| Links to the stylesheet and the boot script | The plain addresses | With `?v=` and `theme::files_version()`, so the previous build's service worker does not answer them |
| Navigation columns | Six, fixed | One per tab, all of one width where the words fit; a label of several words wraps inside its tab, and a word stays whole: a tab is at least as wide as its longest word (`minmax(min-content, 1fr)`, since 0.5.1; 0.4.1 to 0.5.0 broke a long word inside its tab) |
| Long words | A long unbroken word widens the page unless the class has its own `overflow-wrap` (a few do); a `.kv` value like `12,34 €` is squeezed onto two lines at 320 px | `.main` breaks anywhere, and a `.kv` label and value go onto two lines when they do not fit on one (`flex-wrap`, `min-width: 0` on the value). Drop the original's copies of `.kv > div` and `.kv dd` when switching: they would come after the theme and override its `gap` and margin. **Check its other flex rows:** many of them do not wrap and have no `flex-shrink: 0` on the short side, and `.main`'s `overflow-wrap: anywhere` squeezes a short label or button in such a row apart next to an ordinary sentence. After the switch run `scripts/measure-layout.ps1 -NoFixture` on its pages and give each row that breaks `flex-wrap: wrap` or `flex-shrink: 0` on the label or button (see "Long words" under theme) |
| Language of the shell texts and the three JSON error messages | German only | German by default, the same; `Language::English` is a setting (`Shell::page_in`, `Identity::with_language`, `http::reject_cross_site_writes_in`) |
| Upgrade copies | Named with chrono; `VACUUM INTO`, made one file | Same names; `backup_to` (online backup, one file, `quick_check`, written as `.part` first): a damaged database is not upgraded; the copy with the oldest schema of an upgrade is never the one deleted |
| WAL | Set, the answer not read | Checked: `open` fails when `PRAGMA journal_mode = WAL` does not answer `wal` |
| Migration steps | `unchecked_transaction` (deferred) | `IMMEDIATE`; a step that starts with `PRAGMA foreign_keys = OFF;` runs as a table rebuild (`with_foreign_keys_off`); a `PRAGMA foreign_keys` elsewhere in a step is refused; a step another program has done meanwhile is not run again |
| The connection in the server | `Arc<Mutex<Connection>>` and a `db` helper of its own | `Db`: `read` (writes refused), `write` (`IMMEDIATE`), `with`; the closure keeps its own error type; a panic reaches the caller (where the original's helper answered a JSON 500, tower-http's `CatchPanicLayer::custom` does), a transaction left open is rolled back |
| Backup and restore | `backup_to` private, for the copy before an adoption; a restore is a written procedure | `backup_to` and `restore_from` public, the `backup --to` and `restore --from` subcommands; all pages in one backup step (rusqlite's `Connection::backup` takes 100 per step, so another process's write in between restarts it). A damaged live database: `restore_over_damaged` (`--replace-damaged`) keeps its files byte for byte and restores over it |
| Time | Its own `chrono` calls | `time`: instants as UTC RFC 3339 with milliseconds, days as `YYYY-MM-DD`; the copies' names use `chrono` too |

## What is not in here

These stay in each app, because they are tied to its own layout: the cache rules and the charset
fix for served files, the static file service with the client-route fallback, compression, the
error type with its extractors, the shutdown signal, the app's icon files (favicon and PWA icons;
the line icons of a Leptos page are aba-ui's), and the nightly timer (a server script, which runs
the app's own `backup` subcommand).

## Charts and data widgets (0.6.0)

Both twins draw a chart from the same geometry (`aba_core::chart`), so one fixture checks both:
`LineChart`, `BarChart`, `Sparkline`, `DotPair`, `ShareBar` and `HeatTiles` (`aba_kit::ui` and
`aba_ui`), with the colour tokens `--series-*`, `--seq-*` and `--div-*` that every palette
declares, and `aba_core::format` for money (integer cents), numbers, percentages and changes
(`Delta`, `MoneyText`). Around them: `Stat` and `Stats`, `FilterBar`, `MonthStepper`,
`RangePresets`, day groups, the compact density, server-sorted tables with spanning cells and row
headers, `FileDrop` and `FileButton`, `download_bytes`, a navigation with sections and a More tab,
and a strict CSP constant for an app without WebAssembly (`http::CONTENT_SECURITY_POLICY_STRICT`).
A maud page with a chart loads `/aba/aba-chart.js` (`theme::CHART_PATH`, served by
`theme::router`) for the styled read-out and the keys; without it the chart still works.
A maud page with a stepping number field (`Field::number(..).step(..)`, `min`, `max`) loads
`/aba/aba-number.js` (`theme::NUMBER_PATH`, `defer`) for the arrow keys; without it the field is
a plain text field.
[docs/charts.md](docs/charts.md) is their markup and behaviour,
[docs/adopt-v0.6.md](docs/adopt-v0.6.md) what an app deletes and calls per widget.

## Buttons that open something, the icon link, the file picker and the action menu (0.9.0)

- `Button` and `IconButton` take `expanded` (`aria-expanded`) and `haspopup`
  (`Haspopup::Menu`, `Listbox` or `Dialog`): the trigger of a menu, a picker or a panel says what
  it opens and whether it is open. Both are written only when the app sets them; the state is the
  app's. The maud `Button` and `IconButton` have `.expanded(..)` and `.haspopup(..)`.
- `IconLinkButton` (`aba_ui`, `aba_kit::ui`): an icon-only link that looks like `IconButton`
  (`a.icon-btn` with a name and the same text as tooltip), for a back arrow or a plus that goes to
  a page. `ui=ui_name!("..")` (maud `.ui(..)`) names it for the usage log (0.13.0).
- `FilePicker` (`aba_ui`, `aba_kit::ui`): a button-looking picker for files, with an icon,
  `accept`, `capture` (the front or the back camera), `multiple` and a busy state. The Leptos one
  gives `on_files` the `web_sys::File`s untouched; read them yourself, or use `FileDrop`, which
  reads and checks. The maud one is the label around the input of a form the page posts.
- `ActionMenu` with `MenuItem` (`aba_ui`): a popup menu of actions behind an icon button, the
  WAI-ARIA menu button: arrow keys, Home and End, Escape, a press outside, Tab and a choice close
  it, the focus goes back to the trigger; it opens below the trigger, above when there is no room,
  and stays inside a 320 px window. `use_menu` with `MenuAnchor` and `MenuList` is the same for a
  trigger of your own, `open` lets the app hold the state. In `aba_kit::ui` the twin is a native
  `details` with links (`MenuItem::link`) and one-button forms (`MenuItem::post`) and no script,
  without a `role=menu` it could not keep.

Since 0.11.0:

- A busy `Button`, `IconButton`, `FilePicker`, `FileButton` or `FileDrop` keeps the keyboard
  focus: it says `aria-disabled` and `aria-busy` and takes no press.
- `IconButton badge` counts in the corner and says the count in the button's name; `description`
  is a second sentence (tooltip and accessible description). `LinkButton` takes children as its face.
- `ScrollMore failed`: pass it. Without it a load that fails is asked for again without end.
- `ActionMenu` closes on the phone's back and when the focus leaves; `MenuItem::link(label, href)`,
  `.checked(on)` and `.at_once()`. A click outside an open menu is given again once its history step
  is taken. A plain item's callback runs after the menu's history step, so it may navigate or
  open a sheet; one that needs the click itself (clipboard, share, file chooser) is `.at_once()`.

## Live values, lamps, timelines, held buttons and pictures (0.10.0)

| Widget | Props | maud twin |
|---|---|---|
| `Readout`, `Readouts` | `label`, `value` (none: no data) or `text`, (`unit`, `digits` 1, `widest`, `trend: Direction`, `lowest`, `highest`, `state: LiveState`, `state_text`, `size: ReadoutSize`, `note`, `announce`; 0.12.0: `widest_of` the words and `widest_unit` the unit whose room is kept, `on_click` with `haspopup` or `href`: the whole readout is a button or a link) | `Readout::new(lang, label, value)` (`.widest_of(words)`, `.widest_unit(unit)`, `.href(address)`), `readouts` |
| `StatusStrip` | `label`, children (four to eight `Readout`s with `size=ReadoutSize::Compact`), (`end`: a control); the app frame shows one above every page with `AppFrame strip=..` | `StatusStrip::new(label, values)` (`.end(control)`, `.sticky()`) |
| `LiveChart` | `title`, `series: Vec<LiveSeries>` (`LiveSeries::new(label, points)`, `.slot(..)`, `.dash(..)`, `.end_label(false)`; the points a signal of `(seconds, value)`; `Dash` is at the crate's root), (`floor`: the y axis never goes below it, `unit`, `digits` 1, `window` in seconds, `now`, `gap` 2 s, `marks: Vec<LiveMark>`, `limits: Vec<LiveLimit>`, `height` 200 (40 at least), `paused`, `pause_button` true, `fill`: as high as its container, 0.12.0; `head` true: `false` leaves title and legend to screen readers and draws no pause button, 0.12.0) | `LiveChart::new(title, &LiveSpec, &[LiveLine])` (`.head(false)`) |
| `GroundTrack` | `label`, (`track`: metres east and north of the origin, `markers: Vec<TrackMarker>` (`TrackMarker::new(MarkerKind::Moving, east, north, label).course(135.0).old(true).outside_fit()`), `doubt: Doubt`, `areas: Vec<TrackArea>` (`TrackArea::new(AreaShape::Ellipse { .. } or AreaShape::Polygon(..), label).stroke(AreaStroke::Dashed).old(true)`, six at most, with a key), `dots: Vec<(f64, f64)>` (300 at most, one path), `rings`, `origin`, `known` true) | `GroundTrack::new(lang, label, &track)` (`.marker(..)`, `.area(..)`, `.dots(..)`): no zoom |
| `BearingPointer` | `label`, (`from`, `bearing`, `heading`, `distance` in metres, `unit` and `digits` of its own, `arrive_within`, `position_known` true, `announce`, `size: ReadoutSize` `Big` or `Fill`, 0.11.0) | `BearingPointer::new(lang, label, bearing)` |
| `Gauge` | `label`, `value`, `min`, `max`, (`zones: Vec<GaugeZone>`, `unit`, `digits`, `shape: GaugeShape` Bar or Arc, `state`, `state_text`, `announce`) | `Gauge::new(lang, label, value, min, max)` |
| `StatusLight`, `Annunciator` | `label`, `state: LampState`, (`state_text`, `changed_at` in ms since 1970, `size: LampSize` `Big`: read from a few metres, 0.12.0; 0.13.0: `href`: the whole lamp is one link named by name and word; `bare`: no box, phrasing content, for the line of a `Disclosure`; `announce`: says its changes without a panel); the panel: `label`, children, (`announce` true) | `StatusLight::new(lang, label, state)` (`.age(seconds)`, `.big()`, `.href(url)` and `.bare()` 0.13.0), `Annunciator::new(label, lamps)` (`.lamp(..)`) |
| `AnswerLight` (0.12.0) | `label`, `answer: Option<bool>`, (`yes_word`, `no_word`, `unknown_word`, `yes: LampState` Ok, `no: LampState` Warning, `size`, `changed_at`; `href`, `bare`, `announce` as on `StatusLight`, 0.13.0): a tick, a cross or a third sign; the words and the time keep their room; give a big one at least 16 rem of width | `AnswerLight::new(lang, label, answer)` (`.words(yes, no, unknown)`, `.yes(..)`, `.no(..)`, `.age(seconds)`, `.big()`, `.href(url)`, `.bare()`) |
| `EventTimeline` | `label`, `steps: Vec<TimelineStep>` (`.at`, `.done`, `.skipped()`, `.problem()` for one that happened and is bad, 0.11.0, `.state`), (`now` in seconds from the zero time, `grace`, `digits`, `zero` "T", `announce`) | `EventTimeline::new(lang, label, steps)` |
| `HoldButton` | `label`, `on_hold`, (`on_start`, `on_release: Callback<Duration>`, `on_let_go`: the finger is off, 0.13.0, `control: HoldControl`: the program ends a hold with a reason, 0.13.0, `hold_ms` 1000, `gap_ms` 0, `hold_key`: a `KeyboardEvent.code`, `hold_key_label`, `hold_key_over_sheets`: the key passes an open sheet, 0.13.0, `detail`, `holding_label`, `confirm`: the effect a second step names, `sheet_text`, `kind`, `size`, `icon`, `disabled`, `busy`, `back_closes`) | none (a script) |
| `Button`, `IconButton` with `on_long_press` | a resting finger, a right click, the menu key and Shift+F10; with `use_menu` its `menu.open()`, or a sheet's `open.set(true)` | none (a script) |
| `PictureViewer` | `label`, `pictures: Vec<Picture>` (`Picture::new(src, alt)`, `.caption(..)`, `.full(src)`, `.size(width, height)`, `.file_name(name)`), (`index: Bind<usize>`: two-way; `strip`: a row that scrolls and snaps under the finger, keeps its place while pictures are added or one changes its source, dots up to five pictures and a counter above; `save`: a save link on the full screen; `max_zoom`; `footer: Callback<usize, AnyView>`) (0.10.0, `strip` and the rest 0.11.0) | `PictureStrip::new(lang, label, pictures)`: a row to scroll |
| `FullScreenPictures` (0.11.0) | `open: RwSignal<bool>`, `label`, `pictures`, (`index`, `save`, `max_zoom`, `footer`: the app's content under the shown picture): the full screen alone, opened by the app. Escape, Back and the close button close it, an emptied list too | none (a script) |
| `SideView` (0.11.0) | `label`, `outlines: Vec<Outline>` (`Outline::outside(points)`, `::inside`, `::highlighted`, `.open()`; points `(along, across)` in metres), `marks: Vec<AxisMark>` (`AxisMark::new(at, label, AxisMarkKind::Circle\|Quartered\|Diamond\|Triangle)`), (`standing`: without it the box decides, `description`) | `SideView::new(lang, label).outline(..).mark(..)`, (`.standing(..)`, `.description(..)`) |

- A value may change ten times a second: nothing beside it moves, and a screen reader hears only a
  change of the state that lasted a second, and only with `announce` (a panel of lamps announces
  unless told not to).
- `SideView` draws to one scale: zero is the tip (left when lying, at the top when standing), a
  positive `across` is up, or right when standing. Lying it fills the width of its box, standing the
  height (480 px where the box has none of its own).
- `ReadoutSize::Fill` takes the height and the width of its box, so give the box a height; 260 px is
  read from 3 m. `note` is a short word on where the value comes from ("est.", "max", "derived").
- `LiveChart` draws at most five times a second however often the points come, and a quarter of an
  hour at ten points a second stays smooth (docs/charts.md). It moves by itself, so it has a pause
  button; leave that out only where the page has another way to stop it. A series that ended earlier
  than the newest second has no value at the right edge; paused, the chart keeps a copy of what it
  shows, so the app may go on dropping old points.
- `widest_of` (0.12.0, on `Readout`, `Badge` and `Button`) is the whole list of the words that can stand
  there, in the language shown; `widest` and `widest_unit` do the same for a number and a unit. Pass
  them wherever a text changes while somebody looks: nothing beside it moves then.
- A pressable `Readout` is a button or a link itself: do not put it into one.
- With `fill` the chart takes the height of its container, so give it a box of its own with a height.
  It needs a measure and so a script: the maud twin has no `fill`.
- The angles of `BearingPointer` are degrees clockwise from north; `aba_core::bearing` has
  `bearing_of(east, north)`, the compass words and the turn between two directions.
- Every state is a word and an icon beside its colour. The app decides what is stale: it gives
  `LiveState::Stale` when its last message is too old.
- `HoldButton` is protection against a stray touch, not a safety device: what must not happen
  twice or at the wrong time is checked where the command arrives.
- After every `on_start` of a `HoldButton` comes exactly one `on_hold` or one `on_release` (0.11.0), so a
  server that measures the hold too can refuse an action without a start. A label that changes ends
  the hold; a text for the time of the hold is `holding_label`.
- The order of the callbacks never varies (0.13.0): `on_start`, then `on_hold` or `on_release`, then
  `on_let_go`, each once, and all three before the next `on_start`. `on_let_go` says that the finger or the
  key is off: at once with a release by letting go, later when the hold acted or was ended while the finger
  stayed. It also comes when nobody would tell any more (the window without the focus, a tab in the
  background, the button taken out, a browser's menu that took the key).
- A program ends a hold with `HoldControl` (0.13.0): `let control = HoldControl::new()`, `control=control` on
  the button, `let press = control.press()` in `on_start`, and later `press.end("The gate is locked")`. It ends
  that press only, also while its sheet asks, and answers `false` when it came too late. The reason stands in
  the place of the hint, which has room for two lines from the start; give a small button a wide place.
- `hold_key="KeyE"` holds the button from anywhere (0.11.0): not in a text entry, not while a sheet is open
  unless `hold_key_over_sheets`. Of several buttons with one key only one is held (0.13.0): in the uppermost
  open sheet that shows one, else in the page, the first that is not off.
- `hold_key_over_sheets=true` (0.13.0) lets the key pass every dialog the kit opened itself (sheets, questions,
  the full screen of the pictures), and only as a letter, 1 to 9 or F1 to F24. An app's own modal `<dialog>`
  stops it, and a text field in the sheet keeps its keys while it has the focus. A sign over the sheet shows the
  hold. Give it only to what matters more than anything a sheet can ask.
- `use_keys_reach()` is false while no key reaches the page, for a line that says so
  (`use_keys_reach_over_sheets()` for the keys that pass a sheet, 0.13.0). A key alone can be
  pressed by speech input or by accident (WCAG 2.1.4), so give a setting that leaves `hold_key` empty.
- `ButtonKind::Practice` is for a rehearsal that does nothing; put the class `practice-area` on the bar or
  the panel around it. `ButtonSize::Huge` is as wide as its container: size that.

## Tools around live values (0.10.0)

| Widget | Props | maud twin |
|---|---|---|
| `GroundTrack` with `map: TileLayer` | `TileLayer::new("/tiles/{z}/{x}/{y}.png", GeoPoint::new(lat, lon) of the origin, credit)`, `.credit_href(..)`, `.levels(first, last)`; `GeoPoint::metres_from(origin)` turns a position into the track's metres | `.map(TileLayer)`: it does not move |
| `LiveChart` with `cursor`, `ChartZoomBar` | `ChartCursor::new()`, handed to each chart and to the bar (`follow`: a sixth button, "stay at the newest"); `.at`, `.range` and `.follow` are signals of the app's to read and set | none (a script) |
| `Scrubber` | `label`, `bind: Bind<f64>` in seconds, `to`, (`from`, `step` 1, `marks: Vec<LiveMark>`, `range: Bind<Option<(f64, f64)>>`, `format`, `disabled`) | none (a script) |
| `use_device_position`, `use_device_heading`, `AccessButton` | `DevicePosition { access, fix }` (`DeviceFix`: `lat`, `lon`, `accuracy`, `altitude`, `speed`, `at_ms`), `DeviceHeading { access, heading, accuracy }`; the button: `label`, `access`, (`detail`) | none |
| `QrCode`, `copy_text` | `label`, `text`, (`caption`, `least` 192 px, `size` in px: that square whatever the text, 0.12.0; `show_text` true) | `QrCode::new(lang, label, text)`, `.caption(..)`, `.least(..)`, `.size(..)`, `.hide_text()`: no copy button |
| `SoundCues`, `SoundControls` | `SoundCues::new()` or `::with(muted, volume)`; `.play(Tone::new(hertz, ms).times(n))`, `.say(phrase)`, `.stop()`, `.state()`, `.playing()`; the controls: `cues`, (`test: Cue`) | none |
| `KeepAwake`, `use_keep_awake`, `FullScreenButton` | (`bind: Bind<bool>` for a switch, `label`); `use_keep_awake(on) -> Signal<AwakeState>`; (`target`: an element's id, `label`) | none |
| `LogTail`, `LogBuffer` | `LogBuffer::new(most)` with `.push(line)`, `.extend(lines)`, `.clear()`; `label`, `log`, (`filter` true, `paused`) | `LogTail::new(lang, label, lines)`: the lines alone |
| `CheckList` | `label`, `items: Vec<String>`, `bind: Bind<Vec<Option<f64>>>` (`Date.now()` of each tick), (`in_order` true, `time`, `reset` true) | `CheckList::new(lang, label).item(CheckItem::new(..).ticked(time)).action(href)`, `.any_order()`: a form |
| `LegibilitySwitch`, `provide_legibility` | (`bind: Bind<bool>`); docs/themes.md, section 7 | the class `legible` |

- The map's tiles come from the app's own server: a path (`/tiles/..`), which the CSP allows as it
  is. An address of another server draws nothing. The credit is always shown; serve tiles whose
  licence allows it, and say whose they are.
- Position, heading, the screen that stays on and the clipboard need a secure address (https, or
  localhost), and an app that sends a `Permissions-Policy` must allow `geolocation`,
  `accelerometer`, `gyroscope`, `magnetometer`, `screen-wake-lock` and `fullscreen` for itself.
  A phone asks its question only after a press: run `access.ask` in a click, or use `AccessButton`.
  `access.on` says whether it listens: a position that is lost for the moment is `Unavailable`, still
  on, and comes back by itself.
- The `target` of a `FullScreenButton` takes the page's ground, some room at its edge and a scroll bar
  where it needs one, unless the app gives it its own.
- Sounds need one press on the page first. `SoundControls` says so while a cue waits, and its test
  button is that press. A phrase is read by a voice that is on the device; without one for the
  app's language two tones sound in its place. A cue that waited over ten seconds is dropped.
- `KeepAwake` and `SoundCues` stop with the view that made them.

## Parts of a server page that refresh in place (0.13.0)

Maud only: a Leptos app has signals. The page says once when it was made (`LivePage`), puts a
`LivePart` round each piece that changes and loads the script; a job or a handler renders the
same page as before.

```rust
html! {
    (LivePage::new(lang, made_at).every(30).stale_after(180))   // made_at: Unix seconds
    (LivePart::new("checks", checks_list).say("3 of 12 checks fail"))
    (LivePart::new("host", host_tiles))
    script src=(theme::LIVE_PATH) defer {}
}
```

- Every 30 s (`every`, at least 5) while the page is visible, the script asks for the page's own
  address and puts in the children of each part whose HTML the server changed. A failed request, a
  redirect to another path (a login) or a page without `.live-page` changes nothing.
- A part waits while it holds the focus, a selected text, an open dialog or popover, a pressed
  pointer or a field the person changed. The field holds nothing back once the server's page shows
  it as the person left it (by id or name); one the server never shows so stays outside a part, or
  the page's script sets its `defaultValue` after saving. A fold with an id keeps what the person
  opened, a table its sideways scroll, a log the place it was scrolled to. Give folds and tables
  inside a part ids of your own, the same at every rendering, and none shaped like a counted one
  (`t-12`, `s-3`, `p-80`); the ids the kit counts itself are not taken for a change, and `uid` with
  another prefix does not belong in a part.
- Other keys (a part more or less) reload the page, once, not while the person is editing.
- After `stale_after` seconds (at least 120) a line says "Not updated for 5 minutes", counting on;
  it has its room from the start (two lines in the legible mode on a phone), so nothing moves. The status region says that once, and a part's
  `say` when it changes; a part is no live region.
- A part that changed sends `aba:live` (its key in `detail`) for a script of the page's own. The
  kit's scripted pieces (`ScrollMore`, `Pager`, charts with a script) stay outside a part, and so does
  anything inside a `p`.
- Without the script the page is complete and stands still. A page written to a file works too,
  served by a web server: write `theme::LIVE_JS` beside it as `aba/aba-live.js`.

## The usage log's receiver (0.13.0)

`aba_kit::uilog` takes the lines a page records about what is pressed and what changes, checks each one, keeps them in
files and gives the person they are about a page `/aba/log` to switch the log on and off, read it, take it along and
delete it. One receiver for many apps behind the sign-on proxy, or one inside an app on the person's own computer:

```rust
use aba_kit::uilog::{self, Level, People, Receiver};

let log = Receiver::local(folder, "ledger", Level::Strict, People::One);
let app = Router::new().merge(uilog::router(log)); // inside the app's guard and header layers, as every route
```

Only a checked line is ever stored, never a text of a page. Nothing changes in an app that does not mount it. The whole
thing, the wire format and the rules: [docs/ui-log.md](docs/ui-log.md).

## The usage log on server pages (0.13.0)

An app with `theme::with_look` needs nothing else: while a device records, its `Shell` pages load
`/aba/aba-log.js` (served by `theme::router()`), which records what is pressed and what changes, never a text, and
sends it to `/aba/log`. Without the device's mark a page is byte for byte what it was.

```rust
// Only for an app that strangers cannot open: a device without a mark asks whether it may start by itself.
let app = app.layer(middleware::from_fn(theme::log_asks));
// Last on the settings page: the link to /aba/log, where the switch is.
html! { (ui::ui_log_section(lang, true)) }
// A part the log leaves out, a number pad say.
html! { (ui::quiet(pad)) }
```

See docs/ui-log.md, "On server pages".

## The usage log in a browser app (0.13.0)

`AppFrame` starts it; there is nothing to call. It records only on a device that was switched on, and without that it adds
no listener, sends no request and stores nothing. The code itself is in every app with `AppFrame`, also in one that
says `UiLog::Off`: about 90 KB of WebAssembly, 44 KB of them gzipped.

- `ui_routes=UiRoutes::new(&["/", "/recipes/:id"])`: the app's patterns, so that a line names a page `/recipes/:` and never
  an id. Without them a page is the number of its navigation entry.
- `ui_log=UiLog::Full` (default), `Strict` (private content), `NoKeys` (the page listens to no key), `Off`.
- `ui_log_asks=true`: the app may ask its own server once per start whether this device records by itself. Only where every
  visitor is somebody the server knows, never on a public address.
- `<Quiet> .. </Quiet>` keeps what is inside out of the log.
- An app without `AppFrame` calls `aba_ui::uilog::start(routes, level, asks, path, nav)` in its root.

## Names for the usage log, and what widgets tell it (0.13.0)

- A button or link can have a name of its own in the usage log: `ui=ui_name!("save-week")` on aba-ui's
  `Button`, `IconButton`, `LinkButton` and `IconLinkButton`, `.ui(ui_name!("save-week"))` on the maud
  `Button`, `IconButton` and `IconLinkButton` (`aba_kit::ui_name`, `aba_kit::ui::UiName`). It writes
  `data-ui="save-week.c9f0"`, the name and a check. The name is a literal of `a-z`, `0-9` and `-`, up to
  24 characters, checked while compiling: it cannot be made from data.
- Some widgets tell a listening log what nobody sees from outside: a `Spinner` (while it stands in the
  page) and a busy `Button` or `IconButton` are waits; an `ErrorBox`, a toast, a `Notice` with `announce`
  (again each time its flash starts again), a `MessagePage` and the offline line coming are notes. Only
  the kind goes there, never a word of the page. Without a log this costs one read of a thread-local value
  per widget, and no markup changes.

## The maud twins of the browse widgets (0.9.0)

- `ChoiceChips::check(legend, name)` (or `::radio`) with `.chip(ChoiceChip::new(value, text).icon(Icon))`
  and `.icons_only()`: chips with an icon, or only the icon (a 44 px square named by its hidden
  text, the text as tooltip), posted by the form as before. `check_chips` and `radio_chips` are
  the same without icons.
- `ScrollMore::new(lang, next_href).list(id)` after a list whose container has that id: a quiet
  link to the next page. Load `/aba/aba-more.js` (`theme::MORE_PATH`, `defer`) and the next page
  is fetched when the link nears the window or is pressed, its list items are appended to the list
  and the link takes the next address (the element goes when the new page has none). The server
  renders page `n` of the list with its own `ScrollMore` to `n + 1` and none on the last page.
  Without the script, or when a request fails, it is a link to the next page.
- `Pager::new(lang, previous, next).position(i, n)` on a detail page: two arrow links around "3 of
  40". Load `/aba/aba-pager.js` (`theme::PAGER_PATH`, `defer`) and the left and right arrow keys
  and a swipe sideways follow them. A maud `Sheet` does not exist; a page that steps through
  items uses this.

Both scripts are external files, write no HTML and set no style, so they run under the
production CSP. A static app copies them from `assets/` next to `aba-theme.css`.

## Avatars, cover cards, a key and value list, a row's end icon (0.9.0)

- `Avatar` takes `lazy` (`loading="lazy"`, for a grid of many portraits) and `AvatarSize` has two
  more sizes, `XSmall` (24 px) and `Compact` (36 px). `AvatarStack` puts a few faces over each other
  with a `+n` for the rest. `initials()` skips a quote or a bracket in front of a word. The maud
  twin is `aba_kit::ui::Avatar` and `AvatarStack::new(lang)` (initials or a picture; no colour, crop
  or failed-picture swap, which need a script).
- `CoverTiles` and `CoverTile` (`aba_ui`), `cover_tiles` and `cover_tiles_labelled` (`aba_kit::ui`):
  a grid of link cards with a square cover, a title, a line and badges. Upright covers:
  `shape=CoverShape::Portrait` (maud `cover_tiles_shaped`), 0.11.0.
- `KeyValueList` (`aba_ui`) and `key_value_list(pairs, columns)` (`aba_kit::ui`): the kit's `dl.kv`
  with the pairs as data, optionally in a grid of two to four columns.
- `Row` `end_icon` with `end_label` (the maud `Row::end_icon`): an icon after the value that the
  row's one link covers, so it never takes the tap.

## Fields and forms (0.9.0)

- `ColorField` (`aba_ui`) and `Field::color` (`aba_kit::ui`): the browser's colour input in the field
  frame, with the help and error lines of the other fields. `bind` is `Option<String>`: `Some("#rrggbb")`
  for a colour, `None` for "automatic" (a colour the app derives itself, for example from a name). With
  `automatic` (or your own `automatic_label`) there is a box "Automatic" beside the input; while the bind
  is `None` the input shows `fallback`. A form post carries the input as `name` and the box as
  `name_auto`; without a script the maud field does not untick the box when a colour is picked, so the
  server takes a ticked box as automatic.
- `TextField` takes `hide_label` (the label for a screen reader only, as `Select` has had; the maud
  `Field::hide_label()` was there already) and `on_escape`: Escape in the field runs it and stays
  with the field, so a `Sheet` around it does not also close. An inline rename that cancels on Escape
  needs both.
- `RadioGroup` takes `option_trailing`, and the maud `RadioOption` has `.trailing(..)`: a control
  (a play or an info button) after an option's card, outside its `label`, so a tap on the card does
  not press it. Each such option is a `div.radio-option`; the row form ignores it.
- `EditorFrame` and `DiscardBar` take `can_save` and `save_hold`: while `can_save` is false Save is
  `aria-disabled` (still in the Tab order), a press or Enter does nothing, and `save_hold` is a
  status line in the bar that names the button. `EditorFrame` takes `guard`, a `LeaveGuard` the app
  made with the same `dirty` where a Cancel of its own sits, and provides it to its children;
  `guard.ask_leave(callback)` asks the bar's "Leave without saving?" and runs `callback` after
  Discard (at once when nothing is unsaved).
- A paged `Sheet` opens with the focus on the dialog itself (`tabindex="-1"`, named by its heading),
  not on the previous arrow; the arrows stay in the Tab order and the keys step from the dialog.

## Tips, facts, tinted rows and browse widgets (0.8.0)

- `Tooltip` (`aba_ui`, `aba_kit::ui`): a short extra on text, an icon or a control; hover (150 ms),
  keyboard focus and tap, dismissible, hoverable, read by a screen reader. `FactList` and `Fact`:
  a row of short facts with an icon, a label and a tone. `Row` `tone`: a tinted row with a bar.
- Charts: `DotPair` lead colours (`Better`, `Lead`, `dot_pair_by`: the line between the dots says
  who is ahead), tips on the DotPair, the ranked BarChart and HeatTiles with the app's own extra,
  a static legend for a ranked chart (both twins; markup in docs/charts.md).
- aba-ui first: `CheckChips` `option_icon` and `icons_only`, `ScrollMore` (infinite scroll with a
  quiet button), the `Sheet` pager (arrows, keys, swipe), `ImageWithFallback` `fallback_icon`.
  Their maud twins came in 0.9.0 (`ChoiceChips`, `ScrollMore`, `Pager`, as links and two small scripts).
- 23 food and kitchen icons (22 are Lucide's drawings under its ISC licence, `Mushroom` is drawn
  for the set).

What an app changes: [docs/adopt-v0.8.md](docs/adopt-v0.8.md); how it asks for more:
[docs/kit-requests.md](docs/kit-requests.md).

## Floating button and dock (0.7.0)

`FloatingButton` (a round action button, plain, extended, a link or a submit) and `Dock` (a named
panel pinned to a corner) in both twins (`aba_ui`, `aba_kit::ui`). The theme places them: above
the phone tab bar, beside the desktop side bar, under the toasts, lifted by a discard bar. Their
text is the app's own; the dock's built-in region name is `widgets.dock_label`.

## pwa: an installable app (0.7.0)

`aba_kit::pwa` serves the manifest, one service worker, its register script and an offline page,
and writes the head tags (`Pwa::head`, `Pwa::router`), with the optional Web Push handler. The same
files are plain files in `assets/pwa/` for a static site. [docs/pwa.md](docs/pwa.md) is the
guide.

## aba-ui: the Leptos widgets and flows

The crate in `crates/aba-ui`: every widget and every repeating flow of the Leptos apps, built once.
Its classes are in `aba-theme.css` (served by aba-kit), so a client links one stylesheet and has
no widget rule of its own. [docs/adopt-v0.4.md](docs/adopt-v0.4.md) moves an app onto it in one
change.

- Leptos 0.8 (built and tested with 0.8.23 and wasm-bindgen 0.2.130, the versions the apps lock),
  client side only: it builds for `wasm32-unknown-unknown` and depends on nothing of aba-kit's
  server crates. The app picks Leptos' mode (`csr`) in its own `Cargo.toml`.
- Every text a widget writes itself has a built-in German and English version
  (`aba_core::texts`); the app provides its language once and passes a text only to say
  something else.
- Keyboard, focus, names and roles follow docs/conventions.md, section 5: native elements first,
  one Tab stop and the arrow keys for a composite widget, Escape gives the focus back, every
  control at least 44 px, no state told by colour alone, forced-colours rules, reduced motion.
- No inline script, no `style` attribute (the apps' CSP): a moving part (a dragged toast) moves
  through CSSOM, which the CSP allows. The markup tests and the browser tests check it.
- On the host (not wasm32) the widgets render to HTML and leave the document, the history, timers
  and storage alone; that is how their markup is tested.

### Add it to a client

The client crate (the one trunk builds) takes aba-ui; the app's server takes aba-kit from the same
tag and serves `/aba/` (`theme::router()`, under "theme" above):

```toml
[dependencies]
aba-ui = { git = "https://github.com/Abakus2k/AbaKit", tag = "v0.14.0" }
leptos = { version = "0.8.23", features = ["csr"] }
```

```html
<!-- index.html, in <head>: the person's theme before the first paint, the shared look, then
     the app's own stylesheet (screens only, no widget rules) -->
<script src="/aba/aba-boot.js" data-palette="ocean"></script>
<link rel="stylesheet" href="/aba/aba-theme.css" />
```

During `trunk serve` the `/aba/` paths come from the app's server through a `[[proxy]]` in
`Trunk.toml`. A service worker that keeps the app shell for offline use lists
`/aba/aba-theme.css` and `/aba/aba-boot.js` among its files.

The app's root, with leptos_router (`use_location` needs the router around it):

```rust
use aba_ui::*;
use leptos::prelude::*;
use leptos_router::hooks::use_location;

#[component]
fn Frame() -> impl IntoView {
    let location = use_location();
    let lang = RwSignal::new(Lang::English); // the app's setting; a constant works too
    view! {
        <AppFrame
            app="Planner"
            nav=vec![
                NavLink::new("/", "Today").with_icon(Icon::Calendar),
                NavLink::new("/tasks", "Tasks").with_icon(Icon::Check),
                NavLink::new("/settings", "Settings").with_icon(Icon::Sliders).with_separator(),
            ]
            path=location.pathname
            lang
            palette=Palette::Ocean
            brand_icon=Icon::Pot
        >
            <Routes fallback=|| view! { <MessagePage /> }>
                // each page renders <Page> around its content
            </Routes>
        </AppFrame>
    }
}
```

`AppFrame` provides the language (`provide_lang`), the theme (`provide_theme`: the person's
choice over the app's default `palette` and `scheme`), the toasts (`Toasts` in context and the
`ToastArea`), draws the `Shell` (skip link, navigation, `main`; it keeps `document.title` as
`<title> · <app>` and `<html lang>` in step and moves the focus to `main` after a navigation;
without a `title` it leaves `document.title` to the page)
and installs the page-wide keyboard listeners. Its props: `app`, `nav`, `path`, `lang`, `title`,
`palette`, `scheme`, `toasts` (own times), `toast_place`, `brand_icon`, `current` (the app's own
rule for the current entry), `class`, `full_screen` (a `Signal<bool>` for a view with its own
composer: no tab bar on a phone, the shell one screen high, `main` scrolls by itself; the view
fills it with `height: 100%`); from 0.13.0 `one_screen`, `offline_note` (with `offline`,
`offline_text`, `on_reconnect`) and `ready`, all below, and `ui_routes`, `ui_log` and `ui_log_asks`
for the usage log (see "The usage log in a browser app").

**A page exactly one screen high** (0.13.0): `one_screen=true`, or
`one_screen=Signal::derive(move || path.get() == "/live")` for one page. On a phone held upright (below
900 px wide, at least 480 px high) strip, `main` and tab bar share what is in view by their real
heights, the document does not scroll, and `main` scrolls by itself only when its content is higher.
In every other window the prop changes nothing. The last child of `main` fills the room, so a `Page`
that is the only child is as high as the room and a grid in it may say `height: 100%`; an app with a
wrapper of its own round its pages passes the height on (the wrapper a flex column, the page
`flex: 1 0 auto`).

**The offline line** (0.13.0): `offline_note=true` keeps a line of 44 px at the top of every page, in
place of `main`'s top padding, and says there "You are offline."; nothing moves when it comes and goes.
`offline` is the app's own state beside the device's (its server does not answer), `offline_text`
another line ("Offline. Changes are kept."), `on_reconnect` loads again: once each time the device is
back, and on "Try now". A screen reader hears the line once and "You are online again." once, nothing on
a navigation. A `full_screen` view has no such line: place `<OfflineNote one_line=true ..>` where it has
room, with a retry of the view's own (`on_reconnect` runs there too).

**The start** (0.13.0): until the bundle runs, the app's `index.html` shows this in its body, after
300 ms, so a fast start does not flash. The frame removes `#aba-start` when it is mounted, and nothing
else does: a loader that fails writes its message into it.

```html
<div id="aba-start" class="frame-start" role="status">
  <span class="spinner" aria-hidden="true"></span><span>Loading …</span>
</div>
```

It covers the window and takes every press, so a first view without `AppFrame` (a sign-in screen, a
message page) removes `#aba-start` itself.

Then `ready=signal`, until the app has what every page needs: `main` holds the kit's spinner in place of
the pages, and the navigation is already there. The first `true` is final (a page's own loading is
`LoadView`), and the pages are built once.

**Settings and five places (0.13.0).** `NavLink::settings()` is the entry for the app's settings:
the kit's word in the frame's language, the gear, `/settings` (current also below it). It is drawn last
wherever it stands in the list, with a line above it in the side navigation; on a phone it is the last
tab, or the last line behind "More". `nav=five_places(links)` keeps a phone's bar to five places: with
more than five entries the first four stay and every other one goes behind "More", settings last;
entries marked `in_more()` stay there; up to five nothing changes. It is a call, so no app loses a tab
unasked (with a signal: `Signal::derive(move || five_places(links.get()))`). A server page does the
same with `NavItem`: `.icon(..)` for the signs, `NavItem::settings(lang)`, `.menu(MENU).five_places()`
and `.brand_icon(..)` on the `DenseShell` ([theme](#theme-one-look-five-palettes)).

```rust
const MENU: &[NavItem] = &[
    NavItem::new("/", "Today").icon(Icon::Calendar),
    NavItem::new("/lists", "Lists").icon(Icon::Check),
    NavItem::settings(Language::English),
];
const SHELL: DenseShell = Shell { app: "Planner", nav: &[], head: PreEscaped("") }
    .menu(MENU)          // normal density
    .five_places()
    .brand_icon(Icon::Book);
```

Services the app sets up before the frame that show toasts: `provide_context(Toasts::new())`
first; the frame shows those toasts in its area (its `toasts` prop still wins).

`<Shell ..><Page>{content}</Page></Shell>` renders the maud shell's `<body>`, element for element
(a test compares the two for the same input in English and German).

### The language

`provide_lang(Lang::English)` or `provide_lang(signal)` (AppFrame does it); without a provider a
widget speaks German. `use_lang()`, `lang()`, `texts()`, `text(|t| t.flows.save)` (a built-in text
as a signal), `text_or(prop, |t| ...)` (the pattern of every text prop), `in_lang(lang, || ..)`
(renders in a language, for tests). An app's own texts use the same table macro,
`aba_ui::strings!`, with `check_entries` in a test:

```rust
mod words {
    aba_ui::strings! {
        /// The app's own words.
        Words {
            tasks: "Tasks", "Aufgaben";
            left_one: "{n} task left", "{n} Aufgabe übrig";
            left_other: "{n} tasks left", "{n} Aufgaben übrig";
        }
    }
}
// words::EN.tasks, words::DE.tasks; words::ENTRIES for check_entries in a test;
// aba_ui::plural(n, t.left_one, t.left_other) fills {n}, aba_ui::fill the other placeholders.
```

### The widgets

The props in brackets are optional; a text prop with a built-in default is marked "(built-in)".
`bind` takes a `Bind<T>`: an `RwSignal<T>` converts, `bind(signal, get, set)` edits one part of a
bigger value. Every widget takes `class` (layout only) unless the table says otherwise.

| Widget | Props | Classes |
|---|---|---|
| `Spinner` | (`label`, built-in) | `.loading`, `.spinner` (`.small` in a button) |
| `ErrorBox` | `message`, (`details`, `retry: Callback<()>`, `retry_label` built-in, children: more actions) | `.error-box`, `.error-title`, `.error-details` |
| `Toasts` (context) | `Toasts::new()`, `.with_config(ToastConfig { info_ms, error_ms, max_shown })`, `.with_dismiss_label(..)`; `info`, `error`, `error_with_details`, `with_action(text, label, action, ms)`, `show(..)`, `dismiss(id)`, `current()`; `use_toasts()`. The time stands still while hovered or focused; an error is an alert | |
| `ToastArea` | (`place`: `ToastPlace::Bottom` or `Top`; `in_sheet`) | `.toasts`, `.toast` (`.error`), `.toast-text`, `.toast-action` |
| `Sheet` | `open: RwSignal<bool>`, `title`, children (built while open), (`back_closes`, `close_label` built-in, `described_by`, `ui`: `data-ui` on the `dialog` for the usage log, 0.13.0) | `dialog.sheet`, `.sheet-inner`, `.sheet-head`, `.sheet-body` |
| `ConfirmSheet` | `open`, `title`, `text`, `on_confirm`, (`confirm_label`, `cancel_label`, `close_label` built-in, `danger` true, `busy`, `back_closes`); opens on Cancel | the sheet's, `.btn-row` |
| `Segmented<T>` | `label`, `options: Vec<(T, Signal<String>)>`, `value: Bind<T>`, (`on_change`, `hide_label`, `option_class`, `disabled`); one row of equal columns (a choice of several words wraps inside its column); a word never breaks (0.5.1): a column is at least as wide as its longest word, so a choice with a long word takes the room it needs, and only when the words of all choices together do not fit does the bar scroll sideways; the chosen one with a check mark that changes no width (on a phone a bar of four or more choices has smaller type, 0.875rem and 0.75rem below 360 px, and the mark goes on a line of its own above a label that has no room for it) | `fieldset.segmented`, `.segmented-options`, `button[aria-pressed]` |
| `Tabs<T>` | `label`, `options`, `value: Bind<T>`, children (the panel), (`marked: Callback<T, bool>`, `marked_label` built-in, `on_change`); the ARIA tabs pattern | `.tabs`, `.tab[aria-selected]`, `.tab-dot`, `.tab-panel` |
| `Stepper` | `value: Signal<f64>`, `min`, `max`, `step`, `on_change`, `label`, (`unit`, `decimals`, `format`, `less_label`, `more_label` built-in); a step rounds to the decimals of the value and the step (an `f32` value has no binary noise) | `.stepper`, `.stepper-label`, `.stepper-controls` |
| `SearchField` | `value: Bind<String>`, `label`, (`placeholder`, `clear_label` built-in, `icon`, `on_enter`, `name`); Enter never submits a form around it | `.search-field`, `.input.search`, `.search-clear` |
| `Field` | `label`, `id`, children (the control), (`help`, `error`, `required`, `hide_label`, `label_aside`: a small control of the app's beside the label); fields one under the other are 12 px apart in a `.fields` stack (the app's form or a part of it), a `SettingsSection` and a `Sheet`, never in the app's own grid or flex row; in such a stack a help line keeps no bottom margin of its own, so the next field starts 12 px below the last line | `.field-group`, `label.field`, `.req`, `.hint`, `.field-error`, `.field-head`, `.field-aside`; `.fields` on the app's stack |
| `TextField` | `label`, `bind`, (`help`, `error`, `placeholder`, `kind: TextKind` Prose, Plain, Email, Password, NewPassword, Url, Tel, Date, Time; `required`, `native_required` (the browser's own check too, for a form that posts), `disabled`, `readonly`, `maxlength`, `min`, `max` (a Date or Time field's limits), `inputmode`, `enterkeyhint`, `autofocus` (also moves the focus once mounted), `name`, `id`, `autocomplete`, `on_enter`, `on_change` (the commit: blur, Enter, a day picked), `label_aside`) | the field's, `.input` |
| `NumberField` | as TextField without `kind`, `min`, `max`, `inputmode`, `enterkeyhint` (`maxlength` since 0.5.2), plus (`decimal`, `negative`, `unit`, `width: NumberWidth` Narrow (8 characters), Medium (16) or Full, since 0.9.0); without `decimal` a typed separator stays and the field is invalid with the built-in `existing.whole_number` error | `.input`, `.input-unit`, `.unit` |
| `TextArea` | as NumberField without its own three, plus (`rows` 4, `grow`) | `textarea.input` (`.grow`) |
| `Select<T>` | `label`, `options: Signal<Vec<(T, String)>>`, `bind: Bind<Option<T>>`, (`groups: Signal<Vec<OptionGroup<T>>>` as `optgroup`s after the options, `none`, `help`, `error`, `required`, `native_required`, `hide_label`, `autofocus`, `disabled`, `name`, `id`, `label_aside`) | `select.input` |
| `Checkbox` | `label` or children (markup in the label: a formula with a subscript; one of the two must be there: without both the box has no accessible name), `bind: Bind<bool>`, (`switch`, `help`, `error`, `required`, `native_required`, `autofocus`, `disabled`, `name`, `id`) | `.check-line` (`.toggle`), `.toggle-track` |
| `Button` | `label`, (`kind: ButtonKind` Default, Primary, Danger, Ghost, DangerText, Practice; `size` Normal, Big or Huge; `icon`, `submit`, `disabled`, `busy` (no press, the focus stays, 0.11.0), `pressed`, `on_click`, `id`, `aria_label` (a longer name that starts with the label: "Replace Tomato soup"), `title`, `widest_of` (0.12.0): every word the label can be, so the button keeps the widest one's room; maud `.widest_of([..])`, `ui` (`ui_name!(..)`: `data-ui` for the usage log, 0.13.0; maud `.ui(..)`)) | `.btn` (+ kind), `.kept` |
| `IconButton` | `icon`, `label` (its name and tooltip), (`submit`, `disabled`, `busy`, `badge`, `badge_label`, `description`, `pressed`, `on_click`, `id`, `ui` (as on `Button`, 0.13.0)) | `.icon-btn`, `.icon-badge` |
| `LinkButton` | `href`, `label`, (`kind`, `size`, `icon`, `external`, `id`, `aria_label`, `title`, `on_click`: runs before the navigation and does not stop it; children: a face of its own, `label` is then the name, 0.11.0; `ui` as on `Button`, 0.13.0) | `a.btn` |
| `ProgressBar` | `label`, (`value` none: indeterminate; `max` 100, `value_text`, `hide_value`, `hide_label`, `decorative` (inside a link that says the numbers), `announce` (the label is read when it changes), `tone: ProgressTone` Primary, Neutral, Warn; `thin`, `label_view` (the label with markup, `label` stays the name)); without a `value_text` the percentage | `.progress-row`, `.progress` (`.neutral`, `.warn`, `.thin`), `.progress-label`, `.progress-value` |
| `Meter` | `label`, `value`, (`min`, `max` 100, `low`, `high`, `optimum`, `value_text`, `hide_value`, `hide_label`, `decorative`, `announce`, `label_view`); without a `value_text` the number in the language, at most two decimals | `.meter` in the same row |
| `Chips` | `items: Signal<Vec<String>>`, (`label`) | `ul.chips`, `.chip` |
| `CheckChips<T>`, `RadioChips<T>` | `label`, `options`, `bind` (a `Vec<T>` or a `T`), (`name`, `disabled`, `show_label` (the legend shown), `option_disabled`, `option_class`, `option_title`: each a `Callback<T, ..>` asked per value) | `fieldset.chips`, `label.chip`, `.chip-input` |
| `LinkChips` | `label`, `items: Signal<Vec<(href, text)>>`, (`current`) | `nav.chips`, `a.chip[aria-current]` |
| `RemovableChips<T>` | `items`, `on_remove`, (`remove_label` built-in, `label`, `empty_focus`) | `.chip.removable`, `.chip-remove` |
| `PageHead` | `title`, (`back: PageBack`, or a pair: `back=("Recipes", "/recipes")`, the parent's name and address; `sub`, a line below, blank keeps its line; `actions: ViewFn`, below the title under 480 px and right of it from there (in a column of two fifths of the head), whatever the title's length; `actions_beside` for one to three icon buttons, right of it everywhere, in a column as wide as they are, so they are there from the first paint; `hide_title` for a live dashboard only) (0.13.0). First in a page; a button that cannot act yet is disabled, not missing | `.page-head.with-line`, `.page-head-back`, `.page-head-line`, `.page-head-actions` |
| `Disclosure` | `title`, children, (`open`, `count`, `on_toggle`, `heading` (2 to 6: the title as a heading in the summary), `id`, `bind: Bind<bool>` (the open state the app holds; the person's toggle writes back), `summary_line` (a reactive line under the title, shown closed and open; 0.11.0). When `bind` closes it while the focus is inside, the summary gets the focus (0.11.0); `title_view` (drawn in place of the title's text, phrasing content only: a `bare` lamp; 0.13.0) | `details.disclosure`, `.disclosure-body`, `.disclosure-line` |
| `EmptyState` | `title`, (`text`, `icon`, children: the action) | `.empty`, `.empty-title`, `.empty-text` |
| `Notice` | (`kind: NoticeKind` Info, Ok, Warn, Error; `size: NoticeSize` `Big` for one urgent prompt at arm's length, 0.11.0; `title`, `text`, `announce`, `icon`, children, `actions`, `flash`: fades and folds away after 3 s, CSS only, stays under reduced motion; a kept flash starts over when its `text` or `title` changes; `over`: over the page and over an open sheet, moves nothing, always announced, placed with `--over-top`, `--over-bottom`, `--over-width` on `:root`, 0.12.0) | `.notice` (+ kind, `.flash`, `.over` in `.over-layer`), `.notice-body`, `.notice-title`, `.notice-actions` |
| `CardHead` | `title`, (`level` 2 or 3, `id`, children: the aside) | `.card-head` |
| `RowList`, `Row` | `RowList` (`label`), children; `Row` `title`, (`meta`, `value`, `href`, children: an action, `actions` (buttons or forms after the value), `below` (a fold the row wide), `current` (`aria-current="step"`, an edge and a bold title), `quiet` (muted), `tone`, `end_icon` with `end_label`: an icon inside the value, covered by the row's one link (0.9.0), `body` (a block of the app's own between the title and the second line, part of the whole-row target; 0.11.0), `meta_lines` (the second line has 1 to 4 lines whose room is kept, cut with an ellipsis, the whole text as `title`; 0.13.0), `ui` (`ui_name!(..)`: `data-ui` on the row's link or button, for the usage log; 0.13.0)). A whole-row link or button is described by its value (0.11.0) | `.rows`, `.row` (`.quiet`), `.row-main`, `.row-title`, `.row-body`, `.row-meta`, `.row-value`, `.row-actions`, `.row-below` |
| `Tiles`, `Tile` | `Tiles` (`label`), children; `Tile` `name`, (`about`, `href`, `planned`; 0.11.0: `heading` 2 to 6, `label_view` (the name with markup), `badges`, children: with any of these the tile is a card, one link named by `name`, in a wider grid) | `.tiles`, `.tile` (`.detailed`), `.tile-name`, `.tile-about`, `.tile-more`, `.tile-badges` |
| `FieldPair` | two fields as children (0.11.0): side by side, one under the other on a phone | `.field-pair` |
| `Stat`, `Stats` | `label`, `value`, (`delta`, `note`, `spark`, and from 0.11.0 `href` or `on_click`: the whole tile is a link or a button) | `.stats`, `.stat` |
| `ColorKey` | `entries: Signal<Vec<KeyEntry>>`, (`label`): swatches by chart series slot or tone, solid, dashed or outline, with their texts, outside a chart (0.11.0) | `.color-key`, `.key-mark`, `.key-text` |
| `CoverTiles`, `CoverTile` | `CoverTiles` (`label`, `shape: CoverShape`: `Portrait` is a 2:3 cover that shows the whole picture, 0.11.0), children; `CoverTile` `href`, `title`, `cover` (a view: an `Avatar` at `Fill` or an `ImageWithFallback` with `fill`), (`about`, `badges` (a view of `Badge`s), `tint` (a colour behind the cover, CSSOM)) (0.9.0) | `.tiles.covers`, `.tile.with-cover`, `.tile-cover`, `.tile-body`, `.tile-badges` |
| `KeyValueList` | `items: Vec<(label, value)>`, (`columns` 1 to 4: a grid of pairs at least 12 rem wide) (0.9.0) | `.kv` (`.cols-2` to `.cols-4`) |
| `Avatar` | `name`, (`src`, `size: AvatarSize` XSmall (24 px), Small, Compact (36 px), Medium, Large, XLarge (96 px), Fill (as wide as its box); `lazy` (`loading=lazy`, 0.9.0); `decorative`, `colour` (the app's colour, CSSOM; the initials black or white by contrast), `whole` (the whole picture, rounded corners), `crop: Signal<AvatarCrop>` (position and zoom in the frame), `on_load` (the picture's natural size)) | `.avatar` (`.xlarge`, `.fill`, `.whole`, `.crop`), `.avatar-picture` |
| `AvatarStack` | children: the `Avatar`s, (`more`: the people left out, shown as `+n`; `size` of that counter, `label`: names the group) (0.9.0) | `.avatar-stack`, `.avatar-more` |
| `ImageWithFallback` | `src`, `alt`, (`srcset`, `sizes`, `width`, `height`, `eager`, `failed`, `fill`: covers a framed parent); with an empty `alt` the fallback frame is hidden from screen readers | `.img`, `.img-fallback` (`.fill`) |
| `Slider` | `label`, `bind: Bind<f64>`, (`min`, `max` 100, `step` 1, `unit`, `format`, `name`, `help`, `disabled`) | `.slider-row`, `.slider`, `.slider-value` |
| `RadioGroup<T>` | `label`, `options: Signal<Vec<RadioOption<T>>>` (`RadioOption::new(value, title).hint(..)`), `bind`, (`name`, `hide_label`, `disabled`, `row`: up to six short choices side by side, a 1-5 scale; a word never breaks: a card is at least as wide as its longest word, and the row wraps onto a second line only when the words of all choices do not fit, 0.5.1; per option, asked per value as on the chips, 0.5.2: `option_spoken: Callback<T, String>` its own words for a screen reader in place of its title, "no entry" for a "–"; `option_quiet: Callback<T, bool>` a choice that is no answer, not filled like one when chosen; `option_class: Callback<T, String>` the app's class) | `.radio-group` (`.inline` for the row), `.radio-card` (`.quiet`), `.radio-card-title`, `.radio-card-hint` |
| `StarRating` | `bind: Bind<u8>`, (`max` 5, `label` built-in, `name`, `disabled`, `clearable` (the chosen star again sets 0), `clear_hint` built-in) | `fieldset.stars`, `.star` (`.on`) |
| `Stars` | `value: Signal<u8>`, (`max` 5): one image "4 of 5 stars" | `.stars.readonly`, `.star` |
| `Heart` | `bind: Bind<bool>`, (`label` built-in, `disabled`) | `.icon-btn.heart[aria-pressed]` |
| `Badge`, `Badges` | `Badge` (`kind: BadgeKind` Default, Ok, Warn, Danger, Info; `icon`, `title`, `breaks` 0.5.2: a word wider than the badge breaks instead of being cut, `widest_of` 0.12.0: every word it can say, so it keeps the widest one's room), children; `Badges` children | `.badge` (+ kind, `.breaks`), `.badges`, `.kept` |
| `DataTable<R>` | `caption`, `columns: Vec<Column<R>>` (`Column::text(title, cell)`, `Column::new(title, view)`, `.numeric()`, `.sortable(compare)`, `.sortable_by(key)`, `.width_chars(n)` 0.12.0: the column has room for n digits and the table a fixed layout, so a new value moves no column; `.one_line()`: no wrap, an ellipsis, the text as `title`; `.lines(n)` 0.13.0: 1 to 4 lines whose room is kept, in a `span` in the cell, a text one with its text as `title`), `rows: Signal<Vec<R>>`, (`sort`, `hide_caption`, `empty` built-in, `footer: Signal<Vec<R>>` (a `tfoot`, never sorted), `row_class: Callback<R, String>`, `stacked` (below 700 px each row a block of labelled cells), `key: Callback<R, String>` (a row keeps its element through a sort, an insert and a live update: focus, typed text and open folds stay with their record; give it wherever rows can move; a removed row passes its focus on), `version: Callback<R, String>` (with `key`: a row's cells are drawn again only when this text changes, so an open menu or an armed confirm in another row stays; `DayGroupList` has `key` and `version` too), `id` (of the caption)) | `.table-wrap` (`.stacked`), `.table` (`.fixed`, `.least-N`), `col.ch-N`, `.num`, `.one-line`, `.th-sort` |
| `ThemePicker` | (`back`, `scheme_label`, `palette_label` built-in, `schemes`, `palettes`, `state`, `on_change`, `own_switch`: false leaves out the switch "Override the Aba theme"): the scheme as a segmented control (one Tab stop, the arrow keys choose), the palettes as swatches; a tap stores the cookie and changes `<html>` in place | `.theme-picker`, `.swatches`, `.swatch` |
| `ThemeSwitch` | `storage_key` (0.3's key, moved into the cookie once), (`fallback`, `choices`, `label`, `system_label`, `light_label`, `dark_label` built-in, `hide_label`): 0.3's scheme switch | the segmented control's |
| `Shell`, `Page` | see above; `NavLink::new(href, label)` with `.with_icon(icon)`, `.with_heading(text)` (a section heading before it), `.with_separator()`, `.in_more()`; `NavLink::settings()` is the settings entry and `five_places(links)` keeps a phone's bar to five places (see "Settings and five places"); `Page` takes `class` (one screen's own styles) | `.skip-link`, `.shell`, `.nav`, `.brand`, `.nav-list`, `.nav-link`, `.nav-label`, `.nav-section`, `.nav-heading`, `.nav-sep`, `.main`, `.page` |

### The flows

| Flow | Props | What it does |
|---|---|---|
| `AppFrame` | see "Add it to a client" | the app's root |
| `SettingsSection` | `title`, children, (`danger`, `class`, `hidden: Signal<bool>`) | a region named by its heading; `danger` marks the one that deletes; maud twin `settings_section` |
| `ThemeSection` | (`title` built-in, `own_switch`) | `<ThemePicker/>` under "Theme"; maud twin `theme_section` |
| `LanguageSection` | `bind: Bind<Lang>`, (`title`) | the language as a segmented control, each language named in itself |
| `DataSection` | (`on_export`, `on_import: Callback<ImportedFile>` (`name`, `text`), both optional since 0.5.3, `accept` `application/json`, `title`, `text`, `export_label`, `import_label`, children: the import's options, merge or replace, or the app's own words) | export and import; `download_text(file_name, mime, text)` makes the download, `try_download_text(..)` the same and tells whether the browser got the file; an app whose data lives on its own server gives neither (no buttons, no file input: its heading, its `text` and its children) and no `safety_copy` to `DeleteEverything`, and gives both its own `text` (the defaults speak of a file and of "this device"; the wipe's names the server's copy) |
| `DeleteEverything` | `on_delete`, (`safety_copy: SafetyCopy` (`SafetyCopy::now(..)` or the async `SafetyCopy::new(..)`), `title`, `text`, `word`, `safety_copy_label` and `second_text` (the checkbox's text and the second sheet's explanation, since 0.9.0), `step`) | two confirmations: in place (focus on Cancel), then a sheet that asks to type a word ("DELETE" / "LÖSCHEN"); the safety copy runs first and a failed copy stops the wipe |
| `AboutSection` | `version`, (`build_id`, `title`, children) | version and build |
| `UiLogSection` | (`asks`) | the usage log, last on the settings page: what is recorded, "Start recording" or "Stop recording", today's lines, what waits with "Send now", a link to `/aba/log`. Without the switch at this address it says that recording is on; on a device that does not record and without `asks` it draws and sends nothing (0.13.0; no maud twin of the switch) |
| `Quiet` (0.13.0) | children | nothing inside is recorded by the usage log: for what tells a secret by its place alone, such as an app's own number pad. Takes no part in the layout; a password field needs none |
| `ConfirmInline` | `label`, `on_confirm`, (`question`, `cancel_label`, `armed`, `timeout_ms` 6000, `disabled`) | a button that asks "Sure?" in place; Cancel or Escape go back; it disarms itself 6 s after the focus left it, never while the focus is in it (`timeout_ms` 0: never) |
| `EditorFrame` | `dirty`, `on_save`, `on_discard`, children, (`saving`, `label`, `bar_when: BarWhen` Dirty (default) or Asking: only once a way out was held back, for a form with its own Save and Cancel) | `form.editor`; while dirty the `DiscardBar`; links, the back gesture of its layer, Escape and closing the tab ask first (`LeaveGuard`, `Leaving`) |
| `LoadView<T, E: Failure>` | `load: Signal<Load<T, E>>`, children (`let:value`), (`on_retry`, `retry_label`, `actions` (after the retry and under the not-found line), `loading_label`, `not_found_title`, `not_found_text`) | spinner, error box with retry, not found, the content. An error type of another of the app's crates (no `impl Failure` possible: the orphan rule) goes in through `described(load, \|e\| Described::new(text(e)).with_not_found(e.status == 404))` |
| `MessagePage` | (`kind: MessageKind` NotFound, Fault, NoAccess; `title`, `text`, `href`, `link_label`, children, `secondary_href` and `secondary_label` (a second way out), `no_home` (for a page that is itself the start page), `extra` (more content under the line), `icon` (another icon than the kind's)) | a page with an icon, a heading, a line and a way out |
| `OfflineNote` | `on_retry`, (`offline`, `text`, `retry_label`, `retry_on_visible` (also when the page comes back to the front), `retry_every_ms` (while the note shows and the device counts as online)) | a status line while offline; runs `on_retry` when the device is back |
| `OfflineNote one_line=true` (0.13.0) | the same; `text` is "You are offline." by default | the note as one line of 44 px that keeps its place while it is empty; the retry is an icon button; the app frame draws it with `offline_note` |
| `KeyboardShortcuts` | `shortcuts: Vec<Shortcut>` (`Shortcut::key(key, label, action)`, `::digits(from, to, label, action)`, `::go(label, action)`), (`help`, `enabled`) | page shortcuts, never in a text entry, with Ctrl, Alt or Meta, under a dialog or on a repeat; `Shortcut::key(..).over_sheets()` (0.13.0) also works while a sheet of the kit is open, with a letter, 1 to 9 or F1 to F24 (Escape stays the sheet's: give "stop" a letter), and `use_keys_reach_over_sheets()` says whether it does; `enabled` is the app's setting that switches one-key shortcuts off (WCAG 2.1.4) |
| `KeyHint` | `keys: Vec<(Keys, Signal<String>)>`, (`lead`) | the one-line hint, hidden on touch screens |
| `ImagePicker` | `bind: Bind<Option<String>>` (a `data:` URL), (`max_bytes` 10 MB, `on_file`, `alt`, labels, `disabled`, `capture: Option<CameraSide>` (a second button, "Take a photo", that opens the camera), `capture_label` built-in, `busy`, `preview` true: false hands the file to `on_file` without reading it, for an app that uploads and shows the server's copy, `fit: PreviewFit` (`Contain` shows an upright picture whole) and `aspect` (the preview's shape, `"2 / 3"`) 0.11.0) | choose, preview, choose another, remove; refuses a file too large or not a picture; the last pick wins, and Remove wins over a read under way |
| `Markdown` | `text`, (`lang`, `heading_ids` (`md-` and GitHub's id, made unique: `md-next-time`, so never an id of the page; a link in the text to `#next-time` is pointed at it; a link from another page names the prefix; 0.7.0), `external_links` (a new tab, `rel="noopener noreferrer"`, and a screen-reader hint), `task_lists` (a drawn checkbox, its state a word for a screen reader), `text_hook: Callback<String, Option<String>>`, `footnotes`, `drop_html_comments`, `address_hook: Callback<(String, bool), Option<String>>` (the app checks and rewrites every link's and picture's address, `None` keeps the text; 0.7.0), `row_headers` (the first cell of each body row is a `th[scope=row]`, its column keeps a readable width and stays in view while the rest scrolls), `id_prefix` (a block's own prefix for its heading and footnote ids, where a page has more than one)) | pulldown-cmark through `aba_core::markdown`, the one renderer of both twins; raw HTML as text, only safe links and pictures. The hook gets each run of text outside code, alt text and raw HTML, unescaped, and returns HTML it escaped itself (or `None` to keep the text); everything new is off by default, so the HTML of 0.4 stays byte for byte |
| `debounced(signal, ms)`, `Debounce` | | a signal that follows after a quiet time; tickets for the newest answer |

### The theme in a Leptos app

`provide_theme(default)` (AppFrame does it) reads the cookie, puts the look on `<html>`, provides
the `ThemeState` and reads the cookie again when the window gets the focus back, so a choice made
meanwhile in another app shows. `use_theme()` gives the state (`look()`, `choice()`,
`pick_scheme`, `pick_palette`, `pick`, `is_own`, `set_own`, `set_default`, `refresh`); `apply_look`, `document_look`,
`read_theme_cookie`, `write_theme_cookie` act directly; `migrate_legacy_theme(key)` moves 0.3's
`localStorage` word into the cookie once (`aba-boot.js` does the same with `data-legacy-key`).
`Look`, `Palette`, `Scheme` and `ThemeChoice` are at the crate root.

### The back gesture

With `back_closes`, opening a sheet pushes a history entry with the same URL that names it, and
the phone's back gesture closes the sheet instead of leaving the page; closing it from the page
steps back once, and a sheet below another one stays open. The parts are public for a menu or an
editor of the app's own: `back_closes(open)`, `back_closes_guarded(open)` with a `BackGuard` (a
form with unsaved changes sets it, and every way out, back, Escape, the backdrop and the close
button, leaves the layer open and runs the form's "why" callback; a `Sheet` provides one to its
content as context), and `close_then(open, then)`, which closes such a layer and navigates only
after the browser took its step back. An app whose own popstate code must ignore these entries
asks `is_layer_state(&state)`.

**Toasts in a sheet.** A modal `<dialog>` covers everything else, so a toast outside it would sit
behind the backdrop. While a `Sheet` is open the app-wide `ToastArea` shows nothing and the sheet
shows the same toasts at the bottom of itself. Over `max_shown` the oldest toast without an action
goes first, so an undo stays as long as it can. A sideways swipe dismisses a toast.

### Icons and helpers

**The icons** (`Icon::ALL`, 102 of them, 24 px grid, stroked in `currentColor`, inline SVG; the
drawings are in `aba_core::icon`, so the maud twins draw the same): Apple, ArrowDown,
ArrowDownToLines (an arrow down onto two lines), ArrowRightToBar, ArrowUp, Back, Basket, Bean,
Book, Bottle, Branch, Broom, Bulb, Cake, Calendar, Camera, Canister, Carrot, Cart, Check,
ChevronDown, ChevronLeft, ChevronRight, ChevronsRight, Clear (a small x for a field), Clock,
Close, CloudOff, Coffee, Copy, Cup, Database, DotsHorizontal, DotsVertical, Download, Droplet,
Drumstick, Edit (the pencil), Egg, External, Fish, Flame, Fridge, Gauge (a dial with a needle),
Gear, Gem, Heart, IceCream,
Image, Info (an i in a circle), Leaf, Lock, MapPin, Maximize, Menu (three lines), MessageCircle,
MessageSquare, Microphone, Milk, Minimize, Minus, Moon, Mushroom, Nut, Package, Pause, Pen (a pen
on a line), People, Person, Pin (a pushpin), Play, Plus, Pot, Refresh, RefreshCheck (the refresh
turn around a check), Sandwich, Scale, Search, Send, Shaker, ShieldCheck, SkipBack, SkipForward,
Sliders, Snowflake, SoundFile, Soup, Spark, Speaker, Star, Stop, Sun, SunBright (a solid disc
and long rays: bright sunlight), Swap, Timer, Trash, Trophy, Utensils, VolumeOff, Warning, WarningOctagon,
Wheat. Each name says what is drawn, not what an app uses it for. Which drawings follow Feather
Icons (MIT) and which are Lucide's (ISC) is written in `aba_core::icon`.

**Helpers.** `uid(prefix)` (an id for `for` and `aria-*`), `Load<T, E>` with `spawn_load` (`type
Load<T> = aba_ui::Load<T, ApiError>;`), `bind` and `Bind`, `nav_active`, `stepper::step` and
`stepper::number`, `form::clean_number` and `form::clean_signed`, and the pure rules with their
unit tests: `toast::rules`, `layer::rules`, `widgets::table::{next_sort, sorted_rows}`,
`widgets::chips::toggled`, `widgets::progress::percent_of`, `widgets::avatar::initials`.

**Not in aba-ui:** anything that names an app's own data or screens (a recipe card, a calendar
grid, a chat row), an app's own tokens, and one-line helpers tied to an app's names.

## One layout for every app

Where the navigation, the settings, a screen's title and the way back stand is written down in
[docs/layout.md](docs/layout.md), and an app checks it in its own tests: the HTML of a page or of the
navigation without a browser (`aba_contract::layout::Layout`: `assert_page`, `assert_nav`), and
every address in headless Chrome at a phone's and a desktop's size
(`aba_browser_tests::layout::assert_layout`). A page that differs is excepted with a reason, and an
exception that is not needed fails. How: [docs/testing-an-app.md](docs/testing-an-app.md), "Does it
follow the layout?".

## The gallery and the browser tests

`crates/aba-gallery` shows every widget and flow in every state, one page per group
(`/existing/...`, `/widgets/...`, `/flows/...`, `/themes/...`), each state in a
`section.gallery-state[data-state]`; the query `?scheme=light|dark|system&palette=<name>&lang=de|en`
sets the look and the language. The browser-test server also serves the maud twins' gallery
(`/maud`, `/maud/<slug>`), rendered with `Shell::page_themed`. Both run under aba-kit's production
CSP and CSRF guard.

`crates/aba-browser-tests` drives them in headless Chrome over the DevTools protocol (a scratch
profile, no window, a free port per run). Every page is checked at 320, 390 and 1280 px in light
and dark (no console error, no CSP violation, no horizontal overflow, a screenshot), then the
behaviour: keyboard paths, the focus after each step, names and roles in Chrome's accessibility
tree, timers, the history layer, forced colours and reduced motion. The files: `smoke.rs`,
`w1_existing.rs` (the widgets of 0.3), `w2_widgets.rs`, `w3_flows.rs`, `w4_maud.rs`,
`w5_themes.rs`, the additions of 0.5.0 in `v05_fields.rs`, `v05_choice.rs`, `v05_blocks.rs`,
`v05_flows.rs`, the fixes of 0.5.1 in `v051.rs`, those of 0.5.2 in `v052.rs`, and 0.5.3's Ember
(every gallery and maud page in Ember light and dark at the three widths) and data section
without export in `v053.rs`; those of 0.6.0 in `v060_charts.rs`, `v060_data.rs`, `v060_files.rs`
and `v060_nav.rs` (hover, tap and keys on the charts, no overflow at 320, 390 and 1280 px, a picked
and a dropped file, the More tab); those of 0.7.0 in `v070_rows.rs`, `v070_sheets.rs`,
`v070_buttons.rs`, `v070_shown.rs`, `v070_dock.rs`, `v070_frames.rs`, `number_input.rs` and
`pwa_worker.rs`; those of 0.8.0 in `v080_tips.rs`, `v080_charts.rs` and `v080_browse.rs` (tips by hover, focus and tap in both twins, the pager's keys and swipes, ScrollMore's asks). Those of 0.9.0: `v090_maud.rs` (the maud chips with icons, the end-of-list link and the pager with their two scripts), `v090_buttons.rs` (aria-expanded and aria-haspopup, the icon link, the file picker) and `v090_menu.rs` (the action menu in both twins: keys, focus, flip, a sheet, contrast) and `v090_fields.rs` (the colour field, Escape in a text field inside a sheet, a control beside a radio option, a held Save, the paged sheet's opening focus). Those of 0.10.0: `v0100_live.rs` (readouts, gauges, lamps, the timeline, held buttons, long presses, pictures), `v0100_live_charts.rs` (the live chart, the ground track, the pointer), `v0100_strip.rs` (the status strip in the frame), `v0100_map.rs` (the map, the shared cursor, the scrubber) and `v0100_tools.rs` (the log, the check list, the QR code, sensors, sounds, the screen, high legibility; what a real device gives is a stub).
Those of 0.11.0: `v0110_hold.rs` (every way a held button ends, its key, its gap, the shortcuts),
`v0110_live.rs` (the problem step, the large pointer, the big notice), `v0110_charts.rs`,
`v0110_track.rs`, `v0110_sideview.rs`, `v0110_pictures.rs` (the strip and the full screen),
`v0110_buttons.rs` (the badge, busy buttons and the focus, the menu, a failed load),
`v0110_rows.rs`, `v0110_data.rs` (rows that keep their record, Markdown tables),
`v0110_forced_colors.rs` (the live drawings in high contrast) and `v0110_harness.rs`. Those of 0.12.0:
`v0120_over.rs` (the notice over everything), `v0120_press.rs` (the readout that is pressed,
the room for words and units), `v0120_words.rs` (badges, buttons and codes that keep their size),
`v0120_fixed.rs` (table columns that stand still, the light for an answer) and `v0120_fill.rs` (a
live chart that fits its box). Those of 0.13.0: `v0130_head.rs`, `v0130_one_screen.rs` and `v0130_nav.rs` (a
screen's head, the offline line and the start, a page one screen high, the settings entry and five
places), `v0130_live_parts.rs` (parts of a server page that refresh in place), `v0130_rows.rs` (lamps as links
and in a fold, fixed lines), `v0130_layout.rs` (the layout check on two demo apps), `v0130_hold.rs` (when the finger is off, a hold that the
program ends, the keys that pass a sheet) and, for the usage log, `v0130_uilog.rs` (the capture in a browser app: no
text of a page reaches a line), `v0130_uilog_maud.rs` (the script of server pages), `v0130_uilog_page.rs`,
`v0130_uilog_section.rs` and `v0130_uilog_names.rs`. Of 0.14.0: `theme_own.rs` (an app with a theme of
its own beside one that shares the Aba theme). A page load that never finishes fails after 30 s with its address
instead of hanging the run.

CI runs the files in four parts side by side (`cargo xtask browser-tests --part <1 to 4>`, the lists
are in `crates/xtask/src/browser.rs`; a new test file goes into one of them, else a test of `xtask`
fails). A test that fails is run once more alone, in a fresh browser. When it passes then, the part
stays green and names it as **unsteady** in its log and in the job's summary; more than three in one
part make the part red, and so does a test that fails twice. An unsteady test is a task: find what
it races.

The helpers are
in docs/conventions.md, section 10. Since 0.5.1 a click lands only on the element it names: one
that something else covers (a phone's fixed tab bar) is scrolled to the middle of the window first,
and when it is still covered the test fails and names the cover; since 0.5.2 a hit inside a form
control's own label counts (a switch's track over its input). A page's service worker starts
(`offline(true)` takes the page off the network), `wait_loaded` waits for a new page parsed to the
end (a server's answer to a form), and `open_url(url, view)` opens any address in a view, a
deployed copy of an app among them, with `assert_clean_except(&["/api/"])` for a test bed without
the app's backend, or `assert_clean_except_loads(&["/api/savefile"])` (0.5.2), which skips only
the browser's failed load of that path and still fails on a CSP violation, an exception or a
console error that names it. A screenshot keeps the page's view (0.5.2; the whole-page capture
cleared the emulated size, so later checks ran at the headless window's width).

In the repository's folder (PowerShell; a shared `CARGO_TARGET_DIR` is fine, cargo takes turns):

```powershell
cd crates/aba-gallery; trunk build; cd ../..   # optional: the tests build it when it is stale
cargo test -p aba-browser-tests                   # every file; one file: --test w3_flows
cargo xtask browser-tests --part 3                # one part as CI runs it, the second runs included
cargo run -p aba-browser-tests --bin aba-gallery-serve -- 0   # serves the gallery, prints the URL
```

Environment: `ABA_CHROME` (the browser; else Chrome's usual place on Windows, else
`google-chrome`, `google-chrome-stable` or `chromium` on the PATH), `ABA_BROWSERS` (browsers per
test binary at once, default 2), `ABA_GALLERY_DIST` (use a built `dist` as it is; CI does),
`ABA_GALLERY_NO_BUILD` (never run trunk). Screenshots go to
`<target>/aba-screens/<checkout>/<test>/`; they are for looking at, not compared.

A stale gallery is built under a lock in `crates/aba-gallery`, so test programs started side by
side build it once, and each serves a copy of its own (`<target>/aba-dist/`): a later rebuild
leaves a run that is going on as it is (0.11.0).

An app tests its own build with `Session::app(dist)`: its files win over the server's routes, so
its own `/sw.js`, manifest and `/aba/pwa.js` are served. How, and how to test a view as HTML on
the host: [docs/testing-an-app.md](docs/testing-an-app.md).

## Checks

In the repository's folder:

```sh
cargo fmt --all --check
cargo xtask css --check                     # aba-theme.css and 00-tokens.css are up to date
cargo clippy --workspace --exclude aba-gallery --all-targets -- -D warnings
cargo clippy -p aba-core -p aba-ui -p aba-gallery --target wasm32-unknown-unknown -- -D warnings
cargo test --workspace --exclude aba-gallery --exclude aba-browser-tests
cargo test -p aba-browser-tests
```

`cargo test` and `cargo clippy` without `-p` or `--workspace` act on aba-kit only (the repo root is
its package). The gallery is never built on the host or with `--workspace` without
`--exclude aba-gallery`: it turns on Leptos' `csr` feature, aba-ui's tests turn on `ssr`, and one
build of both would unify them. After a change to a partial in `assets/theme/` or to the token
table, `cargo xtask css` writes the generated files. CI (`.github/workflows/ci.yml`) runs all of
this on Linux and aba-kit's tests on Windows; a tag is cut only on a green run.

After a change to `aba-theme.css`, also measure the shell's layout in headless Chrome (no window).
Start the example as shown under "The whole thing in one file", then:

```powershell
pwsh -File scripts/measure-layout.ps1 -Url http://127.0.0.1:8080/ -ScreenshotDir target/layout
```

The script measures at 320, 360, 390, 900 and 1280 px (`-Widths` for others). It runs in
PowerShell 7 on Windows and Linux and finds Chrome by itself (`-Chrome`, else `ABA_CHROME`, else
Chrome's usual place on Windows, else `google-chrome`, `google-chrome-stable`, `chromium` or
`chromium-browser` on the PATH). It replaces the page's
content by a fixture with a 60-character web address and a 60-character unbroken word in every
building block, and fails (exit 1) when a width is wider than its viewport, a tab of the bottom
bar is off screen, or a word of 16 characters or less is broken across two lines, in `main` or
(below 900 px) in the tab bar's labels. A break right after a hyphen ("line-up", "Wochen-Ende", a
soft hyphen) is where a word may break in prose: it is counted in the `AtHyphen` column, not as a
fault (0.5.1). The fixture also has a segmented bar of four choices with one long German word on
the page and in a card, a radio row of six with a hint at each end in a card, and five German tabs
with icons and "Einstellungen" (each broke a word before 0.5.1). The fixture also
holds five flex rows of an app's own, a short label or button next to an ordinary sentence: three
with a remedy (`flex-wrap: wrap`, `flex-shrink: 0` on a label, `flex-shrink: 0` on a button),
which must pass, and two without (none, and `min-width: 0` on the text side), which must squeeze
the label; when they do not, the check is blind or the advice under "Long words" is stale, and the
run fails. With `-NoFixture` it measures the page as it is (an app's own page). With
`-OpenDetails` it opens every `details` element before it measures (what is in a closed one is not
laid out, so a squeezed row in it would not be seen); the fixture has a row with `.row-actions` and
a closed disclosure in `.row-below`, and the table shows `DetailsOpened`. The script stops Chrome
and its helper processes itself when it ends (on every system; before 0.5.1 it used
`taskkill.exe` and ran on Windows only).
