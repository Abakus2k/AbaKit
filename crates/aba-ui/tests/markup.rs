//! The widgets of 0.3 rendered to HTML on the host: their markup,
//! the classes aba-theme.css styles, the shell against aba-kit's maud shell, and the markup
//! contract (docs/markup-contract.md section 1, fixtures in tests/contract/existing/).
//!
//! Two things differ between equal pages without meaning anything, so [`norm`] takes them out
//! before comparing: Leptos writes `<!>` where an optional part is empty (a hydration marker, a
//! comment to the browser), and it writes `class` after the other attributes of a tag. The
//! order of attributes means nothing in HTML; [`norm`] sorts them.
//!
//! Without a language provider a widget speaks German (the default); [`html_en`] renders in
//! English.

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

/// Renders `view` inside a fresh reactive owner (German, the default), normalised.
fn html<V: IntoView + 'static>(view: impl FnOnce() -> V) -> String {
    let owner = Owner::new();
    owner.with(|| norm(&view().into_view().to_html()))
}

/// Renders `view` in English, normalised.
fn html_en<V: IntoView + 'static>(view: impl FnOnce() -> V) -> String {
    in_lang(Lang::English, || norm(&view().into_view().to_html()))
}

/// Renders `view` in English as it is (for the contract, which normalises itself).
fn raw_en<V: IntoView + 'static>(view: impl FnOnce() -> V) -> String {
    in_lang(Lang::English, || view().into_view().to_html())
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
        // English: the words the app passes.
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
fn the_shells_built_in_texts_are_the_maud_shells_in_both_languages() {
    let view = || {
        view! {
            <Shell
                app="Planner"
                nav=vec![NavLink::new("/", "Today"), NavLink::new("/tasks", "Tasks")]
                path="/".to_string()
            >
                <Page>
                    <h1>"Tasks"</h1>
                </Page>
            </Shell>
        }
    };
    let content = || maud::html! { h1 { "Tasks" } };
    let german = MAUD_SHELL.page("Aufgaben", "/", content()).into_string();
    assert_eq!(html(view), norm(maud_body(&german)));
    let english = MAUD_SHELL
        .page_in(Language::English, "Tasks", "/", content())
        .into_string();
    assert_eq!(html_en(view), norm(maud_body(&english)));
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
                title="Archive"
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
    // The title goes to document.title in a browser, never into the markup.
    assert!(!page.contains("Archive"), "{page}");
}

#[test]
fn the_side_navigation_takes_section_headings_and_lines() {
    let page = html_en(|| {
        view! {
            <Shell
                app="Planner"
                nav=vec![
                    NavLink::new("/", "Today"),
                    NavLink::new("/lists", "Lists").with_heading("Planning"),
                    NavLink::new("/notes", "Notes"),
                    NavLink::new("/settings", "Settings").with_separator(),
                ]
                path="/notes".to_string()
            >
                <Page>"x"</Page>
            </Shell>
        }
    });
    assert_has(
        &page,
        concat!(
            r#"<ul class="nav-list">"#,
            r#"<li><a class="nav-link" href="/"><span class="nav-label">Today</span></a></li>"#,
            r#"<li class="nav-section"><span class="nav-heading">Planning</span></li>"#,
            r#"<li><a class="nav-link" href="/lists"><span class="nav-label">Lists</span></a></li>"#,
            r#"<li><a aria-current="page" class="nav-link" href="/notes"><span class="nav-label">Notes</span></a></li>"#,
            r#"<li class="nav-sep" role="separator" aria-hidden="true"></li>"#,
            r#"<li><a class="nav-link" href="/settings"><span class="nav-label">Settings</span></a></li>"#,
            r#"</ul>"#
        ),
    );
    // The built-in texts in English.
    assert_has(
        &page,
        r##"<a class="skip-link" href="#main">Skip to content</a>"##,
    );
    assert_has(&page, r#"<nav class="nav" aria-label="Main navigation">"#);
}

/// The `<nav>` element of a shell's markup.
fn nav_of(shell: &str) -> String {
    let start = shell.find("<nav").expect("a nav");
    let end = shell.find("</nav>").expect("the nav's end") + "</nav>".len();
    shell[start..end].to_string()
}

/// `nav` in a Leptos shell at `path`, in English, in the contract's canonical form.
fn shell_nav_en(nav: Vec<NavLink>, path: &'static str) -> String {
    let page = raw_en(move || {
        view! {
            <Shell app="Planner" nav=nav path=path.to_string()>
                <Page>"x"</Page>
            </Shell>
        }
    });
    aba_contract::norm(&nav_of(&page))
}

#[test]
fn the_navigation_with_sections_is_the_fixture() {
    let nav = shell_nav_en(
        vec![
            NavLink::new("/", "Today"),
            NavLink::new("/lists", "Lists").with_heading("Planning"),
            NavLink::new("/notes", "Notes"),
            NavLink::new("/settings", "Settings").with_separator(),
        ],
        "/notes",
    );
    aba_contract::assert_fixture("existing/shell-nav-sections", &nav);
    aba_contract::assert_csp_clean(&nav);
    aba_contract::assert_styled(&nav, maud_theme::CSS, &[]);
}

#[test]
fn the_more_tab_is_the_fixture_and_only_exists_with_an_entry_behind_it() {
    let nav = shell_nav_en(
        vec![
            NavLink::new("/", "Today"),
            NavLink::new("/bots", "Bots"),
            NavLink::new("/sectors", "Sectors")
                .with_heading("Explore")
                .in_more(),
            NavLink::new("/stocks", "Stocks").in_more(),
            NavLink::new("/how", "How it works").in_more(),
        ],
        "/stocks/7",
    );
    aba_contract::assert_fixture("existing/shell-nav-more", &nav);
    aba_contract::assert_csp_clean(&nav);
    aba_contract::assert_styled(&nav, maud_theme::CSS, &[]);
    // The tab bar without an entry behind More is what it was.
    let plain = shell_nav_en(vec![NavLink::new("/", "Today")], "/");
    assert!(
        !plain.contains("nav-more") && !plain.contains("nav-extra"),
        "{plain}"
    );
    // German: the built-in text of the tab.
    let german = nav_of(&html(|| {
        view! {
            <Shell app="Planner" nav=vec![NavLink::new("/a", "A").in_more()] path="/".to_string()>
                <Page>"x"</Page>
            </Shell>
        }
    }));
    assert!(
        german.contains(r#"<span class="nav-label">Mehr</span>"#),
        "{german}"
    );
    // With signs the tab has one too; the More list keeps each entry's sign.
    let signs = nav_of(&html_en(|| {
        view! {
            <Shell
                app="Planner"
                nav=vec![
                    NavLink::new("/", "Today").with_icon(Icon::Calendar),
                    NavLink::new("/a", "A").with_icon(Icon::Check).in_more(),
                ]
                path="/".to_string()
            >
                <Page>"x"</Page>
            </Shell>
        }
    }));
    let dots = html(|| icon(Icon::DotsHorizontal));
    assert_has(
        &signs,
        &format!(
            r#"<summary class="nav-link">{dots}<span class="nav-label">More</span></summary>"#
        ),
    );
    assert_eq!(
        signs.matches(&html(|| icon(Icon::Check))).count(),
        2,
        "{signs}"
    );
    // An own label for the tab.
    let own = nav_of(&html(|| {
        view! {
            <Shell
                app="Planner"
                nav=vec![NavLink::new("/a", "A").in_more()]
                path="/".to_string()
                more_label="Weiteres"
            >
                <Page>"x"</Page>
            </Shell>
        }
    }));
    assert!(
        own.contains(r#"<span class="nav-label">Weiteres</span>"#),
        "{own}"
    );
}

#[test]
fn the_settings_word_follows_the_language() {
    let owner = Owner::new();
    owner.with(|| {
        let lang = RwSignal::new(Lang::German);
        provide_lang(lang);
        let render = || {
            view! {
                <Shell app="Planner" nav=vec![NavLink::settings()] path="/".to_string()>
                    <Page>"x"</Page>
                </Shell>
            }
            .into_view()
            .to_html()
        };
        assert!(render().contains(">Einstellungen</span>"));
        lang.set(Lang::English);
        assert!(render().contains(">Settings</span>"));
    });
}

#[test]
fn an_entry_takes_a_parent_path_or_a_rule_of_its_own() {
    fn view_b(path: &str) -> bool {
        path == "/stonks?view=b"
    }
    fn view_a(path: &str) -> bool {
        path == "/stonks?view=a"
    }
    let nav = shell_nav_en(
        vec![
            NavLink::new("/tasks", "Tasks").current_under("/archive"),
            NavLink::new("/stonks?view=a", "View A").current_when(view_a),
            NavLink::new("/stonks?view=b", "View B").current_when(view_b),
        ],
        "/stonks?view=b",
    );
    aba_contract::assert_fixture("existing/shell-nav-current", &nav);
    // A sub-page marks its parent tab; the tab's own path still does.
    for path in ["/tasks", "/tasks/4", "/archive", "/archive/3"] {
        let nav = shell_nav_en(
            vec![
                NavLink::new("/", "Today"),
                NavLink::new("/tasks", "Tasks").current_under("/archive"),
            ],
            path,
        );
        assert!(
            nav.contains(r#"<a aria-current="page" class="nav-link" href="/tasks">"#),
            "{path}: {nav}"
        );
        assert_eq!(nav.matches("aria-current").count(), 1, "{path}");
    }
    let elsewhere = shell_nav_en(
        vec![NavLink::new("/tasks", "Tasks").current_under("/archive")],
        "/archived",
    );
    assert!(!elsewhere.contains("aria-current"), "{elsewhere}");
    // An entry's rule beats the shell's: here `/` would match nothing else.
    let own = shell_nav_en(vec![NavLink::new("/", "Today").current_when(view_a)], "/");
    assert!(!own.contains("aria-current"), "{own}");
}

#[test]
fn both_twins_write_the_navigation_alike_in_both_languages() {
    const MENU: &[maud_theme::NavItem] = &[
        maud_theme::NavItem::new("/", "Today"),
        maud_theme::NavItem::new("/lists", "Lists").heading("Planning"),
        maud_theme::NavItem::new("/tasks", "Tasks").current_under(&["/archive"]),
        maud_theme::NavItem::new("/settings", "Settings")
            .separator()
            .in_more(),
        maud_theme::NavItem::new("/about", "About").in_more(),
    ];
    const SHELL: maud_theme::DenseShell = (maud_theme::Shell {
        app: "Planner",
        nav: &[],
        head: maud::PreEscaped(""),
    })
    .menu(MENU);
    let leptos = |path: &'static str| {
        move || {
            view! {
                <Shell
                    app="Planner"
                    nav=vec![
                        NavLink::new("/", "Today"),
                        NavLink::new("/lists", "Lists").with_heading("Planning"),
                        NavLink::new("/tasks", "Tasks").current_under("/archive"),
                        NavLink::new("/settings", "Settings").with_separator().in_more(),
                        NavLink::new("/about", "About").in_more(),
                    ]
                    path=path.to_string()
                >
                    <Page>"x"</Page>
                </Shell>
            }
        }
    };
    for path in ["/", "/archive/2", "/about", "/settings/x", "/nowhere"] {
        let content = || maud::html! { "x" };
        let german = SHELL.page("T", path, content()).into_string();
        assert_eq!(
            html(leptos(path)),
            norm(maud_body(&german)),
            "German, {path}"
        );
        let english = SHELL
            .page_in(Language::English, "T", path, content())
            .into_string();
        assert_eq!(
            html_en(leptos(path)),
            norm(maud_body(&english)),
            "English, {path}"
        );
    }
    the_settings_entry_is_written_alike();
    five_places_are_written_alike();
    icons_are_written_alike();
}

/// A maud shell with the menu `menu`, and `five` of [`maud_theme::DenseShell::five_places`].
fn maud_menu(
    menu: &'static [maud_theme::NavItem<'static>],
    five: bool,
) -> maud_theme::DenseShell<'static> {
    let shell = maud_theme::Shell {
        app: "Planner",
        nav: &[],
        head: maud::PreEscaped(""),
    }
    .menu(menu);
    if five { shell.five_places() } else { shell }
}

/// The body of `shell`'s page at `path` is what `leptos` renders, in both languages, at each path.
#[track_caller]
fn assert_twins(
    shell: maud_theme::DenseShell,
    paths: &[&'static str],
    leptos: impl Fn(&'static str) -> Vec<NavLink> + Copy + Send + Sync + 'static,
    brand: Option<Icon>,
) {
    for &path in paths {
        let view = move || {
            let nav = leptos(path);
            match brand {
                Some(brand) => view! {
                    <Shell app="Planner" nav=nav path=path.to_string() brand_icon=brand>
                        <Page>"x"</Page>
                    </Shell>
                }
                .into_any(),
                None => view! {
                    <Shell app="Planner" nav=nav path=path.to_string()>
                        <Page>"x"</Page>
                    </Shell>
                }
                .into_any(),
            }
        };
        let content = || maud::html! { "x" };
        let german = shell.page("T", path, content()).into_string();
        assert_eq!(html(view), norm(maud_body(&german)), "German, {path}");
        let english = shell
            .page_in(Language::English, "T", path, content())
            .into_string();
        assert_eq!(html_en(view), norm(maud_body(&english)), "English, {path}");
    }
}

fn the_settings_entry_is_written_alike() {
    use maud_theme::NavItem;
    // The word of the entry is the page's, not the one the constant was built with.
    const MENU: &[NavItem] = &[
        NavItem::new("/", "Today"),
        NavItem::settings(Language::English),
        NavItem::new("/lists", "Lists").heading("Planning"),
        NavItem::settings(Language::German),
    ];
    assert_twins(
        maud_menu(MENU, false),
        &["/", "/settings", "/settings/theme", "/lists"],
        |_| {
            vec![
                NavLink::new("/", "Today"),
                NavLink::settings(),
                NavLink::new("/lists", "Lists").with_heading("Planning"),
                NavLink::settings(),
            ]
        },
        None,
    );
}

/// Six entries, nine entries and nine with one marked by the app: the same five places.
fn five_places_are_written_alike() {
    use maud_theme::NavItem;
    const SIX: &[NavItem] = &[
        NavItem::new("/", "A"),
        NavItem::new("/b", "B"),
        NavItem::new("/c", "C"),
        NavItem::new("/d", "D"),
        NavItem::new("/e", "E"),
        NavItem::settings(Language::English),
    ];
    const NINE: &[NavItem] = &[
        NavItem::settings(Language::English),
        NavItem::new("/", "A"),
        NavItem::new("/b", "B"),
        NavItem::new("/c", "C"),
        NavItem::new("/d", "D"),
        NavItem::new("/e", "E"),
        NavItem::new("/f", "F"),
        NavItem::new("/g", "G"),
        NavItem::new("/h", "H"),
    ];
    const MARKED: &[NavItem] = &[
        NavItem::new("/", "A"),
        NavItem::new("/b", "B").in_more(),
        NavItem::new("/c", "C"),
        NavItem::new("/d", "D"),
        NavItem::new("/e", "E"),
        NavItem::new("/f", "F"),
        NavItem::new("/g", "G"),
        NavItem::new("/h", "H"),
        NavItem::settings(Language::English),
    ];
    fn named(path: &str, name: &'static str) -> NavLink {
        NavLink::new(path, name)
    }
    let six = |_: &str| {
        five_places(vec![
            named("/", "A"),
            named("/b", "B"),
            named("/c", "C"),
            named("/d", "D"),
            named("/e", "E"),
            NavLink::settings(),
        ])
    };
    let nine = |_: &str| {
        let mut nav = vec![NavLink::settings(), named("/", "A")];
        nav.extend(
            [
                ("/b", "B"),
                ("/c", "C"),
                ("/d", "D"),
                ("/e", "E"),
                ("/f", "F"),
                ("/g", "G"),
                ("/h", "H"),
            ]
            .map(|(path, name)| named(path, name)),
        );
        five_places(nav)
    };
    let marked = |_: &str| {
        let mut nav = vec![named("/", "A"), named("/b", "B").in_more()];
        nav.extend(
            [
                ("/c", "C"),
                ("/d", "D"),
                ("/e", "E"),
                ("/f", "F"),
                ("/g", "G"),
                ("/h", "H"),
            ]
            .map(|(path, name)| named(path, name)),
        );
        nav.push(NavLink::settings());
        five_places(nav)
    };
    let paths = ["/", "/e", "/settings", "/nowhere"];
    assert_twins(maud_menu(SIX, true), &paths, six, None);
    assert_twins(maud_menu(NINE, true), &paths, nine, None);
    assert_twins(maud_menu(MARKED, true), &paths, marked, None);
    // The rule did something: without the wish all six are tabs.
    let open = maud_menu(SIX, false).page("T", "/", maud::html! {});
    assert!(!open.into_string().contains("nav-more"));
}

fn icons_are_written_alike() {
    use maud_theme::NavItem;
    const MENU: &[NavItem] = &[
        NavItem::new("/", "Today").icon(Icon::Calendar),
        NavItem::new("/tasks", "Tasks").icon(Icon::Check),
        NavItem::new("/notes", "Notes").icon(Icon::Book).in_more(),
        NavItem::settings(Language::English),
    ];
    let leptos = |_: &str| {
        vec![
            NavLink::new("/", "Today").with_icon(Icon::Calendar),
            NavLink::new("/tasks", "Tasks").with_icon(Icon::Check),
            NavLink::new("/notes", "Notes")
                .with_icon(Icon::Book)
                .in_more(),
            NavLink::settings(),
        ]
    };
    assert_twins(
        maud_menu(MENU, false).brand_icon(Icon::Pot),
        &["/", "/tasks", "/notes", "/settings"],
        leptos,
        Some(Icon::Pot),
    );
}

#[test]
fn the_navigation_with_a_settings_entry_is_the_fixture() {
    let nav = shell_nav_en(
        vec![
            NavLink::new("/", "Today"),
            NavLink::settings(),
            NavLink::new("/lists", "Lists").with_heading("Planning"),
            NavLink::new("/notes", "Notes"),
        ],
        "/settings/theme",
    );
    aba_contract::assert_fixture("existing/shell-nav-settings", &nav);
    aba_contract::assert_csp_clean(&nav);
    aba_contract::assert_styled(&nav, maud_theme::CSS, &[]);
    // The gear itself (the fixture leaves the paths open).
    assert!(
        nav.contains(Icon::Gear.paths()[0]) && nav.contains(Icon::Gear.paths()[1]),
        "{nav}"
    );
}

#[test]
fn the_navigation_with_five_places_is_the_fixture() {
    let nav = shell_nav_en(
        five_places(vec![
            NavLink::new("/", "Today"),
            NavLink::new("/lists", "Lists"),
            NavLink::new("/archive", "Archive").in_more(),
            NavLink::new("/recipes", "Recipes"),
            NavLink::new("/shop", "Shop"),
            NavLink::new("/stock", "Stock"),
            NavLink::settings(),
        ]),
        "/stock",
    );
    aba_contract::assert_fixture("existing/shell-nav-five", &nav);
    aba_contract::assert_csp_clean(&nav);
    aba_contract::assert_styled(&nav, maud_theme::CSS, &[]);
}

#[test]
fn the_navigation_with_icons_is_the_fixture() {
    let page = raw_en(|| {
        view! {
            <Shell
                app="Planner"
                nav=vec![
                    NavLink::new("/", "Today").with_icon(Icon::Calendar),
                    NavLink::new("/tasks", "Tasks").with_icon(Icon::Check),
                    NavLink::new("/notes", "Notes").with_icon(Icon::Book).in_more(),
                    NavLink::settings(),
                ]
                path="/tasks".to_string()
                brand_icon=Icon::Pot
            >
                <Page>"x"</Page>
            </Shell>
        }
    });
    let nav = aba_contract::norm(&nav_of(&page));
    aba_contract::assert_fixture("existing/shell-nav-icons", &nav);
    aba_contract::assert_csp_clean(&nav);
    aba_contract::assert_styled(&nav, maud_theme::CSS, &[]);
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
        r#"<button class="icon-btn" type="button" aria-label="Close message" title="Close message">{close}</button>"#
    ));
    let expected = norm(&format!(
        concat!(
            r#"<div class="toasts top" role="status" aria-live="polite">"#,
            r#"<div class="toast"><div class="toast-text"><p>Saved.</p></div>{x}</div>"#,
            r#"<div class="toast error" role="alert"><div class="toast-text"><p>Not saved.</p><ul><li>Name is empty.</li></ul></div>{x}</div>"#,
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
    // Without a label of the app's the x speaks the app's language.
    let german = html(|| {
        let toasts = Toasts::new();
        provide_context(toasts);
        toasts.info("Gespeichert.");
        view! { <ToastArea /> }
    });
    assert!(german.contains(r#"aria-label="Ausblenden""#), "{german}");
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
        // A toast of 0 ms stays until it is dismissed.
        let sticky = toasts.show("Kept.", Vec::new(), false, None, 0);
        assert!(toasts.current().iter().any(|t| t.id == sticky));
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
                r#"<button class="icon-btn" type="button" aria-label="Schließen" title="Schließen">{close}</button></header>"#,
                r#"<div class="sheet-body"><p>Body</p></div>"#,
                r#"<div class="toasts in-sheet" role="status" aria-live="polite"></div>"#,
                r#"</div></dialog>"#
            ),
            id = id,
            close = close,
        ))
    );
    // Closed: no content is built and no toast area; the built-in close label in English.
    let closed = html_en(|| {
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
fn a_confirm_sheet_asks_with_cancel_first_and_the_danger_button() {
    let sheet = html_en(|| {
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
    let text_id = attr(&sheet, "aria-describedby");
    assert!(text_id.starts_with("sheet-text-"), "{sheet}");
    assert_has(
        &sheet,
        &format!(
            concat!(
                r#"<div class="sheet-body"><p id="{t}">It cannot be undone.</p><div class="btn-row">"#,
                r#"<button class="btn" type="button" autofocus>Cancel</button>"#,
                r#"<button class="btn danger" type="button">Delete</button></div></div>"#
            ),
            t = text_id
        ),
    );
    // German built-in texts; busy disables the confirm button and says so.
    let primary = html(|| {
        let open = RwSignal::new(true);
        view! {
            <ConfirmSheet
                open
                title="Senden?"
                text="An alle."
                danger=false
                busy=true
                on_confirm=Callback::new(|_| {})
            />
        }
    });
    assert_has(
        &primary,
        r#"<button class="btn primary" type="button" disabled aria-busy="true">Bestätigen</button>"#,
    );
    assert_has(
        &primary,
        r#"<button class="btn" type="button" autofocus>Abbrechen</button>"#,
    );
}

#[test]
fn spinner_and_error_box() {
    assert_eq!(
        html_en(|| view! { <Spinner /> }),
        norm(
            r#"<div class="loading" role="status"><span class="spinner" aria-hidden="true"></span><span>Loading …</span></div>"#
        )
    );
    // German without a provider; the app's own text wins.
    assert_has(&html(|| view! { <Spinner /> }), "<span>Lädt …</span>");
    assert_has(
        &html(|| view! { <Spinner label="Holt die Liste …" /> }),
        "<span>Holt die Liste …</span>",
    );
    let error = html_en(|| {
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
        html(|| view! { <ErrorBox message="Weg." /> }),
        norm(&format!(
            r#"<div class="error-box" role="alert"><p class="error-title">{warning}<span>Weg.</span></p></div>"#
        ))
    );
    assert_has(
        &html(|| view! { <ErrorBox message="Weg." retry=Callback::new(|_| {}) /> }),
        "<span>Erneut versuchen</span>",
    );
}

#[test]
fn a_stepper_marks_the_end_it_reached_and_keeps_its_focus() {
    let stepper = html_en(|| {
        view! {
            <Stepper
                value=2.5
                min=1.0
                max=2.5
                step=0.5
                unit="kg"
                label="Weight"
                on_change=Callback::new(|_| {})
            />
        }
    });
    let id = attr(&stepper, "aria-labelledby");
    let minus = html(|| icon(Icon::Minus));
    let plus = html(|| icon(Icon::Plus));
    // The decimals follow the step (0.5: one), with no `decimals` given.
    assert_eq!(
        stepper,
        norm(&format!(
            concat!(
                r#"<div class="stepper" role="group" aria-labelledby="{id}">"#,
                r#"<span class="stepper-label" id="{id}">Weight</span><div class="stepper-controls">"#,
                r#"<button type="button" class="icon-btn" aria-label="Decrease" title="Decrease">{minus}</button>"#,
                r#"<output aria-live="polite">2.5 kg</output>"#,
                r#"<button type="button" class="icon-btn" aria-label="Increase" title="Increase" aria-disabled="true">{plus}</button>"#,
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
    assert!(
        !comma.contains("disabled"),
        "neither end is reached: {comma}"
    );
    // German built-in names; an explicit `decimals` still wins.
    let german = html(|| {
        view! {
            <Stepper
                value=2.0
                min=2.0
                max=9.0
                step=0.25
                decimals=0
                label="Portionen"
                on_change=Callback::new(|_| {})
            />
        }
    });
    assert!(
        german.contains(r#"aria-label="Weniger""#) && german.contains(r#"aria-label="Mehr""#),
        "{german}"
    );
    assert_has(&german, r#"<output aria-live="polite">2</output>"#);
    assert_eq!(german.matches(r#"aria-disabled="true""#).count(), 1);
}

#[test]
fn a_segmented_control_is_one_tab_stop_with_classes_per_option() {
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
            r#"<button type="button" tabindex="-1" aria-pressed="false">Small</button>"#,
            r#"<button type="button" tabindex="0" aria-pressed="true">Large</button></div></fieldset>"#
        ))
    );
    // A class per option (a colour per level), a disabled control, a layout class; a value that
    // is none of the options leaves the first button as the Tab stop.
    let levels = html(|| {
        let value = RwSignal::new(9_u8);
        view! {
            <Segmented
                label="Level"
                options=vec![(1, "Low".into()), (2, "High".into())]
                value
                option_class=Callback::new(|v: u8| if v == 2 { "lvl-2".to_string() } else { String::new() })
                disabled=true
                class="wide"
            />
        }
    });
    assert_eq!(
        levels,
        norm(concat!(
            r#"<fieldset class="segmented wide"><legend>Level</legend><div class="segmented-options">"#,
            r#"<button type="button" tabindex="0" disabled aria-pressed="false">Low</button>"#,
            r#"<button type="button" class="lvl-2" tabindex="-1" disabled aria-pressed="false">High</button></div></fieldset>"#
        ))
    );
}

#[test]
fn tabs_are_the_aria_tabs_pattern_with_one_panel() {
    let tabs = html_en(|| {
        let value = RwSignal::new('a');
        view! {
            <Tabs
                label="Texts"
                options=vec![('a', "First".into()), ('b', "Second".into())]
                value
                marked=Callback::new(|tab: char| tab == 'b')
            >
                <p>"Panel"</p>
            </Tabs>
        }
    });
    let panel = attr(&tabs, "aria-controls");
    assert!(panel.starts_with("tabpanel-"), "{tabs}");
    let ids: Vec<String> = tabs
        .split(r#" id=""#)
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .filter(|id| id.starts_with("tab-"))
        .map(str::to_string)
        .collect();
    assert_eq!(ids.len(), 2, "{tabs}");
    assert_eq!(
        tabs,
        norm(&format!(
            concat!(
                r#"<div class="tabs" role="tablist" aria-label="Texts">"#,
                r#"<button type="button" role="tab" class="tab" id="{a}" aria-selected="true" aria-controls="{p}" tabindex="0">First<span class="tab-dot" aria-hidden="true"></span></button>"#,
                r#"<button type="button" role="tab" class="tab" id="{b}" aria-selected="false" aria-controls="{p}" tabindex="-1">Second<span class="tab-dot on" aria-hidden="true"></span><span class="sr-only"> (marked)</span></button>"#,
                r#"</div>"#,
                r#"<div class="tab-panel" role="tabpanel" id="{p}" aria-labelledby="{a}" tabindex="0"><p>Panel</p></div>"#
            ),
            a = ids[0],
            b = ids[1],
            p = panel
        ))
    );
    // German: the dot's words.
    let german = html(|| {
        let value = RwSignal::new(1_u8);
        view! {
            <Tabs
                label="Texte"
                options=vec![(1, "Eins".into())]
                value
                marked=Callback::new(|_| true)
            >
                "x"
            </Tabs>
        }
    });
    assert!(
        german.contains(r#"<span class="sr-only"> (markiert)</span>"#),
        "{german}"
    );
}

#[test]
fn the_theme_switch_is_a_segmented_control() {
    // The theme's widget on the segmented control: only the structure is checked here.
    let all = html(|| view! { <ThemeSwitch storage_key="planner.theme" /> });
    assert!(all.starts_with(r#"<fieldset class="segmented">"#), "{all}");
    assert_eq!(all.matches("aria-pressed=").count(), 3, "{all}");
    assert_eq!(all.matches(r#"aria-pressed="true""#).count(), 1, "{all}");
    assert_eq!(all.matches(r#"tabindex="0""#).count(), 1, "{all}");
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
    let typed = html_en(|| {
        let value = RwSignal::new("milk".to_string());
        view! { <SearchField value label="Search tasks" name="q" /> }
    });
    let clear = html(|| icon(Icon::Clear));
    assert!(
        typed.ends_with(&norm(&format!(
            r#"<button class="icon-btn search-clear" type="button" aria-label="Clear search" title="Clear search">{clear}</button></div>"#
        ))),
        "{typed}"
    );
    assert!(typed.contains(r#"name="q""#), "{typed}");
    assert!(
        !typed.contains("placeholder") && !typed.contains("<svg class=\"icon\" aria"),
        "{typed}"
    );
    let german = html(|| {
        let value = RwSignal::new("Milch".to_string());
        view! { <SearchField value label="Suche" /> }
    });
    assert!(german.contains(r#"aria-label="Suche leeren""#), "{german}");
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
                r#"<input id="{id}" class="input" type="text" autocomplete="off" autocapitalize="none" spellcheck="false" aria-required="true" aria-invalid="true" aria-describedby="{id}-help {id}-error" value="Ada">"#,
                r#"<p id="{id}-help" class="hint">As it shows on the list.</p><p id="{id}-error" class="field-error" role="alert">Too long.</p></div>"#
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
            r#"<input id="{id}" class="input" type="text" inputmode="decimal" autocomplete="off" value="1,5">"#
        ),
    );
}

#[test]
fn a_whole_number_field_keeps_a_separator_and_says_it_is_wrong() {
    // The text stays as typed ("7,5" is never "75"); the field is invalid with the built-in
    // error, in the page's language.
    let english = html_en(|| {
        let count = RwSignal::new("7,5".to_string());
        view! { <NumberField label="Servings" bind=count /> }
    });
    let id = attr(&english, "for");
    assert_has(
        &english,
        &format!(
            r#"<input id="{id}" class="input" type="text" inputmode="numeric" autocomplete="off" aria-invalid="true" aria-describedby="{id}-error" value="7,5">"#
        ),
    );
    assert_has(
        &english,
        &format!(
            r#"<p id="{id}-error" class="field-error" role="alert">Enter a whole number, without a comma or point.</p>"#
        ),
    );
    let german = html(|| {
        let count = RwSignal::new("7.5".to_string());
        view! { <NumberField label="Portionen" bind=count /> }
    });
    assert!(
        german.contains("Bitte eine ganze Zahl eingeben, ohne Komma oder Punkt."),
        "{german}"
    );
    // The app's own error wins; a whole number and a decimal field show none.
    let own = html_en(|| {
        let count = RwSignal::new("7,5".to_string());
        view! { <NumberField label="Servings" bind=count error="Only whole servings." /> }
    });
    assert!(own.contains("Only whole servings."), "{own}");
    assert!(!own.contains("Enter a whole number"), "{own}");
    for (value, decimal) in [("75", false), ("7,5", true)] {
        let fine = html_en(|| {
            let count = RwSignal::new(value.to_string());
            view! { <NumberField label="Servings" bind=count decimal=decimal /> }
        });
        assert!(
            !fine.contains("aria-invalid") && !fine.contains("field-error"),
            "{value} (decimal {decimal}): {fine}"
        );
    }
}

#[test]
fn a_text_field_takes_a_type_a_name_limits_and_an_id() {
    let email = html(|| {
        let text = RwSignal::new(String::new());
        view! {
            <TextField
                label="Mail"
                bind=text
                kind=TextKind::Email
                name="mail"
                id="mail-field"
                maxlength=80
                disabled=true
                readonly=true
                class="half"
            />
        }
    });
    assert_eq!(
        email,
        norm(concat!(
            r#"<div class="field-group half"><label class="field" for="mail-field">Mail</label>"#,
            r#"<input id="mail-field" name="mail" class="input" type="email" autocomplete="email" autocapitalize="none" spellcheck="false" maxlength="80" disabled readonly value=""></div>"#
        ))
    );
    // A new password: what the browser offers to save; a day: no keyboard changes.
    let password = html(|| {
        let text = RwSignal::new(String::new());
        view! { <TextField label="P" bind=text kind=TextKind::NewPassword /> }
    });
    assert!(
        password.contains(r#"type="password""#)
            && password.contains(r#"autocomplete="new-password""#),
        "{password}"
    );
    let day = html(|| {
        let text = RwSignal::new("2026-01-31".to_string());
        view! { <TextField label="D" bind=text kind=TextKind::Date autocomplete="bday" /> }
    });
    assert!(
        day.contains(r#"type="date""#)
            && day.contains(r#"autocomplete="bday""#)
            && day.contains(r#"value="2026-01-31""#)
            && !day.contains("spellcheck"),
        "{day}"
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
                bind=value
                none="None"
            />
        }
    });
    let id = attr(&select, "for");
    assert_has(
        &select,
        &format!(
            concat!(
                r#"<select id="{id}" class="input"><option value="">None</option><option value="9" selected>9</option>"#,
                r#"<option value="1">Home</option><option value="2">Work</option></select>"#
            ),
            id = id
        ),
    );
    let disabled = html(|| {
        let value = RwSignal::new(None::<i64>);
        view! {
            <Select
                label="List"
                options=vec![(1_i64, "Home".to_string())]
                bind=value
                none="None"
                disabled=true
                name="list"
            />
        }
    });
    assert_has(
        &disabled,
        &format!(
            r#"<select id="{}" name="list" class="input" disabled><option value="" selected>None</option>"#,
            attr(&disabled, "for")
        ),
    );
}

#[test]
fn a_checkbox_without_a_label_or_children_has_an_empty_one() {
    // Such a box has no accessible name (README, `Checkbox`): the kit writes no words of its own
    // for it and no `aria-label`, so what is on the page shows the missing label. (The space is
    // how Leptos writes an empty text on a server.)
    let bare = html(|| {
        let on = RwSignal::new(false);
        view! { <Checkbox bind=on /> }
    });
    let id = attr(&bare, "id");
    assert_eq!(
        bare,
        norm(&format!(
            r#"<div class="field-group"><label class="check-line"><input id="{id}" type="checkbox"><span> </span></label></div>"#
        ))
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
            r#"<div class="field-group"><label class="check-line"><input id="{id}" type="checkbox" checked><span>Remind me</span></label></div>"#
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
    // A box that must be ticked, with its problem announced.
    let terms = html(|| {
        let on = RwSignal::new(false);
        view! { <Checkbox label="Agree" bind=on required=true error="Tick the box." /> }
    });
    let id = attr(&terms, "id");
    assert_eq!(
        terms,
        norm(&format!(
            concat!(
                r#"<div class="field-group"><label class="check-line">"#,
                r#"<input id="{id}" type="checkbox" aria-required="true" aria-invalid="true" aria-describedby="{id}-error"><span>Agree</span></label>"#,
                r#"<p id="{id}-error" class="field-error" role="alert">Tick the box.</p></div>"#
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
        view! {
            <Shell
                app="A"
                nav=vec![NavLink::new("/a", "A").with_heading("H").with_separator()]
                path="/a".to_string()
            >
                "x"
            </Shell>
        }
    });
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
            <Tabs label="T" options=vec![(1, "A".into())] value=pick marked=Callback::new(|_| true)>
                "p"
            </Tabs>
            <SearchField value=text label="L" icon=Icon::Search />
            <TextField label="L" bind=text error="e" help="h" required=true />
            <TextArea label="L" bind=text grow=true />
            <NumberField label="L" bind=text unit="kg" />
            <Select label="L" options=vec![(1_u8, "A".to_string())] bind=chosen none="-" />
            <Checkbox label="L" bind=flag switch=true />
            <TextField label="L" bind=text label_aside=|| "a" />
            <Select
                label="L"
                options={
                    let none: Vec<(u8, String)> = Vec::new();
                    none
                }
                groups=vec![("G".to_string(), vec![(1_u8, "A".to_string())])]
                bind=chosen
                hide_label=true
            />
        }
    });
    all += &html(|| view! { <Page class="screen">"x"</Page> });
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
        "tab-panel",
        "check-line",
        "sr-only",
        "input-unit",
        "unit",
        "nav-section",
        "nav-heading",
        "nav-sep",
        "field-head",
        "field-aside",
    ] {
        assert!(used.contains(class), "{class} not rendered: {used:?}");
    }
    let unstyled: Vec<&str> = used
        .iter()
        .map(String::as_str)
        // As in the maud shell: the label needs no rule of its own; `screen` is the app's class
        // on a page.
        .filter(|class| {
            !["nav-label", "screen"].contains(class) && !aba_contract::styled(css, class)
        })
        .collect();
    assert!(unstyled.is_empty(), "no rule for {unstyled:?}");
}

#[test]
fn no_widget_writes_an_inline_style_or_script() {
    let all = every_widget();
    aba_contract::assert_csp_clean(&all);
    for forbidden in ["style=", "<script", "<style", "onclick", "javascript:"] {
        assert!(!all.contains(forbidden), "{forbidden}");
    }
}

// The markup contract (docs/markup-contract.md section 1): the widgets of 0.3 against their
// fixtures in tests/contract/existing/, which their maud twins (aba-kit's `ui`) match too.

/// Compares `rendered` with the fixture and checks it for the CSP and the stylesheet.
fn contract(name: &str, rendered: &str) {
    aba_contract::assert_fixture(name, rendered);
    aba_contract::assert_csp_clean(rendered);
    aba_contract::assert_styled(rendered, maud_theme::CSS, &[]);
}

#[test]
fn contract_spinner() {
    contract("existing/spinner", &raw_en(|| view! { <Spinner /> }));
}

#[test]
fn contract_error_box() {
    contract(
        "existing/error-box",
        &raw_en(|| view! { <ErrorBox message="Not saved." /> }),
    );
    contract(
        "existing/error-box-details-retry",
        &raw_en(|| {
            view! {
                <ErrorBox
                    message="The list could not be loaded."
                    details=vec!["The server did not answer.".to_string()]
                    retry=Callback::new(|_| {})
                />
            }
        }),
    );
}

#[test]
fn contract_toast_area() {
    let html = raw_en(|| {
        let toasts = Toasts::new();
        provide_context(toasts);
        toasts.info("Saved.");
        toasts.error_with_details("Not saved.", vec!["Name is empty.".into()]);
        toasts.with_action("Deleted.", "Undo", || {}, 10_000);
        view! { <ToastArea place=ToastPlace::Top /> }
    });
    contract("existing/toast-area", &html);
}

#[test]
fn contract_field_text() {
    let html = raw_en(|| {
        let title = RwSignal::new("Soup".to_string());
        view! {
            <TextField
                label="Title"
                bind=title
                help="As it shows in the list."
                error="The title is too long."
                required=true
                name="title"
            />
        }
    });
    contract("existing/field-text", &html);
}

#[test]
fn contract_field_number_unit() {
    let html = raw_en(|| {
        let change = RwSignal::new("-2,5".to_string());
        view! {
            <NumberField label="Change" bind=change decimal=true negative=true unit="kg" name="change" />
        }
    });
    contract("existing/field-number-unit", &html);
}

#[test]
fn contract_field_number_maxlength() {
    // 0.5.2: a number keeps a length limit, as the maud field row writes it.
    let html = raw_en(|| {
        let weight = RwSignal::new("72,5".to_string());
        view! {
            <NumberField label="Weight" bind=weight decimal=true unit="kg" name="weight" maxlength=6 />
        }
    });
    contract("existing/field-number-maxlength", &html);
}

#[test]
fn contract_field_number_width() {
    // 0.9.0: a narrow (8 characters) or medium (16) input for a small count; the whole line
    // stays the default.
    let html = raw_en(|| {
        let duration = RwSignal::new("20".to_string());
        view! {
            <NumberField
                label="Duration"
                bind=duration
                name="duration"
                unit="min"
                decimal=true
                width=NumberWidth::Narrow
            />
        }
    });
    contract("existing/field-number-width", &html);
    let medium = raw_en(|| {
        let tokens = RwSignal::new("4096".to_string());
        view! { <NumberField label="Tokens" bind=tokens width=NumberWidth::Medium /> }
    });
    assert!(medium.contains(r#"class="input w-medium""#), "{medium}");
    let full = raw_en(|| {
        let tokens = RwSignal::new("4096".to_string());
        view! { <NumberField label="Tokens" bind=tokens /> }
    });
    assert!(
        full.contains(r#"class="input""#) && !full.contains("w-"),
        "{full}"
    );
}

#[test]
fn contract_field_number_step() {
    // 0.7.0: a step and a range make the arrow keys step the number; the range may show in the
    // help line. The maud field row writes the same attributes.
    let html = raw_en(|| {
        let weight = RwSignal::new("72,5".to_string());
        view! {
            <NumberField
                label="Weight"
                bind=weight
                decimal=true
                unit="kg"
                name="weight"
                step=0.25
                min=0.0
                max=500.0
                show_range=true
            />
        }
    });
    contract("existing/field-number-step", &html);
}

#[test]
fn a_number_field_without_a_step_or_a_range_is_what_it_was() {
    let html = raw_en(|| {
        let weight = RwSignal::new("72".to_string());
        view! { <NumberField label="Weight" bind=weight show_range=true /> }
    });
    for word in ["role=", "aria-value", "data-step", "class=\"hint\""] {
        assert!(!html.contains(word), "{word}: {html}");
    }
}

#[test]
fn a_range_alone_makes_the_field_a_spinbutton_and_the_range_follows_the_language() {
    let en = raw_en(|| {
        let n = RwSignal::new(String::new());
        view! { <NumberField label="N" bind=n max=12.0 help="Servings." show_range=true /> }
    });
    assert!(
        en.contains(r#"role="spinbutton""#) && en.contains(r#"aria-valuemax="12""#),
        "{en}"
    );
    assert!(
        !en.contains("data-step") && !en.contains("aria-valuemin"),
        "{en}"
    );
    assert!(en.contains(">Servings. At most 12.</p>"), "{en}");
    let de = in_lang(Lang::German, || {
        let n = RwSignal::new(String::new());
        view! { <NumberField label="N" bind=n min=0.5 max=12.0 show_range=true /> }
            .into_view()
            .to_html()
    });
    assert!(de.contains(">Zwischen 0,5 und 12.</p>"), "{de}");
}

#[test]
fn contract_field_select() {
    let html = raw_en(|| {
        let place = RwSignal::new(Some(1_u8));
        view! {
            <Select
                label="Place"
                options=vec![(1_u8, "Home".to_string()), (2, "Work".to_string())]
                bind=place
                none="None"
                name="place"
            />
        }
    });
    contract("existing/field-select", &html);
}

#[test]
fn contract_field_textarea_keyboard() {
    let html = raw_en(|| {
        let message = RwSignal::new("Hello".to_string());
        view! {
            <TextArea
                label="Message"
                bind=message
                name="message"
                inputmode="text"
                enterkeyhint="send"
            />
        }
    });
    contract("existing/field-textarea-keyboard", &html);
}

#[test]
fn contract_field_textarea() {
    let html = raw_en(|| {
        let notes = RwSignal::new("First line".to_string());
        view! { <TextArea label="Notes" bind=notes name="notes" /> }
    });
    contract("existing/field-textarea", &html);
}

#[test]
fn contract_field_switch() {
    let html = raw_en(|| {
        let remind = RwSignal::new(true);
        view! { <Checkbox label="Remind me" bind=remind switch=true help="On this device." name="remind" /> }
    });
    contract("existing/field-switch", &html);
}

// ---- 0.5.0 (fields): the fields' new props, the page class, the toasts' offset ------

#[test]
fn contract_field_date_range() {
    let html = raw_en(|| {
        let pause = RwSignal::new("2026-03-14".to_string());
        view! {
            <TextField
                label="Pause until"
                bind=pause
                kind=TextKind::Date
                min="2026-03-01"
                max="2026-12-31"
                help="At most until the end of the year."
                name="pause"
            />
        }
    });
    contract("existing/field-date-range", &html);
}

#[test]
fn contract_field_text_keyboard() {
    let html = raw_en(|| {
        let code = RwSignal::new("12".to_string());
        view! {
            <TextField
                label="Code"
                bind=code
                maxlength=6
                inputmode="numeric"
                enterkeyhint="go"
                autofocus=true
                name="code"
            />
        }
    });
    contract("existing/field-text-keyboard", &html);
}

#[test]
fn contract_field_text_native_required() {
    let html = raw_en(|| {
        let name = RwSignal::new("Ada".to_string());
        view! { <TextField label="Name" bind=name native_required=true name="name" /> }
    });
    contract("existing/field-text-native-required", &html);
}

#[test]
fn contract_field_select_groups() {
    let html = raw_en(|| {
        let voice = RwSignal::new(Some("tenor".to_string()));
        let groups = vec![
            (
                "Stock".to_string(),
                vec![
                    ("alto".to_string(), "Alto".to_string()),
                    ("tenor".to_string(), "Tenor".to_string()),
                ],
            ),
            (
                "Own".to_string(),
                vec![("mine".to_string(), "Mine".to_string())],
            ),
        ];
        view! {
            <Select
                label="Voice"
                options=vec![("auto".to_string(), "Automatic".to_string())]
                groups=groups
                bind=voice
                name="voice"
            />
        }
    });
    contract("existing/field-select-groups", &html);
}

#[test]
fn contract_field_select_hidden_label() {
    let html = raw_en(|| {
        let result = RwSignal::new(Some("ok".to_string()));
        view! {
            <Select
                label="Result"
                options=vec![
                    ("ok".to_string(), "Worked".to_string()),
                    ("no".to_string(), "Failed".to_string()),
                ]
                bind=result
                hide_label=true
                name="result"
            />
        }
    });
    contract("existing/field-select-hidden-label", &html);
}

#[test]
fn contract_field_checkbox_label_view() {
    let html = raw_en(|| {
        let point = RwSignal::new(false);
        view! {
            <Checkbox bind=point native_required=true error="Tick the point first." name="point">
                "H"
                <sub>"2"</sub>
                "O boils at 100 °C"
            </Checkbox>
        }
    });
    contract("existing/field-checkbox-label-view", &html);
}

#[test]
fn contract_field_label_aside() {
    let html = raw_en(|| {
        let step = RwSignal::new("Fry the onions".to_string());
        view! {
            <TextField
                label="Step 2"
                bind=step
                name="step"
                label_aside=|| {
                    view! {
                        <button class="btn danger-text" type="button">
                            <span>"Remove"</span>
                        </button>
                    }
                }
            />
        }
    });
    contract("existing/field-label-aside", &html);
}

#[test]
fn contract_page_class() {
    let html = raw_en(|| {
        view! {
            <Page class="recipes">
                <h1>"Recipes"</h1>
            </Page>
        }
    });
    aba_contract::assert_fixture("existing/page-class", &html);
    aba_contract::assert_csp_clean(&html);
    // The app's own class is the app's to style.
    aba_contract::assert_styled(&html, maud_theme::CSS, &["recipes"]);
    // Without a class (or a blank one) the page is what it was.
    let plain = html_en(|| view! { <Page class="  ">"x"</Page> });
    assert_eq!(plain, norm(r#"<div class="page">x</div>"#));
}

#[test]
fn every_field_takes_the_new_props_and_keeps_its_old_markup_without_them() {
    // The commit hook, the native check, the focus and an aside on every text-like field and the
    // select; without them each renders what it rendered in 0.4.
    let with = html(|| {
        let text = RwSignal::new("x".to_string());
        let chosen = RwSignal::new(Some(1_u8));
        let flag = RwSignal::new(false);
        let commit = Callback::new(|_: String| {});
        view! {
            <TextField label="T" bind=text on_change=commit id="t" />
            <NumberField
                label="N"
                bind=text
                on_change=commit
                autofocus=true
                native_required=true
                label_aside=|| "a"
                id="n"
            />
            <TextArea
                label="A"
                bind=text
                on_change=commit
                autofocus=true
                native_required=true
                label_aside=|| "a"
                id="a"
            />
            <Select
                label="S"
                options=vec![(1_u8, "One".to_string())]
                bind=chosen
                autofocus=true
                native_required=true
                label_aside=|| "a"
                id="s"
            />
            <Checkbox label="C" bind=flag autofocus=true id="c" />
        }
    });
    for id in ["n", "a", "s"] {
        // The start tag of the control with this id.
        let at = with.find(&format!(r#" id="{id}""#)).expect("the control");
        let start = with[..at].rfind('<').expect("its tag");
        let tag = &with[start..at + with[at..].find('>').expect("its end")];
        assert!(
            tag.contains(r#"aria-required="true""#)
                && tag.contains(" autofocus")
                && tag.contains(" required"),
            "{id}: {tag}"
        );
    }
    assert_eq!(
        with.matches(r#"<div class="field-aside">a</div>"#).count(),
        3
    );
    assert!(
        with.contains(r#"<input autofocus id="c" type="checkbox">"#),
        "{with}"
    );
    // The commit hook adds no attribute: the text field is the 0.4 one.
    let plain = html(|| {
        let text = RwSignal::new("x".to_string());
        view! { <TextField label="T" bind=text id="t" /> }
    });
    assert!(with.starts_with(&plain), "{with}\n{plain}");
}

#[test]
fn a_select_lists_a_value_of_a_group_only_in_its_group() {
    // The value is in a group: it is not added in front again.
    let select = html(|| {
        let value = RwSignal::new(Some(7_i64));
        view! {
            <Select
                label="List"
                options=vec![(1_i64, "Home".to_string())]
                groups=vec![("Own".to_string(), vec![(7_i64, "Mine".to_string())])]
                bind=value
            />
        }
    });
    assert_eq!(select.matches(r#"value="7""#).count(), 1, "{select}");
    assert!(
        select.contains(
            r#"<optgroup label="Own"><option selected value="7">Mine</option></optgroup>"#
        ),
        "{select}"
    );
    // A value neither lists: in front, as before.
    let unknown = html(|| {
        let value = RwSignal::new(Some(9_i64));
        view! {
            <Select
                label="List"
                options=vec![(1_i64, "Home".to_string())]
                groups=vec![("Own".to_string(), vec![(7_i64, "Mine".to_string())])]
                bind=value
            />
        }
    });
    assert!(
        unknown.contains(r#"<option selected value="9">9</option><option value="1">Home</option>"#),
        "{unknown}"
    );
}

#[test]
fn the_toasts_at_the_top_start_below_an_apps_own_header() {
    // The app sets --toasts-top on :root; the theme uses it, with 0 when it is not set, and never
    // declares it (the app's value wins wherever it sets it).
    let css = maud_theme::CSS;
    let tops: Vec<&str> = css
        .match_indices("\n.toasts.top {")
        .chain(css.match_indices("\n  .toasts.top {"))
        .map(|(at, _)| {
            let rule = &css[at..];
            &rule[..rule.find('}').unwrap()]
        })
        .collect();
    assert_eq!(tops.len(), 2, "the phone rule and the wide one");
    for rule in tops {
        assert!(rule.contains("var(--toasts-top, 0px)"), "{rule}");
    }
    assert!(!css.contains("  --toasts-top:"), "declared");
}

#[test]
fn every_fixture_of_the_existing_widgets_is_compared() {
    aba_contract::assert_every_fixture_tested(
        "existing",
        &[
            "existing/error-box",
            "existing/error-box-details-retry",
            "existing/field-checkbox-label-view",
            "existing/field-date-range",
            "existing/field-label-aside",
            "existing/field-number-maxlength",
            "existing/field-number-step",
            "existing/field-number-width",
            "existing/field-number-unit",
            "existing/field-select",
            "existing/field-select-groups",
            "existing/field-select-hidden-label",
            "existing/field-switch",
            "existing/field-text",
            "existing/field-text-keyboard",
            "existing/field-text-native-required",
            "existing/field-textarea",
            "existing/field-textarea-keyboard",
            "existing/page-class",
            "existing/shell-nav-current",
            "existing/shell-nav-more",
            "existing/shell-nav-sections",
            "existing/shell-nav-five",
            "existing/shell-nav-icons",
            "existing/shell-nav-settings",
            "existing/spinner",
            "existing/toast-area",
        ],
    );
}

#[test]
fn a_wide_page_is_the_page_with_one_more_class() {
    let wide = html_en(|| view! { <Page wide=true>"x"</Page> });
    assert_eq!(wide, norm(r#"<div class="page wide">x</div>"#));
    let both = html_en(|| view! { <Page wide=true class="tool">"x"</Page> });
    assert_eq!(both, norm(r#"<div class="page wide tool">x</div>"#));
    // Not wide: what it was.
    let plain = html_en(|| view! { <Page wide=false>"x"</Page> });
    assert_eq!(plain, norm(r#"<div class="page">x</div>"#));
    aba_contract::assert_styled(&wide, maud_theme::CSS, &[]);
}

/// The page check reads the navigation aba-ui writes: what a client app's host test does
/// (docs/testing-an-app.md).
#[test]
fn the_layout_check_reads_the_shells_navigation_in_both_languages() {
    for lang in [Lang::English, Lang::German] {
        let nav = in_lang(lang, || {
            let nav = five_places(vec![
                NavLink::new("/", "Today").with_icon(Icon::Calendar),
                NavLink::new("/week", "Week").with_icon(Icon::Calendar),
                NavLink::new("/shop", "Shop").with_icon(Icon::Check),
                NavLink::new("/recipes", "Recipes").with_icon(Icon::Book),
                NavLink::new("/pantry", "Pantry").with_icon(Icon::Pot),
                NavLink::settings(),
            ]);
            view! {
                <Shell app="Planner" nav=nav path="/".to_string()>
                    <Page>"x"</Page>
                </Shell>
            }
            .into_view()
            .to_html()
        });
        assert!(nav.contains("nav-more"), "{nav}");
        aba_contract::layout::Layout::new("Planner").assert_nav(&nav);
    }
}
