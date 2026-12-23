//! The head of a screen: the way back, the title, a line below it and the screen's actions. Twin of
//! aba-ui's `PageHead` (fixtures `widgets/page-head*`, rules in `31-page-head.css`).

use aba_core::{Icon, Lang, fill, texts};
use maud::{Markup, Render, html};

use super::icon;
use super::util::{class_list, rendered};

/// The head of a screen, first in its page:
///
/// ```
/// use aba_kit::{Lang, ui::{Button, PageHead}};
///
/// let head = PageHead::new(Lang::English, "Pancakes")
///     .back("Recipes", "/recipes")
///     .sub("Four people, 20 minutes")
///     .actions(Button::new("Add to week"));
/// # let _ = maud::html! { (head) };
/// ```
///
/// The actions stand on a line of their own below the title on a narrow screen and right of it from
/// 480 px, whatever the title's length (their column is two fifths of the head there);
/// [`PageHead::beside`] keeps them right of it everywhere, in a column as wide as its buttons. A
/// button that cannot act yet is disabled, not missing.
#[derive(Debug, Clone)]
pub struct PageHead {
    lang: Lang,
    title: String,
    back: Option<(String, String)>,
    sub: Option<String>,
    actions: Option<Markup>,
    beside: bool,
    hide_title: bool,
    class: Option<String>,
}

impl PageHead {
    /// A head with its `title`, the screen's one `h1`: it names the screen, not the app.
    pub fn new(lang: Lang, title: impl Into<String>) -> PageHead {
        PageHead {
            lang,
            title: title.into(),
            back: None,
            sub: None,
            actions: None,
            beside: false,
            hide_title: false,
            class: None,
        }
    }

    /// The way back above the title, on a screen that is not in the navigation: the parent
    /// screen's name, alone, and its address. A screen reader hears "Back to Recipes".
    pub fn back(mut self, label: impl Into<String>, href: impl Into<String>) -> PageHead {
        self.back = Some((label.into(), href.into()));
        self
    }

    /// A line below the title. A blank one keeps its line.
    // (The name is the class it writes and aba-ui's prop; a head has nothing to subtract.)
    #[allow(clippy::should_implement_trait)]
    pub fn sub(mut self, sub: impl Into<String>) -> PageHead {
        self.sub = Some(sub.into());
        self
    }

    /// The actions for the whole screen (buttons, links, forms). Their place is there also while
    /// they are empty.
    pub fn actions(mut self, actions: impl Render) -> PageHead {
        self.actions = Some(rendered(actions));
        self
    }

    /// The actions stay right of the title on a narrow screen as well: for one to three icon
    /// buttons.
    pub fn beside(mut self) -> PageHead {
        self.beside = true;
        self
    }

    /// The title is only heard: for a live dashboard whose view is named by its strip or by the
    /// marked tab, and for nothing else.
    pub fn hide_title(mut self) -> PageHead {
        self.hide_title = true;
        self
    }

    /// More classes on the head, for layout only.
    pub fn class(mut self, class: impl Into<String>) -> PageHead {
        self.class = Some(class.into());
        self
    }
}

impl Render for PageHead {
    fn render(&self) -> Markup {
        let class = class_list(
            "page-head with-line",
            &[
                self.beside.then_some("beside"),
                self.hide_title.then_some("no-title"),
                self.class.as_deref().map(str::trim),
            ],
        );
        html! {
            div class=(class) {
                @if let Some((label, href)) = &self.back {
                    a class="page-head-back" href=(href)
                        aria-label=(fill(texts(self.lang).widgets.back_to, &[("name", label)])) {
                        (icon(Icon::Back))
                        span { (label) }
                    }
                }
                div class="page-head-line" {
                    h1 class=[self.hide_title.then_some("sr-only")] { (self.title) }
                    @if let Some(actions) = &self.actions {
                        div class="page-head-actions" { (actions) }
                    }
                }
                @if let Some(sub) = &self.sub {
                    p class="sub" { (sub) }
                }
            }
        }
    }
}
