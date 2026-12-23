//! The usage log in a browser app (0.13.0): what a widget tells (`told`), what waits on the device
//! and how it is sent (`outbox`), and the capture (`watch`, `page`). Its words, lines and rules are
//! `aba_core::uilog`, so that the script of server pages and the receiver hold the same.

pub mod outbox;

// What the widgets tell it (waits and notes): the capture listens here.
pub(crate) mod told;

#[cfg(feature = "uilog-probe")]
pub use told::probe;
