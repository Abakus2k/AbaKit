//! The committed stylesheet is what its sources make: `assets/aba-theme.css` equals the partials
//! in `assets/theme/` put together, and `00-tokens.css` equals the token table's output once it
//! has one. On a failure: run `cargo xtask css` and commit what it wrote.

#[test]
fn the_committed_stylesheet_is_the_partials_put_together() {
    let root = xtask::root();
    let differs = xtask::css(&root, true).expect("the stylesheet's sources are readable");
    assert!(
        differs.is_empty(),
        "out of date: {differs:?}; run `cargo xtask css`"
    );
}

#[test]
fn every_partial_has_its_owner_and_the_order_is_fixed() {
    let root = xtask::root();
    let names: Vec<String> = xtask::partials(&root)
        .unwrap()
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        names,
        [
            "00-tokens.css",
            "10-base.css",
            "20-shell.css",
            "21-one-screen.css",
            "30-blocks.css",
            "31-page-head.css",
            "35-forms.css",
            "40-existing.css",
            "50-widgets.css",
            "51-tips.css",
            "53-menu.css",
            "55-blocks.css",
            "56-browse.css",
            "57-data.css",
            "58-charts.css",
            "59-live.css",
            "59-sideview.css",
            "59-tools.css",
            "59-yes-no.css",
            "60-flows.css",
            "61-over.css",
            "65-markdown.css",
            "70-themes.css",
            "80-maud.css",
        ]
    );
    for path in xtask::partials(&root).unwrap() {
        let text = xtask::read_lf(&path).unwrap();
        assert!(
            text.starts_with("/* Owner: "),
            "{} names no owner",
            path.display()
        );
        // The CSP and the theme tests: nothing from another origin.
        for forbidden in ["url(", "@import", "@font-face", "http:", "https:", "//"] {
            assert!(
                !text.contains(forbidden),
                "{forbidden} in {}",
                path.display()
            );
        }
    }
}
