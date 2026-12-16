//! The value widgets (Delta, MoneyText) on `aba_core::format`; the fixtures are
//! `tests/contract/data/value-*.html`, which the maud twins (`aba_kit::ui::delta`,
//! `aba_kit::ui::money`) match.
//!
//! - [`Delta`]: a change as `span.delta` with its direction (`up`, `down`, `flat`) and, when the
//!   change is good or bad for the reader (`better`), `ok` or `danger`. The value is written with
//!   its sign, an arrow icon (the minus icon for no change) draws the direction and a screen
//!   reader reads the words ("up 2.1 percent") in place of the glyphs: colour is never the only
//!   sign.
//! - [`MoneyText`]: an amount as `span.money` in the page's language (`1.234,56 €`, `€1,234.56`),
//!   `neg` when it shows a minus. Money is `i64` cents.

use aba_core::format::delta_text;
use leptos::prelude::*;

// `aba_ui::format` (money, numbers, percent, durations) and the types the widgets take.
pub use aba_core::format;
use aba_core::format::Direction;
pub use aba_core::format::{Better, Currency, DeltaValue, Money, MoneyError, Sign};

use super::common::join_class;
use crate::icon::{Icon, icon as draw};
use crate::lang::lang;

/// The arrow of a direction: up, down, or the minus for no change.
fn arrow(direction: Direction) -> Icon {
    match direction {
        Direction::Up => Icon::ArrowUp,
        Direction::Down => Icon::ArrowDown,
        Direction::Flat => Icon::Minus,
    }
}

/// A change: `+2.1%` with an arrow, in the page's language. Good or bad follows `better`
/// (`Better::Lower` for a cost: a fall is good); no change is neutral.
///
/// ```ignore
/// <Delta value=DeltaValue::Pct(2.1) />
/// <Delta value=DeltaValue::Money(Money::eur(-1250)) better=Better::Lower />
/// <Delta value=DeltaValue::Abs(3.0) digits=0 />
/// ```
#[component]
pub fn Delta(
    /// The change: percent, a plain number or money.
    #[prop(into)]
    value: Signal<DeltaValue>,
    /// Which direction is the good one.
    #[prop(optional)]
    better: Better,
    /// The decimals of a percent or a plain number (money has cents).
    #[prop(default = 1)]
    digits: u8,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let parts = move || delta_text(lang(), value.get(), better, digits);
    let own = move || {
        let parts = parts();
        let mut own = format!("delta {}", parts.direction.class());
        if let Some(tone) = parts.tone.class() {
            own.push(' ');
            own.push_str(tone);
        }
        own
    };
    let extra = class;
    view! {
        <span class=move || join_class(&own(), extra.get())>
            {move || draw(arrow(parts().direction))}
            <span aria-hidden="true">{move || parts().text}</span>
            <span class="sr-only">{move || parts().words}</span>
        </span>
    }
}

/// An amount of money in the page's language: `1.234,56 €` in German, `€1,234.56` in English.
/// `sign` says when a sign is written (`Sign::Always` for a change: `+€2.50`).
///
/// ```ignore
/// <MoneyText money=Money::eur(123_456) />
/// <MoneyText money=balance sign=Sign::Always />
/// ```
#[component]
pub fn MoneyText(
    /// The amount, in cents.
    #[prop(into)]
    money: Signal<Money>,
    #[prop(optional)] sign: Sign,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let own = move || {
        if money.get().cents < 0 && sign != Sign::Never {
            "money neg"
        } else {
            "money"
        }
    };
    let extra = class;
    view! {
        <span class=move || join_class(own(), extra.get())>
            {move || format::money(lang(), money.get(), sign)}
        </span>
    }
}
