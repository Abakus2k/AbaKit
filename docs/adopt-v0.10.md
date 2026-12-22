# Moving an app onto AbaKit v0.10.0

The recipe for the 0.10.0 widgets: what an app deletes and what it calls. It continues
[adopt-v0.9.md](adopt-v0.9.md) (and through it the earlier ones) and assumes the app is on 0.9.x
already. Read the 0.10.0 entry of [CHANGELOG.md](../CHANGELOG.md) first. Every prop is in the
README ("Live values, lamps, timelines, held buttons and pictures" and "Tools around live values"),
the markup in [markup-contract.md](markup-contract.md), sections 5h and 5i, the charts in
[charts.md](charts.md), section 2. The gallery shows each piece in its states: the pages under
`data/` (`readout`, `gauge`, `status-lights`, `timeline`, `press`, `pictures`, `live-chart`, `ground-track`,
`bearing`, `track-map`, `chart-cursor`, `scrubber`, `log-tail`, `check-list`, `qr-code`, `device`,
`sound`, `screen`, `legible`), `flows/app-frame-strip`, and the maud pages `/maud/live` and
`/maud/tools`.

Rule of the move, as before: the app keeps no widget of its own and no CSS rule for a kit class.
When the kit lacks something, the change does not build it: it follows
[kit-requests.md](kit-requests.md). A marker `KIT GAP (AbaKit v0.9.0)` or older that names one of
the pieces below is closed by this move: take the marked code out in the same change.

## 1. Dependencies and the things every app checks

| Kind | Change |
|---|---|
| Leptos client | `aba-ui = { git = "https://github.com/Abakus2k/AbaKit", tag = "v0.10.0" }` and its server crate on the same tag; then `cargo update -p aba-kit -p aba-ui -p aba-core` |
| maud server | `aba-kit = { git = "...", tag = "v0.10.0" }` (and `aba-core` on the same tag where the page names its types) |
| static app | copy `assets/aba-theme.css` (and the scripts it uses) from the tag; `aba_kit::http::check_static_copy(dir)` tests that the copies equal the tag's |

1. **Nothing changes by itself.** No markup of an earlier widget changed. An app that takes none of
   the new pieces changes its two pins and is done.
2. **Matches and literals.** `Icon` has five more variants (`Copy`, `Maximize`, `Minimize`, `SkipBack`,
   `WarningOctagon`) and `aba_core::Texts` two more fields (`live`, `tools`): only a `match` over
   every icon without a `_` arm, or a `Texts` built by hand, needs a line.
3. **One new dependency**, `qrcode` without its default features (pure Rust, no dependency of its
   own), through aba-core's feature `qr`, which aba-ui and aba-kit turn on.
4. **Classes.** Before the move, grep the app's own stylesheet for the new block classes: `access`,
   `awake`, `chart-zoom`, `checks`, `check-item`, `gauge`, `hold`, `lamp`, `lamps`, `legible`,
   `live-` (a prefix), `log`, `long-press`, `photos`, `photo-strip`, `pointer`, `qr`, `readout`,
   `readouts`, `scrub`, `shell-body`, `shell-strip`, `sound`, `strip`, `timeline` and `track`. A rule
   with one of those names collides with the kit: rename it, or delete it with the widget the kit's
   replaces.
5. **Permissions.** An app (or its proxy) that sends a `Permissions-Policy` allows `geolocation`,
   `accelerometer`, `gyroscope`, `magnetometer`, `screen-wake-lock` and `fullscreen` for itself where
   it uses them. The kit's own headers send none. All of them, and the clipboard, need a secure
   address (https, or localhost).

## 2. Values that change while they are shown

| Instead of | Call (Leptos / maud) |
|---|---|
| a big number whose digits jump, with a unit and a colour for "bad" | `<Readout label value unit widest state />` in `<Readouts>` / `Readout::new(lang, label, value)`, `readouts([..])`. `widest` is the longest value there can be: its room is kept. The state is the app's to decide (`LiveState::Stale` when the last message is too old) |
| a wall display's one number | `size=ReadoutSize::Fill` in a box with a height |
| a row of small figures fixed over every page | `<AppFrame strip=..>` with a `<StatusStrip>` of `ReadoutSize::Compact` values / `StatusStrip::new(label, values).end(control).sticky()` first in the page. The focus, sticky bars and toasts stay clear of the frame's strip; an element the app makes sticky takes `top: var(--strip-h, 0px)`. A maud page with a sticky bar beside its strip sets `--strip-h` on `:root` |
| a bar or a dial with coloured parts | `<Gauge label value min max zones shape />` / `Gauge::new(lang, label, value, min, max)` |
| coloured dots for on, off and trouble | `<StatusLight label state changed_at />`, in a panel `<Annunciator label>` / `StatusLight::new(..)`, `Annunciator::new(..)` |
| a chart library, or a canvas drawn again for each point | `<LiveChart title series window marks limits />` with `LiveSeries::new(label, points)` / `LiveChart::new(title, &spec, &lines)`. The points are one signal of `(seconds, value)`; push as often as they come, it draws at most five times a second |
| a readout under the pointer that several charts share, and zoom buttons | `ChartCursor::new()` handed to each `LiveChart` and to `<ChartZoomBar cursor />`. It follows what the charts hold: old points may be dropped in front, and a new run may begin at 0 |
| a list of expected steps with their times | `<EventTimeline label steps now />` / `EventTimeline::new(lang, label, steps)` |
| a time slider with marks | `<Scrubber label bind to marks range />` |

## 3. Places and directions

| Instead of | Call (Leptos / maud) |
|---|---|
| a path drawn on a canvas in metres | `<GroundTrack label track markers doubt rings />` / `GroundTrack::new(lang, label, &track)` |
| a map library | `map=TileLayer::new("/tiles/{z}/{x}/{y}.png", origin, credit)` on `GroundTrack`: raster tiles of the app's own server (the CSP allows no other), the credit always shown; `GeoPoint::metres_from(origin)` turns a position into the track's metres |
| an arrow turned by a style | `<BearingPointer label bearing heading distance />` / `BearingPointer::new(lang, label, bearing)` |
| `navigator.geolocation` and `deviceorientation` through hand-written bindings | `use_device_position()`, `use_device_heading()`; `<AccessButton label access=place.access />` asks and says what became of it. `access.on` says whether it listens: a position that is lost for the moment is `Unavailable` and still on |

## 4. Presses, sound and the screen

| Instead of | Call (Leptos) |
|---|---|
| a "press and hold" button of the app's | `<HoldButton label on_hold hold_ms confirm />`. It protects from a stray touch only: the server still checks the command |
| timers and `contextmenu` handlers for a long press | `on_long_press` on `Button` and `IconButton`, with `use_menu` (`menu.open()`) or a `Sheet`; say what opens with `haspopup`. A disabled or busy button runs nothing |
| `<audio>` elements for beeps, speech through hand-written bindings | `SoundCues::new()` once, `.play(Tone::new(880.0, 200.0).times(2))`, `.say("..")`; `<SoundControls cues />` is the switch, the volume and the press the browser asks for |
| a wake lock through hand-written bindings | `<KeepAwake />` in the view that needs it, or `<KeepAwake bind=awake />` as a switch |
| `requestFullscreen` in a script | `<FullScreenButton />` for the page, `target="id"` for one element. That element takes the page's ground and some room at the edge unless it has its own; sheets and toasts show over the whole page only |

## 5. Pictures, logs, check lists, codes

| Instead of | Call (Leptos / maud) |
|---|---|
| a carousel and a lightbox | `<PictureViewer label pictures index />` / `PictureStrip::new(lang, label, pictures)` (a row that snaps, each picture a link) |
| a `<pre>` that is scrolled to its end by a script | `LogBuffer::new(500)` with `.push(line)`, `<LogTail label log />` / `LogTail::new(lang, label, lines)` |
| a list of checkboxes with a time for each and a reset | `<CheckList label items bind />` / `CheckList::new(lang, label).item(..).action(href)` |
| a QR code picture from a service or a script | `<QrCode label text />` / `QrCode::new(lang, label, text)` |
| clipboard code | `copy_text(text)` |
| thicker lines and larger type for bright sun | `<LegibilitySwitch />` with `provide_legibility()`, or the class `legible` on a part of the page ([themes.md](themes.md), section 7) |

## 6. Check before the promote

Same as the earlier moves: the app's own tests, its browser tests, the pages with a new piece at 320,
390 and 1280 px in both colour schemes, once with the keyboard only and once with a touch emulation.
Besides: a page with live values for a minute while they change (nothing beside them moves), with
reduced motion, and with the source switched off (the values say that they are stale). Position,
heading, sound, the wake lock and the full screen are tried once on the real device: a headless
browser has none of them.
