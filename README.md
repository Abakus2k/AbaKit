# AbaKit

The repo is AbaKit. It holds two crates, named as Rust crates are named:

- `aba-kit` (the repo root, `aba_kit` in code): the server side, everything below up to
  [aba-ui](#aba-ui-the-leptos-widgets).
- `aba-ui` (`crates/aba-ui`, `aba_ui` in code): the Leptos widgets of the client side, styled by
  aba-kit's `aba-theme.css`. It builds for wasm32 and needs nothing of aba-kit's server crates. See
  [aba-ui](#aba-ui-the-leptos-widgets).

The pieces a small Rust web app behind a sign-on proxy needs, so that the next app does not write
them again. They were taken out of an existing app's server (axum, maud, SQLite), not redesigned.

| Module | What an app gets |
|---|---|
| `identity` | `AbaUser`: the user the sign-on proxy names in `X-Aba-User` |
| `http` | the security headers, the guard against cross-site writes, `/healthz` and `/api/version` |
| `theme` | `aba-theme.css` at `/aba/aba-theme.css` and the page shell for maud |
| `telemetry` | the `tracing` setup |
| `sqlite` | the data layer: open and migrate a database, the `Db` handle, backup and restore ([Data: one way](#data-one-way)) |
| `time` | instants as UTC RFC 3339 text, calendar days as `YYYY-MM-DD` |
| `Language` (crate root) | German (the default) or English for the six texts aba-kit writes itself |

**The rule for this crate:** the API stays small, and every change is checked against the apps
that use it before it is committed.

Built and tested with stable Rust 1.97.1 (edition 2024).

**Licence:** `MIT OR Apache-2.0`: either [LICENSE-MIT](LICENSE-MIT) or [LICENSE-APACHE](LICENSE-APACHE),
at your option. Unless you explicitly state otherwise, any contribution intentionally submitted for
inclusion in this crate, as defined in the Apache-2.0 license, is dual licensed as above, without
any additional terms or conditions.

## Add it to an app

```toml
[dependencies]
aba-kit = { git = "https://github.com/Abakus2k/AbaKit", tag = "v0.3.0" }
```

A Leptos client takes `aba-ui` from the same tag in its own crate (see
[aba-ui](#aba-ui-the-leptos-widgets)); keep both on one tag, because the widgets' markup and the
classes in `aba-theme.css` that the server serves belong together.

The tag names a release, and `Cargo.lock` pins the commit it points to. Every tag stays as it was
(`v0.1.0` keeps working); what each one brought is in [CHANGELOG.md](CHANGELOG.md). To follow the newest `main`
instead, write `branch = "main"` (`cargo update -p aba-kit` then moves the lock); to pin one commit,
write `rev = "<commit>"`. The repository is public, so this needs no token and no key: a CI runner
and an image build fetch it like any other git dependency.

To work on the crate next to an app, point the app at a checkout instead (a path dependency only
builds where that checkout is):

```toml
aba-kit = { path = "../AbaKit" }
```

The app must use the same minor versions of `axum` (0.8), `maud` (0.27), `rusqlite` (0.43) and,
when it uses `time`, `chrono` (0.4) as aba-kit, because their types cross the API.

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
  letters, digits and `-`, `_`, `.`, `@`, starting with a letter or a digit (the rule of AbaRoot
  TECHSTACK.md 3b). It keys the user's rows, the same in every app. Any other id is a 400, and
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

## theme: one look

`aba-theme.css` holds the design tokens (custom properties on `:root`, light and dark by
`prefers-color-scheme`), the base rules, the shell with its navigation (bottom tab bar on phones,
side navigation from 900 px), and the generic building blocks: `.card`, `.page-head`, `.eyebrow`,
`.btn` (`.primary`, `.danger`, `.ghost`, `.big`), `.btn-row`, `.icon-btn`, `.input`, `label.field`,
`.field-group`, `.badge`, `.note`, `.error-box`, `.kv`. It needs nothing from another origin.

Since 0.3.0 it also holds the classes of the [aba-ui](#aba-ui-the-leptos-widgets) widgets (toasts,
sheet, spinner, segmented control, tabs, stepper, search field, field lines, checkbox and switch;
the list is under aba-ui), which a maud page may use with the same markup, and a picked theme:

**`data-theme`.** Without it, the system's preference decides, as before. With
`data-theme="light"` or `data-theme="dark"` on `<html>` that theme applies whatever the system
prefers (aba-ui's `ThemeSwitch` sets it). The two blocks repeat the token values of the two
schemes exactly (a test compares them), so an app never copies the token blocks into its own
stylesheet to pin a theme.

**Long words.** A text with one long unbroken word (a path, a web address, a long compound) breaks
inside the page; it does not make the page wider than the phone, which would also push the fixed
tab bar's right-hand tabs off the screen. `.main` has `overflow-wrap: anywhere`, which everything in
the shell's main element inherits (headings, paragraphs, list lines, labels). A `.kv` pair keeps a
label and its value on one line when they fit and puts them on two lines when they do not, so a
short label is never squeezed apart. Put your own markup in the shell and it follows the same rule.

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

Serve it:

```rust
use aba_kit::theme;

let logged = Router::new()
    .route("/", get(start))
    .with_state(state)
    .merge(theme::router()); // GET /aba/aba-theme.css
```

**A maud app** wraps every view in the shell, which also links the stylesheet:

```rust
use aba_kit::theme::{NavLink, Shell};
use maud::{PreEscaped, html};

const SHELL: Shell = Shell {
    app: "Hello",
    nav: &[NavLink { href: "/", label: "Start" }],
    // More for <head>, written as it is: manifest, icons, the app's own stylesheet.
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

The three texts the shell writes itself (`lang`, the skip link, the navigation's `aria-label`)
are German; `SHELL.page_in(Language::English, "Start", "/", content)` writes them in English
(see "Language" below).

**A Leptos app** links the stylesheet in its `index.html`, in front of its own:

```html
<link rel="stylesheet" href="/aba/aba-theme.css" />
```

and renders the same markup as the shell (`.skip-link`, `.shell`, `.nav`, `.main`, `.page`):
aba-ui's `Shell` and `Page` are that markup in Leptos.

An app's own stylesheet may add tokens and classes. It should not redefine the shared ones.

## Language: the six texts aba-kit writes itself

aba-kit writes six short texts that a person or a client reads. `Language` (crate root) is German
or English for exactly these, and for nothing else; every other text on a page is the app's.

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
`Invalid(Language)`). A Leptos client writes its own `lang` and skip link.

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
three, so the previous build can still start after a rollback.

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
| The user id | 1 to 64 of ASCII letters, digits, `-`, `_`, `.`, `@` (so `.`, `..`, `.x` and capitals pass) | Lower-case letters and digits first, then also `-`, `_`, `.`, `@`; 1 to 64 (AbaRoot TECHSTACK.md 3b). Any other `X-Aba-User` is a 400, and `Identity::new` refuses such a dev user |
| Two `X-Aba-User` headers | The first one counts | 400 |
| The person's apps | Not read | `X-Aba-Apps` in `AbaUser::apps` (the proxy's list) |
| CSRF guard | Only paths under `/api/` | Every path, so a maud app's form targets are covered |
| CSRF guard, `Sec-Fetch-Site` against `Origin` | A foreign `Origin` (`null` included) is refused whatever `Sec-Fetch-Site` says, so a plain form POST of its own page (`Origin: null` under `no-referrer`) would be refused; its client writes with `fetch()` in `cors` mode, which sends the real origin, so it is not hit | `Sec-Fetch-Site` decides first: `same-origin` and `none` pass whatever `Origin` says, `cross-site`, `same-site` and any other value are refused; only without `Sec-Fetch-Site` does `Origin` decide (`null` refused). Changed because the old rule refused every plain form POST of a maud app |
| `/healthz`, `/api/version` | `no-store` from the cache middleware | They set `no-store` themselves. Give `health_router` the app's `method_not_allowed_fallback` and merge it outside the request log, so a wrong method keeps its JSON 405 and `/healthz` is not logged (under http, `health_router`) |
| The version body | `VersionInfo` only | `health_router` takes any `Serialize + Clone` body, so an app with more to say (`personal_data`) flattens `VersionInfo` into its own struct instead of copying the router |
| Cross-origin headers | None | `Cross-Origin-Resource-Policy: same-origin` and `Cross-Origin-Opener-Policy: same-origin` on every response: another site's page cannot load an answer as a subresource or share a window with a page |
| Navigation columns | Six, fixed | One per tab |
| Long words | A long unbroken word widens the page unless the class has its own `overflow-wrap` (a few do); a `.kv` value like `12,34 €` is squeezed onto two lines at 320 px | `.main` breaks anywhere, and a `.kv` label and value go onto two lines when they do not fit on one (`flex-wrap`, `min-width: 0` on the value). Drop the original's copies of `.kv > div` and `.kv dd` when switching: they would come after the theme and override its `gap` and margin. **Check its other flex rows:** many of them do not wrap and have no `flex-shrink: 0` on the short side, and `.main`'s `overflow-wrap: anywhere` squeezes a short label or button in such a row apart next to an ordinary sentence. After the switch run `scripts/measure-layout.ps1 -NoFixture` on its pages and give each row that breaks `flex-wrap: wrap` or `flex-shrink: 0` on the label or button (see "Long words" under theme) |
| Language of the shell texts and the three JSON error messages | German only | German by default, the same; `Language::English` is a setting (`Shell::page_in`, `Identity::with_language`, `http::reject_cross_site_writes_in`) |
| Upgrade copies | Named with chrono; `VACUUM INTO`, made one file | Same names; `backup_to` (online backup, one file, `quick_check`, written as `.part` first): a damaged database is not upgraded |
| WAL | Set, the answer not read | Checked: `open` fails when `PRAGMA journal_mode = WAL` does not answer `wal` |
| Migration steps | `unchecked_transaction` (deferred) | `IMMEDIATE`; a step that starts with `PRAGMA foreign_keys = OFF;` runs as a table rebuild (`with_foreign_keys_off`); a `PRAGMA foreign_keys` elsewhere in a step is refused |
| The connection in the server | `Arc<Mutex<Connection>>` and a `db` helper of its own | `Db`: `read` (writes refused), `write` (`IMMEDIATE`), `with`; the closure keeps its own error type; a panic reaches the caller (where the original's helper answered a JSON 500, tower-http's `CatchPanicLayer::custom` does), a transaction left open is rolled back |
| Backup and restore | `backup_to` private, for the copy before an adoption; a restore is a written procedure | `backup_to` and `restore_from` public, the `backup --to` and `restore --from` subcommands; all pages in one backup step (rusqlite's `Connection::backup` takes 100 per step, so another process's write in between restarts it). A damaged live database: `restore_over_damaged` (`--replace-damaged`) keeps its files byte for byte and restores over it |
| Time | Its own `chrono` calls | `time`: instants as UTC RFC 3339 with milliseconds, days as `YYYY-MM-DD`; the copies' names use `chrono` too |

## What is not in here

These stay in each app, because they are tied to its own layout: the cache rules and the charset
fix for served files, the static file service with the client-route fallback, compression, the
error type with its extractors, the shutdown signal, the app's icon files (favicon and PWA icons;
the line icons of a Leptos page are aba-ui's), and the nightly timer (a server script, which runs
the app's own `backup` subcommand).

## aba-ui: the Leptos widgets

The second crate, in `crates/aba-ui`: the widgets that the Leptos apps had each built by hand
(toasts, the sheet, the error box, the icons, the switches, the form fields), taken out of two
apps and unified into one API, plus the Leptos twin of the maud page shell above. Its classes are
in `aba-theme.css` (served by aba-kit), so a client links one stylesheet and copies no token
block. [docs/aba-ui-migration.md](docs/aba-ui-migration.md) says, per app, what replaces what.

- Leptos 0.8 (built and tested with 0.8.23, wasm-bindgen 0.2.130, the versions the apps lock),
  client side only: it builds for `wasm32-unknown-unknown` and depends on nothing of aba-kit's
  server crates. The app picks Leptos' mode (`csr`) in its own `Cargo.toml`.
- Every text a person reads is a prop. The defaults are English; an app passes its own words, as
  plain text or as a signal that follows its language switch (`Signal::derive(...)` or a
  closure).
- No inline script, no `style` attribute (the apps' CSP): a dragged toast moves through CSSOM,
  which the CSP allows. The markup tests check it.
- On the host (not wasm32) the widgets render to HTML and leave the document, the history,
  timers and storage alone; that is how their markup is tested.

### Add it to a client

The client crate (the one trunk builds) takes aba-ui; the app's server takes aba-kit from the same
tag and serves the stylesheet (`theme::router()`, under "theme" above):

```toml
[dependencies]
aba-ui = { git = "https://github.com/Abakus2k/AbaKit", tag = "v0.3.0" }
leptos = { version = "0.8.23", features = ["csr"] }
```

```html
<!-- index.html: the shared look first, then the app's own -->
<link rel="stylesheet" href="/aba/aba-theme.css" />
```

During `trunk serve` the stylesheet comes from the app's server too, through a `[[proxy]]` for
`/aba/` in `Trunk.toml`. A service worker that keeps the app shell for offline use lists
`/aba/aba-theme.css` among its files.

The app's frame, with leptos_router (`use_location` needs the router around it):

```rust
use aba_ui::*;
use leptos::prelude::*;
use leptos_router::hooks::use_location;

#[component]
fn App() -> impl IntoView {
    provide_context(Toasts::new());
    init_theme("planner.theme", Theme::System); // the remembered theme on <html>
    view! { <Router><Frame /></Router> }
}

#[component]
fn Frame() -> impl IntoView {
    let location = use_location();
    view! {
        <Shell
            app="Planner"
            nav=vec![
                NavLink::new("/", "Today").with_icon(Icon::Calendar),
                NavLink::new("/tasks", "Tasks").with_icon(Icon::Check),
            ]
            path=location.pathname
            brand_icon=Icon::Pot
        >
            <Routes fallback=|| view! { <Page><h1>"Not found"</h1></Page> }>
                // each page renders <Page> around its content
            </Routes>
        </Shell>
        <ToastArea />
    }
}
```

`<Shell ..><Page>{content}</Page></Shell>` renders the maud shell's `<body>`, element for element
(a test compares the two for the same input in English and German).

### The widgets

| Widget | Props (default) | Classes |
|---|---|---|
| `Toasts` (context) | `Toasts::new()`, `.with_config(ToastConfig { info_ms: 4000, error_ms: 7000, max_shown: 4 })`, `.with_dismiss_label("Dismiss")`; `info(text)`, `error(text)`, `error_with_details(text, details)`, `with_action(text, label, action, ms)`, `show(..)` (all return the id), `dismiss(id)`, `current()`; `use_toasts()` | |
| `ToastArea` | `place` (`ToastPlace::Bottom`: above the tab bar, bottom right from 900 px; `Top`), `in_sheet` (the sheet sets it) | `.toasts` (`.top`, `.in-sheet`), `.toast` (`.error`, `.dragging`), `.toast-text`, `.toast-action`, the x an `.icon-btn` |
| `Sheet` | `open: RwSignal<bool>`, `title`, `back_closes` (false), `close_label` ("Close"), children (built only while open) | `dialog.sheet`, `.sheet-inner`, `.sheet-head`, `.sheet-body` |
| `ConfirmSheet` | `open`, `title`, `text`, `on_confirm` (closing is up to it), `confirm_label` ("Confirm"), `cancel_label` ("Cancel"), `danger` (true), `busy` (false), `back_closes`, `close_label` | the sheet's, `.btn-row`, `.btn.danger` or `.btn.primary` |
| `Spinner` | `label` ("Loading …") | `.loading`, `.spinner` (`.spinner.small` fits into a button) |
| `ErrorBox` | `message`, `details` (none), `retry: Callback<()>` (none: no button), `retry_label` ("Try again"), children (more actions, such as a link) | `.error-box`, `.error-title`, `.error-details` |
| `icon(Icon)` | one of `Icon::ALL` (below) | `svg.icon` |
| `Segmented<T>` | `label` (the legend), `options: Vec<(T, Signal<String>)>`, `value: RwSignal<T>`, `on_change` (none; runs after a tap changed the value), `hide_label` (false) | `fieldset.segmented`, `.segmented-options`, `button[aria-pressed]` |
| `Tabs<T>` | `label` (the tablist's name), `options`, `value`, `marked: Callback<T, bool>` (none; a dot after the text) | `.tabs`, `.tab[aria-selected]`, `.tab-dot` (`.on`) |
| `Stepper` | `value: Signal<f64>`, `min`, `max`, `step`, `on_change: Callback<f64>`, `label`, `unit` (none), `decimals` (0), `format: Callback<f64, String>` (none: a point, no trailing zeros), `less_label` ("Decrease"), `more_label` ("Increase") | `.stepper`, `.stepper-label`, `.stepper-controls`, `output` |
| `ThemeSwitch` | `storage_key` (one per app), `fallback` (`Theme::System`), `choices` (System, Light, Dark), `label` ("Theme"), `system_label`, `light_label`, `dark_label` ("System", "Light", "Dark"), `hide_label` | the segmented control's |
| `SearchField` | `value: RwSignal<String>`, `label` (its accessible name), `placeholder` (none), `clear_label` ("Clear search"), `icon` (none; `Icon::Search` in front) | `.search-field`, `.input.search`, `.search-clear` |
| `Field` | `label`, `id` (of the control, `uid("f")`), `help`, `error`, `required` (the star; the fields' controls get `aria-required="true"`, never the native `required`, so the browser shows no validation bubble: the app checks and sets `error`), children (the control) | `.field-group`, `label.field`, `.req`, `.hint`, `.field-error` |
| `TextField` | `label`, `bind: Bind<String>` (an `RwSignal<String>` converts; `bind(signal, get, set)` edits a part of a bigger value), `help`, `error`, `placeholder`, `kind` (`TextKind::Prose`; `Plain` for names, ids and filters: no autocomplete, autocorrect, autocapitalize or spellcheck), `required` | the field's, `.input`, `aria-invalid` while there is an error |
| `NumberField` | as `TextField` without `kind`, plus `decimal` (false: digits only; true: one `.` or `,` too); the text stays as typed, the app parses it | the field's, `.input` |
| `TextArea` | as `TextField`, plus `rows` (4), `grow` (false; one line that grows with its text) | the field's, `textarea.input` (`.grow`) |
| `Select<T>` | `label`, `options: Signal<Vec<(T, String)>>`, `value: RwSignal<Option<T>>`, `none` (the empty option's text; without it no empty option), `help`, `error`, `required`; `T` writes itself as text and reads back (`ToString + FromStr`: ids, keys); a current value that is not among the options is listed in front, also one the app sets later | the field's, `select.input` |
| `Checkbox` | `label`, `bind: Bind<bool>`, `switch` (false; the switch look and `role="switch"`), `help`, `disabled` | `.check-line` (`.toggle`), `.toggle-track` |
| `Shell` | `app`, `nav: Vec<NavLink>` (or a signal of it), `path`, `current` (`nav_active`, the maud rule; an app's own `fn(&str, &str) -> bool`), `brand_icon` (none), `class` (more classes on `.shell`), `skip_label` ("Skip to content"), `nav_label` ("Main navigation"), children | the maud shell's: `.skip-link`, `.shell`, `.nav`, `.brand`, `.nav-list`, `.nav-link`, `.nav-label`, `.main` |
| `Page` | children | `.page` |

`NavLink::new(href, label)` with `.with_icon(icon)`; the maud `NavLink` has no icon, so with icons
the Leptos navigation shows them (the theme sizes `.nav-link .icon` and `.brand .icon`) and
without them it is the maud markup.

**Toasts in a sheet.** A modal `<dialog>` covers everything else, so a toast outside it would sit
behind the backdrop. While a `Sheet` is open the app-wide `ToastArea` shows nothing and the sheet
shows the same toasts at the bottom of itself; a sheet in an app without `Toasts` in context has
no toast area. Over `max_shown` the oldest toast without an action goes first, so an undo stays as
long as it can. A sideways swipe (48 px, more sideways than up or down) dismisses a toast.

**The back gesture.** With `back_closes`, opening a sheet pushes a history entry with the same
URL that names it, and the phone's back gesture closes the sheet instead of leaving the page;
closing it from the page steps back once, and a sheet below another one stays open. The parts
are public for a menu or an editor of the app's own: `back_closes(open)`,
`back_closes_guarded(open)` with a `BackGuard` (a form with unsaved changes sets it, and every way
out, back, Escape, the backdrop and the close button, leaves the layer open and runs the form's
"why" callback; a `Sheet` provides one to its content as context), and `close_then(open, then)`,
which closes such a layer and navigates only after the browser took its step back. An app whose
own popstate code must ignore these entries asks `is_layer_state(&state)`.

**The theme.** `ThemeSwitch` sets `data-theme` on `<html>` (none for System) and remembers the
choice under `storage_key` in `localStorage`; a refused storage (a private window) only loses the
memory. `init_theme(key, fallback)` applies the remembered one when the app starts. So that the
page does not flash in the other theme while the WASM loads, an app also sets it from its boot
script (an external file: the CSP allows no inline script):

```js
try {
  const theme = localStorage.getItem("planner.theme");
  if (theme === "light" || theme === "dark") document.documentElement.dataset.theme = theme;
} catch {}
```

An app that is dark unless asked otherwise writes `data-theme="dark"` into its `index.html`,
gives `ThemeSwitch` `fallback=Theme::Dark` and `choices=vec![Theme::Dark, Theme::Light]`.

**The icons** (`Icon::ALL`, 24 px grid, stroked in `currentColor`, inline SVG): ArrowDown,
ArrowUp, Back, Book, Bottle, Calendar, Canister, Cart, Check, ChevronDown, ChevronLeft,
ChevronRight, Clear (a small x for a field), Clock, Close, CloudOff, Database, Edit, External,
Heart, Image, Leaf, MapPin, Menu (three lines), MessageCircle, MessageSquare, Minus, Pause, People,
Person, Pin (a pushpin), Play, Plus, Pot, Refresh, Search, Send, Shaker, Sliders, Star, Stop, Swap,
Trash, Warning. Each name says what is drawn, not what an app uses it for. Eight follow Feather Icons
(MIT).

**Helpers.** `uid(prefix)` (an id for `for` and `aria-*`), `Load<T, E>` with `spawn_load` (what a
screen shows while it waits; the app names its error type: `type Load<T> = aba_ui::Load<T,
ApiError>;`), `bind` and `Bind`, `nav_active`, `stepper::step` and `stepper::number`,
`form::clean_number`, `toast::rules` and `layer::rules` (the pure rules, unit tested).

**Not in aba-ui** (each stays in its app, [docs/aba-ui-migration.md](docs/aba-ui-migration.md)
says why): widgets only one app has (a star rating, a favourite heart, a score badge, an offline
note, the crop of round images, a colour field), the language switch (it saves into the app's own
settings; it is a `Segmented` there), debouncing, and anything that names an app's own data.

## Checks

In the repository's folder, for aba-kit:

```sh
cargo fmt --all --check
cargo test
cargo clippy --all-targets -- -D warnings
```

and for aba-ui (the wasm32 target once: `rustup target add wasm32-unknown-unknown`):

```sh
cargo build -p aba-ui --target wasm32-unknown-unknown
cargo clippy -p aba-ui --target wasm32-unknown-unknown -- -D warnings
cargo clippy -p aba-ui --all-targets -- -D warnings
cargo test -p aba-ui
```

`cargo test` and `cargo clippy` without `-p` act on aba-kit only (the repo root is its package).

After a change to `aba-theme.css`, measure the layout in headless Chrome (no window). Start the
example as shown under "The whole thing in one file", then:

```powershell
pwsh -File scripts/measure-layout.ps1 -Url http://127.0.0.1:8080/ -Widths 320,390,900,1280 -ScreenshotDir target/layout
```

The script (it needs Chrome at its usual place on Windows, or `-Chrome`) replaces the page's
content by a fixture with a 60-character web address and a 60-character unbroken word in every
building block, and fails (exit 1) when a width is wider than its viewport, a tab of the bottom
bar is off screen, or a word of 16 characters or less is broken across two lines. The fixture also
holds five flex rows of an app's own, a short label or button next to an ordinary sentence: three
with a remedy (`flex-wrap: wrap`, `flex-shrink: 0` on a label, `flex-shrink: 0` on a button),
which must pass, and two without (none, and `min-width: 0` on the text side), which must squeeze
the label; when they do not, the check is blind or the advice under "Long words" is stale, and the
run fails. With `-NoFixture` it measures the page as it is (an app's own page).
