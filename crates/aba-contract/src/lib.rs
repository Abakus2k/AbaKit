//! The markup contract's tools (docs/markup-contract.md): a widget's Leptos version (aba-ui) and
//! its maud twin (aba-kit's `ui` module) render the same element structure, classes, ARIA and
//! data attributes, and both are compared with one HTML fixture under `tests/contract/`.
//!
//! - [`norm`]: rendered HTML in one canonical form. Comments and Leptos' `<!>` markers go,
//!   whitespace between tags goes and runs of whitespace in a text become one space (trimmed),
//!   attributes are sorted by name, class names are sorted, `x=""` is written `x`, a self-closing
//!   tag is written as HTML writes it, and entities are written one way. What is left is what
//!   the contract fixes: elements, their order and nesting, attributes and their values, texts.
//! - [`assert_fixture`]: a rendering against a fixture. A fixture may hold placeholders:
//!   `{{name}}` stands for an id-like value (`[A-Za-z0-9_.:-]+`) that is the same everywhere the
//!   same name appears (a generated id: `id="{{f}}"` ... `aria-describedby="{{f}}-help"`), and
//!   `{{*}}` stands for anything up to the next literal part (an icon's drawing: `{{*}}</svg>`).
//! - [`layout`]: does a page follow `docs/layout.md`?
//! - [`classes`], [`assert_styled`] and [`assert_csp_clean`]: every class has a rule in the theme,
//!   and nothing inline that the CSP would block.
//!
//! ```
//! use aba_contract::{assert_matches, norm};
//!
//! let rendered = r#"<div class="b a"><!><input  id="f-3" type="text"/><p id="f-3-help"> Hi </p></div>"#;
//! assert_eq!(
//!     norm(rendered),
//!     r#"<div class="a b"><input id="f-3" type="text"><p id="f-3-help">Hi</p></div>"#
//! );
//! assert_matches(
//!     "<div class=\"a b\">\n  <input type=\"text\" id=\"{{f}}\">\n  <p id=\"{{f}}-help\">Hi</p>\n</div>",
//!     rendered,
//! );
//! ```

pub mod layout;

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

/// Elements HTML writes without an end tag.
const VOID: [&str; 13] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];

/// One piece of parsed markup.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Node {
    /// `<name attrs>`; `void` when HTML writes no end tag for it.
    Start {
        name: String,
        attrs: Vec<(String, Option<String>)>,
        void: bool,
    },
    End(String),
    Text(String),
    /// `<!DOCTYPE html>` and the like, kept as written (lower-cased).
    Decl(String),
}

/// Decodes the entities a renderer may write (`&amp;`, `&lt;`, `&gt;`, `&quot;`, `&apos;`,
/// `&nbsp;`, `&#NN;`, `&#xHH;`); an unknown one stays as it is.
fn decode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let window = &rest.as_bytes()[..rest.len().min(12)];
        let Some(end) = window.iter().position(|b| *b == b';') else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let entity = &rest[1..end];
        let decoded = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some('\u{a0}'),
            _ => entity
                .strip_prefix("#x")
                .or_else(|| entity.strip_prefix("#X"))
                .and_then(|hex| u32::from_str_radix(hex, 16).ok())
                .or_else(|| entity.strip_prefix('#').and_then(|d| d.parse().ok()))
                .and_then(char::from_u32),
        };
        match decoded {
            Some(c) => {
                out.push(c);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// A text written one way: `&`, `<` and `>` as entities, everything else as it is.
fn encode_text(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// An attribute value written one way: `&`, `"`, `<` and `>` as entities.
fn encode_attr(text: &str) -> String {
    encode_text(text).replace('"', "&quot;")
}

/// Whitespace runs as one space, trimmed.
fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Parses `markup` into nodes (lenient: what a renderer writes, not every HTML).
fn parse(markup: &str) -> Vec<Node> {
    let markup = markup.replace("\r\n", "\n");
    let bytes = markup.as_bytes();
    let mut nodes = Vec::new();
    let mut i = 0;
    let mut text_start = 0;
    // A text split by a comment or a marker is one text in the document: its pieces are joined
    // before the whitespace is collapsed.
    let mut pending = String::new();
    let flush_text = |nodes: &mut Vec<Node>, pending: &mut String| {
        let text = collapse(&decode(pending));
        if !text.is_empty() {
            nodes.push(Node::Text(text));
        }
        pending.clear();
    };
    while i < bytes.len() {
        if bytes[i] != b'<' {
            i += 1;
            continue;
        }
        let rest = &markup[i..];
        if rest.starts_with("<!--") {
            pending.push_str(&markup[text_start..i]);
            let end = rest.find("-->").map_or(markup.len(), |e| i + e + 3);
            i = end;
            text_start = i;
        } else if rest.starts_with("<!>") {
            pending.push_str(&markup[text_start..i]);
            i += 3;
            text_start = i;
        } else if rest.starts_with("<!") {
            pending.push_str(&markup[text_start..i]);
            flush_text(&mut nodes, &mut pending);
            let end = rest.find('>').map_or(markup.len(), |e| i + e + 1);
            nodes.push(Node::Decl(markup[i..end].to_ascii_lowercase()));
            i = end;
            text_start = i;
        } else if rest.starts_with("</") {
            pending.push_str(&markup[text_start..i]);
            flush_text(&mut nodes, &mut pending);
            let end = rest.find('>').map_or(markup.len(), |e| i + e + 1);
            let name = markup[i + 2..end - 1].trim().to_ascii_lowercase();
            if !VOID.contains(&name.as_str()) {
                nodes.push(Node::End(name));
            }
            i = end;
            text_start = i;
        } else if rest.len() > 1 && rest.as_bytes()[1].is_ascii_alphabetic() {
            pending.push_str(&markup[text_start..i]);
            flush_text(&mut nodes, &mut pending);
            let (node, self_closing, used) = start_tag(rest);
            let name = match &node {
                Node::Start { name, .. } => name.clone(),
                _ => unreachable!(),
            };
            let void = VOID.contains(&name.as_str());
            nodes.push(node);
            if self_closing && !void {
                nodes.push(Node::End(name));
            }
            i += used;
            text_start = i;
        } else {
            i += 1;
        }
    }
    pending.push_str(&markup[text_start..]);
    flush_text(&mut nodes, &mut pending);
    nodes
}

/// One start tag at the beginning of `rest`: the node, whether it ended in `/>`, and its length.
fn start_tag(rest: &str) -> (Node, bool, usize) {
    let bytes = rest.as_bytes();
    let mut i = 1;
    while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' && bytes[i] != b'/'
    {
        i += 1;
    }
    let name = rest[1..i].to_ascii_lowercase();
    let mut attrs: Vec<(String, Option<String>)> = Vec::new();
    let mut self_closing = false;
    loop {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        match bytes[i] {
            b'>' => {
                i += 1;
                break;
            }
            b'/' => {
                self_closing = true;
                i += 1;
                continue;
            }
            _ => {}
        }
        let start = i;
        while i < bytes.len()
            && !bytes[i].is_ascii_whitespace()
            && !matches!(bytes[i], b'=' | b'>')
            && !(bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'>'))
        {
            i += 1;
        }
        let attr = rest[start..i].to_ascii_lowercase();
        let mut value = None;
        if i < bytes.len() && bytes[i] == b'=' {
            i += 1;
            if i < bytes.len() && (bytes[i] == b'"' || bytes[i] == b'\'') {
                let quote = bytes[i];
                let from = i + 1;
                let to = rest[from..]
                    .find(quote as char)
                    .map_or(rest.len(), |e| from + e);
                value = Some(decode(&rest[from..to]));
                i = (to + 1).min(rest.len());
            } else {
                let from = i;
                while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' {
                    i += 1;
                }
                value = Some(decode(&rest[from..i]));
            }
        }
        if !attr.is_empty() {
            attrs.push((attr, value));
        }
    }
    let void = VOID.contains(&name.as_str());
    (
        Node::Start {
            name,
            attrs: canonical_attrs(attrs),
            void,
        },
        self_closing,
        i,
    )
}

/// Attributes in name order; class names sorted and deduplicated (an empty class goes);
/// an empty value written as no value.
fn canonical_attrs(attrs: Vec<(String, Option<String>)>) -> Vec<(String, Option<String>)> {
    let mut map: BTreeMap<String, Option<String>> = BTreeMap::new();
    for (name, value) in attrs {
        let value = if name == "class" {
            let classes: BTreeSet<&str> =
                value.as_deref().unwrap_or("").split_whitespace().collect();
            if classes.is_empty() {
                continue;
            }
            Some(classes.into_iter().collect::<Vec<_>>().join(" "))
        } else {
            value.filter(|v| !v.is_empty())
        };
        map.insert(name, value);
    }
    map.into_iter().collect()
}

fn write_node(node: &Node, out: &mut String) {
    match node {
        Node::Start { name, attrs, .. } => {
            out.push('<');
            out.push_str(name);
            for (attr, value) in attrs {
                out.push(' ');
                out.push_str(attr);
                if let Some(value) = value {
                    out.push_str("=\"");
                    out.push_str(&encode_attr(value));
                    out.push('"');
                }
            }
            out.push('>');
        }
        Node::End(name) => {
            out.push_str("</");
            out.push_str(name);
            out.push('>');
        }
        Node::Text(text) => out.push_str(&encode_text(text)),
        Node::Decl(decl) => out.push_str(decl),
    }
}

/// `markup` in the canonical one-line form (see the crate docs).
pub fn norm(markup: &str) -> String {
    let mut out = String::with_capacity(markup.len());
    for node in parse(markup) {
        write_node(&node, &mut out);
    }
    out
}

/// `markup` canonical, one node per line, indented by nesting: for reading a difference.
pub fn pretty(markup: &str) -> String {
    let mut out = String::new();
    let mut depth = 0usize;
    for node in parse(markup) {
        if matches!(node, Node::End(_)) {
            depth = depth.saturating_sub(1);
        }
        out.push_str(&"  ".repeat(depth));
        write_node(&node, &mut out);
        out.push('\n');
        if let Node::Start { void: false, .. } = node {
            depth += 1;
        }
    }
    out
}

/// One part of a fixture after [`norm`]: literal text, a named placeholder or the wildcard.
#[derive(Debug)]
enum Part<'a> {
    Literal(&'a str),
    Named(&'a str),
    Any,
}

fn parts(pattern: &str) -> Vec<Part<'_>> {
    let mut out = Vec::new();
    let mut rest = pattern;
    while let Some(start) = rest.find("{{") {
        let Some(len) = rest[start + 2..].find("}}") else {
            break;
        };
        if start > 0 {
            out.push(Part::Literal(&rest[..start]));
        }
        let name = rest[start + 2..start + 2 + len].trim();
        out.push(if name == "*" {
            Part::Any
        } else {
            Part::Named(name)
        });
        rest = &rest[start + 2 + len + 2..];
    }
    if !rest.is_empty() {
        out.push(Part::Literal(rest));
    }
    out
}

fn id_like(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | ':'))
}

/// Matches a normalised pattern against normalised markup: the placeholders' values, or the
/// byte offset in `actual` where it stops matching.
fn match_parts(pattern: &str, actual: &str) -> Result<BTreeMap<String, String>, usize> {
    let parts = parts(pattern);
    let mut bound: BTreeMap<String, String> = BTreeMap::new();
    let mut pos = 0;
    for (index, part) in parts.iter().enumerate() {
        let next_literal = parts[index + 1..].iter().find_map(|p| match p {
            Part::Literal(l) => Some(*l),
            _ => None,
        });
        match part {
            Part::Literal(lit) => {
                if !actual[pos..].starts_with(lit) {
                    let same = actual[pos..]
                        .bytes()
                        .zip(lit.bytes())
                        .take_while(|(a, b)| a == b)
                        .count();
                    return Err(pos + same);
                }
                pos += lit.len();
            }
            Part::Named(name) => {
                if let Some(value) = bound.get(*name) {
                    if !actual[pos..].starts_with(value.as_str()) {
                        return Err(pos);
                    }
                    pos += value.len();
                } else {
                    let end = match next_literal {
                        Some(lit) => actual[pos..].find(lit).map(|e| pos + e).ok_or(pos)?,
                        None => actual.len(),
                    };
                    let value = &actual[pos..end];
                    // A shorter id-like run, when the literal also starts inside the value.
                    let value = if id_like(value) {
                        value
                    } else {
                        return Err(pos);
                    };
                    bound.insert((*name).to_string(), value.to_string());
                    pos = end;
                }
            }
            Part::Any => {
                pos = match next_literal {
                    Some(lit) => actual[pos..].find(lit).map(|e| pos + e).ok_or(pos)?,
                    None => actual.len(),
                };
            }
        }
    }
    if pos == actual.len() {
        Ok(bound)
    } else {
        Err(pos)
    }
}

/// Panics unless `rendered` matches `pattern` (both normalised; `pattern` may hold `{{name}}` and
/// `{{*}}`). Returns the placeholders' values.
#[track_caller]
pub fn assert_matches(pattern: &str, rendered: &str) -> BTreeMap<String, String> {
    let (pattern, actual) = (norm(pattern), norm(rendered));
    match match_parts(&pattern, &actual) {
        Ok(bound) => bound,
        Err(mut at) => {
            while !actual.is_char_boundary(at) {
                at -= 1;
            }
            let from = actual[..at]
                .char_indices()
                .rev()
                .nth(80)
                .map_or(0, |(i, _)| i);
            let to = actual[at..]
                .char_indices()
                .nth(80)
                .map_or(actual.len(), |(i, _)| at + i);
            panic!(
                "the markup differs from the contract at byte {at}:\n  ...{}[HERE>]{}...\n\nexpected (contract):\n{}\nrendered:\n{}",
                &actual[from..at],
                &actual[at..to],
                pretty(&pattern),
                pretty(&actual),
            )
        }
    }
}

/// The repository's root (two folders above this crate).
pub fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("crates/aba-contract sits two folders below the root")
        .to_path_buf()
}

/// Where the fixture `name` lives: `tests/contract/<name>.html` (`name` like `widgets/button-primary`).
pub fn fixture_path(name: &str) -> PathBuf {
    repo_root()
        .join("tests")
        .join("contract")
        .join(format!("{name}.html"))
}

/// The fixture `name`, as written.
#[track_caller]
pub fn fixture(name: &str) -> String {
    let path = fixture_path(name);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("no fixture {name} ({}): {e}", path.display()))
}

/// Panics unless `rendered` matches the fixture `name`; returns the placeholders' values.
#[track_caller]
pub fn assert_fixture(name: &str, rendered: &str) -> BTreeMap<String, String> {
    let pattern = fixture(name);
    let (p, a) = (norm(&pattern), norm(rendered));
    match match_parts(&p, &a) {
        Ok(bound) => bound,
        Err(_) => {
            eprintln!("fixture: {}", fixture_path(name).display());
            assert_matches(&pattern, rendered)
        }
    }
}

/// The fixture names in `tests/contract/<folder>/` (`<folder>/<file stem>`), sorted: an area's
/// test checks that it compares every one of them.
pub fn fixture_names(folder: &str) -> Vec<String> {
    let dir = repo_root().join("tests").join("contract").join(folder);
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "html"))
                .filter_map(|p| {
                    p.file_stem()
                        .map(|s| format!("{folder}/{}", s.to_string_lossy()))
                })
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

/// Panics unless `tested` names every fixture in `tests/contract/<folder>/`.
#[track_caller]
pub fn assert_every_fixture_tested(folder: &str, tested: &[&str]) {
    let tested: BTreeSet<&str> = tested.iter().copied().collect();
    let missing: Vec<String> = fixture_names(folder)
        .into_iter()
        .filter(|name| !tested.contains(name.as_str()))
        .collect();
    assert!(missing.is_empty(), "fixtures no test compares: {missing:?}");
}

/// The class names `markup` uses.
pub fn classes(markup: &str) -> BTreeSet<String> {
    parse(markup)
        .into_iter()
        .filter_map(|node| match node {
            Node::Start { attrs, .. } => attrs
                .into_iter()
                .find(|(name, _)| name == "class")
                .and_then(|(_, value)| value),
            _ => None,
        })
        .flat_map(|value| {
            value
                .split_whitespace()
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Whether a selector in `css` names `.class`: alone, before a descendant or a child, in a list,
/// joined to another class, with a state or an attribute.
pub fn styled(css: &str, class: &str) -> bool {
    let needle = format!(".{class}");
    css.match_indices(&needle).any(|(at, _)| {
        css[at + needle.len()..]
            .chars()
            .next()
            .is_some_and(|c| " ,.:[>{)~+\n\r".contains(c))
    })
}

/// Panics unless every class of `markup` has a rule in `css`, apart from `unstyled` (a class that
/// is only a hook for a script or a test).
#[track_caller]
pub fn assert_styled(markup: &str, css: &str, unstyled: &[&str]) {
    let missing: Vec<String> = classes(markup)
        .into_iter()
        .filter(|class| !unstyled.contains(&class.as_str()) && !styled(css, class))
        .collect();
    assert!(
        missing.is_empty(),
        "classes without a rule in the theme: {missing:?}"
    );
}

/// Panics when `markup` holds something the production CSP blocks or forbids by rule: a `style`
/// attribute, a `<style>` or `<script>` element, an `on*` handler attribute, a `javascript:` URL.
#[track_caller]
pub fn assert_csp_clean(markup: &str) {
    for node in parse(markup) {
        match node {
            Node::Start { name, attrs, .. } => {
                assert!(name != "script" && name != "style", "a <{name}> element");
                for (attr, value) in attrs {
                    assert!(attr != "style", "an inline style on <{name}>");
                    assert!(
                        !attr.starts_with("on"),
                        "an inline handler {attr} on <{name}>"
                    );
                    assert!(
                        !value
                            .unwrap_or_default()
                            .trim_start()
                            .starts_with("javascript:"),
                        "a javascript: URL on <{name}>"
                    );
                }
            }
            _ => continue,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markers_comments_and_whitespace_go() {
        assert_eq!(
            norm("<p>\n  <!-- a note -->\n  Hello   <!>world\n</p>"),
            "<p>Hello world</p>"
        );
        assert_eq!(
            norm("<ul>\n  <li>a</li>\n  <li>b</li>\n</ul>"),
            "<ul><li>a</li><li>b</li></ul>"
        );
    }

    #[test]
    fn attributes_and_classes_are_sorted() {
        assert_eq!(
            norm(r#"<button type="button" class="primary btn btn" aria-pressed="true">x</button>"#),
            r#"<button aria-pressed="true" class="btn primary" type="button">x</button>"#
        );
        assert_eq!(norm(r#"<div class="">x</div>"#), "<div>x</div>");
        assert_eq!(
            norm(r#"<input disabled="" checked>"#),
            "<input checked disabled>"
        );
    }

    #[test]
    fn void_and_self_closing_tags_are_written_as_html_does() {
        assert_eq!(norm(r#"<input type="text"/>"#), r#"<input type="text">"#);
        assert_eq!(
            norm(r#"<input type="text"></input>"#),
            r#"<input type="text">"#
        );
        assert_eq!(
            norm(r#"<svg><path d="M1 2"/></svg>"#),
            r#"<svg><path d="M1 2"></path></svg>"#
        );
        assert_eq!(norm("<!DOCTYPE html><br/>"), "<!doctype html><br>");
    }

    #[test]
    fn entities_are_written_one_way() {
        assert_eq!(
            norm(
                r#"<a title='a &quot;b&quot; &#39;c&#x27; &gt; d'>x &gt; y &amp; &#34;z&#34;</a>"#
            ),
            r#"<a title="a &quot;b&quot; 'c' &gt; d">x &gt; y &amp; "z"</a>"#
        );
        assert_eq!(
            norm("<p>1 &lt; 2 &unknown; &</p>"),
            "<p>1 &lt; 2 &amp;unknown; &amp;</p>"
        );
        assert_eq!(
            norm(r#"<p title="a > b">c</p>"#),
            r#"<p title="a &gt; b">c</p>"#
        );
    }

    #[test]
    fn placeholders_bind_ids_and_the_wildcard_skips() {
        let bound = assert_matches(
            r#"<label for="{{f}}">Name</label><input id="{{f}}" aria-describedby="{{f}}-help"><svg class="icon">{{*}}</svg>"#,
            r#"<label for="f-12">Name</label><input aria-describedby="f-12-help" id="f-12"><svg class="icon"><path d="M1 2"></path></svg>"#,
        );
        assert_eq!(bound["f"], "f-12");
    }

    #[test]
    #[should_panic(expected = "differs from the contract")]
    fn a_placeholder_keeps_its_value() {
        assert_matches(
            r#"<label for="{{f}}">N</label><input id="{{f}}">"#,
            r#"<label for="f-1">N</label><input id="f-2">"#,
        );
    }

    #[test]
    #[should_panic(expected = "differs from the contract")]
    fn a_missing_attribute_fails() {
        assert_matches(r#"<p role="alert">x</p>"#, "<p>x</p>");
    }

    #[test]
    #[should_panic(expected = "differs from the contract")]
    fn trailing_markup_fails() {
        assert_matches("<p>x</p>", "<p>x</p><p>y</p>");
    }

    #[test]
    fn classes_and_their_rules() {
        let css = ".btn { x: y; }\n.btn.primary { }\n.chip:hover { }\n.row > .x { }\n";
        assert!(styled(css, "btn") && styled(css, "primary") && styled(css, "chip"));
        assert!(styled(css, "row") && styled(css, "x"));
        assert!(!styled(css, "bt") && !styled(css, "chips"));
        assert_eq!(
            classes(r#"<a class="btn primary"><b class="x"></b></a>"#),
            ["btn", "primary", "x"]
                .into_iter()
                .map(String::from)
                .collect()
        );
        assert_styled(r#"<a class="btn hook"></a>"#, css, &["hook"]);
        assert_csp_clean(r#"<a class="btn" href="/x" aria-label="on">x</a>"#);
    }

    #[test]
    #[should_panic(expected = "inline style")]
    fn an_inline_style_is_caught() {
        assert_csp_clean(r#"<div style="color: red"></div>"#);
    }

    #[test]
    #[should_panic(expected = "inline handler")]
    fn an_inline_handler_is_caught() {
        assert_csp_clean(r#"<button onclick="x()"></button>"#);
    }

    /// Every fixture under tests/contract/ says what it is, normalises to itself, holds only
    /// closed placeholders and nothing the CSP blocks.
    #[test]
    fn every_fixture_is_well_formed() {
        let mut count = 0;
        for folder in ["existing", "widgets", "flows", "themes", "maud"] {
            for name in fixture_names(folder) {
                count += 1;
                let text = fixture(&name);
                assert!(
                    text.starts_with("<!-- "),
                    "{name}: no comment saying what it is"
                );
                let once = norm(&text);
                assert_eq!(norm(&once), once, "{name}: the normal form is not stable");
                assert_eq!(
                    once.matches("{{").count(),
                    once.matches("}}").count(),
                    "{name}: an unclosed placeholder"
                );
                assert!(!once.is_empty(), "{name}: empty");
                assert_csp_clean(&once);
            }
        }
        assert!(count >= 60, "only {count} fixtures found");
    }

    #[test]
    fn pretty_indents_by_nesting() {
        assert_eq!(
            pretty("<ul><li>a<br></li></ul>"),
            "<ul>\n  <li>\n    a\n    <br>\n  </li>\n</ul>\n"
        );
    }
}
