# Moving a Leptos app onto aba-ui (0.3.0)

**For 0.4.0 follow [adopt-v0.4.md](adopt-v0.4.md)**: the one-change recipe for every app (Leptos,
maud and static), with each app's map onto the widgets and flows of 0.4.0. This page is the
mapping of 0.3.0 and stays valid for the names it lists, with these changes in 0.4.0:

- Every built-in text comes from the language context in German or English: the label props
  this page passes (`close_label="Schließen"`, `retry_label=...`, `skip_label=...`) are no longer
  needed once the app provides its language (`AppFrame` does it); without a provider the widgets
  speak German.
- `Select` takes `bind` (was `value`); `Tabs` takes the panel as children.
- The side navigation has section headings and separators (`NavLink::with_heading`,
  `with_separator`), so AbaKitchen's own `Nav` goes too.
- `ThemeSwitch` keeps the scheme in the shared `aba_theme` cookie; `ThemePicker` (in
  `ThemeSection`) also offers the palettes.
- Most of the "stays in the app" rows below are in the kit now: the star rating, the heart, the
  offline note, the image with a fallback, debouncing (`Debounce`, `debounced`), the progress
  bar, the avatar, the image picker, the language section, the discard bar (`EditorFrame`). Only
  what names an app's own data stays.

aba-ui (`crates/aba-ui`, from tag `v0.3.0`) was taken out of the hand-built widgets of two Leptos
apps, AbaKitchen (AbaCooking until 2026-11-30) and a second, private app, and unified into one API. This page says,
per app, which of its items maps to which aba-ui item, what the app changes, and what stays in the
app and why. The props and classes of every widget are in the [README](../README.md#aba-ui-the-leptos-widgets).

## The same steps for both apps

1. **One tag for both crates.** The web crate takes
   `aba-ui = { git = "https://github.com/Abakus2k/AbaKit", tag = "v0.3.0" }`, the server's
   `aba-kit` moves to the same tag (`cargo update -p aba-kit -p aba-ui`). The widgets' markup and
   the classes in `aba-theme.css` that the server serves belong together. Both apps are on
   `v0.1.0` today: read the 0.2.0 entry of the [CHANGELOG](../CHANGELOG.md) too (stricter user ids,
   two `X-Aba-Name` headers a 400, CORP and COOP headers).
2. **Switch in one change.** Some kit classes have the same names as the app's own with another
   meaning (`.spinner`, `.segmented`, `.tabs`); bumping the tag first would let the app's old rules
   and the kit's new ones meet on one element. Bump, switch the widgets and trim the stylesheet
   together.
3. **The stylesheet.** `index.html` links `/aba/aba-theme.css` before the app's own stylesheet;
   the server merges `aba_kit::theme::router()`; `trunk serve` reaches it through a `[[proxy]]`
   for `/aba/`; a service worker that stores the app shell lists it. Then the app's stylesheet
   drops every rule the kit now has (lists below) and keeps its own tokens and screens. An app
   rule that should still win over a kit widget's look uses the kit's selector or a stronger one
   (the toast rules are `.toasts .toast`, so a plain `.toast` rule loses).
4. **Texts.** Every visible text and accessible name is a prop with an English default. Pass the
   app's words: a German app passes plain strings, an app with a language switch passes signals
   (`Signal::derive(move || ...)` or a closure), so the texts follow the switch.
5. **Context.** `provide_context(Toasts::new())` once in the app, `<ToastArea />` after the
   shell. A `Sheet` finds the toasts itself and shows them while it is open.
6. **Tests.** The app's host tests of rules that moved (the toast stack, the back gesture's layer
   rules) can go; aba-ui tests them. Keep the app's own tests and run its check list (the
   layout measurement, a look at both themes, the phone's back gesture in a sheet).

## AbaKitchen (AbaCooking until 2026-11-30)

From `crates/web/src/ui.rs`, `crates/web/src/lib.rs` and `crates/web/style/main.css`. The kit took
this app's drawings and looks where the two apps differed for the icons, the toasts and the sheet,
so most of it switches without a visible change. Planned after its production week, together with
its theme half (AbaKitchen T127).

| AbaKitchen | aba-ui | What the app changes |
|---|---|---|
| `Notices`, `Notice`, `NoticeAction`, `use_notices` | `Toasts`, `Toast`, `ToastAction`, `use_toasts` | Provide `Toasts::new().with_config(ToastConfig { info_ms: 3500, error_ms: 8000, max_shown: 3 }).with_dismiss_label("Meldung schließen")` to keep its times and its stack of three. |
| `notices.info(text)` | `toasts.info(text)` | Nothing else. |
| `notices.error(&e)` | `toasts.error_with_details(e.message.clone(), e.details.clone())` | The reload offer for an outdated tab (`needs_reload`) becomes `toasts.show(e.message.clone(), e.details.clone(), true, Some((RELOAD.into(), Arc::new(reload))), 20_000)` in a small function of the app. |
| `notices.info_with_action(text, label, action, ms)` | `toasts.with_action(text, label, action, ms)` | Same arguments, returns the id too. |
| `NoticeArea` (and `NoticeArea in_sheet` inside `Sheet`) | `ToastArea` (default place: the bottom, as now) | The sheet's own area is built into `Sheet`. Over three toasts the oldest one without an action goes first now (an undo stays); a sideways swipe dismisses one (new). |
| `.notices`, `.notice`, `.notice-text`, `.notice-action`, `.notices.in-sheet` | `.toasts`, `.toast`, `.toast-text`, `.toast-action`, `.toasts.in-sheet` | The same look (inverted colours, bottom right from 900 px); drop its rules for them. |
| `Sheet(open, title, children)` | `Sheet` with `close_label="Schließen"` | The same markup and classes. It now provides a `BackGuard` to its content (unused, nothing changes) and can close on the back gesture with `back_closes=true` (off by default, as now). |
| `Spinner(label = "Lädt …")` | `Spinner label="Lädt …"` | The same markup (`.loading`, `.spinner`); `.spinner.small` is in the kit too. |
| `ErrorBox(error, retry, home_on_not_found)` | `ErrorBox message details retry retry_label="Erneut versuchen"` | The not-found case stays a short wrapper of the app: no `retry`, and its link to the current week as the children. The same markup. |
| `Stepper` (`f32`, `fmt::num` with a decimal comma) | `Stepper` (`f64`) | `value=Signal::derive(move \|\| v.get() as f64)`, `on_change` converts back, `format=Callback::new(move \|n: f64\| fmt::num(n as f32, decimals))`, `less_label="weniger"`, `more_label="mehr"`. `logic::step_value` is `aba_ui::stepper::step` (the same rounding to hundredths). |
| `Icon` (28) and `icon()` | `Icon` and `icon()` | Rename the variants (table below); every drawing is the same. |
| `Load`, `spawn_load`, `uid` | `Load<T, E>`, `spawn_load`, `uid` | `type Load<T> = aba_ui::Load<T, ApiError>;` keeps every use as it is. |
| Its shell and `Nav` in `lib.rs` | `Shell` with `current=nav_active` (its own rule), `brand_icon=Icon::Pot`, `skip_label="Zum Inhalt springen"`, `nav_label="Hauptnavigation"`, the entries as `NavLink`s with icons (a signal, because one section can be switched off) | Its section headings and separators in the side navigation (`.nav-heading`, `.nav-sep`) have no place in `Shell`'s list: drop them, or keep its own `Nav` with the theme's classes. The `tabs-N` class on the list goes (the theme makes one column per tab). Pages keep their `<div class="page">` or use `<Page>`. |
| The tabs of the dish picker (hand-written `.tabs`, `.tab` in `week.rs`) | `Tabs` | The kit's tabs are an underline, its own were a pill bar: take the kit's look, or keep its markup and rules and override the kit's `border-bottom` and `margin-bottom` on `.tabs` and `.tab`. |
| Hand-written `label.check-line` (four places) | `Checkbox` | Optional: the class and look are the same (its rule moved into the kit), so the hand markup keeps working. |
| `.search-row` with a search sign (three places) | `SearchField icon=Icon::Search` | Optional: adds the clear button and Escape; `.search-row` stays its own otherwise. |
| `.field-error`, `.input[aria-invalid="true"]` in `main.css` | the field lines of `Field` | The kit has the same two rules; its `.field-error:empty` stays its own. |

**Its icons.** Every drawing is identical; only the names change.

| AbaKitchen | aba-ui | AbaKitchen | aba-ui |
|---|---|---|---|
| `Week` | `Calendar` | `Trash` | `Trash` |
| `Shop` | `Cart` | `Plus` | `Plus` |
| `Recipes` | `Book` | `Minus` | `Minus` |
| `Ingredients` | `Leaf` | `Search` | `Search` |
| `Profile` | `Person` | `Refresh` | `Refresh` |
| `Heart` | `Heart` | `Logo` | `Pot` |
| `Star` | `Star` | `Chevron` | `ChevronDown` |
| `Pin` | `Pin` | `Up` | `ArrowUp` |
| `Check` | `Check` | `Down` | `ArrowDown` |
| `Swap` | `Swap` | `Pantry` | `Canister` |
| `Close` | `Close` | `Shake` | `Shaker` |
| `Clock` | `Clock` | `Offline` | `CloudOff` |
| `Warn` | `Warning` | `Infused` | `Bottle` |
| `External` | `External` | `Image` | `Image` |

**Rules that leave `main.css`** (the kit has them): the token blocks (`:root` and the dark media
block) and the copied building blocks (about 300 lines, AbaRoot's survey of 2026-11-30), `.loading`,
`.spinner`, `.spinner.small`, `@keyframes spin`, `.error-box` and its parts, `.notices` and
`.notice*`, `dialog.sheet`, `.sheet-inner`, `.sheet-head`, `.sheet-body`, `.tabs`, `.tab`,
`.stepper*`, `.check-line`, `.field-error`, `.input[aria-invalid="true"]`. Its own tokens
(`--bar`, `--hs-*`, `--lvl-*`, `--heart` and the like), the `.seg` rating bar and its screens stay.

**Stays in AbaKitchen, and why.**

| Item | Why it stays |
|---|---|
| `Debounce` | Built on its request tickets (`logic::Generation`); the other app has a different helper, so there is no common shape yet. |
| `MetaCtx`, `use_meta`, `modes`, `mode_name`, `choices_or` | Its own data. |
| `set_title`, `refocus`, `scroll_to_id`, `random_seed`, `sleep` | One line each with its name or its screens. |
| `ImageSearch` | The image search address of its ingredients. |
| `OfflineNote`, `on_reconnect` | Its offline store and wording; only one app has them. |
| `HealthBadge` | A score from its recipe source, coloured in its own tokens. |
| `DishImage` | Its server's resized recipe images. |
| `StarsShow`, `StarRating`, `HeartButton` | Only one app rates and marks favourites; the kit takes what two apps use. |
| `.seg` (the five-column rating bar) | Its own colours and look (AbaKit decision 16); the kit's `.segmented` is another class. |

## The second app

From its web crate's shared components, its form-field components and its stylesheets. It
switches first.

| The second app | aba-ui | What the app changes |
|---|---|---|
| `Toasts`, `Toast`, `ToastAction`, `use_toasts`, `ToastArea` | the same names | Its times and its stack of four are the kit's defaults; add `.with_dismiss_label(...)` with its word, and `ToastArea place=ToastPlace::Top` (its toasts sit at the top). |
| `toasts.error(&e)` | `toasts.error(api::error_text(&e))` | The kit takes the text. |
| `toasts.with_action(text, label, action, ms)` with a `ToastAction` | `toasts.show(text, vec![], false, Some((label, action)), ms)` | Or `with_action(text, label, move \|\| action(), ms)`; its undo time stays its own constant. |
| The pure stack and swipe rules | `aba_ui::toast::rules` | `push` takes the limit as an argument. Its host tests of them can go. |
| Its toast look and placement | the kit's `.toasts .toast` (inverted colours) | Its own look stays if its stylesheet writes those rules as `.toasts .toast`; its placement of a sheet's toasts above the sheet (anchor positioning) stays with `position: fixed` added to its `.toasts.in-sheet` rule (the kit sets `position: static` there). |
| The back gesture: `back_closes`, `back_closes_guarded`, `BackGuard`, `LayerClose`, the layer rules, `is_layer_state` | `aba_ui::layer`: `back_closes`, `back_closes_guarded`, `BackGuard`, `rules::Close`, `rules`, `is_layer_state` | Its own popstate handling asks `aba_ui::is_layer_state`. The history state's prefix becomes `aba-layer:`; an entry the old build left in an open tab counts as a page's entry, which is harmless. |
| `close_then` (in its dialogs) | `aba_ui::close_then` | Nothing else. |
| `Sheet` | `Sheet back_closes=true close_label=...` | The same markup, classes, guard and cancel handling. The kit's sheet is centred from 700 px and at most 680 px wide, with a line under its head; its own sheet rules can stay as overrides or go. |
| `ConfirmSheet` (in its dialogs) | `ConfirmSheet back_closes=true cancel_label=... close_label=...` | The same markup. Its confirm sheet sits on its `Sheet`, which always closed on the back gesture; the kit's `back_closes` is off by default, so pass `back_closes=true` on every one. |
| `ErrorBox(error, retry)` | `ErrorBox message=Signal::derive(move \|\| api::error_text(&e)) retry retry_label=...` | The kit adds the line with the warning sign (`.error-title`). |
| `Spinner` | `Spinner label=...` | The classes change from `.spinner` with `.spinner-dot` to `.loading` with `.spinner`: its rules for `.spinner`, `.spinner-dot` and `@keyframes spin` go in the same change, and a stylesheet that places `.spinner` as a container moves to `.loading`. |
| `ThemeSwitch` (dark by default, two choices) | `ThemeSwitch storage_key=<its existing key> fallback=Theme::Dark choices=vec![Theme::Dark, Theme::Light]` with its labels | The stored words stay `dark` and `light`, so the remembered choice survives; its boot script and `data-theme="dark"` in `index.html` stay. Its stylesheet's two token sets go: the kit's `[data-theme]` blocks hold the same values. |
| `LangSwitch` | stays, built on `Segmented` with `on_change` | It saves into the app's settings, so it is not generic. Its markup becomes the kit's segmented bar; its `.segmented` and `.segmented .btn` rules go. |
| `SearchField` | `SearchField clear_label=...` | The same markup and behaviour; its own search-field rules go, its widths stay. |
| Its form fields: `Bind`, `bind`, `bind_signal` | `Bind<String>`, `bind`, an `RwSignal` converts | Its labels as functions become signals (`Signal::derive(move \|\| label().to_string())`). |
| `Kind::Prose`, `Kind::Plain`, `Kind::Numeric` | `TextKind::Prose`, `TextKind::Plain`, `NumberField` | A digits-only text field becomes a `NumberField`. |
| `TextField`, `TextArea` | `TextField`, `TextArea` | The same markup (`.field-group`, `label.field`, `.req`, `.hint`, `.input`, `.grow`); the kit adds the error line. |
| `IdSelect`, `StrSelect` | `Select<i64>`, `Select<String>` with `none` | Its options with separate labels become `(value, label)` pairs; a current value that is not among the options is still listed. |
| Its per-language tabs with a dot | `Tabs` with `marked` | The same markup (`.tabs`, `.tab`, `.tab-dot`, `.on`) and look. |
| `Segmented` | `Segmented hide_label=true` | The classes change from `.seg-group` and `.seg` to `.segmented` and `.segmented-options` (the same joined look); its small variant (`.seg.small`) keeps a rule of its own on a wrapping class. |
| Its icon enum and `icon()` | `Icon` and `icon()` | Each of its icons has a kit icon with byte-identical path data: find the pair by searching aba-ui's `icon.rs` for the path string, and rename at the call sites (the compiler lists them). `Close` and `Plus` are the exception: it writes each as two path strings, the kit as one path (`"M18 6L6 18M6 6l12 12"` and `"M12 5v14M5 12h14"`), the same drawing; each of its two strings is a part of the kit's path, so search for one of them. Two of its variants draw the same sliders: both become `Sliders`. Four take the kit's drawing, which is slightly different: `Person`, `Refresh`, `Star` and `Trash`. |
| Its shell and `Nav` | `Shell` with `current=<its own rule>`, `brand_icon=...`, its labels as signals, `class=` for its page state class | The skip link is part of `Shell` (its own goes); pages keep `<div class="page">` or use `<Page>`. |
| `Load`, `spawn_load`, `uid` | `Load<T, E>`, `spawn_load`, `uid` | `type Load<T> = aba_ui::Load<T, ApiError>;`. |

**Stays in the second app, and why:** `set_title` (its name), its local preferences and `apply_lang`
(its storage keys and languages), the placeholder of an unbuilt screen (its text), the crop of
round images (only one app shows them), its counter under long text fields, its colour field, its
list-of-rows editor and its missing-language panel (one app each), its debounced signal (the other
app's debounce has another shape), its form-state module (its own data shapes) and the small
variant of the segmented bar.

## Not done in 0.3.0, done in 0.4.0

- A progress bar: `ProgressBar` and `Meter` (and their maud twins) since 0.4.0.
- A debounce helper: `debounced` (a signal that follows after a pause) and `Debounce` (request
  tickets) since 0.4.0.
- The pwa module (AbaKit T31) comes with a later tag.
