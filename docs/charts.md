# Charts and data widgets (0.6.0, tips and lead colours 0.8.0)

The chart family (LineChart, BarChart, Sparkline, DotPair, ShareBar, HeatTiles) and the data
widgets (Stat, Delta, MoneyText, FilterBar, MonthStepper, RangePresets, DayGroups, the compact
density). This document is their markup contract, the names of their colour tokens and the
recipe: which files each part owns and which functions it calls. Rules for every widget are in
docs/conventions.md; how a fixture is compared is in docs/markup-contract.md.

## 1. One geometry, two twins

`aba_core::chart` computes every number a chart draws; the maud twin (`aba_kit::ui`, files
`src/ui/chart.rs`) and the Leptos twin (`aba_ui`, files `crates/aba-ui/src/chart/`) only turn
the result into markup. So both write the same SVG, byte for byte, and one fixture in
`tests/contract/charts/` checks both.

| Function | In | Out |
|---|---|---|
| `chart::line(&LineSpec)` | x axis (`XAxis::Labels` or `XAxis::Days`), series, `Unit`, `Size`, digits, area, gaps, zero | `LineGeom`: `y_ticks`, `x_ticks`, `series` (path `d`, `area`), `ends` and `ends_width`, `slots` (one per x: band, crosshair x, read-out rows high to low, `<title>` text), `summary` |
| `chart::bars(&BarSpec)` | `BarLayout::Grouped { categories, series }` or `BarLayout::Ranked { rows }` | `BarGeom`: `ticks` (gridlines and labels), `zero`, `bars` (path `d`, `marker` and `marker_span`, title), `bands` (a group's `rect.chart-band`, a ranked row's top and bottom), `categories`, `summary` |
| `chart::spark(values, w, h)` | values | `SparkGeom`: `d`, `last`, `view_box` |
| `chart::dot_pair(rows, domain, &unit, digits)`, `chart::dot_pair_by(.., better)` | `(a, b)` per row, and which way is better (`Better::Higher` by default, or `Lower`) | `DotPairGeom`: ticks (texts by the unit), zero, per row the dots in percent, their value texts, `lead` (`Lead::First`, `Second`, `Even`; `None` where a value is missing) and `delta_text` (the distance between the two values, never negative, written by the unit with the row's digits; "" where a value is missing). Two values that are the same at the row's digits are `Even` |
| `chart::share(parts)` | parts | `ShareSeg` per part above zero, in percent |
| `chart::heat_step(v, max_abs)`, `chart::heat_level(v, max)` | value | -3..=3, 0..=4 |
| `chart::coord(v)` | a number | the one way a coordinate is written: a tenth at most, never `-0` |
| `chart::moving_average(values, n)` | values | the average line's values |
| `chart::{day_label, day_label_long, date_tick_label}` | `Lang`, `Day` | "16 Dec", "16 Dec 2026"; "16. Dez.", "16. Dez. 2026" |

Every number in the markup is written with `coord()` (`LineGeom::view_box()`,
`BarGeom::view_box()` and `SparkGeom::view_box` already are); every text a chart writes itself
comes from `aba_core::texts(lang).charts` (the summary, "No values yet.", "Values", the month
names). A value that is not finite counts as missing everywhere.

The plot of a line or bar chart is one SVG with `viewBox="0 0 1000 H"` that stretches to its
box (`preserveAspectRatio="none"`, every stroke `vector-effect: non-scaling-stroke` in the CSS):
x is in view-box units (0 to 1000), y in px. Its axis labels sit in SVGs that keep their size,
placed in percent (`XTick::pct`). A hover marker is a zero-length `line` with a round cap, so it
stays round however the plot stretches. A bar's rounded end is 4 view-box units in both
directions: 4 px high, but only 4 thousandths of the plot's width wide, so on a narrow plot
(a phone) the corner is nearly square and only on a plot about 1000 px wide is it round.

## 2. Markup

`{{id}}` is the chart's id (the maud twin's `.id(..)`, else `uid("chart")`); `H` the plot height,
`X`, `Y` coordinates from the geometry, `TEXT` a text from it. No `style` attribute anywhere; a
script positions only through CSS custom properties (section 4).

### LineChart

```html
<figure class="chart chart-line" id="{{id}}" tabindex="0" aria-labelledby="{{id}}-title">
  <figcaption class="chart-title" id="{{id}}-title">TITLE</figcaption>
  <p class="sr-only" id="{{id}}-sum">SUMMARY</p>
  <!-- two series or more: the legend, one checkbox per series -->
  <fieldset class="chart-legend">
    <legend class="sr-only">Shown lines</legend>
    <label class="chart-key s-1" data-s="0">
      <input type="checkbox" class="chart-toggle" checked>
      <svg class="chart-swatch dash-dashed" viewBox="0 0 16 8" aria-hidden="true" focusable="false"><line x1="0" y1="4" x2="16" y2="4"></line></svg>
      <span class="chart-key-name">LABEL</span>
      <span class="chart-key-value">LAST</span>   <!-- only when the chart has end labels -->
    </label>
  </fieldset>
  <div class="chart-grid">
    <svg class="chart-y" width="52" height="H" aria-hidden="true">
      <text x="46" y="Y" dy="0.32em" text-anchor="end">TICK</text>
    </svg>
    <div class="chart-plot">
      <svg class="chart-lines" viewBox="0 0 1000 H" preserveAspectRatio="none" width="100%" height="H" role="img" aria-labelledby="{{id}}-title {{id}}-sum">
        <line class="chart-gridline" x1="0" x2="1000" y1="Y" y2="Y"></line>          <!-- + chart-zero on the zero tick -->
        <g class="chart-series s-1 dash-dashed" data-s="0">
          <path class="chart-area" d="AREA"></path>                                     <!-- only with area -->
          <path class="chart-path" d="D"></path>
        </g>
        <g class="chart-hit" data-i="0">
          <rect class="chart-band" x="X0" y="0" width="X1-X0" height="H"><title>TITLE TEXT</title></rect>
          <line class="chart-cross" x1="X" x2="X" y1="0" y2="H"></line>
          <line class="chart-dot s-1" data-s="0" x1="X" x2="X" y1="Y" y2="Y"></line>  <!-- one per read-out row -->
        </g>
      </svg>
      <div class="chart-tip" aria-hidden="true" hidden></div>
    </div>
    <svg class="chart-ends" width="ENDS_WIDTH" height="H" aria-hidden="true">       <!-- only with end labels -->
      <text class="chart-end s-1" data-s="0" x="6" y="Y" dy="0.32em">TEXT</text>
    </svg>
    <svg class="chart-x" width="100%" height="18" aria-hidden="true">
      <text class="chart-minor" x="PCT%" y="13" text-anchor="start|middle|end">TEXT</text>  <!-- chart-minor only where XTick::phone -->
    </svg>
  </div>
  <div class="chart-live sr-only" role="status" aria-live="polite"></div>
  <template data-i="0">
    <p class="chart-tip-head">LONG X LABEL</p>
    <ul class="chart-tip-rows">
      <li class="chart-tip-row s-1" data-s="0"><svg class="chart-swatch ..."></svg><span class="chart-tip-name">LABEL</span><span class="chart-tip-value">TEXT</span></li>
    </ul>
  </template>
  <details class="disclosure chart-values"><summary>Values</summary><div class="disclosure-body">TABLE</div></details>
</figure>
```

- `data-s` is the series' index in the spec (0-based), `s-N` its colour slot (`Slot::class()`),
  `data-i` the x's index. Order: series in spec order, hit groups and templates in x order, rows
  as `HoverSlot::rows` (highest first).
- The legend appears for two series or more. End labels (`LineGeom::ends`) appear for at most
  four series; below 600 px `.chart-ends` hides and `.chart-key-value` shows (the CSS).
- The Values table is the kit `Table` with `.hidden_caption()` (caption: the title), first
  column the x (`texts.charts.when` on a time axis, else the app's word), one numeric column per
  series, a missing value as `–`.
- An empty chart (`LineGeom::empty`) is the figure with its caption and
  `<p class="chart-empty">SUMMARY</p>` instead of the legend, grid, templates and table.

### BarChart

Ranked (horizontal bars from the zero line, one row of 20 px each):

```html
<figure class="chart chart-bars ranked" id="{{id}}" aria-labelledby="{{id}}-title">
  <figcaption class="chart-title" id="{{id}}-title">TITLE</figcaption>
  <p class="sr-only" id="{{id}}-sum">SUMMARY</p>
  <div class="chart-board">
    <ol class="chart-names">
      <li class="chart-name" data-i="0"><span class="chart-name-text">LABEL</span><span class="chart-name-value">TEXT</span></li>
    </ol>
    <div class="chart-plot">
      <svg class="chart-bars-plot" viewBox="0 0 1000 H" preserveAspectRatio="none" width="100%" height="H" role="img" aria-labelledby="{{id}}-title {{id}}-sum">
        <line class="chart-gridline" x1="X" x2="X" y1="0" y2="H"></line>      <!-- + chart-zero -->
        <g class="chart-series s-1" data-s="0" data-i="0">
          <path class="chart-bar" d="D"><title>TITLE TEXT</title></path>
          <line class="chart-marker" x1="M" x2="M" y1="Y1" y2="Y2"></line>  <!-- only with a marker: BarItem::marker_span -->
        </g>
      </svg>
      <svg class="chart-x" width="100%" height="18" aria-hidden="true"><text x="PCT%" y="13" text-anchor="...">TICK</text></svg>
    </div>
  </div>
  <details class="disclosure chart-values">...</details>
</figure>
```

Grouped (vertical bars, a group per category): the figure has class `chart chart-bars grouped`, a
static legend for two series or more (`<ul class="chart-legend"><li class="chart-key s-1"
data-s="0">SWATCH<span class="chart-key-name">LABEL</span></li></ul>`), then `.chart-grid` with
`.chart-y`, `.chart-plot` holding `svg.chart-bars-plot` with the gridlines and one
`<g class="chart-hit" data-i="I">` per category (`rect.chart-band` from `BarGeom::bands`, `x` its
start, `width` its size, `y="0"`, `height="H"`, with the `<title>`, then
`path.chart-bar.s-N[data-s]` per series), and `.chart-x` with the category labels
(`chart-minor` where `CategoryLabel::phone`). A bar without a value or at zero writes no path.

### Sparkline, DotPair, ShareBar, HeatTiles

```html
<svg class="spark" viewBox="VIEW_BOX" preserveAspectRatio="none" width="W" height="H" aria-hidden="true" focusable="false">
  <path class="spark-line" d="D"></path><line class="spark-dot" x1="X" x2="X" y1="Y" y2="Y"></line>
</svg>

<figure class="chart dot-pair" id="{{id}}" aria-labelledby="{{id}}-title">
  <figcaption class="chart-title" id="{{id}}-title">TITLE</figcaption>
  <ul class="chart-legend">...</ul>                                     <!-- slots 1 and 2 -->
  <ul class="dot-rows">
    <li class="dot-row"><span class="dot-label">LABEL</span>
      <svg class="dot-track" width="100%" height="22" role="img" aria-label="LABEL: A_NAME A_TEXT, B_NAME B_TEXT">
        <line class="dot-zero" x1="Z%" x2="Z%" y1="0" y2="22"></line>
        <line class="dot-link" x1="LO%" x2="HI%" y1="11" y2="11"></line>
        <circle class="dot s-1" cx="A%" cy="11" r="6"></circle><circle class="dot s-2" cx="B%" cy="11" r="6"></circle>
      </svg></li>
  </ul>
  <svg class="chart-x" ...>ticks</svg>
</figure>

<figure class="chart share-bar" id="{{id}}" aria-labelledby="{{id}}-title">
  <figcaption class="chart-title" id="{{id}}-title">TITLE</figcaption>
  <svg class="share" width="100%" height="16" role="img" aria-labelledby="{{id}}-title {{id}}-sum">
    <rect class="share-seg s-1" data-s="0" x="X%" y="0" width="W%" height="16"><title>LABEL: TEXT</title></rect>
  </svg>
  <p class="sr-only" id="{{id}}-sum">LABEL TEXT, LABEL TEXT</p>
  <ul class="chart-legend"><li class="chart-key s-1" data-s="0">SWATCH<span class="chart-key-name">LABEL</span><span class="chart-key-value">TEXT</span></li></ul>
</figure>

<ul class="heat-tiles signed">                       <!-- or "heat-tiles level" -->
  <li class="heat-tile step-p2"><a href="HREF"><span class="heat-label">LABEL</span><span class="heat-value">TEXT</span></a></li>
</ul>
```

- The spark's value is always text beside it (it is `aria-hidden`).
- **Tips and lead colours (0.8.0)**: the next section.
- The share bar's 2 px gaps are the CSS: each `.share-seg` has a 2 px stroke in `--surface`.
- HeatTiles: signed classes `step-m3`, `step-m2`, `step-m1`, `step-0`, `step-p1`, `step-p2`,
  `step-p3` (`heat_step`); level classes `level-0` to `level-4` (`heat_level`). A tile without a
  link is a `span` in place of the `a`. The text keeps the sign (never colour alone).

### LiveChart (0.10.0)

Fixtures `live/chart`, `live/chart-empty`, `live/chart-no-head`, `live/chart-fill` (in `tests/contract/live/`). The geometry is
`chart::live(&LiveSpec, &[LiveLine])`: points of `(seconds, value)`, borrowed, the seconds ascending.

`figure.chart.chart-now[aria-labelledby={{id}}-title] > figcaption.chart-title.chart-head
(span#{{id}}-title + span.chart-paused? + button.icon-btn?) + p.sr-only#{{id}}-sum +
ul.chart-legend? (two series or more; no checkboxes) + div.chart-grid`. The grid is the line
chart's, with the end labels (the last values) on a phone too. In `div.chart-plot` lie the stretched
`svg.chart-lines[role=img]` (gridlines, `line.chart-limit`, `line.chart-mark`, one
`g.chart-series > path.chart-path` per series) and over it `svg.chart-over[aria-hidden]`, which does
not stretch: `text.chart-note` for the names of marks and limits, `circle.chart-newest` for the
newest points; without a value `p.chart-empty[aria-hidden]`. The pause button and `.chart-paused`
are the Leptos twin's only.

- The time axis has the round steps of a clock. With a `window` it starts full length and fills
  from the left, then moves. The y axis fits what is in view and every limit, never a mark.
- Two points farther apart than `gap`, or a value that is not finite, leave a hole. A part of the
  time that begins or ends between two joined points is drawn to its edges.
- The right edge reads as "now": a series whose last value is older than `gap` before the newest
  second has no value beside the plot (0.11.0). Its dot, its line and the cursor's read-out keep it.
  `LiveSeries::end_label(false)`, or `LiveSpec::no_end_label` (the series' indexes) in the maud
  twin, switches the value beside the plot off for a series that goes on. A chart with a `gap`
  so wide that it joins everything (`f64::MAX`) has no series that ended: give such a chart a
  finite `gap`, or `end_label(false)` on the series that is over.
- A step of the y axis that only a sliver of the values reaches into (under a quarter of it) is
  left out below: values from -1 to 990 get the ticks 0 to 1000 and an axis that starts at -1.
  `floor` (`LiveSpec::floor`) keeps the axis at or above a value: what is below it is drawn along
  the lower edge and still written as it is.
- In high contrast (forced colours) every series is one colour, so a series in slot 2 and up
  without a dash of its own gets one of its slot's, also in the legend and the read-out.
- A path has at most four points (the first, the lowest, the highest, the last) for each of 500
  pieces of the window, so no peak is lost and the cost does not grow with the points.
- It draws at most every 200 ms, and changes its summary for a screen reader at most every 2 s; there
  is no live region. It has a read-out only with a cursor (below).
- The plot is `height` px high, 40 at least (0.12.0; before, 80). Where two labels of the value axis
  would be under 12 px apart, every other one (or more) is left out and the lowest and the highest
  stay; the gridlines stay. `LiveGeom::y_ticks` has an empty `text` where a label is left out, and
  neither twin writes it. Under 71 px there are fewer than three rows for the names of marks,
  and under 45 px none: the lines of the marks stay, without their names (the summary for a screen
  reader still has them).

**In a box of its own** (0.12.0). `fill=true` (Leptos only: it measures, so it needs a script; the
maud twin has none) makes the figure as high as its container: `figure.chart.chart-now.fill` is a
flex column of 100 % height without a margin, `div.chart-grid` takes what the title, legend and
read-out leave, with rows `minmax(40px, 1fr) auto`, and the drawings of the plot's row lie out of
the flow, so only the box decides their height (no loop between a drawing and its measure). One
element more, after `svg.chart-x`: `div.chart-least[aria-hidden]` with an empty `svg`, `height` the
one asked for and `width` that of the last values. It gives the row its natural height where the
container has none, and may shrink where it has one. The plot's own px (`client_height`) are
measured, so the legible look's `zoom` changes nothing. While the chart stands still,
`span.chart-paused` lies in the upper corner of `div.chart-plot`, also with a head: in the title's row it
could wrap the title and push the plot down. In a box too low for all of it the plot
stays 40 px high and the chart runs out at the bottom. The keys of a filled chart need no finger's
height on a touch screen (they switch nothing). Give the chart a container of its own: something
else in the same box takes its height from it.

```rust
<div class="track"> // the app's box, with a height
    <LiveChart title="Height" series=series fill=true head=false />
</div>
```

**Without its head** (0.12.0). `head=false` (maud `.head(false)`): `figcaption.chart-head` and
`ul.chart-legend` carry `.sr-only` and take no room, the figure keeps its name. There is no pause
button (it would be one nobody sees); a page that needs one drives `paused`. While the chart stands
still, `span.chart-paused` lies in the upper corner of `div.chart-plot` and takes no room, so a
still chart never looks live. With two series or more the page itself has to say which line is
which.

Measured on 2026-12-22 (`v0100_live_charts.rs`, `a_live_chart_stays_smooth_after_a_quarter_of_an_hour`,
headless Chrome at 390 px, the processor slowed down by six, an unoptimised build): three series
that start with 9,000 points each and grow by ten a second. Over 15 minutes (at the end 18,000 points a series):
53,188 frames, half of them within 16.7 ms, 95 % within 32 ms, 99 % within 45 ms, the longest 70 ms;
4.8 drawings a second; 30 tasks over 50 ms, the longest 55 ms; a path of 21 kB, 53 elements.
`ABA_SOAK_SECS=900` runs it that long.

**With a cursor** (Leptos only, fixture `tools/chart-cursor`). `ChartCursor::new()` is what the charts
of a page share: `at`, the second somebody points at, and `range`, the seconds shown while they are
zoomed. A LiveChart with `cursor=..` has more markup, one without it is unchanged:

- The figure is `tabindex="0"` and `aria-describedby` `p.sr-only#{{id}}-keys`; beside it a
  `div.sr-only[role=status]`, which only the keys write.
- `p.chart-at` over the plot: `span.chart-at-time`, then per series
  `span.chart-at-row.s-N (svg.chart-swatch + span.chart-at-name + span.chart-at-value)`. It is there
  all the time, with the newest values while nobody points, so a cursor moves nothing. A series has
  the value of its nearest point; in a hole, and beyond its ends, it is a dash.
- While the cursor stays after a finger, a key or the app set it (not while a mouse hovers),
  `p.chart-at` ends with `button.icon-btn.chart-at-close`, which puts it away. It lies over the
  row's end, so nothing moves. A finger that scrolls the page leaves no cursor.
- `div.chart-plot.points` takes the pointer; while a second is pointed at, `svg.chart-over` holds a
  `line.chart-cursor` and a dot per value, in every chart of the cursor.
- A mouse reads while it is over the plot. A finger reads by a touch or sideways, and what it read
  stays; up and down scroll the page. Two fingers and the wheel with Control zoom, around the point
  they are at. Keys on the figure: left and right (with Shift ten times as far), Home, End, Page
  Up and Page Down for an earlier and a later part, plus, minus, 0 for everything, Escape for no
  cursor. `ChartZoomBar` has buttons for the zoom. Where a chart has nothing in the part shown
  (another one goes on longer), the arrows walk that part.
- A zoom starts from what the charts show (their windows, not their whole past) and keeps the
  newest second in view while that was shown; around the cursor once one is set. Out from windowed
  charts goes as far as the whole past.
- `ChartZoomBar follow=true` adds "stay at the newest": the zoomed part keeps its length and moves
  on (`ChartCursor::follow`, `follow_newest`). Moving to an earlier part switches it off.
- After a zoom by key or button a screen reader is told the seconds shown.
- A zoomed chart keeps its seconds while points come; its y axis fits what is in view.

Measured on 2026-12-22 (`v0100_map.rs`, `a_chart_that_grows_stays_smooth_with_a_cursor_on_it`, the page and
the slowdown as above): two charts with three series of 9,000 points that grow by ten a second, and
a pointer that moves over one of them in every frame. Over 15 minutes: 45,017 frames, half of them
within 16.6 ms, 95 % within 46 ms, 99 % within 62 ms, the longest 130 ms; 24 tasks over 50 ms, the
longest 99 ms. The chart without a cursor, measured again in the same hour on a busier computer:
50,250 frames, half within 16.7 ms, 95 % within 47 ms, 99 % within 60 ms, the longest 139 ms, but
1,694 tasks over 50 ms where the first run had 30.

### Tips and lead colours (0.8.0)

One tip pattern for the DotPair, the ranked BarChart and HeatTiles, the LineChart's own (above): a
hit element, one tip box, one live region and one `<template>` per hit that the chart script (or
the Leptos twin) copies into the box. Without tips every markup above stays byte for byte.

- The figure (DotPair, ranked BarChart) gets the class `has-tips` and `tabindex="0"`; HeatTiles
  with a tip are wrapped (an `ul` may hold only `li`):
  `<div class="heat-wrap has-tips" id="{{id}}" tabindex="0" role="group" aria-label="NAME">` around
  the `ul`, the tip box, the live region and the templates; NAME is the app's `label` or
  `texts.charts.tiles_keys` ("Tiles with details, arrow keys move between them").
- Hit elements carry `data-i` (the row's or the tile's index, 0-based): DotPair `li.dot-row`, ranked
  bars `li.chart-name` and `g.chart-series`, heat tiles `li.heat-tile` (only the tiles that have a
  tip).
- After the plot (DotPair: after `svg.chart-x`; ranked bars: after `.chart-board`; heat tiles: after
  the `ul`): `<div class="chart-tip" aria-hidden="true" hidden></div>`, then
  `<div class="chart-live sr-only" role="status" aria-live="polite"></div>`, then a
  `<template data-i="I">` per hit:

```html
<template data-i="0">
  <p class="chart-tip-head">LABEL</p>
  <ul class="chart-tip-rows">
    <li class="chart-tip-row s-1" data-s="0"><svg class="chart-swatch swatch-dot" ...></svg><span class="chart-tip-name">NAME</span><span class="chart-tip-value">TEXT</span></li>
    <!-- DotPair with a lead: the last row -->
    <li class="chart-tip-row lead-row lead-second"><svg class="chart-swatch" ...></svg><span class="chart-tip-name">Second ahead</span><span class="chart-tip-value">DELTA</span></li>
  </ul>
  <div class="chart-tip-extra">THE APP'S MARKUP</div>   <!-- only when given -->
</template>
```

The tip is `aria-hidden` and vanishes when the pointer leaves, so the app's markup in it is text,
badges and a `FactList` only: nothing to click or focus (a link or a button there cannot be
reached by keyboard).

- DotPair template: head = the row label; one `li.chart-tip-row.s-1` / `.s-2` per value the row
  has (a dot swatch, the dot's name, the value text); with a lead a last row `li.chart-tip-row.lead-row`
  with `lead-first`, `lead-second` or `lead-even` (a line swatch, `texts.charts.ahead(name)`, the
  `delta_text`; `even` has the word `even` and no swatch or value).
- Ranked bar template (a row with a value only): head = the row's label; one `li.chart-tip-row.s-N`
  with a box swatch and the value text (no name: the head names the row). `BarRow::id` picks the
  row an extra belongs to.
- HeatTiles template (a tile with a tip only): head = the tile's label; one `li.chart-tip-row` with
  the value text; `div.chart-tip-extra`.

Builder methods (maud twin):

| Call | What it does |
|---|---|
| `DotPair::lead(Better)` | the second dot is ahead when its value is higher (`Better::Higher`) or lower (`Lower`); each `li.dot-row` of a row with two values gets `lead-second`, `lead-first` or `lead-even`; two more legend keys after the two dots, `li.chart-key.lead-key.lead-second` (a line swatch and "SECOND ahead") and `.lead-first` (no `data-s`: they are not toggles); the row's `aria-label` ends with `texts.charts.ahead_by(name, delta)` or `even` |
| `DotPair::tips()`, `DotPair::row_with_tip(label, a, b, extra)` | row tips; the second adds a row with the app's markup in its tip (and turns tips on) |
| `BarChart::tips()` | ranked chart: a tip per row, its label and its value text |
| `BarChart::tip(id, extra)` | the app's markup in the tip of the row whose `BarRow::id` is `id` (turns tips on) |
| `BarChart::key(slot, label)` | ranked chart: a static legend `ul.chart-legend` above the board, written like the grouped chart's (`li.chart-key.s-N[data-s]` with a box swatch and `span.chart-key-name`); each call adds a key |
| `HeatTiles::tile_with_tip(label, text, step, href, tip)` | a tile with the app's markup in its tip; `HeatTiles::id(..)` names the wrapper, `label(..)` its accessible name (else a built-in text in `lang(..)`) |

Leptos twin (`aba_ui`): the same markup, byte for byte (the same fixtures), through props: `BarChart`
`tips: bool`, `tip: Option<Callback<String, Option<AnyView>>>` (row id to the app's extra, `None` for
a row without one; turns tips on) and `keys: Vec<(Slot, String)>`; `DotPair` `lead: Option<Better>`,
`tips: bool` and `row_tip: Option<Callback<usize, Option<AnyView>>>`; `HeatTiles` `tile_tip:
Option<Callback<usize, Option<AnyView>>>` (a tile whose callback gives `None` has no tip) and `id`. The
behaviour is Rust, not a script: pointer, tap, focus and keys copy the hit's `<template>` into
`.chart-tip` as `aba-chart.js` does for the maud twin.

Behaviour of both: the tip sits above the hit element (below it where there is no room above), held
8 px inside the viewport, placed through `--tip-x` and `--tip-y` (px from the figure's padding box).
It takes the pointer, so it stays while the pointer is on it. Up and Down step the rows (Left and
Right too in the tiles), Home and End jump, Escape hides, a tap elsewhere puts a touch's tip away. A
tap on a tile that is a link follows the link; hover and focus show its tip.

The texts are `texts.charts.ahead` ("{name} ahead", "{name} vorn"), `ahead_by` ("{name} ahead by
{delta}", "{name} vorn um {delta}") and `even` ("even", "gleichauf").

### Data widgets (fixtures in `tests/contract/data/`)

The data package fixes their markup in its fixtures; these names are reserved so the chart and
data CSS cannot collide: `stat`, `stats`, `stat-label`, `stat-value`, `stat-note`, `stat-spark`,
`delta` (with `up`, `down`, `flat`), `money`, `filter-bar`, `month-stepper`, `range-presets`,
`day-groups`, `day-group`, `[data-density="compact"]` on `<html>` or the shell. Reserved by the
tips (0.8.0): `has-tips`, `heat-wrap`, `lead-key`, `lead-row`, `lead-first`, `lead-second`,
`lead-even`, `chart-tip-extra`. A Stat's note, its
Delta and its spark are slots: the app passes rendered markup (`delta(..)`, `sparkline(..)`).
From 0.11.0 a Stat with a target is `a.stat` or `button.stat` with `span`s for its parts (the
markup contract, section 5k); the colour key outside a chart (`color-key`, `key-mark`,
`key-text`) reuses the series classes `.s-N`.

## 3. Colour tokens

Written by `cargo xtask css` from `aba_core::tokens`, per palette times scheme:

| Token | What |
|---|---|
| `--series-1` to `--series-8` | the categorical colours, the same order in every palette (a series keeps its colour in every look); at least 3:1 on every surface |
| `--series-0` | the neutral context line (a ninth series and beyond, a reference line) |
| `--seq-0` to `--seq-4` | HeatTiles level: one hue, five steps (0 is no value) |
| `--div-m3` to `--div-m1`, `--div-0`, `--div-p1` to `--div-p3` | HeatTiles signed: the `--danger` side, a grey middle, the `--ok` side |

The chart CSS maps a slot once: `.s-N { color: var(--series-N) }` for N 0 to 8, and every stroke
and fill of a series reads `currentColor`. Text stays in the text tokens, never in a series colour.
Up and down are `--ok` and `--danger` with the sign and an arrow. Forced colours: lines and bars
become `CanvasText` and keep their dash. No animation.

## 4. Behaviour

- Legend toggles without a script: for each index K from 0 to 15,
  `.chart:has(.chart-key[data-s="K"] .chart-toggle:not(:checked)) [data-s="K"]:not(.chart-key)`
  hides that series' path, dots, end label and read-out row. Only the first 16 series get a
  checkbox: a key from the 17th on is the swatch and the name without the `input` (no control
  that does nothing; such a series is a grey context line anyway). The checkbox is hidden
  visually, so its key shows the focus: `.chart-key:has(:focus-visible)` gets the kit's focus
  ring (`outline: 3px solid var(--focus); outline-offset: 2px`, as `:focus-visible` in
  `10-base.css`), never colour alone.
- Hover without a script: `.chart-hit:hover` shows its `.chart-cross` and `.chart-dot`s; the
  band's `<title>` is the read-out.
- `/aba/aba-chart.js` (`aba_kit::theme::CHART_PATH`, loaded with `defer`): on hover, tap and drag
  it finds the nearest `data-i`, clones that `<template>`'s content into `.chart-tip`
  (`cloneNode`, never `innerHTML`), places it with `el.style.setProperty('--tip-x', ..)` and
  `--tip-y` (CSSOM, which `style-src 'self'` allows; never a `style` attribute), and marks the
  hit group `.on`. Keys on the focused figure: Left and Right step, Home and End jump, Escape
  hides. It writes the read-out's text into `.chart-live`. It does nothing on a page without a
  chart. The Leptos twin does the same in Rust with the same markup; it loads no script.
- Tips on the DotPair, the ranked BarChart and HeatTiles (0.8.0): the same script and the same
  keys on the focused `.has-tips` element, finding the nearest `data-i` among the hit elements
  of "Tips and lead colours" in section 2. The classes `lead-first`, `lead-second` and `lead-even`
  on a `li.dot-row` colour its `line.dot-link` (`--danger` for first ahead, `--ok` for second ahead,
  `--border` for even; the same colours on the lead keys' swatches and the tip's lead row), never
  colour alone: the row's `aria-label` and the tip say who leads and by how much.
- A hit band is at least 24 px wide where the points allow; on a dense axis the script snaps to
  the nearest x. Tap targets stay 44 px under `(pointer: coarse)`, also in the compact density.

## 5. Recipe

Each package edits only its own files; a file not listed is read only. Run the checks of
README "Checks" on your files; compile errors in another package's files are left to the
integration pass.

**Format and colour tokens.** Owns `crates/aba-core/src/format.rs`, `tokens.rs`, `contrast.rs`,
`texts/value.rs`, `assets/theme/00-tokens.css` (generated), `src/ui/value.rs`,
`crates/aba-ui/src/widgets/value.rs`, `tests/contract/data/value-*.html`,
`tests/contract_maud/value.rs`, `crates/aba-ui/tests/contract_widgets/value.rs`. Writes
`Money { cents: i64, currency }`, `money`, `parse_money` (never `f64`), `number`, `percent`,
`signed` (U+2212), `duration`, `clock`; the tokens of section 3 and their contrast and colour
vision gates; Delta and MoneyText in both twins. A chart's unit is then
`Unit::new(move |v, d| format::percent(lang, v, d))`.

**Maud charts.** Owns `src/ui/chart.rs`, `assets/theme/58-charts.css`, `tests/contract/charts/*.html`,
`tests/contract_maud/charts.rs`, `crates/aba-core/src/texts/charts.rs` (new keys only). Builds
`LineChart`, `BarChart`, `sparkline`, `DotPair`, `ShareBar`, `HeatTiles` on `chart::line`,
`chart::bars`, `chart::spark`, `chart::dot_pair`, `chart::share`, `chart::heat_step`,
`chart::heat_level`, writing every number with `chart::coord`; the Values table with
`ui::Table::hidden_caption()` inside `ui::Disclosure`. Lists every fixture in its `TESTED`
(`contract_maud.rs` checks the `charts/` folder is covered).

**Leptos charts.** Owns `crates/aba-ui/src/chart/mod.rs`, `chart/line.rs`, `chart/bars.rs`,
`chart/small.rs`, `crates/aba-ui/tests/contract_charts.rs`. The same geometry calls, the same
fixtures (its test binary checks the `charts/` folder with `assert_every_fixture_tested`); `spec`
and `visible` are signals; hover, tap and keys in Rust. `chart/mod.rs` declares its files and
re-exports their public names (`pub use line::LineChart;`); the crate root takes them through
`src/api/charts.rs`. Reads `texts().charts`.

**Data widgets.** Owns `src/ui/data.rs`, `crates/aba-ui/src/widgets/data.rs`,
`assets/theme/57-data.css`, `assets/theme/20-shell.css` (density tokens only), `src/theme.rs`
(`Shell::density` only), `crates/aba-ui/src/flows/frame.rs` (the `density` prop only),
`tests/contract/data/*.html` (not `value-*`), `tests/contract_maud/data.rs`,
`crates/aba-ui/tests/contract_widgets/data.rs`, `crates/aba-core/src/texts/data.rs`. Reads
`aba_core::chart::Day`, `day_label` and `month_short` for MonthStepper.

**Tables.** Owns `src/ui/table.rs`, `crates/aba-ui/src/widgets/table.rs`,
`assets/theme/55-blocks.css` (table rules only), `src/http.rs`, the table fixtures. The maud
`Table::hidden_caption()` exists already (the charts use it); keep its markup.

Shared files that are already in place, so no package edits them: `crates/aba-core/src/lib.rs`,
`chart/*`, `texts/mod.rs`, `src/ui/mod.rs`, `crates/aba-ui/src/lib.rs`,
`crates/aba-ui/src/api/*.rs`, `crates/aba-ui/src/widgets/mod.rs`, `tests/contract_maud.rs`,
`crates/aba-ui/tests/contract_widgets.rs`, `crates/xtask/**`. The empty modules' glob re-exports
carry `#[allow(unused_imports)]`, which can stay. A gap in the geometry goes into the package's
report, not into `chart/*`.
