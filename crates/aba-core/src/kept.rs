//! Words whose room a widget keeps (`widest_of` on `Badge` and `Button` of both twins): the widget
//! is as wide and high as the widest of them, so a status or a label that changes moves nothing.

/// The words of a `widest_of` list that take room: the empty and the blank ones are skipped. An
/// empty result means the widget is drawn as if it had no list.
pub fn kept_words<I>(words: I) -> Vec<String>
where
    I: IntoIterator,
    I::Item: Into<String>,
{
    words
        .into_iter()
        .map(Into::into)
        .filter(|word: &String| !word.trim().is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_words_are_skipped_and_the_rest_stays_in_order() {
        assert_eq!(
            kept_words(["ok", "", "  ", "\t\n", "warning"]),
            ["ok", "warning"]
        );
        assert_eq!(kept_words(["one"]), ["one"]);
        assert_eq!(kept_words(vec![String::from(" spaced ")]), [" spaced "]);
    }

    #[test]
    fn nothing_but_blank_words_is_no_list() {
        assert!(kept_words(Vec::<String>::new()).is_empty());
        assert!(kept_words(["", " "]).is_empty());
    }
}
