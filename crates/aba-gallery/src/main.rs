//! AbaKit's gallery: every widget and flow of aba-ui in every state, in both schemes, every
//! palette and both languages. A static Leptos app (trunk); the browser tests
//! (crates/aba-browser-tests) serve it under the production CSP and open its pages.
//!
//! - `app.rs` (foundation): the frame: the bar with the areas and the scheme, palette and language
//!   switches (also set by `?scheme=`, `?palette=`, `?lang=`), the routes, the ready marker.
//! - `pages/mod.rs` (foundation): the registry ([`pages::PageDef`]) and the helpers of a page.
//! - `pages/existing.rs` (W1), `pages/widgets.rs` (W2), `pages/flows.rs` (W3), `pages/themes.rs`
//!   (W5): each worker's pages, one file each.
//!
//! A page lives at `/<area>/<slug>` (`/widgets/buttons`); `/` lists every page.

mod app;
mod pages;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(app::App);
}
