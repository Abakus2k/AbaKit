//! AbaKit's gallery: every widget and flow of aba-ui in every state, in both schemes, every
//! palette and both languages. A static Leptos app (trunk); the browser tests
//! (crates/aba-browser-tests) serve it under the production CSP and open its pages.
//!
//! - `app.rs`: the frame: the bar with the areas and the scheme, palette and language
//!   switches (also set by `?scheme=`, `?palette=`, `?lang=`), the routes, the ready marker.
//! - `pages/mod.rs`: the registry ([`pages::PageDef`]) and the helpers of a page.
//! - `pages/<area>.rs`: the pages of each area, one file each.
//!
//! A page lives at `/<area>/<slug>` (`/widgets/buttons`); `/` lists every page.

mod app;
mod pages;

fn main() {
    console_error_panic_hook::set_once();
    // The layout check's demo app takes the whole document: its rules name `/` and `/settings`.
    if pages::v0130_layout::wanted() {
        leptos::mount::mount_to_body(pages::v0130_layout::Demo);
    } else if pages::v0130_uilog::wanted() {
        // So does the usage log's: it is one app with its own frame.
        leptos::mount::mount_to_body(pages::v0130_uilog::Demo);
    } else {
        leptos::mount::mount_to_body(app::App);
    }
}
