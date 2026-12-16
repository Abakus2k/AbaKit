//! The maud value widgets (Delta, MoneyText) on `aba_core::format`; the fixtures are
//! `tests/contract/data/value-*.html`, which aba-ui's `Delta` and `MoneyText` match.
//!
//! - [`delta`]: a change as `span.delta` with its direction (`up`, `down`, `flat`) and, when the
//!   change is good or bad for the reader ([`Better`]), `ok` or `danger`. The value is written
//!   with its sign, an arrow icon (the minus icon for no change) draws the direction and a screen
//!   reader reads the words ("up 2.1 percent") in place of the glyphs: colour is never the only
//!   sign. A Stat takes it as its `delta` slot.
//! - [`money`]: an amount as `span.money` in the page's language (`1.234,56 €`, `€1,234.56`),
//!   `neg` when it shows a minus. Money is `i64` cents.
//!
//! The number functions a page needs beside them (`parse_money`, `number`, `percent`,
//! `duration`) are in [`format`].

use aba_core::Icon;
use aba_core::Lang;
use aba_core::format::{Direction, delta_text};
use maud::{Markup, html};

use super::icon::icon;

/// `aba_core::format`: money, numbers, percent and durations as a page writes them.
pub use aba_core::format;
pub use aba_core::format::{Better, Currency, DeltaValue, Money, MoneyError, Sign};

/// The arrow of a direction: up, down, or the minus for no change.
const fn arrow(direction: Direction) -> Icon {
    match direction {
        Direction::Up => Icon::ArrowUp,
        Direction::Down => Icon::ArrowDown,
        Direction::Flat => Icon::Minus,
    }
}

/// A change with one decimal (a percent or a plain number): `+2.1%` with an arrow. Good or bad
/// follows `better` (`Better::Lower` for a cost: a fall is good); no change is neutral.
///
/// ```
/// use aba_kit::Lang;
/// use aba_kit::ui::{Better, DeltaValue, delta};
///
/// let html = delta(Lang::English, DeltaValue::Pct(2.1), Better::Higher).into_string();
/// assert!(html.starts_with(r#"<span class="delta up ok"><svg"#));
/// assert!(html.ends_with(r#"<span aria-hidden="true">+2.1%</span><span class="sr-only">up 2.1 percent</span></span>"#));
/// ```
pub fn delta(lang: Lang, value: DeltaValue, better: Better) -> Markup {
    delta_digits(lang, value, better, 1)
}

/// [`delta`] with `digits` decimals (money has cents).
pub fn delta_digits(lang: Lang, value: DeltaValue, better: Better, digits: u8) -> Markup {
    let parts = delta_text(lang, value, better, digits);
    let class = match parts.tone.class() {
        Some(tone) => format!("delta {} {tone}", parts.direction.class()),
        None => format!("delta {}", parts.direction.class()),
    };
    html! {
        span class=(class) {
            (icon(arrow(parts.direction)))
            span aria-hidden="true" { (parts.text) }
            span class="sr-only" { (parts.words) }
        }
    }
}

/// An amount of money in the page's language: `1.234,56 €` in German, `€1,234.56` in English,
/// a minus when it is negative.
///
/// ```
/// use aba_kit::Lang;
/// use aba_kit::ui::{Money, money};
///
/// assert_eq!(
///     money(Lang::English, Money::eur(123_456)).into_string(),
///     r#"<span class="money">€1,234.56</span>"#
/// );
/// ```
pub fn money(lang: Lang, amount: Money) -> Markup {
    money_with(lang, amount, Sign::Auto)
}

/// [`money`] with the sign as `sign` says (`Sign::Always`: `+€2.50` for a change).
pub fn money_with(lang: Lang, amount: Money, sign: Sign) -> Markup {
    let class = if amount.cents < 0 && sign != Sign::Never {
        "money neg"
    } else {
        "money"
    };
    html! { span class=(class) { (format::money(lang, amount, sign)) } }
}
