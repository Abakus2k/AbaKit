# Moving an app onto AbaKit v0.13.0

The recipe for 0.13.0: what an app changes, what it deletes and what it calls. It continues
[adopt-v0.12.md](adopt-v0.12.md) (and through it the earlier ones) and assumes the app is on 0.12.x
already. Read the 0.13.0 entry of [CHANGELOG.md](../CHANGELOG.md) first. Every prop is in the README,
the markup in [markup-contract.md](markup-contract.md) (section 5n), the layout in
[layout.md](layout.md), the usage log in [ui-log.md](ui-log.md).

What the release is about: **every app has the same frame, settings and way back**; a server page keeps
its values up to date in place; a held button can be ended by the program; and a log of what is pressed, off
until a device is switched on. An app that passes none of the new props looks as before, but for the lines of
section 2.

Rule of the move, as before: the app keeps no widget of its own and no CSS rule for a kit class.
When the kit lacks something, the change does not build it: it follows
[kit-requests.md](kit-requests.md). A marker `KIT GAP` that names one of the pieces below is closed by
this move: take the marked code out in the same change.

## 1. Dependencies and the things every app checks

| Kind | Change |
|---|---|
| Leptos client | `aba-ui = { git = "https://github.com/Abakus2k/AbaKit", tag = "v0.13.0" }` and its server crate on the same tag; then `cargo update -p aba-kit -p aba-ui -p aba-core` |
| maud server | `aba-kit = { git = "...", tag = "v0.13.0" }` (and `aba-core` on the same tag where the page names its types) |
| static app | copy `assets/aba-theme.css` (and the scripts it uses) from the tag; `aba_kit::http::check_static_copy(dir)` tests that the copies equal the tag's. A copy of an older `sw.js` needs no change |
| an app with browser tests of its own | `aba-browser-tests` on the same tag |

1. **The lock file.** aba-kit depends on `getrandom`, and on `tokio` (`rt`) also without the feature
   `sqlite`. A build with `--locked` needs the updated `Cargo.lock` in the same commit.
2. **The size.** A browser app with `AppFrame` grows by about 90 KB of WebAssembly (44 KB gzipped): the
   capture of the usage log is in it, whether the app uses the log or not. There is no switch that leaves it
   out in this release; `ui_log=UiLog::Off` keeps it from running, not from being there. An app with a limit
   on its size measures again. Server pages load nothing more: the log's script (36 KB, 12 KB when the server
   compresses) is fetched only by a device that records.
3. **Classes.** Before the move, grep the app's own stylesheet for the new classes: `page-head-back`,
   `page-head-line`, `page-head-actions`, `with-line`, `one-screen`, `frame-note`, `frame-start`, `lamp-row`,
   `lines-` (a prefix), `live-page` and `live-part` (both prefixes), `hold-room`, `hold-now`, `hold-over`,
   `ui-quiet`, `uilog-send`; and for a rule on a bare `.bare`, `.beside`, `.said`, `.stale`, `.no-title` or
   `.with-room`, which the kit now writes beside a class of its own. A rule with one of those names collides with
   the kit: rename it, or delete it with the widget the kit's replaces.
4. **A rule of the app on `.page-head`** (its padding, its `h1`) goes when a page takes `PageHead`.

## 2. The Breaking lines, and what an app does about each

| Change | Only when the app | The line to change |
|---|---|---|
| `NavLink` has the field `settings`, `NavItem` has `icon` and `settings`, `Shortcut` has `over_sheets` | builds one of them field by field | use the builder (`NavLink::new(..)`, `NavItem::new(..)`, `Shortcut::key(..)`), or add the fields |
| new keys in `texts::{existing, widgets, live, maud, flows}` | builds such a table of texts itself | add the keys the CHANGELOG names |
| `hold_key="Escape"` is no key | holds a button with Escape | another key |
| one `hold_key` on several buttons holds one of them | has two buttons with one key that are both shown | a key for each |
| a context menu elsewhere ends a hold; a hidden button does not act | relied on neither | nothing |
| under a status strip there is more room at the end of a page with a floating button | has both, and a screenshot test | nothing, or a new picture |

## 3. The frame, the navigation and the head of a screen

The rules behind this section are numbered in [layout.md](layout.md).

| Instead of | Call (Leptos / maud) |
|---|---|
| the app's own entry for its settings | `NavLink::settings()` / `NavItem::settings(lang)`; the page moves to `/settings`, the old address redirects |
| `in_more` marks set by hand, or a bar with more than five places | `nav=five_places(links)` / `.menu(NAV).five_places()`: the first four stay, so the order of the list decides |
| a server page's navigation without signs | `NavItem::new("/", "Today").icon(Icon::Calendar)`, `.brand_icon(Icon::Book)` |
| a `.page-head` written by hand, a back link of the app's own | `<PageHead title=name back=("Recipes", "/recipes") sub=line actions=buttons />` / `PageHead::new(lang, name).back("Recipes", "/recipes").sub(line).actions(buttons)` |
| an `OfflineNote` on each page | `<AppFrame offline_note=true ..>`, with `on_reconnect` for the retry, `offline` for the app's own state and `offline_text` for its own sentence |
| a white page or an own splash until the bundle runs | `#aba-start` in `index.html` (README, "The start"), and `ready=signal` while the app waits for what every page needs |
| a dashboard with `100dvh` and sums of the bar's height | `one_screen=Signal::derive(move \|\| path.get() == "/live")` |

Traps:

- **`PageHead` needs its buttons from the first paint.** From 480 px the actions have two fifths of the head,
  whatever is in it. With `actions_beside` the column is as wide as its buttons: one that comes later can wrap
  a long title. A button that cannot act yet is disabled, not missing.
- `PageHead` does not write the document's title: the frame does, from the entry or the app's `title`.
- A path with a query (`/settings?tab=x`) does not mark an entry: pass the path without it.
- Five places limits the count, not the width: keep one short word per entry.
- `offline_note` is not for an app that can do nothing offline, and not drawn in a `full_screen` view: that
  one places `<OfflineNote one_line=true on_retry=load_again />` where it has room. `on_reconnect` runs in both.
- **`#aba-start` covers the window until `AppFrame` is mounted.** A first view without the frame (a sign-in
  screen, a message page) removes the element itself. A loader that fails writes its message into it.
- The first `true` of `ready` is final: a page's own loading is `LoadView`.
- In a `one_screen` page the last child of `main` fills the room. An app with a wrapper of its own round its
  pages passes the height on: the wrapper a flex column, the page `flex: 1 0 auto`.

**The check.** A server app adds `aba-contract` (same tag) to its dev-dependencies and one line to the tests that
render its pages: `layout.assert_page("/recipes/7", &html)`. A client app calls `layout.assert_nav(&html)` on its
frame, and `aba_browser_tests::layout::assert_layout` where it uses the kit's harness already. A page that differs
on purpose is named with its reason: `Layout::new("Pantry").except("/live", Rule::VisibleTitle, "the strip names
the view")`. An exception that is not needed fails too. How: [testing-an-app.md](testing-an-app.md).

## 4. Parts of a server page that refresh in place (maud)

In place of a script of the app's own that asks again, and of a reload every minute:

```rust
html! {
    (LivePage::new(lang, made_at))                 // once; made_at: Unix seconds, when this HTML was made
    (LivePart::new("checks", checks_list).say("3 of 12 checks fail"))
    script src=(theme::LIVE_PATH) defer {}
}
```

- The script asks for the page's own address every 30 s (`.every(secs)`, at least 5) and changes only the parts
  the server changed. After 180 s without an answer (`.stale_after(secs)`, at least 120) a line says so, in a
  place it has from the start.
- **Folds and tables inside a part get an id of the app's own**, the same at every rendering, or they close and
  scroll back. Not one shaped like a counted id (`t-12`, `s-3`, `p-80`).
- A part is a `div`: not inside a `p`, not in another part. Charts with a script, `ScrollMore` and `Pager` stay
  outside.
- **A part waits while the person is in it** (focus, a selected text, an open dialog, a field they changed), and
  no part can opt out of that. What must always be current is a small part of its own, with nothing to press.
- A field that the page's script saves needs nothing when the server renders the saved value. Else it holds its
  part back until the script sets the field's `defaultValue`.
- A script of the page's own binds again on the event `aba:live` (the key in `detail`).
- A page written to a file: the job writes `theme::LIVE_JS` beside it as `aba/aba-live.js` and passes the time of
  writing as `made_at`. It needs a web server; opened as a file nothing refreshes.

## 5. Rows of a status list

| Instead of | Call (Leptos / maud) |
|---|---|
| a lamp beside a link to its details | `<StatusLight label="Backup" state=state href="/areas/backup" />` / `StatusLight::new(lang, "Backup", state).href("/areas/backup")` |
| a fold with a badge or a lamp of the app's own in its line | `<Disclosure title="Backup" title_view=move \|\| view! { <StatusLight label="Backup" state=state bare=true /> }>` / `Disclosure::new(lamp.bare(), body)` |
| an `Annunciator` around a single lamp, only so that it is said | `announce=true` on the lamp (Leptos only) |
| a two-line clamp in the app's CSS | `<Row title=name meta=detail meta_lines=2 />`, `Column::text(..).lines(2)` / `Row::new(name, value).meta(detail).meta_lines(2)`, `.column("Detail").lines(2)` |

- `AnswerLight` has the same three.
- A `bare` lamp takes a line of its own. In a flex row of the app's it needs a width. With `href` it is no bare
  lamp: `href` wins.
- Cut lines hold plain text: no link and no button in them. A phone shows no `title`, so what matters stands in
  the first line. A table without `width_chars` still sizes its columns by the longest text.

## 6. The held button

```rust
let control = HoldControl::new();           // once, by the page
let begun = Callback::new(move |()| {
    let press = control.press();            // the press that has just begun
    spawn_local(async move {
        if let Err(why) = ask_the_program().await {
            press.end(why);                 // false: too late, or another press runs
        }
    });
});
view! {
    <HoldButton label="Open the gate" hold_key="KeyE" hold_key_over_sheets=true control
        on_start=begun on_hold=act on_release=ended_early on_let_go=finger_off />
}
```

- **The order never varies:** `on_start`, one of `on_hold` and `on_release`, `on_let_go`, and all of them before the
  next `on_start`. Listeners of the app's own for the up after a hold go.
- A label that was changed only to end a hold goes back to being fixed: that is `HoldControl`. The reason stands
  in the hint's place, which has room for two lines from the start; give a small button a wide place.
- `false` from `end` means the action has left already: the server is the one that refuses it.
- **`hold_key_over_sheets` is for what matters more than anything a sheet can ask.** Only letters, 1 to 9 and F1 to
  F24 pass, and only the kit's own dialogs; an app's own `<dialog>` stops the key. A text field in the sheet keeps
  its letters while it has the focus, so such a sheet starts with the focus elsewhere. Code that closed the sheet
  first goes; `use_keys_reach_over_sheets()` is the signal for "this key does not work now".
- `Shortcut::key("s", "Stop", stop).over_sheets()` does the same for a shortcut (`stop` says whether it did something). Escape stays the sheet's: give
  "stop" a letter as well.
- A hold still protects from a stray touch only: the server checks the command.

## 7. The usage log

**The tag alone switches nothing on.** Without the mark on a device a page reads one cookie: no listener, no
request, nothing stored, and a server page is byte for byte what it was. A device records after a press on "Start
recording", or by itself when the app asks and its receiver says that the app has one person.

| Kind of app | Beyond the tag |
|---|---|
| a browser app | nothing more; `ui_routes=UiRoutes::new(&["/", "/recipes/:id"])` gives readable page names in place of `nav2/:` |
| a browser app with private content | `ui_log=UiLog::Strict` |
| a browser app where nothing of the keyboard may be recorded | `ui_log=UiLog::NoKeys`, and `Level::NoKeys` in its receiver |
| an app that wants no log | `ui_log=UiLog::Off` |
| server pages with `theme::with_look` | nothing more; without it, that layer, put on with `Router::layer` after the routes |
| an app **only its own people can open** (behind the sign-on proxy, or on the person's own computer) | `ui_log_asks=true`; server pages: `.layer(middleware::from_fn(theme::log_asks))`. **Never on an address strangers can open** |
| an app on the person's own computer | its own receiver: `.merge(uilog::router(Receiver::local(folder, "ledger", Level::Strict, People::One)))`, and `.host("desk.example:8080")` for every other address it is opened under |
| many apps behind one proxy | one shared receiver, `Receiver::shared(root, identity)`, for all of them ([ui-log.md](ui-log.md), "The receiver") |
| a settings page | `<UiLogSection />` last, after About / `ui::ui_log_section(lang, true)`; with `asks=true` where the address has the receiver and every visitor is known to it |

- **Never recorded:** what is typed or shown, any `value`, `title`, address or id. Three things stay with the app:
  `<Quiet>` (maud `ui::quiet(..)`) round what tells a secret by its place alone, such as an own number pad; the level
  for private content; and `autocomplete="current-password"` (or `new-password`) on a password field that an own
  "show password" switch turns into text. The kit's password fields need nothing.
- **Mount the receiver with the same upgrade** when other apps on the same domain record: a device's mark counts in every
  app under it, and without a receiver at the address the lines wait on the device (at most 256 KiB) and are never sent.
- The receiver goes inside the app's guard and header layers. The shared one is served with
  `into_make_service_with_connect_info::<SocketAddr>()`, or no header of the proxy counts; the proxy sets `X-Aba-App`, and
  removes it and `X-Aba-User` when they come from outside.
- An app that caches its server pages for several people varies that cache by cookie.
- `UiLogSection asks=true` stands at its full height from the first paint; without `asks` it is for an address that only
  sends. Below it nothing may follow, because its height depends on an answer.
- A name for a button in the log, where the place is not enough: `ui=ui_name!("save-week")` / `.ui(ui_name!("save-week"))`.
  It is a literal; one made from data does not compile.
- An app without `AppFrame` calls `aba_ui::uilog::start(routes, level, asks, path, nav)` once, before its widgets are
  built.

## 8. Check before the promote

Same as the earlier moves: the app's own tests, its browser tests, the pages with a new piece at 320,
390 and 1280 px in both colour schemes, once with the keyboard only and once with a touch emulation.
Besides:

- the layout check on every page, or its exceptions with their reasons;
- a page with `offline_note` once offline and back, and the app once on a slow start: nothing moves;
- a page with `one_screen` on a real phone whose browser bar comes and goes;
- a server page with live parts once left open for some minutes, once with a fold open and once with the server
  stopped: the line says that it is old;
- a held button once let go after the action, once ended by the program, and its key once over an open sheet;
- with the log: one press on a device that is not switched on, and the network stays quiet; then "Start
  recording", a few presses, and `/aba/log` shows lines without a word of the page.
