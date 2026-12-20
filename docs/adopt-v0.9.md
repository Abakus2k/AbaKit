# Moving an app onto AbaKit v0.9.0

The recipe for the 0.9.0 widgets, per widget: what an app deletes and what it calls. It continues
[adopt-v0.8.md](adopt-v0.8.md) (and through it [adopt-v0.7.md](adopt-v0.7.md),
[adopt-v0.6.md](adopt-v0.6.md) and [adopt-v0.4.md](adopt-v0.4.md)) and assumes the app is on 0.8.x
already. Read the 0.9.0 entry of [CHANGELOG.md](../CHANGELOG.md) first (the **Breaking** lines), then
[conventions.md](conventions.md) section 5 (accessibility) and section 7 (the pill radius). The markup
of every new piece is in [markup-contract.md](markup-contract.md), sections 5d to 5g, the tokens in
[themes.md](themes.md). The gallery shows each piece in its states (every state has an address
`#state-<name>`): the pages `widgets/buttons-v090`, `widgets/menu`, `widgets/avatar-faces`, `widgets/cover-tiles`,
`widgets/key-value`, `widgets/row-end-icon`, `widgets/radio-trailing`, `existing/color-field`,
`existing/text-escape`, `flows/editor-save-held`, `flows/sheet-pager`, and the maud pages
`/maud/buttons-v090`, `/maud/menu`, `/maud/fields-v090`, `/maud/v090-tiles`, `/maud/v090-chips`,
`/maud/v090-more` and `/maud/v090-pager-1`.

Rule of the move, as before: the app keeps no widget of its own and no CSS rule for a kit class.
When the kit lacks something, the change does not build it: it follows
[kit-requests.md](kit-requests.md) (one journal record, a stopgap only where the release cannot
wait, marked `KIT GAP (AbaKit vX.Y.Z): ...`). A marker `KIT GAP (AbaKit v0.8.0)` or older that names
one of the pieces below is closed by this move: take the marked code out in the same change.

## 1. Dependencies and the things every app checks

| Kind | Change |
|---|---|
| Leptos client | `aba-ui = { git = "https://github.com/Abakus2k/AbaKit", tag = "v0.9.0" }` and its server crate on the same tag; then `cargo update -p aba-kit -p aba-ui -p aba-core` |
| maud server | `aba-kit = { git = "...", tag = "v0.9.0" }` (and `aba-core` on the same tag where the page names its types) |
| static app | copy `assets/aba-theme.css`, `assets/aba-boot.js` and, where used, `aba-more.js` and `aba-pager.js` from the tag; `aba_kit::http::check_static_copy(dir)` is the one-line test that the copies equal the tag's. The two new scripts are not in `http::STATIC_APP_FILES` (as `aba-chart.js` is not): copy them by name |

1. **`Tokens` literals.** `aba_core::tokens::Tokens` has two more fields, `scrim` and `scrim_strong`
   (`TOKEN_COUNT` 47, `FOR_THE_APP` is `["--scrim-strong"]`). Only a test that builds a `Tokens` by
   hand is touched: name the two fields or spread another set.
2. **`AvatarSize` matches.** `aba_ui::AvatarSize` has `XSmall` (24 px) and `Compact` (36 px). A
   `match` over it without a `_` arm needs them. The enum and `initials()` live in
   `aba_core::avatar` now; `aba_ui::AvatarSize` and `aba_ui::widgets::avatar::initials` still work.
3. **A paged `Sheet`'s markup.** The dialog is `tabindex="-1"` and opens with the focus on itself
   (named by its heading), not on the previous arrow. A test of the app that compares a paged
   sheet's markup, or that expects the first arrow to hold the focus, follows it.
4. **The pill radius.** Chips, badges and a toast's action button take `--pill-radius` (16 px)
   instead of `999px`: one line still looks like a pill, a piece whose text wraps is a rounded box.
   An app rule with `border-radius: 999px` on something that holds a sentence goes (or says
   `white-space: nowrap`); run `aba_kit::theme::wrapping_pill_rules(css, never_text)` over the
   app's stylesheet in a test to find them. The icon-only chip stays a circle.
5. **Classes.** The new classes are reserved. Before the move, grep the app's own stylesheet for
   `menu`, `menu-list`, `menu-item`, `menu-trigger`, `file-btn`, `color-row`, `color-input`,
   `color-auto`, `radio-option`, `radio-option-trailing`, `discard-hold`, `covers`, `with-cover`,
   `tile-cover`, `tile-body`, `tile-badges`, `avatar-stack`, `avatar-more`, `xsmall`, `compact`,
   `w-narrow`, `w-medium` and `cols-2` to `cols-4`: a rule with one of those names collides with the
   kit and goes (the kit's widget replaces the hand-made one anyway).
6. **Toasts and the dark backdrop.** The toast action is 44 px high (drop a rule that raised it).
   A dark page's Sheet backdrop is 60 % instead of 50 %. An app with a side rail sets
   `--toasts-left` and `--toasts-right` on `:root` (0 without them).

## 2. Theme, small sizes, tokens

| Instead of | Call (Leptos / maud) |
|---|---|
| a hard-coded dim colour behind an app's own popup or image viewer | `var(--scrim)` (light 50 %, dark 60 %) and `var(--scrim-strong)` (an image viewer's) in the app's stylesheet |
| `border-radius: 999px` on a tag or a chip the app styles itself | `var(--pill-radius)`; or the kit's `Chips` / `Badge` |
| a `theme-color` meta that the app rewrites by hand after the person switches the look | nothing: `aba-boot.js` and aba-ui's picker, switch and `ThemeState` rewrite both `meta[name=theme-color]` entries to the new bar colour (the accent in light, the page in dark, as the server writes them). A page that wants a fixed bar colour has no such meta. `aba_ui::apply_theme_color(look)` is there for an app that sets the look itself |
| toasts hand-placed over the content column | `--toasts-left` / `--toasts-right` on `:root` (the app's tokens, like `--toasts-top`) |
| a `width` rule on the input of a small count field | `<NumberField width=NumberWidth::Narrow>` (8 characters; `Medium` 16, `Full` the line) / `Field::number(..).width(NumberWidth::Narrow)` |
| two texts the app patched into the wipe-everything flow | `<DeleteEverything safety_copy_label=.. second_text=..>`; without them the built-in texts stand |

## 3. Buttons, pickers, the menu

| Instead of | Call (Leptos / maud) |
|---|---|
| `aria-expanded` and `aria-haspopup` set by hand on a trigger (a script, a `node_ref`) | `<Button expanded=Signal<bool> haspopup=Haspopup::Menu>` and `IconButton` the same / `Button::new(..).expanded(open).haspopup(Haspopup::Menu)`; written only when set; the state is the app's |
| a hand-written `<a class="icon-btn" href aria-label title>` (a back arrow, a "new" plus) | `<IconLinkButton icon label href>` / `IconLinkButton::new(icon, label, href)` |
| a `label.btn` around an `input type=file` with a camera option | `<FilePicker label icon accept capture multiple on_files>` (the `web_sys::File`s as they are; `FileDrop` is the one that reads and checks) / `FilePicker::new(label).accept(..).capture(CameraSide::Environment).name(..)` (a form posts the file) |
| a per-row or per-item "more" menu with its own open state, outside-click and focus code | `<ActionMenu trigger_label items=vec![MenuItem::new(label, callback).icon(..).danger()]>` (arrow keys, Home and End, Escape, an outside press, focus back to the trigger, flip above, inside a 320 px window) / `ActionMenu::new(lang).trigger_label(..).item(MenuItem::link(label, href))` or `MenuItem::post(label, action).hidden(name, value)` (a native `details`, no script, no keys) |
| a trigger that is not an icon button | `use_menu()` with `<MenuAnchor menu>`, your own `Button` (`id=menu.trigger_id()`, `expanded=menu.is_open()`) and `<MenuList menu items>` |

Rules: the menu holds actions, not navigation; a link item belongs in the maud twin only. A menu
the app wants open from the outside is `open: Bind<bool>`. The maud menu promises no keys and has
no `role=menu`: its items are plain links and buttons, so Tab goes through them.

## 4. Fields and forms

| Instead of | Call (Leptos / maud) |
|---|---|
| an `input type=color` in a hand-made label, with an "automatic" box and a fallback | `<ColorField label bind=RwSignal<Option<String>> automatic=true fallback=".." name>` (`None` is automatic; a post carries `name` and `name_auto`) / `Field::color(name, label).automatic(lang).fallback(..)` (without a script a ticked box is automatic on the server) |
| a one-line rename field that hides its label and handles Escape with a window listener | `<TextField hide_label on_escape=Callback>`: the key stays with the field, so a `Sheet` around it does not also close |
| a play or info button beside a radio option, kept out of the label by hand | `<RadioGroup option_trailing=Callback<T, AnyView>>` / `RadioOption::trailing(..)` |
| a Save that the app keeps from working while a check runs, with a reason line of its own | `<EditorFrame can_save=Signal<bool> save_hold="..">`: Save is `aria-disabled` and stays in the Tab order, a click and Enter do nothing, the reason is read with the button |
| a Cancel of the app's own that cannot ask "Leave without saving?" | `let guard = LeaveGuard::new(dirty);` `<EditorFrame guard=guard ..>` and `guard.ask_leave(callback)` in the Cancel's handler (runs `callback` after Discard, or at once when nothing is unsaved) |
| a paged sheet whose focus the app moved back by hand | nothing: it opens on the dialog itself |

## 5. Avatars, cards, lists, rows

| Instead of | Call (Leptos / maud) |
|---|---|
| a wrapper of `ImageWithFallback` to get lazy loading in a grid of portraits (and the loss of the avatar's crop and initials) | `<Avatar lazy=true ..>` / `Avatar::new(name).lazy()` |
| a 24 px or a 36 px face drawn with an app class | `AvatarSize::XSmall` / `AvatarSize::Compact` |
| two or three overlapping faces with a ring and a "+n" | `<AvatarStack more=n label=..>` with `Avatar` children / `AvatarStack::new(lang).face(..).more(n)`. The page cuts the list itself (`take(n)`) |
| initials of a name that starts with a quote or a bracket | nothing: `initials()` takes the first letter or digit of a word |
| a library grid of link cards built from a `Tile` and a hand-made cover | `<CoverTiles label><CoverTile href title about cover badges tint /></CoverTiles>` / `cover_tiles_labelled(label, [CoverTile::new(title, href, cover).about(..).badges(..)])`. The cover is an `Avatar` at `AvatarSize::Fill` or an `ImageWithFallback` with `fill`, `decorative` (the card is named by its title) |
| a `dl.kv` written by hand, or a grid of figures made of `div`s | `<KeyValueList items columns>` / `key_value_list(pairs, columns)` (`columns` 2 to 4 is a grid of at most that many columns, each at least 12 rem) |
| an icon in a row's `children` with `pointer-events: none` so the tap reaches the row | `<Row end_icon=Icon::Heart end_label="Liked">` / `Row::end_icon(icon, label)`: the icon sits inside `span.row-value`, the row's link covers it, a screen reader hears the label |
| a `Row`'s link and an `ActionMenu` in its `actions` | works as is: an open menu is above the rows after it |

The maud `Avatar` has no fallback to initials when a picture fails, no colour and no crop (they need
a script and the CSSOM); `CoverTile` `tint` is Leptos only (the CSP forbids a `style` attribute), a
page that wants a colour behind a cover styles it in its own stylesheet.

## 6. The maud twins of the browse widgets

| Instead of | Call (maud) |
|---|---|
| a hand-written chip row with icons or icon-only toggles in a server form | `ChoiceChips::check(legend, name)` or `::radio(..)` with `.chip(ChoiceChip::new(value, text).icon(Icon::..))` and `.icons_only()`: 44 px round toggles, named by their text, posted as before |
| an infinite-scroll script of the app's own | `ScrollMore::new(lang, next_href).list("list-id")` after the list, and `<script src="/aba/aba-more.js" defer>` (`theme::MORE_PATH`): the link is the page without the script; with it the next page is appended when the element nears the window, and the link goes away when none is left. Put the list's rows in an element with that id |
| previous and next links with key and swipe code for a detail page | `Pager::new(lang, previous, next).position(i, n)` and `<script src="/aba/aba-pager.js" defer>` (`theme::PAGER_PATH`): the arrow keys and a quick swipe follow the links; a text field, a slider, a radio group, a menu, a scrolling region, a media element and an open dialog keep their keys |

Both scripts are external files that write no HTML and set no style, so they run under the
production CSP; without them the links are normal links. `theme::router` serves them. A maud
`Sheet` does not exist: a page that steps through items uses `Pager`.

## 7. The browser-test harness

`aba_browser_tests::Session` has `hover`, `move_mouse`, `tap`, `touch_click`, `swipe`, `swipe_as`,
`middle` and `add_init_script`. An app's own browser test that kept a local copy of one of them
deletes it. `touch_click` is for a control that opens on a click: headless Chrome's tap sends no
click, so it sends the touch pointer events and then the click.

## 8. Check before the promote

Same as the earlier moves: the app's own tests, its browser tests, a look at the pages with a menu,
a colour field, a stack of faces or a wrapped chip at 320 and 390 px in both colour schemes and in
forced-colors, once with the keyboard only (open a menu with the arrow keys, Escape, focus back on
the trigger) and once with a touch emulation (a tap opens a menu, a tap elsewhere closes it).
