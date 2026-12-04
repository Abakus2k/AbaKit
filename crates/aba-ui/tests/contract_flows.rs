//! Owner: W3 (flows). The markup contract of the flows (docs/markup-contract.md): each widget
//! rendered to HTML on the host (Leptos' `ssr`, in `aba_ui::in_lang`) and compared with its
//! fixture in tests/contract/flows/ by `aba_contract::assert_fixture`, which the maud twin
//! matches too. The pattern:
//!
//! ```ignore
//! use aba_ui::*;
//! use leptos::prelude::*;
//!
//! #[test]
//! fn a_plain_button() {
//!     let html = in_lang(Lang::English, || view! { <Button label="Cancel" /> }.to_html());
//!     aba_contract::assert_fixture("flows/button", &html);
//!     aba_contract::assert_csp_clean(&html);
//!     aba_contract::assert_styled(&html, aba_kit::theme::CSS, &[]);
//! }
//!
//! #[test]
//! fn every_fixture_is_compared() {
//!     aba_contract::assert_every_fixture_tested("flows", &["flows/button", /* ... */]);
//! }
//! ```
//!
//! Foundation stub: no test yet.
