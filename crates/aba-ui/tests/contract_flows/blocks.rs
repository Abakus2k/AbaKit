//! The markup contract of the
//! Markdown flow's 0.5.0 additions (heading ids, external links, task lists, the text hook) and
//! those of 0.7.0 (heading links, footnotes, HTML comments dropped, the address hook):
//! each new state rendered on the host and compared with its fixture in tests/contract/flows/
//! (`flows/markdown-*`), which the maud twin `aba_kit::ui::markdown` matches too. Start with
//! `use super::*;` to get `check`, `en`, `aba_ui::*` and `leptos::prelude::*`. The test of 0.4
//! (`markdown_shows_raw_html_as_text`, fixture `flows/markdown`) stays in `contract_flows.rs`.

use super::*;

/// Every fixture of tests/contract/flows/ this file compares (`flows/<name>`); the coverage test
/// in `contract_flows.rs` joins it with the others.
pub(super) const TESTED: &[&str] = &[
    "flows/markdown-address-hook",
    "flows/markdown-external-links",
    "flows/markdown-footnotes",
    "flows/markdown-heading-ids",
    "flows/markdown-heading-links",
    "flows/markdown-html-comments",
    "flows/markdown-id-prefix",
    "flows/markdown-row-headers",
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
fn markdown_points_a_link_to_a_heading_of_the_block_at_its_namespaced_id() {
    let html = en(|| {
        view! {
            <Markdown
                text="See [the prep](#prep) and [the tips](#tips), not [away](/log/b2#prep).\n\n## Prep\n\n## Tips"
                heading_ids=true
            />
        }
        .to_html()
    });
    check("flows/markdown-heading-links", &html);
    // A heading never takes the id of a field or of the shell.
    let ids = en(|| view! { <Markdown text="# Main\n\n## Title" heading_ids=true /> }.to_html());
    assert!(
        ids.contains("id=\"md-main\"") && ids.contains("id=\"md-title\""),
        "{ids}"
    );
    assert!(
        !ids.contains("id=\"main\"") && !ids.contains("id=\"title\""),
        "{ids}"
    );
}

#[test]
fn markdown_shows_footnotes_with_ids_of_their_own() {
    let src = "Mix well.[^a] Then rest.[^b]\n\n[^a]: Stir slowly.\n[^b]: Cover it.";
    let html = en(|| view! { <Markdown text=src footnotes=true /> }.to_html());
    check("flows/markdown-footnotes", &html);
    let plain = en(|| view! { <Markdown text=src /> }.to_html());
    assert!(
        !plain.contains("footnote") && plain.contains("[^a]"),
        "{plain}"
    );
}

#[test]
fn markdown_drops_html_comments_when_asked() {
    let src =
        "Before<!-- note --> after.\n\n<!-- a block -->\n\n<!--\nmany\nlines\n-->\n\n<b>raw</b>";
    let html = en(|| view! { <Markdown text=src drop_html_comments=true /> }.to_html());
    check("flows/markdown-html-comments", &html);
    let plain = en(|| view! { <Markdown text=src /> }.to_html());
    assert!(plain.contains("&lt;!-- note --&gt;"), "{plain}");
}

#[test]
fn markdown_asks_the_apps_address_hook_for_every_link_and_picture() {
    let src = "[Notes](notes/b.md) ![Cover](cover.png) [Elsewhere](https://example.org)";
    let html = en(|| {
        let route = Callback::new(|(url, image): (String, bool)| {
            if url.contains(':') {
                return None;
            }
            let page = if image { "/picture" } else { "/view" };
            Some(format!("{page}?path={url}"))
        });
        view! { <Markdown text=src address_hook=route /> }.to_html()
    });
    check("flows/markdown-address-hook", &html);
    // A hook cannot let a scheme the kit refuses in.
    let bad = en(|| {
        let route = Callback::new(|_: (String, bool)| Some("javascript:alert(1)".to_string()));
        view! { <Markdown text="[x](a.md)" address_hook=route /> }.to_html()
    });
    assert!(!bad.contains("javascript") && !bad.contains("<a "), "{bad}");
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

#[test]
fn markdown_names_a_tables_rows_when_asked() {
    let src = "| Case | Open | Shut |\n|---|:-:|--:|\n| Rain | yes | no |\n| Sun | no | yes |";
    let html = en(|| view! { <Markdown text=src row_headers=true /> }.to_html());
    check("flows/markdown-row-headers", &html);
}

#[test]
fn markdown_gives_a_blocks_ids_its_prefix() {
    let src = "## Mix\n\nSee [above](#mix).[^a]\n\n[^a]: Stir.";
    let html = en(|| {
        view! { <Markdown text=src heading_ids=true footnotes=true id_prefix="n7" /> }.to_html()
    });
    check("flows/markdown-id-prefix", &html);
}
