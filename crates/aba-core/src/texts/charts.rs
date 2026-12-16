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
    #[test]
    fn complete() {
        crate::check_entries("charts", super::ENTRIES);
    }
}
