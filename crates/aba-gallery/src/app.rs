//! The gallery's frame. It uses no aba-ui widget apart from the language
//! context, so a change to a widget cannot break the frame the pages
//! sit in.
//!
//! - The switches: scheme (`data-theme` on `<html>`, none for system), palette (`data-palette`),
//!   language (`<html lang>` and aba-ui's language context) and, since 0.6.0, density
//!   (`data-density="compact"` on `<html>`, none for the comfortable one). They start from the
//!   query (`?scheme=dark&palette=ember&lang=en&density=compact`, what the browser tests open)
//!   and write it back.
//! - The routes: `/` lists every page, `/<area>` an area's pages, `/<area>/<slug>` one page.
//! - The ready marker: `data-gallery-ready="1"` on `<html>` once the first page is in the
//!   document, and `data-gallery-root` (this crate's folder when it was built), which the
//!   browser tests compare with their own checkout (several clones share one target folder).

use aba_core::theme::{Palette, Scheme};
use aba_ui::{Lang, provide_lang};
use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::hooks::{use_location, use_params_map};
use leptos_router::path;
use wasm_bindgen::JsValue;

use crate::pages::{self, Area, Frame};

/// The switches' state, provided to every view.
#[derive(Clone, Copy)]
struct Switches {
    scheme: RwSignal<Scheme>,
    palette: RwSignal<Palette>,
    lang: RwSignal<Lang>,
    /// The data apps' compact density (`data-density="compact"` on `<html>`, 0.6.0).
    compact: RwSignal<bool>,
}

/// The query's value of `name`, if any.
fn query(name: &str) -> Option<String> {
    let search = web_sys::window()?.location().search().ok()?;
    web_sys::UrlSearchParams::new_with_str(&search)
        .ok()?
        .get(name)
}

impl Switches {
    fn from_query() -> Self {
        Switches {
            scheme: RwSignal::new(
                query("scheme")
                    .and_then(|s| Scheme::parse(&s))
                    .unwrap_or_default(),
            ),
            palette: RwSignal::new(
                query("palette")
                    .and_then(|p| Palette::parse(&p))
                    .unwrap_or_default(),
            ),
            lang: RwSignal::new(
                query("lang")
                    .and_then(|l| Lang::parse(&l))
                    .unwrap_or_default(),
            ),
            compact: RwSignal::new(query("density").as_deref() == Some("compact")),
        }
    }

    /// Writes the state onto `<html>` and into the address (`history.replaceState`).
    fn apply(self) {
        let (scheme, palette, lang) = (self.scheme.get(), self.palette.get(), self.lang.get());
        let compact = self.compact.get();
        let Some(window) = web_sys::window() else {
            return;
        };
        if let Some(root) = window.document().and_then(|d| d.document_element()) {
            let _ = match scheme.attribute() {
                Some(value) => root.set_attribute("data-theme", value),
                None => root.remove_attribute("data-theme"),
            };
            let _ = root.set_attribute("data-palette", palette.name());
            let _ = root.set_attribute("lang", lang.code());
            let _ = if compact {
                root.set_attribute("data-density", "compact")
            } else {
                root.remove_attribute("data-density")
            };
        }
        let Ok(href) = window.location().href() else {
            return;
        };
        if let Ok(url) = web_sys::Url::new(&href) {
            let params = url.search_params();
            params.set("scheme", scheme.as_str());
            params.set("palette", palette.name());
            params.set("lang", lang.code());
            // Only a compact page names its density: the comfortable one stays out of the address.
            if compact {
                params.set("density", "compact");
            } else {
                params.delete("density");
            }
            if let Ok(history) = window.history() {
                let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(&url.href()));
            }
        }
    }
}

/// Marks the document as ready for the browser tests.
fn mark_ready() {
    if let Some(root) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element())
    {
        let _ = root.set_attribute("data-gallery-root", env!("CARGO_MANIFEST_DIR"));
        let _ = root.set_attribute("data-gallery-ready", "1");
    }
}

#[component]
pub fn App() -> impl IntoView {
    let switches = Switches::from_query();
    provide_context(switches);
    provide_lang(switches.lang);
    Effect::new(move |_| switches.apply());
    Effect::new(move |_| mark_ready());
    view! {
        <Router>
            <UsageLog />
            <Routes fallback=|| view! { <Framed><p>"No such page."</p></Framed> }>
                <Route path=path!("/") view=Index />
                <Route path=path!("/:area") view=AreaIndex />
                <Route path=path!("/:area/:slug") view=PageView />
            </Routes>
        </Router>
    }
}

/// The gallery has no `AppFrame`, so it starts the usage log itself (0.13.0). Not on the pages where
/// buttons drive what waits on the device, whose tests count every line, unless `?capture=1`.
#[component]
fn UsageLog() -> impl IntoView {
    let path = use_location().pathname;
    if query("capture").is_some() || !path.read_untracked().starts_with("/flows/usage-log-") {
        aba_ui::uilog::start(
            None,
            aba_ui::UiLog::Full,
            false,
            path.into(),
            Signal::stored(Vec::new()),
        );
    }
}

/// The bar and the main element around a view.
#[component]
fn Framed(children: Children) -> impl IntoView {
    view! {
        <Bar />
        <main id="main" class="gallery-main" tabindex="-1">
            <div class="gallery-page">{children()}</div>
        </main>
    }
}

/// The gallery's bar: home, the areas, the switches.
#[component]
fn Bar() -> impl IntoView {
    let switches = expect_context::<Switches>();
    let location = use_location();
    let areas = Area::ALL
        .into_iter()
        .map(|area| {
            let href = format!("/{}", area.slug());
            let prefix = href.clone();
            let current = move || {
                let path = location.pathname.get();
                (path == prefix || path.starts_with(&format!("{prefix}/"))).then_some("page")
            };
            view! {
                <a href=href aria-current=current>
                    {area.title()}
                </a>
            }
        })
        .collect_view();
    let scheme_options = Scheme::ALL
        .into_iter()
        .map(|s| {
            view! {
                <option value=s.as_str() selected=move || switches.scheme.get() == s>
                    {s.as_str()}
                </option>
            }
        })
        .collect_view();
    let palette_options = Palette::ALL
        .into_iter()
        .map(|p| {
            view! {
                <option value=p.name() selected=move || switches.palette.get() == p>
                    {p.name()}
                </option>
            }
        })
        .collect_view();
    let lang_options = Lang::ALL
        .into_iter()
        .map(|l| {
            view! {
                <option value=l.code() selected=move || switches.lang.get() == l>
                    {l.name()}
                </option>
            }
        })
        .collect_view();
    view! {
        <header class="gallery-bar">
            <a class="gallery-home" href="/">
                "AbaKit gallery"
            </a>
            <nav class="gallery-areas" aria-label="Areas">
                {areas}
            </nav>
            <div class="gallery-switches">
                <label>
                    "Scheme"
                    <select
                        class="input"
                        on:change=move |ev| {
                            if let Some(s) = Scheme::parse(&event_target_value(&ev)) {
                                switches.scheme.set(s);
                            }
                        }
                    >
                        {scheme_options}
                    </select>
                </label>
                <label>
                    "Palette"
                    <select
                        class="input"
                        on:change=move |ev| {
                            if let Some(p) = Palette::parse(&event_target_value(&ev)) {
                                switches.palette.set(p);
                            }
                        }
                    >
                        {palette_options}
                    </select>
                </label>
                <label>
                    "Language"
                    <select
                        class="input"
                        on:change=move |ev| {
                            if let Some(l) = Lang::parse(&event_target_value(&ev)) {
                                switches.lang.set(l);
                            }
                        }
                    >
                        {lang_options}
                    </select>
                </label>
                <label>
                    "Density"
                    <select
                        class="input"
                        on:change=move |ev| switches.compact.set(event_target_value(&ev) == "compact")
                    >
                        <option value="comfortable" selected=move || !switches.compact.get()>
                            "comfortable"
                        </option>
                        <option value="compact" selected=move || switches.compact.get()>
                            "compact"
                        </option>
                    </select>
                </label>
            </div>
        </header>
    }
}

/// `/`: every area and its pages.
#[component]
fn Index() -> impl IntoView {
    let areas = Area::ALL
        .into_iter()
        .map(|area| {
            view! {
                <section>
                    <h2>
                        <a href=format!("/{}", area.slug())>{area.title()}</a>
                    </h2>
                    <PageList area />
                </section>
            }
        })
        .collect_view();
    view! {
        <Framed>
            <h1>"AbaKit gallery"</h1>
            <p class="muted">
                "Every widget and flow of aba-ui in every state. The switches above change the scheme, the palette and the language."
            </p>
            {areas}
        </Framed>
    }
}

/// The pages of `area` as links.
#[component]
fn PageList(area: Area) -> impl IntoView {
    let items = area
        .pages()
        .into_iter()
        .map(|page| {
            view! {
                <li>
                    <a href=format!("/{}/{}", area.slug(), page.slug)>{page.title}</a>
                    " · "
                    <span class="muted">{page.about}</span>
                </li>
            }
        })
        .collect_view();
    view! { <ul class="gallery-list">{items}</ul> }
}

/// `/<area>`: the area's pages.
#[component]
fn AreaIndex() -> impl IntoView {
    let params = use_params_map();
    move || {
        let slug = params.read().get("area").unwrap_or_default();
        match Area::parse(&slug) {
            Some(area) => view! {
                <Framed>
                    <h1>{area.title()}</h1>
                    <PageList area />
                </Framed>
            }
            .into_any(),
            None => view! {
                <Framed>
                    <p>"No such area."</p>
                </Framed>
            }
            .into_any(),
        }
    }
}

/// `/<area>/<slug>`: one page, framed or bare.
#[component]
fn PageView() -> impl IntoView {
    let params = use_params_map();
    move || {
        let (area, slug) = {
            let map = params.read();
            (
                map.get("area").unwrap_or_default(),
                map.get("slug").unwrap_or_default(),
            )
        };
        match pages::find(&area, &slug) {
            Some((_, page)) if page.frame == Frame::Bare => (page.view)(),
            Some((area, page)) => view! {
                <Framed>
                    <p class="muted">
                        <a href=format!("/{}", area.slug())>{area.title()}</a>
                    </p>
                    <h1>{page.title}</h1>
                    {(page.view)()}
                </Framed>
            }
            .into_any(),
            None => view! {
                <Framed>
                    <p>"No such page."</p>
                </Framed>
            }
            .into_any(),
        }
    }
}
