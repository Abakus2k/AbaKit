//! The gallery pages of 0.9.0 for the buttons that open something and the action menu: a button
//! with `expanded` and `haspopup`, an icon link, the file picker (`/widgets/buttons-v090`) and the
//! action menu in its places (`/widgets/menu`). `pages(area)` returns the pages this file adds to
//! `area`; `mod.rs` appends them to the area's own pages.
//!
//! A state that is the example of a fixture (tests/contract/buttons/) keeps the fixture's names
//! and texts, so the browser tests compare the live markup. What the demos did is written into
//! `data-*` attributes and lists, which the browser tests read.

use aba_ui::*;
use leptos::prelude::*;

use super::{Area, Frame, PageDef, state};

/// The pages this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Widgets => vec![
            PageDef {
                slug: "buttons-v090",
                title: "Buttons that open something, icon link, file picker",
                about: "0.9.0: a button and an icon button with `expanded` and `haspopup`; an icon-only link; a button that picks files (also the camera).",
                frame: Frame::Gallery,
                view: buttons_v090,
            },
            PageDef {
                slug: "menu",
                title: "Action menu",
                about: "0.9.0: a menu of actions behind an icon button (arrow keys, Escape, outside tap, focus back), in a row's end and start, with a trigger of the app's own, held by the app, and inside a sheet.",
                frame: Frame::Gallery,
                view: menu_page,
            },
        ],
        _ => Vec::new(),
    }
}

fn text(s: &str) -> String {
    s.to_string()
}

// ---- buttons ---------------------------------------------------------------------------------

fn buttons_v090() -> AnyView {
    // A button that opens a panel of the page.
    let panel = RwSignal::new(false);
    let toggle_panel = Callback::new(move |()| panel.update(|on| *on = !*on));
    // An icon button that opens a popup.
    let popup = RwSignal::new(false);
    let toggle_popup = Callback::new(move |()| popup.update(|on| *on = !*on));
    // The icon links count their clicks (the navigation itself goes to a hash).
    let link_clicks = RwSignal::new(0_u32);
    let on_link = Callback::new(move |()| link_clicks.update(|n| *n += 1));
    // The file pickers log what they got.
    let audio = RwSignal::new(Vec::<String>::new());
    let photos = RwSignal::new(Vec::<String>::new());
    let busy = RwSignal::new(false);
    let log_of = |into: RwSignal<Vec<String>>| {
        Callback::new(move |files: Vec<web_sys::File>| {
            into.update(|lines| {
                lines.push(
                    files
                        .iter()
                        .map(|f| format!("{} {}", f.name(), f.size()))
                        .collect::<Vec<_>>()
                        .join(", "),
                );
            });
        })
    };
    let lines = |from: RwSignal<Vec<String>>| {
        move || {
            from.get()
                .into_iter()
                .map(|line| view! { <li>{line}</li> })
                .collect_view()
        }
    };
    view! {
        {state(
            "button-expanded",
            view! {
                <div class="btn-row">
                    <Button label="Add" haspopup=Haspopup::Dialog expanded=false />
                    <Button label="Options" haspopup=Haspopup::Menu expanded=true />
                    <Button label="Filters" expanded=true />
                </div>
            },
        )}
        {state(
            "button-toggle-panel",
            view! {
                <div class="btn-row">
                    <Button
                        label="Add an ingredient"
                        icon=Icon::Plus
                        expanded=panel
                        on_click=toggle_panel
                    />
                </div>
                <p data-panel=move || panel.get().to_string()>
                    {move || if panel.get() { "The picker is open." } else { "The picker is closed." }}
                </p>
            },
        )}
        {state(
            "icon-button-menu",
            view! {
                <div class="btn-row">
                    <IconButton
                        icon=Icon::DotsVertical
                        label="More actions"
                        haspopup=Haspopup::Menu
                        expanded=popup
                        on_click=toggle_popup
                    />
                </div>
                <p data-popup=move || popup.get().to_string()>
                    {move || if popup.get() { "open" } else { "closed" }}
                </p>
            },
        )}
        {state(
            "icon-links",
            view! {
                <div class="btn-row">
                    <IconLinkButton href="#back" icon=Icon::Back label="All recipes" on_click=on_link />
                    <IconLinkButton href="#new" icon=Icon::Plus label="New recipe" on_click=on_link />
                </div>
                <p data-link-clicks=move || link_clicks.get().to_string()>
                    {move || format!("{} clicks", link_clicks.get())}
                </p>
            },
        )}
        {state(
            "file-pickers",
            view! {
                <div class="btn-row">
                    <FilePicker
                        label="Choose an audio file"
                        icon=Icon::SoundFile
                        accept="audio/*"
                        disabled=busy
                        on_files=log_of(audio)
                    />
                    <FilePicker
                        label="Take a photo"
                        icon=Icon::Camera
                        accept="image/*"
                        capture=CameraSide::Environment
                        multiple=true
                        kind=ButtonKind::Primary
                        on_files=log_of(photos)
                    />
                    <Button
                        label="Busy"
                        pressed=busy
                        on_click=Callback::new(move |()| busy.update(|on| *on = !*on))
                    />
                </div>
                <ul data-log="audio">{lines(audio)}</ul>
                <ul data-log="photos">{lines(photos)}</ul>
            },
        )}
        {state(
            "file-picker-default",
            view! {
                <div class="btn-row">
                    <FilePicker on_files=Callback::new(|_files: Vec<web_sys::File>| {}) />
                </div>
            },
        )}
    }
    .into_any()
}

// ---- the menu --------------------------------------------------------------------------------

fn menu_page() -> AnyView {
    let chosen = RwSignal::new(String::new());
    let pick = move |what: &'static str| Callback::new(move |()| chosen.set(what.to_string()));
    let soup_items = move || {
        vec![
            MenuItem::new("Edit", pick("edit")).icon(Icon::Edit),
            MenuItem::new("Export", pick("export")).icon(Icon::Download),
            MenuItem::new("Archive", pick("archive")).disabled(true),
            MenuItem::new("Delete", pick("delete"))
                .icon(Icon::Trash)
                .danger(),
        ]
    };

    // A menu the app holds.
    let held = RwSignal::new(false);
    // A trigger of the app's own.
    let own = use_menu();
    let own_items = vec![
        MenuItem::new("New recipe", pick("new")),
        MenuItem::new("Import recipes", pick("import")),
    ];
    // A menu inside a sheet.
    let sheet = RwSignal::new(false);
    view! {
        {state(
            "chosen",
            view! { <p data-chosen=move || chosen.get()>{move || format!("Chosen: {}", chosen.get())}</p> },
        )}
        {state(
            "menu-end",
            view! {
                <CardHead title="Tomato soup" level=3>
                    <ActionMenu
                        trigger_label="More actions for Tomato soup"
                        items=soup_items()
                    />
                </CardHead>
            },
        )}
        {state(
            "menu-start",
            view! {
                <div class="btn-row">
                    <ActionMenu trigger_label="More actions at the start" items=soup_items() />
                    <span>"A menu at the start of its row"</span>
                </div>
            },
        )}
        {state(
            "menu-own-trigger",
            view! {
                <MenuAnchor menu=own>
                    <Button
                        label="Add"
                        icon=Icon::Plus
                        id=own.trigger_id()
                        haspopup=Haspopup::Menu
                        expanded=own.is_open()
                        on_click=Callback::new(move |()| own.toggle())
                    />
                    <MenuList menu=own items=own_items />
                </MenuAnchor>
            },
        )}
        {state(
            "menu-held",
            view! {
                <div class="btn-row">
                    <ActionMenu
                        trigger_label="Held menu"
                        items=soup_items()
                        open=held
                        place=MenuPlace::Above
                    />
                    <Button
                        label="Close it"
                        on_click=Callback::new(move |()| held.set(false))
                    />
                </div>
                <p data-held=move || held.get().to_string()>
                    {move || if held.get() { "held open" } else { "held closed" }}
                </p>
            },
        )}
        {state(
            "menu-in-sheet",
            view! {
                <button class="btn" type="button" data-open="menu-sheet" on:click=move |_| sheet.set(true)>
                    {text("Open the sheet")}
                </button>
                <Sheet open=sheet title="A sheet with a menu">
                    <p>"The menu below closes on Escape; the sheet stays."</p>
                    <ActionMenu trigger_label="Sheet menu" items=soup_items() />
                </Sheet>
            },
        )}
        {state(
            "menu-in-rows",
            view! {
                <RowList label="Linked rows with a menu each">
                    <Row
                        title="Tomato soup"
                        link="#menu-in-rows"
                        actions=move || view! {
                            <ActionMenu trigger_label="More actions for Tomato soup row" items=soup_items() />
                        }
                    />
                    <Row
                        title="Pea soup"
                        link="#menu-in-rows"
                        actions=move || view! {
                            <ActionMenu trigger_label="More actions for Pea soup row" items=soup_items() />
                        }
                    />
                    <Row
                        title="Onion soup"
                        link="#menu-in-rows"
                        actions=move || view! {
                            <ActionMenu trigger_label="More actions for Onion soup row" items=soup_items() />
                        }
                    />
                </RowList>
            },
        )}
        {state(
            "menu-last",
            view! {
                <p>"The last state of the page: scroll it to the bottom of the window and the menu opens upwards."</p>
                <ActionMenu trigger_label="Menu at the bottom" items=soup_items() />
            },
        )}
    }
    .into_any()
}
