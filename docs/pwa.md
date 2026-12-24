# An installable app: the `pwa` module

`aba_kit::pwa` makes an app installable ("Add to home screen") and lets it open without its
server: the manifest, the head tags, one service worker, its register script and an offline page.
It is the same code for a server-rendered maud app, a client-side Leptos app and (as plain files)
a static site. Web Push works through it: the worker shows the notifications, the app keeps the
server side.

## In an app

```rust
use aba_kit::{Language, pwa::{Manifest, Push, Pwa}, theme::{NavLink, Shell}};
use maud::PreEscaped;

let manifest = Manifest::new("Planner", "Planner")? // name, short name (at most 12 letters)
    .description("Plans the day")
    .language(Language::English);
let pwa = Pwa::new(manifest)
    .version(env!("GIT_SHA"))   // a new build is a new worker and a new cache
    .tailnet(true);             // the offline page says "reachable only over Tailscale"

let head = pwa.head().into_string();
let shell = Shell { app: "Planner", nav: &[NavLink { href: "/", label: "Today" }],
                    head: PreEscaped(&head) };
let app = axum::Router::new().merge(pwa.router()); // plus the app's own routes
```

The router serves four paths, each with `Cache-Control: no-cache`:

| Path | Content |
|---|---|
| `/manifest.webmanifest` | the manifest, `application/manifest+json` |
| `/sw.js` | the service worker, scope `/` |
| `/aba/pwa.js` | the register script (and the page side of Web Push) |
| `/aba/offline.html` | the offline page, in the manifest's language |

The app itself serves its icons (`/icon.svg`, `/icon-192.png`, `/icon-512.png`,
`/icon-maskable-512.png` for the manifest, `/apple-touch-icon.png` for iOS): the manifest lists
them, `Pwa::shell_files` changes the list the worker stores. `Shell` already writes the
viewport and the two `theme-color` metas; `head()` adds the manifest link, the SVG icon, the
apple-touch icon, the iOS title and `<script src="/aba/pwa.js" defer>`.

The house defaults of the manifest are `id`, `start_url` and `scope` `/`, display `standalone`,
`theme_color` `#2f6b3a` and `background_color` `#f6f5f0` (the light look; `Manifest::colors`
changes them), and an icon list with the maskable icon on its own file (never `any maskable`).

## What the worker does

- At install it stores the shell: the offline page, the stylesheet and boot script, the register
  script, the manifest and the files `shell_files` names. A server-rendered app stores nothing else:
  the offline shell is **opt-in**, so every page of such an app stays the network's.
- A client-side app (`Pwa::client_shell()`) also stores its `index.html` and every file it names,
  as a whole (a file that cannot be downloaded fails the install, the previous shell stays), and
  answers an offline navigation with it, marked with `<meta name="aba-offline" content="1">`.
- A navigation goes to the network first. After 3.5 seconds without an answer
  (`navigation_timeout_ms`), on a network error and on a 502 to 504 the person gets the offline
  page: "Offline. App runs on abaserver and is reachable only over Tailscale. Turn Tailscale on,
  then reload." for a tailnet app, "Offline. Check the connection, then reload." for a public one,
  with a reload link that needs no script.
- A form sent while offline gets the offline page with its "Not saved" line, and is not retried.
- Never stored or answered from the cache: `/api/*`, every non-GET request, every page of a
  server-rendered app, everything the shell list does not name.
- A heavy page (a report, an import) that needs more than 3.5 seconds on a healthy network sets a
  larger `navigation_timeout_ms`, or it gets the offline page while the server is still answering.
  A form that fails with a 502 to 504 is told "Not saved" although the app may have received it.
- The cache name carries the version, and shell files are answered from it first. `.version(...)`
  must change with every build (a commit hash); an app that leaves the default `dev` gets the
  network first for shell files and the copy only offline, so it never serves a stale stylesheet.
- After a deploy the first page comes from the network while the previous worker still answers shell files.
  So a page links the stylesheet and the boot script with `?v=<theme::files_version()>`: the copy the
  previous worker holds has another address. A `Shell` does it by itself; an app with an `index.html` of its
  own writes it there. The offline page keeps the plain links, which its worker stored with it.
- Older caches of this worker go on activate (an app's own caches stay); `skipWaiting` and `clients.claim`.

## Web Push

The worker holds a table of kinds. A push message carries only a kind word (`{"kind":"checkin"}`),
the words are written in the worker, so nothing personal travels through the push service:

```rust
let pwa = pwa.push(
    Push::new("/checkin")                    // where a tap on the notification leads
        .kind("checkin", "Check-in", "Today's check-in is open.")
        .kind("test", "Test", "The reminder reaches this device.")
        .fallback("checkin")                 // a message with no or an unknown kind
        .tag("daily-checkin"),               // a second push replaces the first
);
```

A tap focuses a window of the app and navigates it to that path, or opens one. A push always shows
a notification (`userVisibleOnly`).

**An app's own handler.** `Pwa::push_script("/push-handler.js")` names a same-origin script the app
serves. The worker imports it while it starts. It may set
`self.abaPush = (message) => ({ title, body, tag, path })` (return `null` for the table) or add
listeners of its own.

**The page side** is in `/aba/pwa.js`, as `window.AbaPwa`: `push.supported`, `push.subscribed()`,
`push.enable({ key, url })` (call it from a click handler: it asks the permission, subscribes with
the server's public VAPID key and posts the subscription JSON to `url`) and
`push.disable({ url })` (posts `{ endpoint }`, then unsubscribes). `enable` replaces a subscription made with
another server key and unsubscribes again when the post to the app fails. The server side (VAPID keys,
encrypting and sending) stays the app's.

## Plain files

A site that cannot link the crate (a static page, a one-file image) serves three files from
`assets/pwa/` as they are: `sw.js`, `pwa.js` and `offline.html`. Between the two `aba:settings`
markers of each is the only part to edit (version, shell list, language, wording). The router
writes exactly those lines, and a test checks that everything else is the same text. The manifest
and the head tags are then written by hand; the standard is the list above.

A site on `default-src 'none'` adds `manifest-src 'self'; worker-src 'self'; img-src 'self'` to its
CSP; with `default-src 'self'` (the kit's) nothing is needed.

## Checks

`cargo test -p aba-kit pwa` (manifest JSON, head tags, content types and cache headers, the
offline page in both languages and both wordings, plain files against the served ones);
`cargo test -p aba-browser-tests --test pwa_worker` (headless Chrome: the worker registers under
the production CSP, the stopped app shows the offline page and the live page returns, a form
sent while the app is stopped gets "Not saved"; and the worker's logic itself: its source runs against
fake events, a fake cache and a fake network for push, notification taps, the kind table, the
timeout and a refused connection).
