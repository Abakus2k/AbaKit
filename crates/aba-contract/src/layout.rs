//! The layout check: the rules of `docs/layout.md` that can be read from a page's HTML
//! ([`Layout::assert_page`], [`Layout::assert_nav`]). What only a browser knows (where the bar
//! is, how big a target is) is checked by `aba_browser_tests::layout::assert_layout`, which uses
//! the same [`Layout`] and its exceptions.
//!
//! ```
//! use aba_contract::layout::{Layout, Rule};
//!
//! let html = r#"<html lang="en"><body><div class="shell">
//!   <nav class="nav"><ul class="nav-list">
//!     <li><a class="nav-link" href="/"><svg class="icon"></svg><span class="nav-label">Today</span></a></li>
//!     <li><a class="nav-link" href="/settings"><svg class="icon">
//!       <path d="M12 9a3 3 0 1 0 0 6a3 3 0 1 0 0-6z"></path>
//!       <path d="M19.4 15a1.65"></path></svg><span class="nav-label">Settings</span></a></li>
//!   </ul></nav>
//!   <main><div class="page"><h1>Week</h1></div></main>
//! </div></body></html>"#;
//! let layout = Layout::new("Pantry").except_everywhere(Rule::Settings, "a demo with a cut gear");
//! assert!(layout.judge("/", &layout.read_page("/", html)).is_empty());
//! ```
//!
//! Error pages (`MessagePage`) have no frame of their own and are not checked: do not pass them.

use std::collections::BTreeSet;

use crate::{Node, parse};

/// A rule of `docs/layout.md` that a check reads. The number and the sentence are those of the
/// document (a test holds them together).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Rule {
    /// 1: the kit's frame, the bar at the bottom and the list on the left (browser check).
    Frame,
    /// 2: at most five places in the phone's bar.
    Places,
    /// 3: an icon and one short word on every entry, the same order on phone and desktop.
    Icons,
    /// 4: the first entry is the start screen at `/`.
    Start,
    /// 5: nothing but the kit's menu is called More.
    More,
    /// 6: settings last, at `/settings`, with the kit's word and the gear.
    Settings,
    /// 9: one visible title that names the screen.
    VisibleTitle,
    /// 10: a screen outside the navigation has a back link above its title.
    Back,
    /// 10: that screen's entry stays marked.
    Parent,
    /// 20: nothing scrolls sideways (browser check).
    Width,
}

impl Rule {
    /// Every rule, in the document's order.
    pub const ALL: [Rule; 10] = [
        Rule::Frame,
        Rule::Places,
        Rule::Icons,
        Rule::Start,
        Rule::More,
        Rule::Settings,
        Rule::VisibleTitle,
        Rule::Back,
        Rule::Parent,
        Rule::Width,
    ];

    /// The rule's number in `docs/layout.md`.
    pub const fn number(self) -> u8 {
        match self {
            Rule::Frame => 1,
            Rule::Places => 2,
            Rule::Icons => 3,
            Rule::Start => 4,
            Rule::More => 5,
            Rule::Settings => 6,
            Rule::VisibleTitle => 9,
            Rule::Back | Rule::Parent => 10,
            Rule::Width => 20,
        }
    }

    /// The rule in the words of `docs/layout.md`.
    pub const fn sentence(self) -> &'static str {
        match self {
            Rule::Frame => "The app uses the kit's frame",
            Rule::Places => "The phone's bar has at most five places",
            Rule::Icons => "Every entry has an icon and one short word",
            Rule::Start => "The first entry is the start screen, at /",
            Rule::More => "No page and no entry is called More",
            Rule::Settings => "Settings are the last entry, at /settings",
            Rule::VisibleTitle => "A screen has one visible title at the top left",
            Rule::Back => "A screen that is not in the navigation has a back link above its title",
            Rule::Parent => "That screen's entry stays marked in the navigation",
            Rule::Width => "Nothing scrolls sideways",
        }
    }

    /// Whether [`Layout::assert_page`] reads this rule.
    pub const fn on_page(self) -> bool {
        !matches!(self, Rule::Frame | Rule::Width)
    }

    /// Whether the browser check reads this rule itself (besides what it reads through the page
    /// check).
    pub const fn in_browser(self) -> bool {
        matches!(
            self,
            Rule::Frame | Rule::Places | Rule::VisibleTitle | Rule::Back | Rule::Width
        )
    }
}

/// The rules [`Layout::assert_nav`] reads.
const NAV_RULES: [Rule; 5] = [
    Rule::Places,
    Rule::Icons,
    Rule::Start,
    Rule::More,
    Rule::Settings,
];

/// The gear of `aba_core::Icon::Gear` (a test holds the two together).
#[doc(hidden)]
pub const GEAR_PATHS: [&str; 2] = [
    "M12 9a3 3 0 1 0 0 6a3 3 0 1 0 0-6z",
    "M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z",
];

/// The longest word a tab may carry ("Einstellungen" has 13 letters; five tabs of them fit a
/// 320 px phone).
const LONGEST_WORD: usize = 15;

/// Something a check found on a page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub rule: Rule,
    /// What was found.
    pub found: String,
    /// What to write instead.
    pub instead: String,
}

/// What a check read on one page: the rules it could judge, those that had something to say, and
/// what it found. The browser check adds its own and joins the pages of its two window sizes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Seen {
    scope: BTreeSet<Rule>,
    applied: BTreeSet<Rule>,
    findings: Vec<Finding>,
}

impl Seen {
    /// A rule this check can judge and that had something to say on the page.
    pub fn applied(&mut self, rule: Rule) {
        self.scope.insert(rule);
        self.applied.insert(rule);
    }

    /// A problem; `rule` counts as applied.
    pub fn add(&mut self, rule: Rule, found: impl Into<String>, instead: impl Into<String>) {
        self.applied(rule);
        let finding = Finding {
            rule,
            found: found.into(),
            instead: instead.into(),
        };
        if !self.findings.contains(&finding) {
            self.findings.push(finding);
        }
    }

    /// The other check's findings with these.
    pub fn join(&mut self, other: Seen) {
        self.scope.extend(other.scope);
        self.applied.extend(other.applied);
        for finding in other.findings {
            if !self.findings.contains(&finding) {
                self.findings.push(finding);
            }
        }
    }

    pub fn findings(&self) -> &[Finding] {
        &self.findings
    }
}

#[derive(Debug, Clone)]
struct Exception {
    /// `None`: on every page.
    path: Option<String>,
    rule: Rule,
    reason: String,
}

/// An app's layout: its name (which a title must not repeat) and the pages that differ, each
/// with its reason.
#[derive(Debug, Clone)]
pub struct Layout {
    app: String,
    exceptions: Vec<Exception>,
}

/// An address without query and hash, without the server and without a slash at its end.
fn clean(address: &str) -> String {
    let mut path = address.split(['?', '#']).next().unwrap_or("");
    for scheme in ["http://", "https://"] {
        if let Some(rest) = path.strip_prefix(scheme) {
            path = rest.find('/').map_or("/", |at| &rest[at..]);
        }
    }
    let trimmed = path.trim_end_matches('/');
    if trimmed.is_empty() && path.starts_with('/') {
        "/".to_string()
    } else {
        trimmed.to_string()
    }
}

impl Layout {
    /// The layout of the app called `app` (the name a screen's title must not be).
    pub fn new(app: impl Into<String>) -> Layout {
        Layout {
            app: app.into(),
            exceptions: Vec::new(),
        }
    }

    /// The page at `path` may differ from `rule`, for `reason`. An exception that a checked page
    /// does not need is a problem, so an old one does not stay. A blank reason panics.
    #[track_caller]
    pub fn except(self, path: &str, rule: Rule, reason: &str) -> Layout {
        self.exception(Some(clean(path)), rule, reason)
    }

    /// Every page may differ from `rule`, for `reason`; a page on which the rule has something to
    /// say and is met does not need it, which is a problem. A blank reason panics.
    #[track_caller]
    pub fn except_everywhere(self, rule: Rule, reason: &str) -> Layout {
        self.exception(None, rule, reason)
    }

    #[track_caller]
    fn exception(mut self, path: Option<String>, rule: Rule, reason: &str) -> Layout {
        assert!(
            !reason.trim().is_empty(),
            "an exception from rule {} needs a reason",
            rule.number()
        );
        self.exceptions.push(Exception {
            path,
            rule,
            reason: reason.trim().to_string(),
        });
        self
    }

    /// Panics unless the page at `path` (query and hash do not count), rendered as `html`,
    /// follows the rules: one line per problem, all of them at once.
    #[track_caller]
    pub fn assert_page(&self, path: &str, html: &str) {
        report(&self.judge(path, &self.read_page(path, html)));
    }

    /// Panics unless the navigation in `html` (the frame of a client app rendered on the host,
    /// or any page) follows the rules of the navigation: places, icons and words, the start, no
    /// More, settings last.
    #[track_caller]
    pub fn assert_nav(&self, html: &str) {
        report(&self.judge("navigation", &self.read_nav(html)));
    }

    /// What the page check reads on the page at `path`, before the exceptions.
    pub fn read_page(&self, path: &str, html: &str) -> Seen {
        let doc = Doc::read(html);
        let path = clean(path);
        let mut seen = Seen::default();
        seen.scope
            .extend(Rule::ALL.into_iter().filter(|r| r.on_page()));
        let nav = Nav::read(&doc);
        if let Some(nav) = &nav {
            self.check_nav(&doc, nav, &mut seen);
        } else {
            seen.add(
                Rule::Start,
                "no navigation (ul.nav-list)",
                "the kit's Shell or AppFrame with its entries",
            );
        }
        self.check_title(&doc, &mut seen);
        if let Some(nav) = &nav
            && !nav.hrefs().any(|href| href == path)
        {
            check_back(&doc, nav, &mut seen);
        }
        seen
    }

    /// What the page check reads in the navigation alone, before the exceptions.
    pub fn read_nav(&self, html: &str) -> Seen {
        let doc = Doc::read(html);
        let mut seen = Seen::default();
        seen.scope.extend(NAV_RULES);
        match Nav::read(&doc) {
            Some(nav) => self.check_nav(&doc, &nav, &mut seen),
            None => seen.add(
                Rule::Start,
                "no navigation (ul.nav-list)",
                "the kit's Shell or AppFrame with its entries",
            ),
        }
        seen
    }

    /// The problems as lines, after the exceptions: one per rule and page, with the address, the
    /// rule's number and sentence, what was found and what to write instead. Empty when the page
    /// follows the layout.
    pub fn judge(&self, address: &str, seen: &Seen) -> Vec<String> {
        let path = clean(address);
        let mut lines = Vec::new();
        for rule in Rule::ALL {
            let here: Vec<&Exception> = self
                .exceptions
                .iter()
                .filter(|e| e.rule == rule && e.path.as_ref().is_none_or(|p| *p == path))
                .collect();
            let found: Vec<&Finding> = seen.findings.iter().filter(|f| f.rule == rule).collect();
            let head = format!("{address}: rule {} \"{}\"", rule.number(), rule.sentence());
            if found.is_empty() {
                for e in here {
                    let judged = match e.path {
                        Some(_) => seen.scope.contains(&rule),
                        None => seen.applied.contains(&rule),
                    };
                    if judged {
                        lines.push(one_line(&format!(
                            "{head}: found an exception that is not needed (\"{}\"); write: take \
                             it out of the layout",
                            e.reason
                        )));
                    }
                }
            } else if here.is_empty() {
                let mut what: Vec<&str> = Vec::new();
                let mut instead: Vec<&str> = Vec::new();
                for f in found {
                    if !what.contains(&f.found.as_str()) {
                        what.push(&f.found);
                    }
                    if !instead.contains(&f.instead.as_str()) {
                        instead.push(&f.instead);
                    }
                }
                lines.push(one_line(&format!(
                    "{head}: found {}; write: {}",
                    what.join(", "),
                    instead.join(", ")
                )));
            }
        }
        lines
    }

    fn check_nav(&self, doc: &Doc, nav: &Nav, seen: &mut Seen) {
        for rule in NAV_RULES {
            seen.applied(rule);
        }
        let places = nav.places();
        if places > 5 {
            seen.add(
                Rule::Places,
                format!("{places} places in the phone's bar"),
                "nav=five_places(links) (a server page: .menu(&NAV).five_places())",
            );
        }
        check_icons(nav, seen);
        match nav.entries.first() {
            Some(first) if first.href != "/" => seen.add(
                Rule::Start,
                format!("the first entry is \"{}\" at {}", first.word, first.href),
                "the start screen as the first entry, with href /",
            ),
            None => seen.add(Rule::Start, "no entry", "the start screen at /"),
            Some(_) => {}
        }
        let mut called_more: Vec<String> = nav
            .entries
            .iter()
            .filter(|e| is_more(&e.word))
            .map(|e| format!("the entry \"{}\"", e.word))
            .collect();
        called_more.extend(
            doc.all()
                .filter(|n| n.el.name == "h1" && is_more(&n.el.text()))
                .map(|n| format!("a title \"{}\"", n.el.text())),
        );
        if !called_more.is_empty() {
            seen.add(
                Rule::More,
                called_more.join(" and "),
                "a name that says what the page holds; the kit's menu is the only More",
            );
        }
        check_settings(doc, nav, seen);
    }

    fn check_title(&self, doc: &Doc, seen: &mut Seen) {
        seen.applied(Rule::VisibleTitle);
        let titles: Vec<Found<'_>> = doc.all().filter(|n| n.el.name == "h1").collect();
        let problem = match titles.as_slice() {
            [] => Some("no h1".to_string()),
            [one] => {
                let text = one.el.text();
                if text.is_empty() {
                    Some("an empty h1".to_string())
                } else if one.hidden {
                    Some(format!("a hidden h1 \"{text}\""))
                } else if text.to_lowercase() == self.app.trim().to_lowercase() {
                    Some(format!("the app's name \"{text}\" as the title"))
                } else {
                    None
                }
            }
            more => Some(format!("{} h1 elements", more.len())),
        };
        if let Some(found) = problem {
            seen.add(
                Rule::VisibleTitle,
                found,
                "one <PageHead title=..> (or h1) with the screen's name",
            );
        }
    }
}

#[track_caller]
fn report(lines: &[String]) {
    assert!(
        lines.is_empty(),
        "the layout check found {} problem(s):\n{}",
        lines.len(),
        lines.join("\n")
    );
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn is_more(word: &str) -> bool {
    matches!(word.trim().to_lowercase().as_str(), "more" | "mehr")
}

fn check_icons(nav: &Nav, seen: &mut Seen) {
    let mut without = Vec::new();
    let mut words = Vec::new();
    for entry in nav.entries.iter().chain(&nav.menu) {
        let name = format!("\"{}\"", entry.word);
        if !entry.icon && !without.contains(&name) {
            without.push(name.clone());
        }
        let long = entry.word.chars().count() > LONGEST_WORD;
        let several = entry.word.split_whitespace().count() != 1;
        if (long || several) && !words.contains(&name) {
            words.push(name);
        }
    }
    if !without.is_empty() {
        seen.add(
            Rule::Icons,
            format!("no icon on {}", without.join(" and ")),
            "NavLink::new(..).with_icon(Icon::..) (a server page: NavItem::new(..).icon(..))",
        );
    }
    if !words.is_empty() {
        seen.add(
            Rule::Icons,
            format!(
                "a label that is not one short word: {}",
                words.join(" and ")
            ),
            format!("one word of at most {LONGEST_WORD} letters"),
        );
    }
    // What a phone keeps in its bar comes before what it keeps behind More, so that the bar and
    // the side list read alike.
    if let Some(at) = nav.entries.iter().position(|e| e.extra)
        && let Some(late) = nav.entries[at..].iter().find(|e| !e.extra)
    {
        seen.add(
            Rule::Icons,
            format!(
                "\"{}\" in the phone's bar after \"{}\" that sits behind More",
                late.word, nav.entries[at].word
            ),
            "the entries behind More last, so phone and desktop read in one order",
        );
    }
}

fn check_settings(doc: &Doc, nav: &Nav, seen: &mut Seen) {
    let instead = "NavLink::settings() (a server page: NavItem::settings(lang)) as the last entry";
    let Some(last) = nav.menu.last().or_else(|| nav.entries.last()) else {
        return;
    };
    let lang = doc
        .all()
        .find(|n| n.el.name == "html")
        .and_then(|n| n.el.attr("lang"))
        .unwrap_or("");
    let words: &[&str] = if lang.starts_with("de") {
        &["Einstellungen"]
    } else if lang.starts_with("en") {
        &["Settings"]
    } else {
        &["Settings", "Einstellungen"]
    };
    if last.href != "/settings" {
        seen.add(
            Rule::Settings,
            format!("the last entry is \"{}\" at {}", last.word, last.href),
            instead,
        );
    } else if !words.contains(&last.word.as_str()) {
        seen.add(
            Rule::Settings,
            format!("the settings entry says \"{}\"", last.word),
            format!("{} (the kit's word) with {instead}", words.join(" or ")),
        );
    } else if !last.gear {
        seen.add(
            Rule::Settings,
            "the settings entry without the gear",
            instead,
        );
    }
}

/// Back link and marked parent: only for an address that is no entry.
fn check_back(doc: &Doc, nav: &Nav, seen: &mut Seen) {
    seen.applied(Rule::Back);
    seen.applied(Rule::Parent);
    let all: Vec<Found<'_>> = doc.all().collect();
    let title = all.iter().position(|n| n.el.name == "h1");
    let link = all.iter().enumerate().find(|(at, n)| {
        n.el.name == "a"
            && n.el.has_class("page-head-back")
            && n.in_main
            && title.is_none_or(|t| *at < t)
    });
    match link {
        Some((_, n)) => {
            let name =
                n.el.attr("aria-label")
                    .map(str::to_string)
                    .unwrap_or_else(|| n.el.text());
            if name.trim().is_empty() {
                seen.add(
                    Rule::Back,
                    "a back link without a name",
                    "<PageHead title=.. back=(\"Name of the list\", \"/list\") />",
                );
            }
        }
        None => seen.add(
            Rule::Back,
            "no back link above the title (a.page-head-back in main)",
            "<PageHead title=.. back=(\"Name of the list\", \"/list\") />",
        ),
    }
    let marked: BTreeSet<&str> = nav
        .entries
        .iter()
        .chain(&nav.menu)
        .filter(|e| e.current)
        .map(|e| e.href.as_str())
        .collect();
    if marked.len() != 1 {
        seen.add(
            Rule::Parent,
            format!("{} entries marked as current", marked.len()),
            "current_under(\"/detail\") on the one entry that leads to this screen",
        );
    }
}

/// An element of a page.
struct El {
    name: String,
    attrs: Vec<(String, Option<String>)>,
    kids: Vec<Kid>,
}

enum Kid {
    El(El),
    Text(String),
}

impl El {
    fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_deref().unwrap_or(""))
    }

    fn has_class(&self, class: &str) -> bool {
        self.attr("class")
            .is_some_and(|c| c.split_whitespace().any(|c| c == class))
    }

    fn text(&self) -> String {
        fn gather(el: &El, out: &mut String) {
            for kid in &el.kids {
                match kid {
                    Kid::Text(t) => {
                        out.push_str(t);
                        out.push(' ');
                    }
                    Kid::El(e) if e.name != "svg" => gather(e, out),
                    Kid::El(_) => {}
                }
            }
        }
        let mut out = String::new();
        gather(self, &mut out);
        one_line(&out)
    }

    /// The elements below this one, in the document's order.
    fn elements(&self) -> impl Iterator<Item = &El> {
        self.kids.iter().filter_map(|k| match k {
            Kid::El(e) => Some(e),
            Kid::Text(_) => None,
        })
    }

    fn find(&self, matches: &dyn Fn(&El) -> bool) -> Option<&El> {
        for e in self.elements() {
            if matches(e) {
                return Some(e);
            }
            if let Some(found) = e.find(matches) {
                return Some(found);
            }
        }
        None
    }
}

/// Removes what is not part of a page's markup: comments, and the content of scripts and styles
/// (their `<` would be read as tags).
fn without_raw_text(html: &str) -> String {
    let mut out = html.to_string();
    for (open, close) in [
        ("<!--", "-->"),
        ("<script", "</script>"),
        ("<style", "</style>"),
    ] {
        let mut kept = String::with_capacity(out.len());
        let mut rest = out.as_str();
        loop {
            let lower = rest.to_ascii_lowercase();
            let Some(start) = lower.find(open) else {
                kept.push_str(rest);
                break;
            };
            kept.push_str(&rest[..start]);
            let end = lower[start..]
                .find(close)
                .map_or(rest.len(), |e| start + e + close.len());
            rest = &rest[end..];
        }
        out = kept;
    }
    out
}

fn tree(html: &str) -> El {
    let mut stack = vec![El {
        name: String::new(),
        attrs: Vec::new(),
        kids: Vec::new(),
    }];
    fn close_to(stack: &mut Vec<El>, at: usize) {
        while stack.len() > at {
            let done = stack.pop().expect("a stack");
            stack
                .last_mut()
                .expect("the document")
                .kids
                .push(Kid::El(done));
        }
    }
    for node in parse(&without_raw_text(html)) {
        match node {
            Node::Start { name, attrs, void } => {
                // A list item ends the one before it, as HTML reads it.
                if name == "li"
                    && let Some(at) = stack
                        .iter()
                        .rposition(|e| matches!(e.name.as_str(), "li" | "ul" | "ol"))
                    && stack[at].name == "li"
                {
                    close_to(&mut stack, at);
                }
                let el = El {
                    name,
                    attrs,
                    kids: Vec::new(),
                };
                if void {
                    stack
                        .last_mut()
                        .expect("the document")
                        .kids
                        .push(Kid::El(el));
                } else {
                    stack.push(el);
                }
            }
            Node::End(name) => {
                if let Some(at) = stack.iter().rposition(|e| e.name == name)
                    && at > 0
                {
                    close_to(&mut stack, at);
                }
            }
            Node::Text(text) => stack
                .last_mut()
                .expect("the document")
                .kids
                .push(Kid::Text(text)),
            Node::Decl(_) => {}
        }
    }
    close_to(&mut stack, 1);
    stack.pop().expect("the document")
}

/// An element with what its place says about it.
struct Found<'a> {
    el: &'a El,
    in_main: bool,
    hidden: bool,
}

/// A page read into its elements.
struct Doc {
    root: El,
}

impl Doc {
    fn read(html: &str) -> Doc {
        Doc { root: tree(html) }
    }

    /// Every element in the document's order. A `template` and a `dialog` that is not open are no
    /// part of the screen and are left out.
    fn all(&self) -> std::vec::IntoIter<Found<'_>> {
        fn walk<'a>(el: &'a El, in_main: bool, hidden: bool, out: &mut Vec<Found<'a>>) {
            for e in el.elements() {
                if e.name == "template" || (e.name == "dialog" && e.attr("open").is_none()) {
                    continue;
                }
                let hidden = hidden
                    || e.attr("hidden").is_some()
                    || e.attr("aria-hidden") == Some("true")
                    || e.has_class("sr-only")
                    || e.has_class("no-title");
                out.push(Found {
                    el: e,
                    in_main,
                    hidden,
                });
                walk(e, in_main || e.name == "main", hidden, out);
            }
        }
        let mut out = Vec::new();
        walk(&self.root, false, false, &mut out);
        out.into_iter()
    }
}

/// One entry of the navigation.
struct Entry {
    href: String,
    word: String,
    icon: bool,
    gear: bool,
    /// Behind More on a phone (`li.nav-extra`).
    extra: bool,
    current: bool,
}

impl Entry {
    fn read(link: &El, extra: bool) -> Entry {
        let label = link.find(&|e| e.name == "span" && e.has_class("nav-label"));
        let icon = link.find(&|e| e.name == "svg" && e.has_class("icon"));
        let gear = icon.is_some_and(|svg| {
            let paths: Vec<&str> = svg.elements().filter_map(|p| p.attr("d")).collect();
            GEAR_PATHS.iter().all(|d| paths.contains(d))
        });
        Entry {
            href: clean(link.attr("href").unwrap_or("")),
            word: label.unwrap_or(link).text(),
            icon: icon.is_some(),
            gear,
            extra,
            current: link.attr("aria-current").is_some_and(|c| c != "false"),
        }
    }
}

/// The navigation: what the side list holds (`entries`), and what the phone's More menu holds.
struct Nav {
    entries: Vec<Entry>,
    menu: Vec<Entry>,
    has_menu: bool,
}

impl Nav {
    fn read(doc: &Doc) -> Option<Nav> {
        let list = doc
            .all()
            .find(|n| n.el.name == "ul" && n.el.has_class("nav-list"))?
            .el;
        let link = |e: &El| e.name == "a" && e.has_class("nav-link");
        let mut nav = Nav {
            entries: Vec::new(),
            menu: Vec::new(),
            has_menu: false,
        };
        for li in list.elements().filter(|e| e.name == "li") {
            if li.has_class("nav-sep") || li.has_class("nav-section") {
                continue;
            }
            if li.has_class("nav-more") {
                nav.has_menu = true;
                if let Some(panel) = li.find(&|e| e.name == "ul" && e.has_class("nav-more-list")) {
                    for line in panel.elements() {
                        if let Some(a) = line.find(&link) {
                            nav.menu.push(Entry::read(a, true));
                        }
                    }
                }
            } else if let Some(a) = li.find(&link) {
                nav.entries.push(Entry::read(a, li.has_class("nav-extra")));
            }
        }
        Some(nav)
    }

    /// The places of the phone's bar: the entries not behind More, and More itself.
    fn places(&self) -> usize {
        self.entries.iter().filter(|e| !e.extra).count() + usize::from(self.has_menu)
    }

    fn hrefs(&self) -> impl Iterator<Item = &str> {
        self.entries
            .iter()
            .chain(&self.menu)
            .map(|e| e.href.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GEAR: &str = r#"<svg class="icon"><path d="M12 9a3 3 0 1 0 0 6a3 3 0 1 0 0-6z"></path><path d="GEAR2"></path></svg>"#;

    fn gear() -> String {
        GEAR.replace("GEAR2", GEAR_PATHS[1])
    }

    fn entry(href: &str, word: &str, current: bool) -> String {
        let current = if current {
            r#" aria-current="page""#
        } else {
            ""
        };
        format!(
            r#"<li><a class="nav-link" href="{href}"{current}><svg class="icon"><path d="M1 1"></path></svg><span class="nav-label">{word}</span></a></li>"#
        )
    }

    fn settings(word: &str) -> String {
        format!(
            r#"<li><a class="nav-link" href="/settings">{}<span class="nav-label">{word}</span></a></li>"#,
            gear()
        )
    }

    /// The good navigation in `lang`, with `current` marked.
    fn nav(lang: &str, current: &str) -> String {
        let (start, list, word) = match lang {
            "de" => ("Woche", "Rezepte", "Einstellungen"),
            _ => ("Week", "Recipes", "Settings"),
        };
        format!(
            r#"<nav class="nav"><a class="brand" href="/"><span>Pantry</span></a><ul class="nav-list">{}{}{}</ul></nav>"#,
            entry("/", start, current == "/"),
            entry("/recipes", list, current == "/recipes"),
            settings(word)
        )
    }

    fn page(lang: &str, nav: &str, main: &str) -> String {
        format!(
            r#"<!DOCTYPE html><html lang="{lang}"><head><title>x</title><script>if (1 < 2) document.title = "<h1>";</script></head><body><div class="shell">{nav}<main id="main"><div class="page">{main}</div></main></div></body></html>"#
        )
    }

    const BACK: &str = r#"<a class="page-head-back" href="/recipes" aria-label="Back to Recipes"><span>Recipes</span></a><h1>Pancakes</h1>"#;

    fn start(lang: &str) -> String {
        page(lang, &nav(lang, "/"), "<h1>Week</h1>")
    }

    fn layout() -> Layout {
        Layout::new("Pantry")
    }

    /// The lines of `html` at `path`: exactly one, naming `rule`.
    #[track_caller]
    fn only(rule: Rule, path: &str, html: &str, found: &str) {
        let lines = layout().judge(path, &layout().read_page(path, html));
        assert_eq!(lines.len(), 1, "{lines:#?}");
        let head = format!(
            "{path}: rule {} \"{}\": found ",
            rule.number(),
            rule.sentence()
        );
        assert!(lines[0].starts_with(&head), "{lines:#?}");
        assert!(lines[0].contains(found), "{lines:#?}");
        assert!(lines[0].contains("; write: "), "{lines:#?}");
    }

    #[test]
    fn a_page_that_follows_every_rule_passes_in_both_languages() {
        for lang in ["de", "en"] {
            layout().assert_page("/", &start(lang));
            layout().assert_page(
                "/recipes",
                &page(lang, &nav(lang, "/recipes"), "<h1>Rezepte</h1>"),
            );
            layout().assert_page(
                "/recipes/7?from=x#top",
                &page(lang, &nav(lang, "/recipes"), BACK),
            );
            layout().assert_page("/settings", &start(lang));
            layout().assert_nav(&nav(lang, "/"));
            // The addresses of a server's own entries may carry a query or a slash.
            layout().assert_page(
                "/recipes/",
                &page(
                    lang,
                    &nav(lang, "/recipes").replace("\"/recipes\"", "\"/recipes?view=a\""),
                    "<h1>Rezepte</h1>",
                ),
            );
        }
    }

    #[test]
    fn six_places_break_the_rule_of_places() {
        let more: String = ["/a", "/b", "/c", "/d"]
            .iter()
            .map(|h| entry(h, "Alpha", false))
            .collect();
        let html = start("en").replacen(
            "<ul class=\"nav-list\">",
            &format!("<ul class=\"nav-list\">{}{more}", entry("/", "Start", true)),
            1,
        );
        // The old first entry is a second one at "/", which is no problem of its own.
        only(Rule::Places, "/", &html, "8 places");
    }

    #[test]
    fn an_entry_without_icon_or_with_two_words_breaks_the_rule_of_icons() {
        let bare = start("en").replacen(r#"<svg class="icon"><path d="M1 1"></path></svg>"#, "", 1);
        only(Rule::Icons, "/", &bare, "no icon on \"Week\"");
        let words = start("en").replace(">Recipes<", ">All recipes<");
        only(
            Rule::Icons,
            "/",
            &words,
            "not one short word: \"All recipes\"",
        );
        let long = start("en").replace(">Recipes<", ">Rezeptesammlungen<");
        only(Rule::Icons, "/", &long, "Rezeptesammlungen");
    }

    #[test]
    fn an_entry_behind_more_before_one_in_the_bar_breaks_the_rule_of_icons() {
        let extra = entry("/later", "Later", false).replace("<li>", "<li class=\"nav-extra\">");
        let more = format!(
            r#"<li class="nav-more"><details class="nav-more-menu"><summary class="nav-link"><span class="nav-label">More</span></summary><ul class="nav-more-list">{}{}</ul></details></li>"#,
            entry("/later", "Later", false),
            settings("Settings")
        );
        let html = start("en")
            .replacen(
                &entry("/recipes", "Recipes", false),
                &format!("{extra}{}", entry("/recipes", "Recipes", false)),
                1,
            )
            .replace("</ul></nav>", &format!("{more}</ul></nav>"));
        only(
            Rule::Icons,
            "/",
            &html,
            "\"Recipes\" in the phone's bar after \"Later\"",
        );
    }

    #[test]
    fn a_start_that_is_not_the_first_entry_breaks_the_rule_of_the_start() {
        let html = start("en").replacen("href=\"/\" aria-current=\"page\"", "href=\"/today\"", 1);
        only(
            Rule::Start,
            "/today",
            &html,
            "the first entry is \"Week\" at /today",
        );
        only(
            Rule::Start,
            "/recipes",
            &page("en", "", "<h1>Week</h1>"),
            "no navigation",
        );
    }

    #[test]
    fn a_page_or_an_entry_called_more_breaks_the_rule_of_more() {
        let html = start("en").replace("<h1>Week</h1>", "<h1>More</h1>");
        only(Rule::More, "/", &html, "a title \"More\"");
        let html = start("de").replace(">Rezepte<", ">Mehr<");
        only(Rule::More, "/", &html, "the entry \"Mehr\"");
    }

    #[test]
    fn settings_that_are_not_last_or_not_the_kits_break_the_rule_of_settings() {
        let elsewhere = start("en").replace("href=\"/settings\"", "href=\"/profile\"");
        only(
            Rule::Settings,
            "/",
            &elsewhere,
            "the last entry is \"Settings\" at /profile",
        );
        let word = start("en").replace(">Settings<", ">Profile<");
        only(Rule::Settings, "/", &word, "says \"Profile\"");
        let german = start("de").replace(">Einstellungen<", ">Settings<");
        only(Rule::Settings, "/", &german, "says \"Settings\"");
        let other_sign = start("en").replace(GEAR_PATHS[0], "M2 2");
        only(Rule::Settings, "/", &other_sign, "without the gear");
    }

    #[test]
    fn the_more_menus_last_line_is_where_settings_stand() {
        let extra = settings("Settings").replace("<li>", "<li class=\"nav-extra\">");
        let more = format!(
            r#"<li class="nav-more"><details class="nav-more-menu"><summary class="nav-link" aria-current="true"><span class="nav-label">More</span></summary><ul class="nav-more-list">{}{}</ul></details></li>"#,
            entry("/later", "Later", false),
            settings("Settings")
        );
        let later = entry("/later", "Later", false).replace("<li>", "<li class=\"nav-extra\">");
        let html = start("en")
            .replace(&settings("Settings"), &format!("{later}{extra}"))
            .replace("</ul></nav>", &format!("{more}</ul></nav>"));
        layout().assert_page("/", &html);
    }

    #[test]
    fn a_title_that_is_missing_twice_empty_hidden_or_the_apps_name_breaks_the_rule() {
        for (main, found) in [
            ("<p>no title</p>", "no h1"),
            ("<h1>A</h1><h1>B</h1>", "2 h1 elements"),
            ("<h1> </h1>", "an empty h1"),
            ("<h1 class=\"sr-only\">Live</h1>", "a hidden h1"),
            (
                "<div class=\"page-head no-title\"><h1>Live</h1></div>",
                "a hidden h1",
            ),
            ("<h1 hidden>Live</h1>", "a hidden h1"),
            ("<h1>pantry</h1>", "the app's name"),
        ] {
            only(
                Rule::VisibleTitle,
                "/",
                &page("en", &nav("en", "/"), main),
                found,
            );
        }
        // A title in a closed dialog or a template is not on the screen.
        let more = "<h1>Week</h1><dialog><h1>Ask</h1></dialog><template><h1>T</h1></template>";
        layout().assert_page("/", &page("en", &nav("en", "/"), more));
    }

    #[test]
    fn a_screen_outside_the_navigation_needs_a_back_link_before_its_title() {
        let on = |main: &str| page("en", &nav("en", "/recipes"), main);
        only(
            Rule::Back,
            "/recipes/7",
            &on("<h1>Pancakes</h1>"),
            "no back link",
        );
        // After the title is too late.
        only(
            Rule::Back,
            "/recipes/7",
            &on("<h1>Pancakes</h1><a class=\"page-head-back\" href=\"/recipes\">Recipes</a>"),
            "no back link",
        );
        only(
            Rule::Back,
            "/recipes/7",
            &on("<a class=\"page-head-back\" href=\"/recipes\"></a><h1>Pancakes</h1>"),
            "without a name",
        );
        // A link outside main is not the screen's.
        let outside = on("<h1>Pancakes</h1>").replace(
            "<main",
            "<a class=\"page-head-back\" href=\"/recipes\">Recipes</a><main",
        );
        only(Rule::Back, "/recipes/7", &outside, "no back link");
    }

    #[test]
    fn a_screen_outside_the_navigation_keeps_one_entry_marked() {
        only(
            Rule::Parent,
            "/recipes/7",
            &page("en", &nav("en", "/none"), BACK),
            "0 entries marked",
        );
        let two = nav("en", "/recipes").replacen(
            "class=\"nav-link\" href=\"/\"",
            "class=\"nav-link\" href=\"/\" aria-current=\"page\"",
            1,
        );
        only(
            Rule::Parent,
            "/recipes/7",
            &page("en", &two, BACK),
            "2 entries marked",
        );
    }

    #[test]
    fn the_browsers_rules_are_told_as_the_others_are() {
        let mut seen = Seen::default();
        seen.add(Rule::Frame, "the bar is not at the bottom", "AppFrame");
        seen.add(
            Rule::Width,
            "the page is 500 px wide",
            "a table that scrolls",
        );
        let lines = layout().judge("/live", &seen);
        assert_eq!(
            lines,
            [
                "/live: rule 1 \"The app uses the kit's frame\": found the bar is not at the bottom; write: AppFrame",
                "/live: rule 20 \"Nothing scrolls sideways\": found the page is 500 px wide; write: a table that scrolls",
            ]
        );
        let excepted = layout()
            .except("/live", Rule::Frame, "a board")
            .except_everywhere(Rule::Width, "a wide tool");
        assert!(excepted.judge("/live", &seen).is_empty());
    }

    #[test]
    fn an_exception_works_for_its_page_alone() {
        let html = page("en", &nav("en", "/"), "<h1 class=\"sr-only\">Live</h1>");
        let strip = layout().except("/?x", Rule::VisibleTitle, "the strip names the view");
        strip.assert_page("/", &html);
        assert_eq!(
            strip
                .judge(
                    "/recipes",
                    &strip.read_page(
                        "/recipes",
                        &page("en", &nav("en", "/recipes"), "<h1 class=\"sr-only\">R</h1>")
                    )
                )
                .len(),
            1
        );
        let all = layout().except_everywhere(Rule::VisibleTitle, "a board");
        all.assert_page("/", &html);
        // Excepted on an address does not concern the navigation alone.
        strip.assert_nav(&nav("en", "/"));
    }

    #[test]
    fn an_exception_that_is_not_needed_is_a_problem() {
        let stale = layout().except("/", Rule::Back, "once a detail page");
        let lines = stale.judge("/", &stale.read_page("/", &start("en")));
        assert_eq!(lines.len(), 1, "{lines:#?}");
        assert!(
            lines[0].contains("rule 10") && lines[0].contains("not needed"),
            "{lines:#?}"
        );
        assert!(lines[0].contains("once a detail page"), "{lines:#?}");
        // Elsewhere it is not looked at.
        stale.assert_page(
            "/recipes",
            &page("en", &nav("en", "/recipes"), "<h1>Rezepte</h1>"),
        );
        let all = layout().except_everywhere(Rule::VisibleTitle, "old");
        assert_eq!(all.judge("/", &all.read_page("/", &start("en"))).len(), 1);
        // One everywhere that has nothing to say on this page is not judged by it.
        let back = layout().except_everywhere(Rule::Back, "no back links");
        back.assert_page("/", &start("en"));
        // The navigation alone judges its own rules only.
        let places = layout().except_everywhere(Rule::Places, "old");
        assert_eq!(
            places
                .judge("navigation", &places.read_nav(&nav("en", "/")))
                .len(),
            1
        );
        let title = layout().except_everywhere(Rule::VisibleTitle, "old");
        title.assert_nav(&nav("en", "/"));
    }

    #[test]
    #[should_panic(expected = "needs a reason")]
    fn an_exception_without_a_reason_is_refused() {
        layout().except("/", Rule::Back, "  ");
    }

    #[test]
    #[should_panic(expected = "needs a reason")]
    fn an_exception_everywhere_without_a_reason_is_refused() {
        layout().except_everywhere(Rule::Back, "");
    }

    #[test]
    fn a_page_with_two_problems_says_both_and_panics_once() {
        let html = page("en", &nav("en", "/none"), "<p></p>");
        let lines = layout().judge("/x", &layout().read_page("/x", &html));
        assert_eq!(lines.len(), 3, "{lines:#?}");
        let error = std::panic::catch_unwind(|| layout().assert_page("/x", &html)).unwrap_err();
        let message = error.downcast_ref::<String>().expect("a message");
        assert!(
            message.starts_with("the layout check found 3 problem(s):\n"),
            "{message}"
        );
        assert_eq!(message.lines().skip(1).collect::<Vec<_>>(), lines);
    }

    #[test]
    fn an_address_is_compared_without_server_query_and_hash() {
        assert_eq!(clean("http://127.0.0.1:80/a/b/?q=1#h"), "/a/b");
        assert_eq!(clean("https://host"), "/");
        assert_eq!(clean("/?lang=en"), "/");
        assert_eq!(clean("/settings"), "/settings");
    }

    #[test]
    fn a_list_without_end_tags_is_read_as_html_reads_it() {
        let open = nav("en", "/").replace("</li>", "");
        layout().assert_nav(&open);
    }

    /// `docs/layout.md` numbers its rules and says who checks each one: the same numbers, the
    /// same marks and the same words as [`Rule`].
    #[test]
    fn the_document_and_the_check_name_the_same_rules() {
        let path = crate::repo_root().join("docs").join("layout.md");
        let text = std::fs::read_to_string(&path).expect("docs/layout.md");
        let mut rules = std::collections::BTreeMap::new();
        let mut current: Option<(u8, String)> = None;
        let mut close = |current: &mut Option<(u8, String)>| {
            if let Some((n, body)) = current.take() {
                assert!(rules.insert(n, body).is_none(), "rule {n} twice");
            }
        };
        for line in text.lines() {
            let number = line
                .split_once(". ")
                .and_then(|(n, rest)| n.parse::<u8>().ok().map(|n| (n, rest)));
            if let Some((n, rest)) = number {
                close(&mut current);
                current = Some((n, rest.to_string()));
            } else if let Some((_, body)) = &mut current {
                if line.starts_with("   ") {
                    body.push(' ');
                    body.push_str(line.trim());
                } else {
                    close(&mut current);
                }
            }
        }
        close(&mut current);
        assert_eq!(
            rules.keys().copied().collect::<Vec<_>>(),
            (1..=20).collect::<Vec<_>>()
        );
        for (number, body) in &rules {
            let page = body.contains("page check");
            let browser = body.contains("browser check");
            let reviewer = body.ends_with("(reviewer)");
            assert!(
                page || browser || reviewer,
                "rule {number} says who checks it: {body}"
            );
            let here: Vec<Rule> = Rule::ALL
                .into_iter()
                .filter(|r| r.number() == *number)
                .collect();
            assert_eq!(
                page,
                here.iter().any(|r| r.on_page()),
                "rule {number}: page check"
            );
            assert_eq!(
                browser,
                here.iter().any(|r| r.in_browser()),
                "rule {number}: browser check"
            );
            for rule in here {
                let plain = body.replace(['`', '"'], "");
                assert!(
                    plain.contains(rule.sentence()),
                    "rule {number} lacks the words \"{}\": {plain}",
                    rule.sentence()
                );
            }
        }
        for rule in Rule::ALL {
            assert!(rules.contains_key(&rule.number()), "{rule:?}");
        }
    }
}
