# The usage log (0.13.0)

A person who uses their own apps every day gets used to long ways in them. The log records what is pressed and what
changes on the screen, so that a program can find such ways. It is off until a device is switched on. The words, the
lines and the rules are in `aba_core::uilog`; the receiver is `aba_kit::uilog`.

## What is never recorded, and why

No text of a page: nothing typed, nothing shown, no `value`, `placeholder`, `title`, `aria-*`, `href`, `id` or `name`.
No type of the log can hold one (no `String` comes from outside: words are fixed enums, names a developer wrote with
`ui_name!`, and route patterns with their variable parts replaced by `:`). A recording of texts would hold what people
write to each other, their health and their money; the ways through an app need none of it. An error in the log switches
the log off, never the app.

## The lines

One JSON object per line, UTF-8, no spaces, fields in the order of the table, a field without a value left out. First
`t`, `s`, `n`, `e`, then the event's own fields, last `lost` (only above 0: how many lines were dropped since the line
before). Example: `{"t":1766458683214,"s":"k3f9a1","n":12,"e":"away","p":"/week","ms":183000}`.

`t` is milliseconds since 1970 by the device's clock (1600000000000 to 4102444800000), `s` a session of six
characters `a-z0-9`, `n` the line's number in it (1 to 3001). `ms`: 0 to 86400000. `pct`: 0 to 100. `count`: 0 to 999.
`dec`: 0 to 99.9 with at most one decimal, `2` and not `2.0`. `?` means optional. A line is taken only when writing it
again gives exactly the received text.

| `e` | Fields in order | At the strict level |
|---|---|---|
| `start` | `d`? 4 hex (the receiver's), `b`? 8 hex, `kit`, `win` [w,h] 1 to 10000, `in` touch mouse, `as` app tab, `how` cold reload, `lv` full strict nokeys, `ms`? | same |
| `go` | `p` route, `to` route, `how` tab more link back forward code, `ms`, `deep` pct, `did` count | same |
| `press` | `p`, `at` place, `k` kind, `v`? variant, `i`? icon, `u`? name, `x` pct, `y` pct, `deep` dec, `by` touch mouse pen key, `r` go open close change busy off none live, `lag`? 201 to 60000, `rep`? 2 to 999, `ms`? only with `rep`, `held`? 1, `swipe`? 1 | same |
| `miss` | `p`, `at` place that ends in what lay there, `x`, `y`, `by` | `at` without its end |
| `open` | `p`, `at`, `k` sheet menu fold more viewer, `u`?, `from`? place | same |
| `close` | `p`, `at`, `k` as in open, `how` action button outside escape back code, `ms`, `did` | same |
| `change` | `p`, `at`, `k` kind, `u`?, `to`? 1 to 999, `of`? 1 to 999 | without `to` |
| `edit` | `p`, `at`, `k` text number date file, `u`?, `ms`? | without `ms` |
| `scroll` | `p`, `in` place, `a` pct, `b` pct, `scr` dec, `ms`, `v` dec, `turn` count, `stop` count, `end` 0 1, `by` | same |
| `wait` | `p`, `at`, `k` page button, `ms` from 300 | same |
| `note` | `p`, `at`, `k` error refusal warning question offline info | same |
| `fault` | `p`, `k` script panic file | same |
| `keys` | `p`, `tab`, `arrow`, `esc`, `cut` counts, `ms` | same |
| `clip` | `p`, `at`, `k` copy paste | the line goes |
| `size` | `win`, `k` turn window keyboard zoom | same |
| `away` | `p`, `ms` from 5000 | same |
| `end` | `p`, `ms`, `act` ms, `press` count | same |

- **kind:** button iconbutton link tab chip switch check radio select slider stepper row tile fold picture text number
  date file hold. **variant:** primary danger ghost danger-text practice. **icon:** `Icon::name()`.
- **place:** `zone[n]` or `zone[n]/block n` or `zone[n]/[block n/]end`, for example `sheet1/form1/button2`. Zones: bar
  more side strip head main sheet menu viewer toast dock; only sheet, menu and viewer have a number. Blocks: card form
  table list fold tabs, always numbered. The end is a kind with a number, or in `miss` what lay there: text picture row
  badge card empty. Numbers go from 1 to 99.
- **strict, in every place:** the numbers of a block, and of an end inside a list or a table, are rounded down to 1, 2,
  6 or 21, so a line does not tell which entry of a list was used.
- **nokeys** is strict, and further: `keys` and `edit` lines go; `press`, `miss` and `scroll` with `by` key go; `close`
  with `how` escape goes; `size` with `k` keyboard goes; `r` live becomes change. A page at this level listens to no key
  and no input. A press on a text, number or date field takes no result and no `lag` from what follows: that may be
  the typing.
- **result and lag:** the recorder looks 600 ms after a press for what followed (`r`) and for the first change on the
  screen. `lag` is written above 200 ms, so it lies between 201 and 600: a slower answer gives no `lag`; where the page
  shows a busy state it is `r` `busy` and a `wait` line with its time.
- **name:** what `ui_name!` allows (`a-z`, `0-9`, `-`, 1 to 24). **route:** a route pattern of at most 64 characters of
  `a-z0-9/:-`, or `nav<n>` / `nav<n>/:` in an app without patterns.

## The mark: who is recorded

The readable cookie `aba_uilog` says what a device does: `itself` (it started by itself), `on` (a press), `off`
(switched off here). The device's own cookie `aba_uilog_id` (32 hex digits, `HttpOnly`) no page can read. The receiver
is told how many people an app has (`People`):

| The mark | `People::One` | `People::Several` |
|---|---|---|
| none | an app that asks starts by itself | nothing; "Start recording" is offered |
| `itself` | records | refused with 409: the page drops what waits at this address and stops |
| `on` | records | records |
| `off` | nothing, and no app asks | nothing; "Start recording" is offered |

A person is somebody who can sign in, not a visitor of a public page. "Stop recording" switches the whole device off, in
every app.

**Only the person who switched it on is recorded.** On a device that several people use, the cookies stay when somebody
else signs in. A shared receiver keeps nothing of a request that names another person: it answers 204, so the page drops
the lines and never sends them later under the person's name. There is nothing for the other person to stop, and
the switch stays the person's. Where nobody signs in (a public address) the device alone decides: there the receiver cannot
know who holds it.

## The receiver

```rust
use aba_kit::uilog::{self, Level, People, Receiver};

// one receiver for many apps, behind the sign-on proxy
let log = Receiver::shared("/var/lib/usage-log", identity)
    .person("p1")                                    // the one person whose devices may record
    .app("pantry", Level::Full, People::One)         // one person: the devices start by themselves
    .app("ledger", Level::Strict, People::Several)   // more than one: only after a press
    .reader("overview");                             // the app id under which every app's lines can be read
log.set_people("pantry", People::Several);           // also while it runs

// inside an app on the person's own computer
let log = Receiver::local(folder, "ledger", Level::Strict, People::One).host("desk.example:8080");

let app = Router::new().merge(uilog::router(log));   // inside the app's guard and header layers
```

- **Shared:** the person is the user of `Identity` (`X-Aba-User`), the app `X-Aba-App`; both count only from a trusted
  peer, so serve with `into_make_service_with_connect_info::<SocketAddr>()`. An app that was not named is 404; two
  `X-Aba-App` values are 400.
- **Local:** no person. It answers only when `Host` is `127.0.0.1`, `localhost` or `[::1]` (any port) or one given with
  `.host()`, else 403: without this a page of another site could reach it through a changed DNS answer. The app decides
  who can reach its port.
- The receiver guards its writes with the kit's cross-site guard itself. As for every form of the kit, the page's buttons
  work over https and on the person's own computer, not over plain http to another computer.

## The requests

| Request | Answer | Who |
|---|---|---|
| `POST /aba/log` | 204 taken; 403 no known device or the mark is none or `off`; 409 the app has several people and the mark is `itself`; 413 above 64 KB or 400 lines; 429 today is full; 500 a file cannot be written | the device cookie (shared: a known one; local: a well-formed one) and the mark, also where nobody is signed in. For another person than the receiver's: 204, and nothing is kept |
| `GET /aba/log/state` | JSON, `no-store`; sets no cookie | person or local; else 403 `{"may":false}` |
| `POST /aba/log/on` | sets both cookies, mark `on`; 303 to `/aba/log`, with `Accept: application/json` the state. With the form field `by=itself` the mark is `itself` (an `on` stays `on`), 409 without a cookie when the app has several people or the mark is `off` | person or local |
| `POST /aba/log/off` | mark `off`, device cookie and device go; answers as `on` | person or local |
| `GET /aba/log?back=/settings` | the page (switch, today, export, the last 50 lines, delete, and "Back" to `back`, a path of this app, else `/`) | person or local; else a page that says so, 403 |
| `GET /aba/log/mine` | this app's lines as the file `usage-log-<app>.jsonl` | person or local |
| `POST /aba/log/delete` | form field `what` = `app` or `all`; 303 to `/aba/log`, or the state | person or local |
| `GET /aba/log/all?from=YYYY-MM-DD` | every app's lines, before each file `{"app":"pantry","day":"2026-12-24"}` | shared, the person, under the reader's app id; else 404 |

State: `{"may":true,"on":true,"by_itself":false,"today":214,"last":1766458683214,"full":false,"refused":0}`. `on`: a
`POST` of lines from this device would be taken. `by_itself`: it would not, the mark is not `off` and the app has one
person, so the page may switch itself on. `today` and `last` are the app's, of all devices; `refused` counts the lines
refused since the server started.

## Taking lines, limits and files

- A line must read (`Line::read`), carry no device and have a `t` of the last 30 days, at most one hour ahead; else it is
  dropped and counted, and the answer stays 204 (the page must not send it again). The receiver then takes out what the
  app's level does not record (whatever the line claims), writes the device's four-digit sign into a `start` line and
  stores the text written from that. Nothing received is ever written otherwise, not to a file and not to the server's
  log.
- A second copy of a line (same session and number) is dropped; the numbers of the last 200 sessions are kept in memory.
  After a restart a copy can get in: a reader drops it.
- A request with a `start` line renews both cookies (one year from the last use).
- A day file holds 20,000 lines or 5 MB per app; a request that does not fit today stores what fits and gets 429 (a full
  day of the past only counts the lines as refused). All files together hold 500 MB, the oldest days go first; files
  older than 90 days go. Both run at the first request of each day.
- Files: `<root>/<app>/<YYYY-MM-DD>.jsonl`, the server's local day of `t`. A shared receiver keeps the devices in
  `<root>/devices.json` (id, sign, day; at most 20, the one used longest ago goes). It holds the device secrets: readable
  for the service only, in no backup and in no export.

## For the tests

`aba-browser-tests` serves a local receiver for the app `demo` (`uilog_demo.rs`): it starts with `People::Several`, and
`/__harness/uilog/people`, `/__harness/uilog/answer`, `uilog_demo::stored` and `uilog_demo::sends` steer and read it.

## In a browser app

```rust
<AppFrame ... />                                   // enough: it records nothing on a device that is not switched on
<AppFrame ... ui_routes=UiRoutes::new(&["/", "/recipes/:id"]) ui_log=UiLog::Strict />
<AppFrame ... ui_log_asks=true />                  // the device may switch itself on
<Quiet> <NumberPad /> </Quiet>
```

- **`ui_routes`** names the pages: a line says `/recipes/:`, never the id. Without it a page is the number of its entry
  in the navigation, `nav2`, and `nav2/:` below it; a page that no pattern and no entry knows is `nav0`.
- **`ui_log`**: `Full` (default), `Strict`, `NoKeys`, `Off`. The receiver has a level of its own; the stricter one counts.
- **`ui_log_asks`**, false by default: the app may ask its own server, once per start and after its first frame, whether
  this device records by itself. Right only where every visitor is somebody the server knows. On an address strangers can
  open it stays false: there a page without the mark sends nothing and stores nothing.
- **`Quiet`** is `div.ui-quiet`, `display: contents`. Nothing is recorded for what starts inside it, nor in a password
  field (`type="password"`, or shown as text with an `autocomplete` that ends in `password`): no press, miss, change,
  edit, key, copy or paste. For what tells a secret by its place alone, such as an app's
  own number pad.
- An app without `AppFrame` calls `aba_ui::uilog::start(routes, level, asks, path, nav)` once, in its root and before
  its widgets are built.

**Without the mark** there is no listener, no observer, no timer and no request, but for the one question of an app that
asks. **With it** the capture listens on the window, in the capture phase and passively, and only to what the person did:
an event that a script made says nothing.

| What | How it is seen |
|---|---|
| a press | `click` with the `pointerdown` before it; without one it was a key. A button that is off, a held button and a swipe give no click: they are told by the finger |
| what a press changed | one observer of the page, connected at a press and off again 10 s after the last one, so that the next press knows whether the page changes by itself. It keeps the time of a change and nothing else |
| layers | one observer of the attribute `open` (dialogs, folds, More) and of `hidden` (menus only: what an app hides did not close). A dialog that is shown in another way is not seen |
| why a layer closed | the close button, a press outside, Escape, the back gesture, else the press inside it, else the program |
| scrolling | read at most every 100 ms: where the box stands and how high it is |
| the window | its size, once it rests |
| a fault | whether a script, the program itself or a file failed. Never its message |

A place counts what matches the same line of the tables in `aba_core::uilog` in the same zone and block, in the order of
the document. An input inside its label (a switch, a chip, a star) is the label. A toast's note stands at `toast`.

At `NoKeys` the page does not listen to `keydown`, `keyup`, `beforeinput`, `input`, `copy` or `paste`, a key's press on a
button gives no line, a filled text field gives none, and the window's size is not read while a text field has the focus.

`uilog/page.rs` is the one file that reads the page, and its head lists the functions that read something that could hold
a text, each to decide one thing. A test keeps such reads inside them, and a browser test writes a marker into every text,
value and attribute of every gallery page, presses and types there, and looks for it in what is stored.

**An error ends the log, never the app:** whatever is missing or fails takes the listeners off for this page.

## On server pages

A server page records through a script of the kit, `/aba/aba-log.js` (`theme::LOG_JS`, `LOG_JS_PATH`, served with an
ETag by `theme::router()`). An app writes no tag itself. It needs the layer `theme::with_look` (as for the person's
look), put on with `Router::layer` after its routes, and pages drawn by a `Shell`:

```rust
let app = Router::new()
    .route("/recipes/{id}", get(recipe))
    .merge(theme::router())
    .merge(uilog::router(log))
    .layer(middleware::from_fn_with_state(Look::default(), theme::with_look));
```

While the device records (the mark is `itself` or `on`) a page carries `data-route="/recipes/:"` on `<html>` and
`<script src="/aba/aba-log.js" defer data-kit="..">` in its head. **Without the mark, and with `off`, a page is byte for
byte what it was:** no tag, no request, nothing stored. Such an answer depends on a cookie: an app that caches its
pages for several people varies the cache by cookie.

- The route is axum's matched pattern, so it holds no id. A fallback has none, its route is `/:`. A pattern of a
  `nest` is its whole path (`/week/:/step/:`).
- `theme::current_log()` is that route inside the layer while the device records, else `None`.
- A page that no `Shell` draws (the app's own `<html>`) is not recorded, and neither is the receiver's page.

### An app that only its own people can open

`theme::log_asks` is a second layer, for an app behind the sign-on proxy or on the person's own computer. A page for a
device **without** a mark gets the tag too, with `data-asks`; the script then asks `GET /aba/log/state` once per tab
and starts only when the answer says that this device may start by itself (one person, see the table above). With the
mark `off` no page gets the tag, and the layer sets that cookie again on the page it answers, so that it does not run
out. It works on either side of `with_look`, and alone.

**Never put it on an address that strangers can open:** every visitor's browser would ask, and one that the receiver
takes would record.

```rust
.layer(middleware::from_fn(theme::log_asks))
```

### What the script records, and what differs from a browser app

The rules are the ones of `aba_core::uilog` (the script runs the same cases, `tests/contract/uilog/cases.json`), the
places are found by the same tables, and what waits is kept and sent as above.

- **A page change is a page load.** Session, line number, the last route and the times live in `sessionStorage`. A new
  page writes `go`: how from the last press (`bar`, `side`: `tab`; `more`; else `link`), `back` for the browser's back
  and forward, `code` without a press. The same route again (a form that comes back, a reload) is no `go`.
- `start` comes once per tab, with the first eight digits of `git_sha` from `/api/version` when the app has it. `end`
  is written only when a tab rested 30 minutes and is used again; closing a tab writes none.
- What a page shows as it loads is a `note` (a toast, a `.notice`, an `.error-box`). There are no `wait` lines and no
  `i` (icon) field on a server page.
- A part that `aba-live.js` replaces changes by itself: it writes nothing, and a press near it ends `live`.
- Nothing inside `ui::quiet(..)` and no password field is recorded, also one that the page shows as text for a moment
  (its `autocomplete` ends in `password`; a field of an own "show password" switch needs that attribute).
- "Stop recording" ends the capture of a tab that is still open at its next line, and what waits there is dropped.
  Lines that waited for an app whose pages are all closed stay on the device: such a page carries no tag any more, so
  nothing reads them, and they are sent if recording is started again.
- **Level:** a server page does not know the person's level. It always writes `full`; the receiver takes out what the
  level of the app does not keep before it stores a line. So the promises of `nokeys` about what leaves the device hold
  only in a browser app.
- Without `fetch`, `sessionStorage` or `MutationObserver` the script does nothing. An error in it switches it off.
- The script is about 36 KB without its comment lines (about 12 KB compressed, when the server compresses), loaded
  only by a device that records.

### The settings section of a server page

`ui::ui_log_section(lang, page)`, last on the settings page. With `page` (the address has `uilog::router`) it is the
heading and the link to `/aba/log`, which has the switch. Without `page` it draws nothing unless the device records, and
then says that the switch is in another app. `ui::quiet(content)` wraps a part that the log leaves out.

## Names

A button or link can have a name of its own, which the line of a press carries: `ui=ui_name!("save-week")` on
aba-ui's `Button`, `IconButton`, `LinkButton` and `IconLinkButton`, `.ui(ui_name!("save-week"))` on the maud `Button`,
`IconButton` and `IconLinkButton`. It writes `data-ui="save-week.c9f0"` on the button or link itself and changes
neither its accessible name nor anything else on the page. aba-ui's `Row` (on its link or button) and `Sheet` (on
the `dialog`) take `ui` the same way.

- The name is a literal of `a-z`, `0-9` and `-`, 1 to 24 characters, checked while compiling (`ui_name!`). No `String`
  becomes a name, so no name can be made from data. There is no other way to write `data-ui`.
- The four hex digits after the dot are a check of the name (`Word::from_mark`). It is no secret: it tells `ui_name!`
  from an attribute somebody wrote by hand, which the log leaves out.

What nobody sees from outside, a widget of aba-ui tells the capture itself (`uilog::told`, inside the crate): a kind, the
element it happened at, never a text.

| Widget | Tells |
|---|---|
| `Spinner` | a wait of the page, while it stands in the page. The fallback of a `<Suspense>` that is never shown is none, its wait ends when the data takes its place, and each showing is a wait of its own |
| `Button`, `IconButton` | a wait of the button while `busy` |
| `ErrorBox` | an error, when it is shown |
| `Toasts::show` | an error for an error toast, else information; no place |
| `Notice` with `announce` | an error, a warning, or information (`Info` and `Ok`); again each time its flash starts again. Without `announce` nothing, also with `over` |
| `MessagePage` | a refusal for `NoAccess`, else an error |
| `OfflineNote`, also in one line and as `AppFrame offline_note` | offline, each time the line comes |

- A widget built before somebody listens is not told: `AppFrame` starts the log before its children are built.
- Without a listener a widget reads one thread-local value: no effect, no node reference, no closure, no change of
  markup.
- The gallery hears them with `uilog::probe`, behind the feature `uilog-probe`, for the page `/flows/uilog-tellers`.
  No app turns that feature on.

## The settings section

`<UiLogSection asks=true />` (aba-ui), last on the settings page, after About: its height depends on an answer of the
server, and with nothing below it nothing moves. It is headed "Usage log" and asks `GET /aba/log/state` once.

| The answer | It shows |
|---|---|
| JSON with `may: true` | what is recorded; "Start recording" or "Stop recording" (by `on`) and where it counts; today's lines, the last one's time and what waits; the link to `/aba/log`; "Send now" while lines wait |
| anything else, and the device records | that recording is on and the switch is in another app; what waits, with "Send now" |
| anything else | nothing |

**Nothing moves at the first paint of a device that records:** with `asks` the switch stands at its full height with
its numbers still empty; without it (a public address, which only takes lines) the second row of the table stands from
the start. So give `asks` wherever the address has the switch.

The status line below "Send now" says "Sent.", that there is no connection, that the server takes nothing now, or that
the switch did not switch. A device that was switched off in another app drops what waits here when the section opens.

A press on the switch is a `POST` to `/on` (without `by`: the mark is `on`) or `/off`; "Stop recording" then removes
everything the log keeps on the device at this address. Give `asks` only where every visitor is somebody the server
knows. Without it, and on a device that does not record, the section draws nothing and sends nothing.

**What waits on the device** (`aba_ui::uilog::outbox`, and the same for the script of server pages): one
`localStorage` entry per session, `aba-uilog:<session>`, one line per text line. `aba-uilog.day` is
`YYYY-MM-DD:<lines>` by the device's date (a page stops at 10,000; 10,001 says that the server answered 429 that day:
nothing is written or sent until the date changes), `aba-uilog.press` says that the server answered 409 at this
address. At most 256 KiB wait; the oldest lines of the oldest entry go first. Lines go by `fetch` with `keepalive`
(never a beacon), at most 50 lines and 16 KiB a request, one at a time: every 30 s, at once from 50 lines, and when
the page is hidden. An entry of another session whose newest line is a minute old goes first. 204 takes the sent lines
out; 403 stops sending for this page and keeps them; 409 drops everything; 429 waits for the next day; 408, 5xx and no
answer try again after 30 s, 2 min, then every 5 min and when the connection is back; anything else (404, a web page, a
redirect) stops sending for this page and keeps the lines.
