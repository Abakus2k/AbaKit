//! The rows of a status list (0.13.0): a lamp as the line of a fold, and texts of a fixed number
//! of lines. `check` and `render` come from the parent file.

use super::*;

/// Every fixture this file compares, as `<folder>/<name>`.
pub(super) const TESTED: &[&str] = &[
    "widgets/disclosure-lamp",
    "widgets/row-lines",
    "widgets/table-lines",
];

const COPY: &str = "The last copy is 30 hours old.";

#[test]
fn a_lamp_is_the_line_of_a_fold() {
    check("widgets/disclosure-lamp", || {
        view! {
            <Disclosure
                title="Backup"
                id="backup"
                title_view=move || {
                    view! { <StatusLight label="Backup" state=LampState::Caution bare=true /> }
                }
            >
                <p>"Two checks."</p>
            </Disclosure>
        }
    });
    let heading = render(Lang::English, || {
        view! {
            <Disclosure
                title="Backup"
                heading=3
                title_view=move || {
                    view! { <StatusLight label="Backup" state=LampState::Ok bare=true /> }
                }
            >
                <p></p>
            </Disclosure>
        }
    });
    assert!(heading.contains("<summary><h3><span"), "{heading}");
}

#[test]
fn a_rows_second_line_of_fixed_lines() {
    check("widgets/row-lines", || {
        view! {
            <RowList>
                <Row title="db-3" meta=COPY meta_lines=2 />
                <Row title="db-4" meta_lines=2 />
                <Row title="web" meta="ok" meta_lines=9 link="/checks/web" />
            </RowList>
        }
    });
}

#[test]
fn a_column_of_fixed_lines() {
    check("widgets/table-lines", || {
        let columns = vec![
            Column::text("Name", |r: &(&'static str, &'static str, &'static str)| {
                r.0.to_string()
            })
            .row_header(),
            Column::text(
                "Detail",
                |r: &(&'static str, &'static str, &'static str)| r.1.to_string(),
            )
            .lines(2),
            Column::text("Note", |r: &(&'static str, &'static str, &'static str)| {
                r.2.to_string()
            })
            .one_line()
            .lines(1),
        ];
        let rows = vec![("db-3", COPY, "ok"), ("db-4", "", "")];
        view! { <DataTable caption="Checks" columns=columns rows=rows stacked=true /> }
    });
}

#[test]
fn one_line_takes_the_place_of_lines_and_a_view_has_no_title() {
    let html = render(Lang::English, || {
        let columns = vec![
            Column::text("A", |r: &u8| r.to_string())
                .lines(2)
                .one_line(),
            Column::new("B", |_: &u8| view! { <b>"bold"</b> }.into_any()).lines(3),
        ];
        view! { <DataTable caption="T" columns=columns rows=vec![7_u8] /> }
    });
    assert!(
        html.contains(r#"title="7""#) && html.contains("one-line"),
        "{html}"
    );
    assert!(!html.contains("lines-2"), "{html}");
    let view = html.split(r#"class="lines-3""#).nth(1).expect("the span");
    assert!(
        !view.split('>').next().unwrap_or_default().contains("title"),
        "{html}"
    );
}
