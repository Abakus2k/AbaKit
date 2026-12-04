//! Owner: W4 (maud twins). The maud version of every widget a server-rendered page can use, with
//! the same markup and classes as its aba-ui twin (docs/markup-contract.md): a page of a maud app
//! and a page of a Leptos app look and read the same, and one fix in aba-theme.css fixes both.
//!
//! Each function takes the page's [`Lang`](crate::Lang) where the widget writes a built-in text
//! (`aba_core::texts(lang)`, the same table aba-ui reads) and returns [`maud::Markup`]. Nothing
//! here writes an inline style or script (the CSP).
//!
//! tests/contract_maud.rs compares every twin with its fixture under tests/contract/.
//!
//! Foundation stub: W4 adds one file per group here and declares it below.
