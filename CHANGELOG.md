# Changelog

Each release is a tag (`vX.Y.Z`) that is never moved. An app moves to a new one by changing the
`tag` in its `Cargo.toml` and running `cargo update -p aba-kit`, then its own tests.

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
