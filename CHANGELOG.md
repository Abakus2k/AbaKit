# Changelog

Each release is a tag (`vX.Y.Z`) that is never moved. An app moves to a new one by changing the
`tag` in its `Cargo.toml` and running `cargo update -p aba-kit` (and `-p aba-ui` for a Leptos
client), then its own tests. From 0.3.0 the repo holds two crates with one version and one tag:
aba-kit and aba-ui.

## 0.3.0 (2026-11-30)

No public item of aba-kit was removed or changed, and no class or token of `aba-theme.css`: an
app on 0.2.0 builds unchanged, and a page that uses only the 0.2.0 classes looks the same. The
stylesheet grew, hence the minor version.

- **aba-ui**, a new crate in `crates/aba-ui` (Leptos 0.8, builds for wasm32, nothing of aba-kit's
  server crates): toasts with an action and swipe (`Toasts`, `ToastArea`), the sheet on a native
  `<dialog>` with an optional back gesture (`Sheet`, `ConfirmSheet`, `back_closes`, `BackGuard`,
  `close_then`), `Spinner`, `ErrorBox`, one icon set of 44 (`Icon`, `icon`), `Segmented`, `Tabs`,
  `Stepper`, `ThemeSwitch`, `SearchField`, form fields (`Field`, `TextField`, `NumberField`,
  `TextArea`, `Select`, `Checkbox` with a switch look) and the Leptos twin of the maud shell
  (`Shell`, `NavLink`, `Page`). Taken out of two Leptos apps' own copies and unified; English
  default texts, every text a prop. Markup tests render them on the host; the shell's body equals
  the maud shell's for the same input.
- **theme:** `aba-theme.css` holds the classes of those widgets, and `data-theme="light"` or
  `data-theme="dark"` on `<html>` picks a theme over the system's preference (the token values of
  the two schemes, repeated exactly; a test compares them). Without the attribute nothing changes.
- The repo root is a workspace with aba-ui as a member; a git dependency on `aba-kit` resolves to
  the same package as before.
- CI: format over both crates, and a job for aba-ui (the wasm32 build and clippy, clippy and the
  tests on the host).
- [docs/aba-ui-migration.md](docs/aba-ui-migration.md): what each Leptos app replaces with what.

## 0.2.0 (2026-11-29)

No public item was removed or changed in a way that breaks a caller: an app on 0.1.0 builds
unchanged. Three rules are stricter, so an app's tests may need new fixtures.

- **identity:** a user id follows the rule of AbaRoot TECHSTACK.md 3b: 1 to 64 characters of
  lower-case ASCII letters and digits, with `-`, `_`, `.` and `@` allowed after the first one. So
  `.`, `..`, `.anna`, `-anna` and `Anna` are refused with 400 (as `X-Aba-User`) and as
  `ABA_DEV_USER`.
- **identity:** two `X-Aba-Name` headers in one trusted request are refused with 400, as two
  `X-Aba-User` or two `X-Aba-Apps` headers already were.
- **http:** `security_headers` also sends `Cross-Origin-Resource-Policy: same-origin` and
  `Cross-Origin-Opener-Policy: same-origin`.
- **http:** `health_router` takes any `Serialize + Clone` version body, so an app that adds a
  field (`personal_data`) flattens `VersionInfo` into its own struct instead of keeping a copy of
  the router. A `VersionInfo` works as before.
- README: a panic in a `Db` closure answered as the app's own JSON 500 (tower-http's
  `CatchPanicLayer::custom`, tested in `tests/db_panic.rs`); trusted peers, the fallback user and
  where to merge the health routes, as AbaCooking's switch found them.
- CI on GitHub Actions: format, clippy with `-D warnings` and the tests on Linux, clippy and the
  tests on Windows.
- `scripts/measure-layout.ps1` lets its own Chrome pick a free DevTools port.

## 0.1.0 (2026-11-29)

The first tag. Taken out of AbaCooking's server, not redesigned:

- **identity:** `AbaUser` and `Option<AbaUser>` from `X-Aba-User`, `X-Aba-Name` and `X-Aba-Apps`
  of a trusted peer (`ABA_TRUSTED_PEERS`, default loopback), `ABA_DEV_USER` for local runs.
- **http:** the security headers, the guard against cross-site writes (every path, no off switch),
  `/healthz` and `/api/version`, the `--healthcheck` probe.
- **theme:** `aba-theme.css` at `/aba/aba-theme.css` and the maud page shell.
- **telemetry:** the `tracing` setup.
- **sqlite:** open and migrate, the `Db` handle, `backup_to`, `restore_from` and
  `restore_over_damaged`.
- **time:** instants as UTC RFC 3339 text, calendar days as `YYYY-MM-DD`.
- `Language`: German (the default) or English for the six texts the crate writes itself.
- Licence `MIT OR Apache-2.0`.
