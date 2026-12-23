//! The classes of a table with fixed columns (0.12.0), which both table twins write and the
//! stylesheet has a rule for each of. A column with a width has room for that many digits beside
//! its padding, whatever is in it; a column without one shares what is left. And (0.13.0) the class
//! of a text of a fixed number of lines, which a table's column and a row's second line share.

/// The widest a column can be, in digits.
pub const MOST_CHARS: u8 = 40;

/// The least width of a column that sorts: its header is a button, which wants 44 px.
pub const SORT_CHARS: u8 = 4;

/// The digits reckoned for a column without a width, in the least width of its table.
pub const FREE_CHARS: u32 = 8;

/// The digits a column's padding is reckoned as, in the least width of its table.
const PADDING_CHARS: u32 = 3;

/// The steps of the least width: the lowest, the highest and the step between them.
const LEAST: (u32, u32, u32) = (16, 200, 8);

/// The most lines a text of fixed lines has (0.13.0).
pub const MOST_LINES: u8 = 4;

/// The class of a text of a fixed number of lines (0.13.0), `lines-1` to `lines-4`: 0 is "not
/// given" (no class), more than [`MOST_LINES`] counts as that.
pub fn lines_class(lines: u8) -> Option<&'static str> {
    match lines.min(MOST_LINES) {
        1 => Some("lines-1"),
        2 => Some("lines-2"),
        3 => Some("lines-3"),
        4 => Some("lines-4"),
        _ => None,
    }
}

/// A width in digits as the stylesheet has it: 0 counts as 1, more than [`MOST_CHARS`] as that.
pub fn width_chars(chars: u8) -> u8 {
    chars.clamp(1, MOST_CHARS)
}

/// The width a column is given: one that sorts has [`SORT_CHARS`] at least, so its button is one
/// that can be pressed and stays in its column.
pub fn column_width(width: Option<u8>, sorts: bool) -> Option<u8> {
    width.map(|chars| {
        let least = if sorts { SORT_CHARS } else { 1 };
        width_chars(chars).max(least)
    })
}

/// The class of a `col` with a width: `ch-1` to `ch-40`.
pub fn width_class(chars: u8) -> String {
    format!("ch-{}", width_chars(chars))
}

/// The class of the least width of a table with fixed columns, from its columns' widths (`None`
/// for a column without one): `least-16` to `least-200` in steps of 8, rounded up. A frame
/// narrower than that scrolls sideways, so the columns that share the rest keep [`FREE_CHARS`]
/// digits each. Above 200 the class stays `least-200`.
pub fn least_class(widths: impl IntoIterator<Item = Option<u8>>) -> String {
    let (low, high, step) = LEAST;
    let sum = widths.into_iter().fold(0u32, |sum, width| {
        let chars = width.map_or(FREE_CHARS, |chars| u32::from(width_chars(chars)));
        sum.saturating_add(chars + PADDING_CHARS)
    });
    let rounded = sum.min(high).div_ceil(step) * step;
    format!("least-{}", rounded.clamp(low, high))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_width_is_kept_between_one_and_forty_digits() {
        assert_eq!(width_class(0), "ch-1");
        assert_eq!(width_class(9), "ch-9");
        assert_eq!(width_class(40), "ch-40");
        assert_eq!(width_class(255), "ch-40");
    }

    #[test]
    fn a_text_has_one_to_four_lines_or_none_given() {
        assert_eq!(lines_class(0), None);
        assert_eq!(lines_class(1), Some("lines-1"));
        assert_eq!(lines_class(4), Some("lines-4"));
        assert_eq!(lines_class(255), Some("lines-4"));
    }

    #[test]
    fn a_column_that_sorts_is_wide_enough_for_its_button() {
        assert_eq!(column_width(Some(1), true), Some(SORT_CHARS));
        assert_eq!(column_width(Some(9), true), Some(9));
        assert_eq!(column_width(Some(255), true), Some(MOST_CHARS));
        assert_eq!(column_width(Some(0), false), Some(1));
        assert_eq!(column_width(None, true), None);
    }

    #[test]
    fn the_least_width_is_the_columns_with_their_padding_rounded_up_to_a_step() {
        // 8 for the free one, 9, 8 and 6, each with 3: 43, so 48.
        assert_eq!(least_class([None, Some(9), Some(8), Some(6)]), "least-48");
        // A step that is met stays.
        assert_eq!(least_class([Some(5), Some(5)]), "least-16");
        // One digit more goes to the next step.
        assert_eq!(least_class([Some(5), Some(6)]), "least-24");
        // A width of 0 counts as 1, one above 40 as 40.
        assert_eq!(least_class([Some(0), Some(0)]), "least-16");
        assert_eq!(least_class([Some(200)]), "least-48");
    }

    #[test]
    fn the_least_width_stays_between_its_first_and_last_step() {
        assert_eq!(least_class([Some(1)]), "least-16");
        assert_eq!(least_class([]), "least-16");
        assert_eq!(least_class([Some(40); 10]), "least-200");
        assert_eq!(least_class(std::iter::repeat_n(None, 100_000)), "least-200");
    }
}
