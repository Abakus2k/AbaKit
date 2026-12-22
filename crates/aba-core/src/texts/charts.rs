//! The texts of the charts (`aba_core::chart` and both chart twins): the summary sentence a
//! screen reader reads, the "no values" line, the day and month labels of a time axis, and the
//! words the chart markup writes itself (docs/charts.md). Add a key per text
//! (`key: "English", "Deutsch";`).

crate::strings! {
    /// The texts of the charts.
    Charts {
        /// What a chart without a single value says instead of a plot.
        no_values: "No values yet.", "Noch keine Werte.";
        /// The summary: how many lines have values.
        summary_lines_one: "{n} line", "{n} Linie";
        summary_lines_other: "{n} lines", "{n} Linien";
        /// The summary: how many bars of a ranked chart have values.
        summary_bars_one: "{n} bar", "{n} Balken";
        summary_bars_other: "{n} bars", "{n} Balken";
        /// The summary: how many groups a grouped bar chart has.
        summary_groups_one: "{n} group", "{n} Gruppe";
        summary_groups_other: "{n} groups", "{n} Gruppen";
        /// The summary: the first and the last x.
        summary_range: "{first} to {last}", "{first} bis {last}";
        /// The summary: the series with the highest last value.
        summary_highest: "highest {name} {value}", "am höchsten {name} {value}";
        /// The summary of a chart with one line: its last value.
        summary_last: "last value {value}", "zuletzt {value}";
        /// The disclosure with every value as a table.
        values: "Values", "Werte";
        /// The head of the Values table's first column on a time axis.
        when: "When", "Wann";
        /// The name of the legend, whose checkboxes show and hide the lines.
        legend: "Shown lines", "Angezeigte Linien";
        /// A dot pair's legend key and tip row: whose value is the better one in a row (`{name}`
        /// is the first or the second dot's name).
        ahead: "{name} ahead", "{name} vorn";
        /// A dot pair row's accessible text: who is ahead and by how much (`{delta}` is the
        /// difference as the chart's unit writes it).
        ahead_by: "{name} ahead by {delta}", "{name} vorn um {delta}";
        /// A dot pair row whose two values are the same.
        even: "even", "gleichauf";
        /// The name of a heat tile list that has tips (the focusable wrapper that takes the arrow
        /// keys); an app can give its own name instead.
        tiles_keys: "Tiles with details, arrow keys move between them", "Kacheln mit Details, Pfeiltasten wechseln zwischen ihnen";
        /// The summary of a live chart (0.10.0): each line, the time shown, each mark.
        live_line: "{name}: last {value}, {low} to {high} in view.", "{name}: zuletzt {value}, {low} bis {high} im Bild.";
        live_line_none: "{name}: no value in view.", "{name}: kein Wert im Bild.";
        live_time: "Time {first} to {last}.", "Zeit {first} bis {last}.";
        live_mark: "{label} at {time}.", "{label} bei {time}.";
        /// A live chart that stands still, and the button that stops it or lets it go on.
        paused: "Paused", "Angehalten";
        pause: "Pause", "Anhalten";
        go_on: "Continue", "Weiter";
        /// A day on a time axis and in a summary, and with its year in a read-out.
        day_short: "{day} {month}", "{day}. {month}";
        day_long: "{day} {month} {year}", "{day}. {month} {year}";
        month_jan: "Jan", "Jan.";
        month_feb: "Feb", "Feb.";
        month_mar: "Mar", "März";
        month_apr: "Apr", "Apr.";
        month_may: "May", "Mai";
        month_jun: "Jun", "Juni";
        month_jul: "Jul", "Juli";
        month_aug: "Aug", "Aug.";
        month_sep: "Sep", "Sept.";
        month_oct: "Oct", "Okt.";
        month_nov: "Nov", "Nov.";
        month_dec: "Dec", "Dez.";
    }
}

#[cfg(test)]
mod tests {
    use crate::{Lang, fill, texts};

    #[test]
    fn complete() {
        crate::check_entries("charts", super::ENTRIES);
    }

    #[test]
    fn the_lead_texts_are_in_both_languages() {
        let (en, de) = (texts(Lang::English).charts, texts(Lang::German).charts);
        let name = |t: &str| fill(t, &[("name", "Second")]);
        assert_eq!(name(en.ahead), "Second ahead");
        assert_eq!(name(de.ahead), "Second vorn");
        let by = |t: &str| fill(t, &[("name", "Second"), ("delta", "1.5")]);
        assert_eq!(by(en.ahead_by), "Second ahead by 1.5");
        assert_eq!(by(de.ahead_by), "Second vorn um 1.5");
        assert_eq!((en.even, de.even), ("even", "gleichauf"));
        assert!(en.tiles_keys.contains("arrow keys"));
        assert!(de.tiles_keys.contains("Pfeiltasten"));
    }
}
