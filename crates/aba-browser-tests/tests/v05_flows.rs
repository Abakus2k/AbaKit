//! Owner: flows (the 0.5.0 wave; docs/conventions.md, sections 10 and 13). The browser tests of
//! this worker's 0.5.0 additions (message pages, load view, offline note, settings sections and their maud twins, app frame, editor frame, image picker): the gallery pages and the maud pages
//! in headless Chrome under the production CSP, with `Session::new()` and `check_page` (320, 390
//! and 1280 px, light and dark), then the behaviour (keyboard, focus, names in the accessibility
//! tree), as tests/w2_widgets.rs does. Each test fails without the change it covers.
