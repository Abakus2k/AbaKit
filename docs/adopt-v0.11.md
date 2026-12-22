# Moving an app onto AbaKit v0.11.0

The recipe for 0.11.0: what an app changes, what it deletes and what it calls. It continues
[adopt-v0.10.md](adopt-v0.10.md) (and through it the earlier ones) and assumes the app is on 0.10.x
already. Read the 0.11.0 entry of [CHANGELOG.md](../CHANGELOG.md) first: this release has three lists
of Breaking lines, and section 2 says what each means for an app. Every prop is in the README, the
markup in [markup-contract.md](markup-contract.md) (sections 5h and 5j to 5l), the charts in
[charts.md](charts.md), section 2. The gallery shows each new piece in its states, on the pages
under `data/` (`hold`, `timeline-problem`, `pointer-sizes`, `side-view`, `live-chart-more`,
`ground-track-areas`, `ground-track-map-marks`, `picture-strip`, `picture-full`, `kept-rows`,
`kept-days`, `markdown-tables`, `meter-texts`) and `widgets/` (`rows-tiles`, `buttons-v0110`,
`menu-v0110`, `load-failed`, `notice-big`, `look-icons`, `picture-picker`), and on the maud pages
`/maud/v0110-*`, `/maud/side-view` and `/maud/data-texts`.

Rule of the move, as before: the app keeps no widget of its own and no CSS rule for a kit class.
When the kit lacks something, the change does not build it: it follows
[kit-requests.md](kit-requests.md). A marker `KIT GAP (AbaKit v0.10.0)` or older that names one of
the pieces below is closed by this move: take the marked code out in the same change.

## 1. Dependencies and the things every app checks

| Kind | Change |
|---|---|
| Leptos client | `aba-ui = { git = "https://github.com/Abakus2k/AbaKit", tag = "v0.11.0" }` and its server crate on the same tag; then `cargo update -p aba-kit -p aba-ui -p aba-core` |
| maud server | `aba-kit = { git = "...", tag = "v0.11.0" }` (and `aba-core` on the same tag where the page names its types) |
| static app | copy `assets/aba-theme.css` (and the scripts it uses) from the tag; `aba_kit::http::check_static_copy(dir)` tests that the copies equal the tag's |
| an app with browser tests of its own | `aba-browser-tests` on the same tag, and `Session::app(dist)` in the place of `ABA_GALLERY_DIST` with `Session::new()` ([testing-an-app.md](testing-an-app.md)): the app's own service worker and manifest are then the ones that are served |

1. **No new dependency.** The lock file changes by the kit's own versions only.
2. **Classes.** Before the move, grep the app's own stylesheet for the new block classes:
   `color-key`, `disclosure-line`, `field-pair`, `icon-badge`, `key-` (a prefix), `menu-check`,
   `photos-` (a prefix), `practice`, `practice-area`, `portrait-covers`, `row-body`, `sideview`,
   `tile-more` and `track-` (a prefix); and for a rule on a bare `.huge`, `.detailed`, `.old`,
   `.now`, `.next`, `.problem`, `.solid`, `.dashed` or `.outline`, which the kit now writes beside a
   class of its own. A rule with one of those names collides with the kit: rename it, or delete it
   with the widget the kit's replaces.
3. **Two props every app that uses the widget should pass**, since nothing else fixes the fault:
   `failed` on `ScrollMore` (a failed load is asked for again without end otherwise), and `key` on a
   `DataTable` or `DayGroupList` whose rows hold a button, a field or a fold and can move.

## 2. The Breaking lines, and what an app does about each

### Does it still compile

| Change | Only when the app | The line to change |
|---|---|---|
| `Icon` +3, `StepState::Problem`, `ButtonKind::Practice`, `ButtonSize::Huge`, `MarkerKind::Moving` | has a `match` over the enum without a `_` arm | add the arms, or `_` |
| `TrackMarker`, `Picture`, `chart::LiveSpec`, `aba_core::track`'s geometry | builds one field by field | `TrackMarker::new(..)`, `Picture::new(..)`, `LiveSpec { .., ..LiveSpec::new(lang) }`; `MarkerGeom::label` is an `Option` |
| new keys in `texts::live::Live`, `texts::tools::Tools`, `texts::Widgets` | builds a table of texts itself | add the keys the CHANGELOG names |

### Does it look and read the same

| Change | What an app does |
|---|---|
| a busy `Button`, `HoldButton`, `FileButton` or `FileDrop` is `aria-disabled`, not `disabled` | a test or a style that asks `:disabled` or `.disabled` of a busy one asks `[aria-busy=true]`. For work in progress on a `FilePicker` pass `busy=`, not `disabled=`, so it keeps the focus too |
| a whole-row link or button is described by its value (`id`, `aria-describedby`) | only a test that compares the row's exact markup |
| an `external` `LinkButton` ends its name with "(opens in a new tab)" | a test that finds the link by its exact name; delete a hint of the app's own |
| maud: a disabled `Button::href(..)` is a `span`, no link | a test or a style that looks for `a.btn` |
| a link button with a face of its own is running text | a face of a picture and a text brings its own flex row |
| maud: `ProgressBar` without `.text(..)` shows its percentage, `Meter` its number | `.hide_value()` where the page wants none; `.lang(lang)` on a page that is not German |
| a `Meter` without a value text writes at most two decimals, in the language's form | nothing, or `.text(..)` / `value_text` for other words |
| maud: a `Table` without rows says "Nothing to show" | drop the page's own "nothing here" line, or write it as `.empty("No entries yet.")`; `.lang(lang)` on a page that is not German |
| maud: an empty `PictureStrip` says "No pictures" | drop the page's own line |
| `EventTimeline announce` has two status regions, `ChartZoomBar` has one, a cursor's read-out can end with a close button | a test that expects exactly one `[role=status]`: the timeline's first is the step, its second the problems |

### Does it behave the same

| Change | What an app does |
|---|---|
| a `LiveChart` series that ended has no value at the right edge | nothing where that is right. A series whose points lie farther apart than `gap` (2 s) loses its value between them: raise `gap`. **A chart with a `gap` that joins everything (`f64::MAX`) never counts a series as ended**: give it a finite `gap`, or `.end_label(false)` on the series that is over |
| a zoom starts from the charts' windows and keeps the newest second | nothing |
| a zoomed or moved `GroundTrack` shows an arrow toward what left the picture | nothing |
| a `HoldButton` whose `label` changes ends the hold | **a label that carries a live value (a countdown, a height) can no longer be held to the end**: the label stays fixed, the live text goes into `holding_label` |
| a `MenuItem`'s callback runs a moment after the click | an item that writes the clipboard, shares, opens a file chooser or a new window says `.at_once()`, and then neither navigates nor opens a sheet. All others may do both now |
| a click outside an open `ActionMenu` arrives a moment later, on the same element | a test that presses beside an open menu waits for the result |
| the full screen of a `PictureViewer` follows the picture, not the place, when the list changes; swipes of 70 px at any speed | nothing |
| a page scrolled behind a `Sheet`, an `EditorFrame` or a menu stays where it is | delete code that put the scroll position back |

## 3. Commands that matter

| Instead of | Call (Leptos / maud) |
|---|---|
| a held button that cannot say when it was begun or let go | `<HoldButton label on_start on_release on_hold hold_ms=600 />`. After every `on_start` comes exactly one `on_hold` or one `on_release(Duration)`, so a server that measures the hold too refuses an action without a start |
| a key handler beside the button | `hold_key="KeyE"` (`KeyboardEvent.code`; `hold_key_label` where the derived name is wrong). Show a line when `use_keys_reach()` is false, and offer a setting that leaves `hold_key` empty: a key alone can be pressed by speech input or by accident (WCAG 2.1.4) |
| a hold that a glove or a wet finger breaks off | `gap_ms=200` |
| a hand-built large button | `size=ButtonSize::Huge` / `.huge()`: it is as wide as its container, so size that. A `detail` line names the effect |
| an own look for a dry run | `kind=ButtonKind::Practice` / `.practice()` on its buttons and the class `practice-area` on the bar or panel around them. **The class belongs on the area, not on the button**, and the app's own words say "Practice" too |
| a "Problem:" text before a done step | `TimelineStep::new("Pump jammed").done(t).problem()`. An open step before it is not skipped by it: the app marks that with `.skipped()` |
| a banner in large type | `<Notice kind=NoticeKind::Error size=NoticeSize::Big title text announce />` / `Notice::new(kind, text).size(NoticeSize::Big)`. Take kind `Error` for what must be heard at once (`role=alert`) |
| an "is the focus in a field" check before a shortcut | nothing: `KeyboardShortcuts` has the rule, and works on a checkbox, a radio and a slider now |

A `HoldButton` protects from a stray touch only: the server still checks the command.

## 4. Drawings of live values

| Instead of | Call (Leptos / maud) |
|---|---|
| a side view on a canvas or a hand-written SVG | `<SideView label outlines marks />` with `Outline::outside(points)`, `::inside`, `::highlighted` (`(along, across)` in metres from the tip) and `AxisMark::new(at, label, AxisMarkKind::Circle)` / `SideView::new(lang, label).outline(..).mark(..)` |
| a dimmed or dashed area on a plan | `areas` on `GroundTrack`: `TrackArea::new(AreaShape::Ellipse { east, north, half_a, half_b, direction }, "Likely").stroke(AreaStroke::Dashed)` / `.area(..)`. Six at most, each with a stroke of its own: the plot names none, the key does |
| a cloud of possible points | `dots=points` / `.dots(points)`: 300 at most, one path |
| a marker for something that moves | `TrackMarker::new(MarkerKind::Moving, east, north, "Boat").course(135.0).old(late).outside_fit()` |
| an arrow in the largest type | `<BearingPointer size=ReadoutSize::Big />`, or `Fill` in a box |
| an axis that runs below zero for a value that cannot | `floor=0.0` on `LiveChart` |
| "keep me at the newest" while zoomed | `<ChartZoomBar cursor follow=true />` |
| `aba_core::chart::Dash` imported beside aba-ui | `aba_ui::Dash` |
| a legend beside a drawing of the app's | `<ColorKey label entries />` with `KeyEntry::new("Done", KeyColor::Series(Slot::nth(0))).dashed()` / `ColorKey::new([..])` |

Traps:

- **A filling pointer needs a box with a height** (`BearingPointer` with `ReadoutSize::Fill`, as the
  `Readout`): without one it is 16 rem high and its sizes follow the width.
- **A `SideView` takes the height of a box that has one**, also without `standing`; standing in a box
  without a height it is 480 px high. From about 17 names at 240 px of height its labels are
  squeezed together.
- Pausing a chart switches "stay at the newest" off for its cursor.
- `GroundTrack` draws new points at most five times a second: a test that adds one waits for it.

## 5. Pictures

| Instead of | Call (Leptos / maud) |
|---|---|
| a row of pictures that snaps, with dots and arrows | `<PictureViewer label pictures strip=true index save=true max_zoom=4.0 />`, each picture `Picture::new(small, alt).full(large).size(width, height).file_name("picture-3.webp")`: the size keeps the row from jumping while a picture loads |
| a lightbox the app opens itself | `<FullScreenPictures open label pictures index save=true footer />` with `footer: Callback<usize, AnyView>` for what stands under the picture (its data, keep and discard). Removing the shown one moves to its neighbour, so no frozen copy of the list is needed |
| a preview that cuts an upright picture | `<ImagePicker bind fit=PreviewFit::Contain aspect="2 / 3" />` |
| a rule for upright covers | `<CoverTiles shape=CoverShape::Portrait>` / `cover_tiles_shaped(CoverShape::Portrait, Some(label), tiles)` |

The `footer` is built anew for each picture: what was typed in it is the app's to keep, by picture.

## 6. Buttons, menus, lists and tables

| Instead of | Call (Leptos / maud) |
|---|---|
| a count laid over an icon button | `<IconButton icon label badge=count />` / `.badge(lang, n)`: nothing at 0, "99+" above 99, and the exact number is in the name; `badge_label="{n} pictures to come"` for other words |
| a second sentence in the button's name | `description` / `.description(text)` |
| `a.btn` written by hand for a label with markup | `<LinkButton href label="Centre of mass l SP">"l"<sub>"SP"</sub></LinkButton>` / `Button::new(name).href(..).label_markup(..)` |
| a menu entry that navigates in a callback; a menu of choices | `MenuItem::link("All recipes", "/recipes")`; `.checked(on)` |
| a list end that spins for ever when the server is away | `<ScrollMore .. failed=load_failed />`, set by the app when a load fails and cleared when the next one starts |
| a hand-written row link with bars in it | `<Row title meta link body=move \|\| view! { <ProgressBar .. /> } />` / `Row::new(..).link(..).body(..)`. Nothing to click goes into the body |
| a `details` with a line of its own under the title | `<Disclosure title summary_line />` / `.line(..)` |
| a tile of figures that is a button | `<Stat label value on_click />` or `href` / `Stat::new(..).href(..)` |
| linked cards | `<Tiles>` with `<Tile name href heading=3 badges>` and children / `Tile::link(name, href).heading(3).body(..)` |
| a two-column grid for a pair of fields | `<FieldPair>` / `field_pair(a, b)` |
| a table whose rows lose their focus or their typed text when it sorts or a value changes | `<DataTable .. key=Callback::new(\|r: Row\| r.id.to_string()) />`, the same on `DayGroupList` |
| Markdown tables read by their first column | `row_headers=true` / `.row_headers()` |
| two Markdown blocks with headings or footnotes on one page | `id_prefix="note-1"` / `.id_prefix("note-1")`, another one for each block |
| a bar whose label has an index | `label_view` / `.label_markup(..)`; `label` stays the name |

**A live table with an open menu, an armed confirm or a held button in its rows needs `version`
beside `key`** (`Callback<R, String>`: what of the row is shown, as text). Without it a change in
any row draws the cells of every row again, and the menu closes.

## 7. Check before the promote

Same as the earlier moves: the app's own tests, its browser tests, the pages with a new piece at 320,
390 and 1280 px in both colour schemes, once with the keyboard only and once with a touch emulation.
Besides:

- each held button once by finger, by mouse and by its key: let go early, scroll during it, press
  Escape; and the server's log shows a start for every action;
- each `ScrollMore` once with the server stopped;
- each table that changes while it is open: the focus on a button of a row, then a change;
- a sheet or a menu opened on a scrolled page and closed again: the page stays;
- a full screen of pictures on a real phone: pinch, swipe down, and the phone's back.
