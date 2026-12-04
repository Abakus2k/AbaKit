//! Owner: blocks (the 0.5.0 wave; docs/conventions.md, section 13). The markup contract of the
//! Markdown flow's 0.5.0 additions (heading ids, external links, task lists, the text hook):
//! each new state rendered on the host and compared with its fixture in tests/contract/flows/
//! (`flows/markdown-*`), which the maud twin `aba_kit::ui::markdown` matches too. Start with
//! `use super::*;` to get `check`, `en`, `aba_ui::*` and `leptos::prelude::*`. The test of 0.4
//! (`markdown_shows_raw_html_as_text`, fixture `flows/markdown`) stays in `contract_flows.rs`.

use super::*;

/// Every fixture of tests/contract/flows/ this file compares (`flows/<name>`); the coverage test
/// in `contract_flows.rs` joins it with the others.
pub(super) const TESTED: &[&str] = &[
    "flows/markdown-external-links",
    "flows/markdown-heading-ids",
    "flows/markdown-task-lists",
    "flows/markdown-text-hook",
];

#[test]
fn markdown_gives_headings_githubs_ids() {
    let html = en(|| {
        view! {
            <Markdown
                text="## Steps\n\nMix.\n\n## Steps\n\n### Next time (B2)"
                heading_ids=true
            />
        }
        .to_html()
    });
    check("flows/markdown-heading-ids", &html);
}

#[test]
fn markdown_opens_outside_links_in_a_new_tab_and_says_so_in_the_apps_language() {
    let html = en(|| {
        view! {
            <Markdown
                text="[Shop](https://example.org/shop) and [the recipe](/recipes/3)."
                external_links=true
            />
        }
        .to_html()
    });
    check("flows/markdown-external-links", &html);
    let de = in_lang(Lang::German, || {
        view! { <Markdown text="[Laden](https://example.org/shop)" external_links=true /> }
            .to_html()
    });
    assert!(de.contains("(öffnet in einem neuen Tab)"), "{de}");
    // Without the prop the link is that of 0.4.
    let plain = en(|| view! { <Markdown text="[Shop](https://example.org/shop)" /> }.to_html());
    assert!(
        !plain.contains("target") && !plain.contains("sr-only"),
        "{plain}"
    );
}

#[test]
fn markdown_shows_task_lists() {
    let html =
        en(|| view! { <Markdown text="- [x] Flour\n- [ ] Sugar" task_lists=true /> }.to_html());
    check("flows/markdown-task-lists", &html);
    let plain = en(|| view! { <Markdown text="- [x] Flour" /> }.to_html());
    assert!(
        !plain.contains("<input") && plain.contains("[x] Flour"),
        "{plain}"
    );
}

#[test]
fn markdown_runs_the_apps_text_hook_outside_code() {
    let html = en(|| {
        let symbols = Callback::new(|text: String| {
            text.contains("m_m")
                .then(|| text.replace("m_m", "m<sub>m</sub>"))
        });
        view! { <Markdown text="Set m_m, not `m_m`." text_hook=symbols /> }.to_html()
    });
    check("flows/markdown-text-hook", &html);
}
