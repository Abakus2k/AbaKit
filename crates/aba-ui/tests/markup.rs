//! The widgets rendered to HTML on the host: their markup, the classes aba-theme.css styles,
//! and the shell against aba-kit's maud shell.
//!
//! Two things differ between equal pages without meaning anything, so [`norm`] takes them out
//! before comparing: Leptos writes `<!>` where an optional part is empty (a hydration marker, a
//! comment to the browser), and it writes `class` after the other attributes of a tag. The
//! order of attributes means nothing in HTML; [`norm`] sorts them.

use std::collections::BTreeSet;

use aba_kit::{Language, theme as maud_theme};
use aba_ui::*;
use leptos::prelude::*;

/// `markup` without Leptos' empty markers and with each start tag's attributes in name order.
fn norm(markup: &str) -> String {
    let markup = markup.replace("<!>", "");
    let mut out = String::with_capacity(markup.len());
    let mut rest = markup.as_str();
    while let Some(start) = rest.find('<') {
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        let end = rest.find('>').expect("a closed tag");
        let tag = &rest[1..end];
        rest = &rest[end + 1..];
        if tag.starts_with('/') || tag.starts_with('!') {
            out.push_str(&format!("<{tag}>"));
            continue;
        }
        // Split into name and attributes; a quoted value holds no `"` (it is escaped).
        let (name, mut attrs) = tag.split_once(' ').unwrap_or((tag, ""));
        let mut list = Vec::new();
        while !attrs.trim().is_empty() {
            attrs = attrs.trim_start();
            let stop = attrs.find([' ', '=']).unwrap_or(attrs.len());
            if attrs[stop..].starts_with("=\"") {
                let close = attrs[stop + 2..].find('"').expect("a closed value") + stop + 2;
                list.push(attrs[..=close].to_string());
                attrs = &attrs[close + 1..];
            } else {
                list.push(attrs[..stop].to_string());
                attrs = &attrs[stop..];
            }
        }
        list.sort();
        out.push('<');
        out.push_str(name);
        for attr in list {
            out.push(' ');
            out.push_str(&attr);
        }
        out.push('>');
    }
    out.push_str(rest);
    out
}

/// Renders `view` inside a fresh reactive owner, normalised.
fn html<V: IntoView + 'static>(view: impl FnOnce() -> V) -> String {
    let owner = Owner::new();
    owner.with(|| norm(&view().into_view().to_html()))
}

/// The classes a piece of markup uses.
fn classes(markup: &str) -> BTreeSet<String> {
    markup
        .split("class=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .flat_map(str::split_whitespace)
        .map(str::to_string)
        .collect()
}

/// The value of the first `name="..."` in `markup`.
fn attr(markup: &str, name: &str) -> String {
    markup
        .split(&format!(" {name}=\""))
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .unwrap_or_else(|| panic!("no {name} in {markup}"))
        .to_string()
}

#[track_caller]
fn assert_has(markup: &str, part: &str) {
    let part = norm(part);
    assert!(markup.contains(&part), "missing\n{part}\nin\n{markup}");
}

/// The body of a maud page.
fn maud_body(page: &str) -> &str {
    let start = page.find("<body>").expect("a body") + "<body>".len();
    let end = page.rfind("</body>").expect("the body's end");
    &page[start..end]
}

const MAUD_SHELL: maud_theme::Shell = maud_theme::Shell {
    app: "Planner",
    nav: &[
        maud_theme::NavLink {
            href: "/",
            label: "Today",
        },
        maud_theme::NavLink {
            href: "/tasks",
            label: "Tasks",
        },
    ],
    head: maud::PreEscaped(""),
};

fn leptos_shell(path: &'static str, skip: &'static str, nav_label: &'static str) -> String {
    html(move || {
        view! {
            <Shell
                app="Planner"
                nav=vec![NavLink::new("/", "Today"), NavLink::new("/tasks", "Tasks")]
                path=path.to_string()
                skip_label=skip
                nav_label=nav_label
            >
                <Page>
                    <h1>"Tasks"</h1>
                </Page>
            </Shell>
        }
    })
}

#[test]
fn the_shell_is_the_maud_shells_body() {
    for path in ["/tasks/42", "/", "/elsewhere"] {
        let content = || maud::html! { h1 { "Tasks" } };
        // English: the Leptos defaults.
        let maud_page = MAUD_SHELL
            .page_in(Language::English, "Tasks", path, content())
            .into_string();
        let leptos = leptos_shell(path, "Skip to content", "Main navigation");
        assert_eq!(leptos, norm(maud_body(&maud_page)), "English, {path}");
        // German: the words the app passes.
        let maud_page = MAUD_SHELL.page("Aufgaben", path, content()).into_string();
        let leptos = leptos_shell(path, "Zum Inhalt springen", "Hauptnavigation");
        assert_eq!(leptos, norm(maud_body(&maud_page)), "German, {path}");
    }
    // The comparison sees a difference: another current tab is another page.
    let maud_page = MAUD_SHELL
        .page_in(
            Language::English,
            "Tasks",
            "/",
            maud::html! { h1 { "Tasks" } },
        )
        .into_string();
    let leptos = leptos_shell("/tasks", "Skip to content", "Main navigation");
    assert_ne!(leptos, norm(maud_body(&maud_page)));
}

#[test]
fn the_normaliser_only_sorts_attributes_and_drops_markers() {
    assert_eq!(
        norm(r#"<a href="/x" class="b c" hidden>t<!></a><br><!-- c -->"#),
        r#"<a class="b c" hidden href="/x">t</a><br><!-- c -->"#
    );
    assert_eq!(norm("plain text"), "plain text");
}

#[test]
fn the_shell_takes_icons_an_own_rule_and_more_classes() {
    fn also_archive(href: &str, path: &str) -> bool {
        nav_active(href, path) || (href == "/tasks" && path.starts_with("/archive"))
    }
    let page = html(|| {
        view! {
            <Shell
                app="Planner"
                nav=vec![
                    NavLink::new("/", "Today").with_icon(Icon::Calendar),
                    NavLink::new("/tasks", "Tasks").with_icon(Icon::Check),
                ]
                path="/archive/3".to_string()
                current=also_archive
                brand_icon=Icon::Pot
                class="wide"
            >
                <Page>"x"</Page>
            </Shell>
        }
    });
    let pot = html(|| icon(Icon::Pot));
    let check = html(|| icon(Icon::Check));
    assert_has(&page, r#"<div class="shell wide">"#);
    assert!(
        page.contains(&format!(
            r#"<a class="brand" href="/">{pot}<span>Planner</span></a>"#
        )),
        "{page}"
    );
    assert!(
        page.contains(&format!(
            r#"<a aria-current="page" class="nav-link" href="/tasks">{check}<span class="nav-label">Tasks</span></a>"#
        )),
        "{page}"
    );
    assert_eq!(page.matches("aria-current").count(), 1, "{page}");
}

#[test]
fn an_icon_is_inline_svg_with_one_path_per_stroke_group() {
    assert_eq!(
        html(|| icon(Icon::Close)),
        norm(
            r#"<svg class="icon" viewBox="0 0 24 24" aria-hidden="true" focusable="false"><path d="M18 6L6 18M6 6l12 12"></path></svg>"#
        )
    );
    for which in Icon::ALL {
        let markup = html(move || icon(which));
        assert_eq!(
            markup.matches("<path d=").count(),
            which.paths().len(),
            "{which:?}"
        );
    }
}

/// Toasts of every kind in an area at the top.
fn toast_markup() -> String {
    html(|| {
        let toasts = Toasts::new().with_dismiss_label("Close message");
        provide_context(toasts);
        toasts.info("Saved.");
        toasts.error_with_details("Not saved.", vec!["Name is empty.".into()]);
        toasts.with_action("Deleted.", "Undo", || {}, 10_000);
        view! { <ToastArea place=ToastPlace::Top /> }
    })
}

#[test]
fn a_toast_has_its_text_details_action_and_x() {
    let area = toast_markup();
    let close = html(|| icon(Icon::Close));
    let x = norm(&format!(
        r#"<button class="icon-btn" type="button" aria-label="Close message">{close}</button>"#
    ));
    let expected = norm(&format!(
        concat!(
            r#"<div class="toasts top" role="status" aria-live="polite">"#,
            r#"<div class="toast"><div class="toast-text"><p>Saved.</p></div>{x}</div>"#,
            r#"<div class="toast error"><div class="toast-text"><p>Not saved.</p><ul><li>Name is empty.</li></ul></div>{x}</div>"#,
            r#"<div class="toast"><div class="toast-text"><p>Deleted.</p></div><button class="toast-action" type="button">Undo</button>{x}</div>"#,
            r#"</div>"#
        ),
        x = x
    ));
    assert_eq!(area, expected);
    // The drag moves a toast through CSSOM only while a finger drags: no style attribute.
    assert!(!area.contains("style="), "{area}");
    // The default place is the bottom: no modifier class.
    let bottom = html(|| {
        provide_context(Toasts::new());
        view! { <ToastArea /> }
    });
    assert_eq!(
        bottom,
        norm(r#"<div class="toasts" role="status" aria-live="polite"></div>"#)
    );
}

#[test]
fn the_stack_keeps_the_newest_and_the_undo() {
    let owner = Owner::new();
    owner.with(|| {
        let toasts = Toasts::new().with_config(ToastConfig {
            max_shown: 2,
            ..ToastConfig::default()
        });
        let undo = toasts.with_action("Deleted.", "Undo", || {}, 10_000);
        toasts.info("One.");
        let last = toasts.info("Two.");
        let ids: Vec<u64> = toasts.current().iter().map(|t| t.id).collect();
        assert_eq!(ids, [undo, last]);
        toasts.dismiss(undo);
        assert_eq!(toasts.current().len(), 1);
    });
}

#[test]
fn a_sheet_is_a_dialog_with_head_body_and_its_own_toasts() {
    let open_sheet = html(|| {
        provide_context(Toasts::new());
        let open = RwSignal::new(true);
        view! {
            <Sheet open title="Edit" close_label="Schließen">
                <p>"Body"</p>
            </Sheet>
        }
    });
    let id = attr(&open_sheet, "aria-labelledby");
    assert!(id.starts_with("sheet-title-"), "{open_sheet}");
    let close = html(|| icon(Icon::Close));
    assert_eq!(
        open_sheet,
        norm(&format!(
            concat!(
                r#"<dialog class="sheet" aria-labelledby="{id}"><div class="sheet-inner">"#,
                r#"<header class="sheet-head"><h2 id="{id}">Edit</h2>"#,
                r#"<button class="icon-btn" type="button" aria-label="Schließen">{close}</button></header>"#,
                r#"<div class="sheet-body"><p>Body</p></div>"#,
                r#"<div class="toasts in-sheet" role="status" aria-live="polite"></div>"#,
                r#"</div></dialog>"#
            ),
            id = id,
            close = close,
        ))
    );
    // Closed: no content is built and no toast area; the default close label is English.
    let closed = html(|| {
        provide_context(Toasts::new());
        let open = RwSignal::new(false);
        view! { <Sheet open title="Edit"><p>"Body"</p></Sheet> }
    });
    assert!(
        closed.ends_with(r#"<div class="sheet-body"></div></div></dialog>"#),
        "{closed}"
    );
    assert!(closed.contains(r#"aria-label="Close""#), "{closed}");
    // Without the app's toasts: no toast area either.
    let no_toasts = html(|| {
        let open = RwSignal::new(true);
        view! { <Sheet open title="Edit"><p>"Body"</p></Sheet> }
    });
    assert!(
        no_toasts.ends_with(r#"<div class="sheet-body"><p>Body</p></div></div></dialog>"#),
        "{no_toasts}"
    );
}

#[test]
fn a_confirm_sheet_asks_with_cancel_and_the_danger_button() {
    let sheet = html(|| {
        let open = RwSignal::new(true);
        view! {
            <ConfirmSheet
                open
                title="Delete the list?"
                text="It cannot be undone."
                confirm_label="Delete"
                on_confirm=Callback::new(|_| {})
            />
        }
    });
    assert_has(
        &sheet,
        concat!(
            r#"<div class="sheet-body"><p>It cannot be undone.</p><div class="btn-row">"#,
            r#"<button class="btn" type="button">Cancel</button>"#,
            r#"<button class="btn danger" type="button">Delete</button></div></div>"#
        ),
    );
    let primary = html(|| {
        let open = RwSignal::new(true);
        view! {
            <ConfirmSheet
                open
                title="Send?"
                text="To all."
                danger=false
                busy=true
                on_confirm=Callback::new(|_| {})
            />
        }
    });
    assert_has(
        &primary,
        r#"<button class="btn primary" type="button" disabled>Confirm</button>"#,
    );
}

#[test]
fn spinner_and_error_box() {
    assert_eq!(
        html(|| view! { <Spinner /> }),
        norm(
            r#"<div class="loading" role="status"><span class="spinner" aria-hidden="true"></span><span>Loading …</span></div>"#
        )
    );
    assert_has(
        &html(|| view! { <Spinner label="Lädt …" /> }),
        "<span>Lädt …</span>",
    );
    let error = html(|| {
        view! {
            <ErrorBox
                message="Could not load."
                details=vec!["Timeout".to_string()]
                retry=Callback::new(|_| {})
            >
                <a class="btn primary" href="/">
                    "Home"
                </a>
            </ErrorBox>
        }
    });
    let warning = html(|| icon(Icon::Warning));
    let refresh = html(|| icon(Icon::Refresh));
    assert_eq!(
        error,
        norm(&format!(
            concat!(
                r#"<div class="error-box" role="alert"><p class="error-title">{warning}<span>Could not load.</span></p>"#,
                r#"<ul class="error-details"><li>Timeout</li></ul>"#,
                r#"<button class="btn" type="button">{refresh}<span>Try again</span></button>"#,
                r#"<a class="btn primary" href="/">Home</a></div>"#
            ),
            warning = warning,
            refresh = refresh
        ))
    );
    assert_eq!(
        html(|| view! { <ErrorBox message="Gone." /> }),
        norm(&format!(
            r#"<div class="error-box" role="alert"><p class="error-title">{warning}<span>Gone.</span></p></div>"#
        ))
    );
}

#[test]
fn a_stepper_disables_the_end_it_reached() {
    let stepper = html(|| {
        view! {
            <Stepper
                value=2.5
                min=1.0
                max=2.5
                step=0.5
                decimals=1
                unit="kg"
                label="Weight"
                on_change=Callback::new(|_| {})
            />
        }
    });
    let id = attr(&stepper, "aria-labelledby");
    let minus = html(|| icon(Icon::Minus));
    let plus = html(|| icon(Icon::Plus));
    assert_eq!(
        stepper,
        norm(&format!(
            concat!(
                r#"<div class="stepper" role="group" aria-labelledby="{id}">"#,
                r#"<span class="stepper-label" id="{id}">Weight</span><div class="stepper-controls">"#,
                r#"<button type="button" class="icon-btn" aria-label="Decrease">{minus}</button>"#,
                r#"<output aria-live="polite">2.5 kg</output>"#,
                r#"<button type="button" class="icon-btn" aria-label="Increase" disabled>{plus}</button>"#,
                r#"</div></div>"#
            ),
            id = id,
            minus = minus,
            plus = plus
        ))
    );
    let comma = html(|| {
        view! {
            <Stepper
                value=2.5
                min=1.0
                max=9.0
                step=0.5
                label="Gewicht"
                format=Callback::new(|v: f64| format!("{v:.1}").replace('.', ","))
                less_label="weniger"
                more_label="mehr"
                on_change=Callback::new(|_| {})
            />
        }
    });
    assert_has(&comma, r#"<output aria-live="polite">2,5</output>"#);
    assert!(
        comma.contains(r#"aria-label="weniger""#) && comma.contains(r#"aria-label="mehr""#),
        "{comma}"
    );
    assert!(!comma.contains("disabled"), "{comma}");
}

#[test]
fn segmented_and_tabs() {
    let segmented = html(|| {
        let value = RwSignal::new(2_u8);
        view! {
            <Segmented
                label="Size"
                options=vec![(1, "Small".into()), (2, "Large".into())]
                value
                hide_label=true
            />
        }
    });
    assert_eq!(
        segmented,
        norm(concat!(
            r#"<fieldset class="segmented"><legend class="sr-only">Size</legend><div class="segmented-options">"#,
            r#"<button type="button" aria-pressed="false">Small</button>"#,
            r#"<button type="button" aria-pressed="true">Large</button></div></fieldset>"#
        ))
    );
    let tabs = html(|| {
        let value = RwSignal::new('a');
        view! {
            <Tabs
                label="Texts"
                options=vec![('a', "First".into()), ('b', "Second".into())]
                value
                marked=Callback::new(|tab: char| tab == 'b')
            />
        }
    });
    assert_eq!(
        tabs,
        norm(concat!(
            r#"<div class="tabs" role="tablist" aria-label="Texts">"#,
            r#"<button type="button" role="tab" class="tab" aria-selected="true">First<span class="tab-dot" aria-hidden="true"></span></button>"#,
            r#"<button type="button" role="tab" class="tab" aria-selected="false">Second<span class="tab-dot on" aria-hidden="true"></span></button>"#,
            r#"</div>"#
        ))
    );
}

#[test]
fn the_theme_switch_offers_the_choices_in_order() {
    let all = html(|| view! { <ThemeSwitch storage_key="planner.theme" /> });
    assert_eq!(
        all,
        norm(concat!(
            r#"<fieldset class="segmented"><legend>Theme</legend><div class="segmented-options">"#,
            r#"<button type="button" aria-pressed="true">System</button>"#,
            r#"<button type="button" aria-pressed="false">Light</button>"#,
            r#"<button type="button" aria-pressed="false">Dark</button></div></fieldset>"#
        ))
    );
    let dark_first = html(|| {
        view! {
            <ThemeSwitch
                storage_key="planner.theme"
                fallback=Theme::Dark
                choices=vec![Theme::Dark, Theme::Light]
                label="Design"
                dark_label="Dunkel"
                light_label="Hell"
            />
        }
    });
    assert_has(
        &dark_first,
        concat!(
            r#"<legend>Design</legend><div class="segmented-options">"#,
            r#"<button type="button" aria-pressed="true">Dunkel</button>"#,
            r#"<button type="button" aria-pressed="false">Hell</button></div>"#
        ),
    );
}

#[test]
fn the_search_field_shows_its_clear_button_only_with_text() {
    let search = html(|| icon(Icon::Search));
    let empty = html(|| {
        let value = RwSignal::new(String::new());
        view! { <SearchField value label="Search tasks" placeholder="Search" icon=Icon::Search /> }
    });
    assert_eq!(
        empty,
        norm(&format!(
            concat!(
                r#"<div class="search-field">{search}"#,
                r#"<input class="input search" type="search" inputmode="search" enterkeyhint="search" autocomplete="off" autocapitalize="none" spellcheck="false" aria-label="Search tasks" placeholder="Search">"#,
                r#"</div>"#
            ),
            search = search
        ))
    );
    let typed = html(|| {
        let value = RwSignal::new("milk".to_string());
        view! { <SearchField value label="Search tasks" /> }
    });
    let clear = html(|| icon(Icon::Clear));
    assert!(
        typed.ends_with(&norm(&format!(
            r#"<button class="icon-btn search-clear" type="button" aria-label="Clear search" title="Clear search">{clear}</button></div>"#
        ))),
        "{typed}"
    );
    assert!(
        !typed.contains("placeholder") && !typed.contains("<svg class=\"icon\" aria"),
        "{typed}"
    );
}

#[test]
fn a_field_labels_its_control_and_names_its_lines() {
    let field = html(|| {
        let name = RwSignal::new("Ada".to_string());
        view! {
            <TextField
                label="Name"
                bind=name
                help="As it shows on the list."
                error="Too long."
                kind=TextKind::Plain
                required=true
            />
        }
    });
    let id = attr(&field, "for");
    assert!(id.starts_with("f-"), "{field}");
    assert_eq!(
        field,
        norm(&format!(
            concat!(
                r#"<div class="field-group"><label class="field" for="{id}">Name<span class="req" aria-hidden="true"> *</span></label>"#,
                r#"<input id="{id}" class="input" type="text" autocomplete="off" autocapitalize="none" spellcheck="false" aria-required="true" aria-invalid="true" aria-describedby="{id}-help {id}-error">"#,
                r#"<p id="{id}-help" class="hint">As it shows on the list.</p><p id="{id}-error" class="field-error">Too long.</p></div>"#
            ),
            id = id
        ))
    );

    // Prose without lines: the browser's keyboard defaults, no describedby, no star.
    let prose = html(|| {
        let text = RwSignal::new(String::new());
        view! { <TextArea label="Notes" bind=text grow=true /> }
    });
    let id = attr(&prose, "for");
    assert_eq!(
        prose,
        norm(&format!(
            concat!(
                r#"<div class="field-group"><label class="field" for="{id}">Notes</label>"#,
                r#"<textarea id="{id}" class="input grow" rows="1"></textarea></div>"#
            ),
            id = id
        ))
    );

    let number = html(|| {
        let amount = RwSignal::new("1,5".to_string());
        view! { <NumberField label="Amount" bind=amount decimal=true /> }
    });
    let id = attr(&number, "for");
    assert_has(
        &number,
        &format!(
            r#"<input id="{id}" class="input" type="text" inputmode="decimal" autocomplete="off">"#
        ),
    );
}

#[test]
fn a_select_lists_none_the_options_and_an_unknown_current_value() {
    let select = html(|| {
        let value = RwSignal::new(Some(9_i64));
        view! {
            <Select
                label="List"
                options=vec![(1_i64, "Home".to_string()), (2, "Work".to_string())]
                value
                none="None"
            />
        }
    });
    let id = attr(&select, "for");
    assert_has(
        &select,
        &format!(
            concat!(
                r#"<select id="{id}" class="input"><option value="">None</option><option value="9">9</option>"#,
                r#"<option value="1">Home</option><option value="2">Work</option></select>"#
            ),
            id = id
        ),
    );
}

#[test]
fn a_checkbox_and_a_switch() {
    let checkbox = html(|| {
        let on = RwSignal::new(true);
        view! { <Checkbox label="Remind me" bind=on /> }
    });
    let id = attr(&checkbox, "id");
    assert_eq!(
        checkbox,
        norm(&format!(
            r#"<div class="field-group"><label class="check-line"><input id="{id}" type="checkbox"><span>Remind me</span></label></div>"#
        ))
    );
    let switch = html(|| {
        let on = RwSignal::new(false);
        view! { <Checkbox label="Dark mode" bind=on switch=true help="On this device." /> }
    });
    let id = attr(&switch, "id");
    assert_eq!(
        switch,
        norm(&format!(
            concat!(
                r#"<div class="field-group"><label class="check-line toggle">"#,
                r#"<input id="{id}" type="checkbox" role="switch" aria-describedby="{id}-help">"#,
                r#"<span class="toggle-track" aria-hidden="true"></span><span>Dark mode</span></label>"#,
                r#"<p id="{id}-help" class="hint">On this device.</p></div>"#
            ),
            id = id
        ))
    );
}

/// Every widget once, in every state that adds a class.
fn every_widget() -> String {
    let mut all = toast_markup();
    all += &leptos_shell("/", "Skip", "Nav");
    all += &html(|| {
        provide_context(Toasts::new());
        let open = RwSignal::new(true);
        let text = RwSignal::new("x".to_string());
        let flag = RwSignal::new(true);
        let pick = RwSignal::new(1_u8);
        let chosen = RwSignal::new(None::<u8>);
        view! {
            <ConfirmSheet open title="T" text="Q" on_confirm=Callback::new(|_| {}) />
            <Spinner />
            <ErrorBox message="E" details=vec!["d".into()] retry=Callback::new(|_| {}) />
            <Stepper value=1.0 min=0.0 max=2.0 step=1.0 label="S" on_change=Callback::new(|_| {}) />
            <Segmented label="G" options=vec![(1, "A".into())] value=pick hide_label=true />
            <Tabs label="T" options=vec![(1, "A".into())] value=pick marked=Callback::new(|_| true) />
            <SearchField value=text label="L" icon=Icon::Search />
            <TextField label="L" bind=text error="e" help="h" required=true />
            <TextArea label="L" bind=text grow=true />
            <NumberField label="L" bind=text />
            <Select label="L" options=vec![(1_u8, "A".to_string())] value=chosen none="-" />
            <Checkbox label="L" bind=flag switch=true />
        }
    });
    all
}

#[test]
fn every_class_the_widgets_use_is_styled_by_the_theme() {
    let css = maud_theme::CSS;
    let used = classes(&every_widget());
    for class in [
        "toasts",
        "toast",
        "sheet",
        "stepper",
        "segmented",
        "tabs",
        "check-line",
        "sr-only",
    ] {
        assert!(used.contains(class), "{class} not rendered: {used:?}");
    }
    for class in &used {
        if class == "nav-label" {
            // As in the maud shell: the label needs no rule of its own.
            continue;
        }
        // A selector names it: alone, before a descendant, in a list, joined to another class,
        // with a state or an attribute.
        let styled = [" ", ",", ".", ":", "["]
            .iter()
            .any(|next| css.contains(&format!(".{class}{next}")));
        assert!(styled, "no rule for .{class}");
    }
}

#[test]
fn no_widget_writes_an_inline_style_or_script() {
    let all = every_widget();
    for forbidden in ["style=", "<script", "<style", "onclick", "javascript:"] {
        assert!(!all.contains(forbidden), "{forbidden}");
    }
}

/// The markup contract (docs/markup-contract.md): the widgets of 0.3 against their fixtures in
/// tests/contract/existing/, which their maud twins (aba-kit's `ui`) match too. The foundation
/// put in the two that already match; W1 adds every fixture of the folder once the widget is
/// changed to it, and `assert_every_fixture_tested` then lists them all.
#[test]
fn the_existing_widgets_match_the_contract() {
    let spinner = in_lang(Lang::English, || view! { <Spinner /> }.to_html());
    aba_contract::assert_fixture("existing/spinner", &spinner);
    let error = in_lang(Lang::English, || {
        view! { <ErrorBox message="Not saved." /> }.to_html()
    });
    aba_contract::assert_fixture("existing/error-box", &error);
    aba_contract::assert_csp_clean(&spinner);
    aba_contract::assert_styled(&error, maud_theme::CSS, &[]);
}
