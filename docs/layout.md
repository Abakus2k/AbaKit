# One layout for every app

A person who knows one app knows the next: the navigation, the settings, a screen's title and the
way back are in the same place, and nothing moves under a finger. The rules below say where.
Each one ends with who checks it: **(page check)** reads the HTML, without a browser
(`aba_contract::layout`), **(browser check)** measures the running app
(`aba_browser_tests::layout`), and **(reviewer)** is read by a person. How to run the checks:
[testing-an-app.md](testing-an-app.md), "Does it follow the layout?".

**Frame and navigation**

1. The app uses the kit's frame: the bar at the bottom on a phone, the list on the left from 900 px.
   (browser check)
2. The phone's bar has at most five places. With more entries the first four stay and the rest go
   into the kit's More menu (`five_places`). (page check, browser check)
3. Every entry has an icon and one short word, in the same order on phone and desktop. (page check)
4. The first entry is the start screen, at `/`. (page check)
5. "More" is only the kit's menu. No page and no entry is called More. (page check)
6. Settings are the last entry, at `/settings`, with the kit's word and the gear
   (`NavLink::settings()`). (page check)

**Settings**

7. The page's order: the app's own settings, theme, language, data, delete everything, about. What the
   app does not have is left out, and last the usage log, where there is one. (reviewer)
8. A setting saves at once, without a button. (reviewer)

**A screen's head**

9. A screen has one visible title at the top left. It names the screen, not the app.
   (page check, browser check)
10. A screen that is not in the navigation has a back link above its title: an arrow and the name of
   the screen it leads to. That screen's entry stays marked in the navigation (`current_under`).
   (page check, browser check)
11. The action for the whole screen stands in the head. One main button; further ones go into a menu.
   (reviewer)
12. An action for one card stays in that card. (reviewer)

**States and messages**

13. Loading shows the kit's spinner, at the app's start too. Empty says what is missing and offers
   the next step. An error stands where the content would be, with "Try again". (reviewer)
14. An app that works offline switches on the frame's offline line. (reviewer)
15. Short messages come from the bottom; from the top only where a text box or a dock sits at the
   bottom. (reviewer)
16. What comes and goes has its room from the start: nothing moves under a finger. (reviewer)

**Forms and dialogs**

17. Save first, then Cancel, at the end of the form. Delete stands apart from them. (reviewer)
18. A small form opens in a sheet; a long one has a screen of its own with the kit's save bar.
   (reviewer)
19. Nothing is deleted, reset or handed in on one tap: the app asks first or offers Undo. (reviewer)

**Width**

20. A page is 980 px wide; a dashboard or a tool with a large view uses the wide page. A data app may
   be compact. Nothing scrolls sideways. (browser check: sideways scrolling; reviewer: the width)

## What may differ, and what stays the same then

- **A chat** may hide the phone's bar. It keeps a way out at the top left with the name of the
  list, and toasts at the top.
- **A player or a timer** that is watched from a distance may hide the navigation while it runs. The
  way out is at the top left and asks if something would be lost.
- **A full-screen editor** hides the bar. Cancel is at the top left, Save at the top right.
- **A live dashboard** may be exactly one screen high on a phone (`one_screen`) and may hide the
  title (`hide_title`) if the strip or the marked tab names the view. Frame, bar and settings stay.
- **A switch that filters the whole app** may stand above the title, at the same place on every
  page.
- Nothing else. A page that differs is named in the app's layout test, with its reason.

## How to write it

A client app: one frame around every page, the title and the way back in the page itself.

```rust
let nav = five_places(vec![
    NavLink::new("/", "Week").with_icon(Icon::Calendar),
    NavLink::new("/recipes", "Recipes").with_icon(Icon::Book),
    NavLink::settings(),
]);
view! {
    <AppFrame app="Pantry" lang=Lang::English nav=nav path=path>
        // The page of one recipe, at /recipes/7: its entry stays marked.
        <Page>
            <PageHead title="Pancakes" back=("Recipes", "/recipes") />
        </Page>
    </AppFrame>
}
```

A server app, with the same pieces in maud:

```rust
const NAV: &[NavItem] = &[
    NavItem::new("/", "Week").icon(Icon::Calendar),
    NavItem::new("/recipes", "Recipes").icon(Icon::Book),
    NavItem::settings(Lang::English),
];
const SHELL: DenseShell = Shell { app: "Pantry", nav: &[], head: PreEscaped("") }
    .menu(NAV)
    .five_places();

SHELL.page_in(Language::English, "Pancakes", "/recipes/7", html! {
    (PageHead::new(Lang::English, "Pancakes").back("Recipes", "/recipes"))
})
```
