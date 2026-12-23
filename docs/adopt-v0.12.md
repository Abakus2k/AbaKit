# Moving an app onto AbaKit v0.12.0

The recipe for 0.12.0: what an app changes, what it deletes and what it calls. It continues
[adopt-v0.11.md](adopt-v0.11.md) (and through it the earlier ones) and assumes the app is on 0.11.x
already. Read the 0.12.0 entry of [CHANGELOG.md](../CHANGELOG.md) first. Every prop is in the README,
the markup in [markup-contract.md](markup-contract.md) (section 5m), the chart in
[charts.md](charts.md), section 2. The gallery shows each new piece in its states: `data/`
(`readout-press`, `readout-words`, `fixed-columns`, `answer-lights`, `live-chart-fill`) and
`widgets/` (`kept-size`, `notice-over`), and the maud pages `/maud/v0120-press`, `/maud/v0120-words`,
`/maud/fixed-answers` and `/maud/v0120-over`.

What the release is about: **nothing on a screen moves as data comes in.** A piece whose content
changes is told the widest it can hold, and keeps that room from the first moment. An app that passes
none of the new props looks as before, but for the lines of section 2.

Rule of the move, as before: the app keeps no widget of its own and no CSS rule for a kit class.
When the kit lacks something, the change does not build it: it follows
[kit-requests.md](kit-requests.md). A marker `KIT GAP (AbaKit v0.11.0)` or older that names one of
the pieces below is closed by this move: take the marked code out in the same change.

## 1. Dependencies and the things every app checks

| Kind | Change |
|---|---|
| Leptos client | `aba-ui = { git = "https://github.com/Abakus2k/AbaKit", tag = "v0.12.0" }` and its server crate on the same tag; then `cargo update -p aba-kit -p aba-ui -p aba-core` |
| maud server | `aba-kit = { git = "...", tag = "v0.12.0" }` (and `aba-core` on the same tag where the page names its types) |
| static app | copy `assets/aba-theme.css` (and the scripts it uses) from the tag; `aba_kit::http::check_static_copy(dir)` tests that the copies equal the tag's |
| an app with browser tests of its own | `aba-browser-tests` on the same tag |

1. **No new dependency.** The lock file changes by the kit's own versions only.
2. **Classes.** Before the move, grep the app's own stylesheet for the new classes: `kept` and
   `kept-` (a prefix), `readout-press`, `live-unit-now`, `lamp-words`, `lamp-word`, `lamp-size`,
   `one-line`, `ch-` and `least-` (prefixes), `qr-square`, `qr-blank`, `chart-least`, `over-layer`;
   and for a rule on a bare `.over`, `.fixed`, `.answer`, `.words`, `.pressable`, `.fill` or `.big`, which
   the kit now writes beside a class of its own. A rule with one of those names collides with the
   kit: rename it, or delete it with the widget the kit's replaces.
3. **Padding.** An app that sets a padding of its own on the cells of `.table` sets `--cell-x` on
   `.table` instead when it uses `width_chars`: the widths count with it.

## 2. The Breaking lines, and what an app does about each

| Change | Only when the app | The line to change |
|---|---|---|
| `Icon::Gauge` | has a `match` over `Icon` without a `_` arm | add the arm, or `_` |
| `yes`, `no`, `not_known` in `texts::live::Live` | builds that table of texts itself | add the three keys |
| the copy button of `QrCode` keeps the room of "Copied" | has a test that reads the button's whole text or its exact markup | read `.kept-now`; the button is a little wider while it says "Copy" |
| a live plot can be 40 px high (it was 80) | passes a `height` under 80 to `LiveChart` | nothing, or the height it wants to see: it is drawn as asked now |
| value labels under 12 px apart are left out; under 45 px the marks have no names | has a low live chart, or reads `LiveGeom::y_ticks` itself | skip a tick whose `text` is empty |
| a busy `Button` with an icon keeps its width, one without grows by 28 px (24 before) | has a screenshot test of one | `widest_of` on the one without an icon: it then keeps its width too |
| a compact `Readout` keeps 16 px for its state's icon | has a label that just fitted a compact readout | a shorter label |

## 3. Room that is kept

| Instead of | Call (Leptos / maud) |
|---|---|
| words cut or padded by hand before they reach a readout | `<Readout label="Igniter" text=word widest_of=words />` / `.widest_of(["OPEN", "connected"])`. The whole list, beside `widest` where a number can stand there too |
| a dash that takes the unit's place away | `widest_unit="km/h"` / `.widest_unit("km/h")`, and `unit` may be none while there is no value |
| a badge or a button in a fixed track of the app's grid | `<Badge kind=kind widest_of=words>{word}</Badge>`, `<Button label=text icon=icon widest_of=words on_click=copy />` / `Badge::new("ok").widest_of(["ok", "caution"])`, `Button::new("Copy").widest_of(["Copy", "Copied"])` |
| numbers padded with figure spaces so a table stands still | `Column::text("Value", \|f: &Field\| f.value.clone()).numeric().width_chars(9)` / `.numeric_column("Value").width_chars(9)` |
| a long text that makes its row higher | `.one_line()` on the column: an ellipsis, and the whole text as `title` |
| a QR code in a box of the app's own | `<QrCode label="Place" text=place size=224.0 show_text=false />` / `QrCode::new(lang, label, text).size(224.0).hide_text()` |
| a chart whose `height` is found by trying | `<LiveChart title="Height" series=series fill=true head=false />` in a `div` of the app's with a height |

`widest_of` in Leptos is a `Signal<Vec<String>>`. A fixed list is written with `.to_string()`; a list
that follows the language is a derived signal over the same texts as the shown word:

```rust
<Readout label="Igniter" text=word
    widest_of=vec!["OPEN".to_string(), "connected".to_string(), "not known".to_string()] />

let words = Signal::derive(move || vec![copy.get(), copied.get()]);
<Button label=shown icon=Icon::Copy widest_of=words on_click=copy_it />
```

Traps:

- **The list is complete, or it moves.** A badge or a button shows a wider word that is not in the
  list whole and grows; a readout cuts it with an ellipsis. A number is never cut.
- A readout needs a place that gives it a width (a grid cell, a flex row where it takes its share).
  In a place too narrow for the full size, a number with `widest_of` is drawn up to 15 % smaller than
  without it.
- **A trend that comes later still takes its room then**, and so does the line of `lowest` and
  `highest`: pass `Direction::Flat` instead of none until there is a trend.
- A Leptos `Badge` decides when it is built whether it keeps room: a list that is empty then and
  filled later (names from a server) changes nothing. Build the badge once the names are there.
- `widest_of` is not on `LinkButton` and `IconButton`, a maud `Button` with `href` ignores it, and the
  maud `Button` has no busy state.
- `width_chars` counts digits of the page's font, from 1 to 40; a column that sorts is 4 wide at
  least. With one width the whole table has a fixed layout: the columns without one share the rest,
  and a frame that is too narrow scrolls sideways.
- In maud `width_chars` and `one_line` are for the column added last; before the first column they do
  nothing.
- A code that is too small is not read: 3 px a module at least, and a text of 40 bytes has 37 modules
  with its edge.
- **A filled chart needs a box of its own with a height**; something else in the same box takes its
  height from it. With `head=false` there is no pause button (drive `paused` where the page needs
  one), and with two series or more the page says which line is which. The maud chart has
  `.head(false)` and no `fill`: it would need a script.
- A chart without data gets a little narrower inside its figure with the first value, by the room of
  the last values beside the plot.

## 4. A value that is pressed

| Instead of | Call (Leptos / maud) |
|---|---|
| a small icon button in the cell of a value | `<Readout label="Altitude" value=altitude unit="m" on_click=open_details haspopup=Haspopup::Dialog />` |
| a link around a readout | `<Readout .. href="/altitude" />` / `Readout::new(lang, "Altitude", Some(120.0)).unit("m").href("/altitude")` |

- The readout is the button: do not put one with `on_click` or `href` into a button, a link or a
  linked row.
- A screen reader hears label, note, value, unit, trend and state as the button's name. `lowest` and
  `highest` are not in it: the details that open say them.
- `announce` stays on the few values that matter.
- maud has the link only; a button would need a script.

## 5. A light for yes, no or not known

| Instead of | Call (Leptos / maud) |
|---|---|
| a notice or a badge with a tick or a cross | `<AnswerLight label="Gate sensor" answer=connected yes_word="connected" no_word="OPEN" unknown_word="not known" />` with `answer` a signal of `Option<bool>` / `AnswerLight::new(lang, "Gate sensor", Some(false)).words("connected", "OPEN", "not known")` |
| a lamp whose yes is the bad answer | `yes=LampState::Warning no=LampState::Off` / `.yes(LampState::Warning).no(LampState::Off)` |
| a lamp in the largest type beside large readouts | `size=LampSize::Big` on it or on `StatusLight` / `.big()` |
| a maud panel of both kinds | `Annunciator::new(label, status_lights).lamp(answer_light)` |

- It is a widget of its own, not a mode of `StatusLight`. The sign says the answer, the colour and the
  edge say what it means; no answer is always the state "unknown".
- Without `yes` and `no` a yes is `Ok` and a no is `Warning`: a no that is harmless says so.
- A big one needs 16 rem of width at least; the grid of an `Annunciator` gives it that.

## 6. A notice over everything

| Instead of | Call (Leptos / maud) |
|---|---|
| closing the open sheet so that an urgent notice is seen; a fixed bar of the app's own | `<Show when=move \|\| urgent.get()><Notice over=true kind=NoticeKind::Error size=NoticeSize::Big title="Take cover" text=what actions=buttons /></Show>` |
| the same on a server page | `Notice::new(NoticeKind::Error, text).title(title).over()`; for more than one `over_layer([a, b])` |

- It is there for as long as it is mounted, always announced (drop `announce`), and takes neither the
  focus nor a press beside its own box. The sheet under it stays open.
- **A number that changes all the time goes into the children**, not into `title` or `text`: those are
  said again with each change.
- Its place is set on `:root`, not on an element of the app: `--over-top`, `--over-bottom` and
  `--over-width`. At the bottom of the window: `--over-top: auto` with `--over-bottom: 40px`.
- A rule of the app that reaches the notice through a parent's class does not apply: the notice is
  moved out of that parent. The class `legible` around it is carried over.
- **It lies over the kit's own dialogs only**: `Sheet` and the full screen of the pictures. A modal
  `<dialog>` that a script of the app's opened covers it, in a Leptos app and on a server page alike.
- An app that puts a video or a canvas in full screen puts the element around it in full screen, or
  the notice is seen there and takes no press.
- On a server page several notices with `.over()` of their own lie on each other: `over_layer` puts
  them below each other.

## 7. The icon

`Icon::Gauge`, a dial with a needle, for the entry "Dashboard" of a navigation.

## 8. Check before the promote

Same as the earlier moves: the app's own tests, its browser tests, the pages with a new piece at 320,
390 and 1280 px in both colour schemes, once with the keyboard only and once with a touch emulation.
Besides:

- each live page once with its data going from none to a value, to the longest word and back: nothing
  beside the changing piece moves;
- the same in the high legibility mode, where the app offers it;
- the language switched while a badge or a button with `widest_of` is shown;
- a notice with `over` once on the page, once over an open sheet and once over a second one: its
  buttons work, and the sheet is still open when it goes;
- a pressable readout once with Tab and Enter, and its details closed again: the focus is back on it.
