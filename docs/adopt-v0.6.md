# Moving an app onto AbaKit v0.6.0

The recipe for the 0.6.0 widgets, per widget: what an app deletes and what it calls. It
continues [adopt-v0.4.md](adopt-v0.4.md) (the move onto the kit, rules and checks of section 4
and 6 there, the pins of an app that is still on 0.4 or 0.5) and assumes the app is on 0.5.x
already. Read the 0.6.0 entry of [CHANGELOG.md](../CHANGELOG.md) first (every **Breaking:** line),
then [charts.md](charts.md) for the chart and data markup and [markup-contract.md](markup-contract.md)
for the rest. The gallery shows every new widget in every state (`/charts`, `/data`,
`/widgets/files`, and the maud pages `/maud/charts-line`, `charts-bars`, `charts-small`,
`data-stats`, `data-values`, `data-controls`, `data-tables`, `data-days`; every state has an
address `#state-<name>`).

Rule of the move, as before: the app keeps no widget of its own and no CSS rule for a kit class.
When the kit lacks something, the change writes the gap into its report and keeps the old piece
for that one item, marked with a comment that names the gap.

## 1. Dependencies and the three things every app does

| Kind | Change |
|---|---|
| Leptos client | `aba-ui = { git = "https://github.com/Abakus2k/AbaKit", tag = "v0.6.0" }` and its server crate on the same tag; then `cargo update -p aba-kit -p aba-ui -p aba-core` |
| maud server | `aba-kit = { git = "...", tag = "v0.6.0" }`; a page that builds a chart spec (`LineSpec`, `BarSpec`, `Series`, `Slot`, `Unit`, `XAxis`) also names `aba-core = { git = "...", tag = "v0.6.0" }`, because `aba_kit::ui` re-exports `Day` but not the specs |
| static app | copy `assets/aba-theme.css`, `assets/aba-boot.js` and, for a page with a chart, `assets/aba-chart.js` from the tag; `aba_kit::http::check_static_copy(dir)` is the one-line test that the copies equal the tag's (`STATIC_APP_FILES`) |

1. **The exhaustive `match` over `Icon`** (and any type that names `[Icon; 60]`) gets the ten new
   variants: Trophy, Flame, VolumeOff, SkipForward, Timer, Lock, Download, Scale, Gear, Gem.
   An app's own icon for one of these (a drawing in its code) is deleted for the kit's.
2. **`ok` and `info` look different.** The kit's `ok` badge and notice and the `info` badge are
   drawn with `--ok`, `--ok-bg`, `--ok-text`, `--info`, `--info-bg`, `--info-text` now. Delete the
   app's rules that recoloured them (a green badge of its own, an override of `.badge.ok`) and
   look at every page that shows one in every palette (an `ok` badge in Ember is no longer
   orange). `FOR_THE_APP` is empty: an app's test that listed it needs no entry.
3. **A maud app with no WebAssembly takes the strict CSP**: replace
   `security_headers` by `security_headers_strict` (`CONTENT_SECURITY_POLICY_STRICT`, the
   standard policy without `'wasm-unsafe-eval'`); the app's route test checks the header equals
   the constant, not a copy of it. A Leptos client keeps `security_headers`.

## 2. Charts

Both twins draw the same SVG from `aba_core::chart`, so an app deletes its own chart code (axis
maths, tick picking, path building, tooltip script, legend, colour list) completely.

| Instead of | Call (maud / Leptos) |
|---|---|
| a line or area chart with its own scales | `LineChart::new(title, &spec)` / `<LineChart title spec=Signal<LineSpec> />` |
| bars (a grouped column chart, a ranked list with a marker) | `BarChart` with `BarLayout::Grouped` or `BarLayout::Ranked` |
| a tiny trend inside a tile or a row | `sparkline(&values)` / `<Sparkline values />` |
| two values per row on one scale (before and after, plan and result) | `DotPair` |
| one 100 % bar with a legend | `ShareBar` with `Part::new(label, value, Slot(n))` |
| a coloured grid of tiles | `HeatTiles` with `Heat::Signed` or `Heat::Level` |

What an app passes:

- `LineSpec::new(lang, XAxis::Labels(..) | XAxis::Days(..), series)`, with `Series::new(key,
  name, Slot(1..=8), values)` (`Slot(0)` is the neutral context line; more than 8 series are
  context lines too, named in the read-out), `.unit(Unit::new(|v, digits| ..))` (use
  `aba_core::format` so the chart and the page write numbers the same way), `.digits(n)`, `.area(true)`,
  `.gaps(Gaps::Span | Gaps::Break)`, `Series::dash(Dash::Solid | Dashed | Dotted)` (a solid current line against a dashed
  older one, a dotted reference). Values are `Option<f64>`; not finite counts as missing.
  `chart::moving_average(values, n)` makes the average line.
- Leave out every colour: a slot is a class (`s-N`) that the palette colours, and the series
  colours pass the contrast and colour-vision gates in every palette. An app never writes a hex
  value for a chart and never a `style` attribute.
- The Values table (a disclosure under the figure, with every number) is on by default; it is
  the text alternative. `values_table(false)` leaves it out only where the page shows the same
  numbers beside the chart.
- **The chart script route.** A maud page with a chart loads the script with
  `<script src="/aba/aba-chart.js" defer></script>` in its head (`aba_kit::theme::CHART_PATH`;
  `theme::router()` serves it with the other two `/aba/` files, a static app copies the file).
  Without it the chart still works: legend toggles, the crosshair and the band's title. With it
  there is the styled read-out, tap and drag, and the keys. The Leptos twin does all of that in
  Rust and loads nothing. The script does nothing on a page without a chart, so a shared layout
  may load it everywhere.
- **The strict CSP constant.** The script is plain JavaScript from the app's own origin, and sets
  positions through CSSOM custom properties, so the strict policy (`script-src 'self'`, no
  `'wasm-unsafe-eval'`) holds with charts on the page. Check a page with the browser tests'
  `assert_clean` (zero CSP violations).
- Test: the chart's numbers come from the app's own data, so the app's route test asserts the
  figures that it shows (a value in the Values table), not the SVG paths.

## 3. Data widgets

| Instead of | Call |
|---|---|
| a row of KPI tiles with a label, a number and a change | `Stats::new([Stat::new(label, value).delta(..).spark(..)])` / `<Stats>` with `<Stat>` |
| the arrow and the sign of a change | `delta(lang, DeltaValue::Pct(2.1), Better::Higher)` / `<Delta value=DeltaValue::Pct(2.1) better digits />` (`Better::Lower` for a cost) |
| formatting cents, percentages, durations by hand | `aba_core::format` (`money`, `parse_money`, `number`, `signed`, `percent`, `duration`, `clock`); `MoneyText` for a money cell |
| a row of filters above a list | `FilterBar::new(lang).item(..)`, `.sticky(true)` |
| previous and next month links | `MonthStepper`, with `Month::new(year, month)` and `.min`, `.max` |
| a row of 30, 90, 365-day links | `range_presets(..)` / `<RangePresets>` (links, so the range is in the address) |
| rows grouped under a date heading | `DayGroups::new(lang).day(day, rows)` (maud) / `<DayGroupList groups row />` |
| a compact page for a data-heavy app | `Shell::density(Density::Compact)` (then `.menu(..)` and the page methods) / `<AppFrame density=..>` |

Money is an `i64` count of cents plus a currency (`Money { cents, currency }`), never a float:
`parse_money` reads what a person types (German or English separators) and refuses overflow and
a part of a cent. Delete the app's own number formatting and its own minus sign (the kit writes
U+2212 and an en dash for a value that is not finite).

## 4. Tables

| Instead of | Call |
|---|---|
| a sort script on a server page | `Table::sort_column(title, href, Option<Sort>)` and `numeric_sort_column`: the header is a link and the server sorts; delete the app's own sort script and the rules for its sort links |
| a row with an empty cell under a spanning one | `Table::row_cells([Cell::new(..).span(n)])`; Leptos `Column::span_when(columns, when)` |
| a first column that names the row | `Table::row_header(title)` / `Column::row_header()` (`th[scope=row]`) |
| green and red numbers | `Cell::new(..).tone(CellTone::Up)` (`Down`, `Flat`) / `Column::signed(tone_fn)` (`td.up`, `td.down`, `td.flat` on `--ok`, `--danger`, `--muted`) |
| a caption only a screen reader reads | `Table::hidden_caption()` (no padded band) |

A table's caption now stays within the frame's width and in view while the table scrolls; delete
any rule of the app that did that.

## 5. Files

| Instead of | Call |
|---|---|
| a file input and a `FileReader` for a second import | `<FileButton label accept on_file />` (the same control `DataSection`'s import uses now) |
| a drop zone that reads files | `<FileDrop accept multiple max_bytes on_files busy />`: `Vec<PickedFile { name, mime, bytes }>`; it reads bytes, not text, so a file in a legacy code page arrives intact, and it names every refused file while the rest go through |
| a hand-made download of bytes (`Blob`, an anchor) | `download_bytes(file_name, mime, &bytes)`; `try_download_bytes` returns whether it could |

## 6. Navigation

A maud app replaces `Shell { nav, .. }` by `Shell::menu(&[NavItem])`, with
`NavItem::new(href, label)` and the const builders `.heading(text)`, `.separator()`,
`.in_more()`, `.current_under(path)` and `.current_when(fn(&str) -> bool)` (a tab that stays
current for a sub-page or a query string). A Leptos app sets the same on `NavLink` (`in_more`,
`current_under`, `current_when`). The side navigation (from 900 px) lists every entry; the
phone's tab bar shows the entries that fit and a More tab for the rest, so an app with seven
views needs no custom menu. `Page` takes `wide` for a tool page. An `AppFrame` without a `title`
names the document after the current entry; an explicit title still wins, and an app that set a
title only to get a name there drops it.

## 7. Checks before the push

The app's own tests and CI, and in a kit checkout the browser tests (`v060_*.rs`) show the new
widgets under the production CSP. In the app: no `style=` attribute, no inline script, a route test
for the CSP header, the app's no-own-widget check (the one that fails when the app defines a
widget or a rule of its own for a kit class) green, a headless screenshot at 390 and 1280 px of
every page that has a chart or a table, and the kit's `ok` and `info` blocks looked at in every
palette.
