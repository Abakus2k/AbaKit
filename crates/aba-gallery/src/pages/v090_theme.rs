//! The gallery pages of 0.9.0 for the theme and the small sizes: pieces that hold a sentence next
//! to the pill radius token (chips and badges that wrap), a number field that is not the whole
//! line, and the delete-everything flow with an app's own copy. `pages(area)` returns the pages
//! this file adds to `area`; `mod.rs` appends them to the area's own pages.

use aba_ui::*;
use leptos::prelude::*;

use super::{Area, Frame, PageDef, state};

/// The pages this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Widgets => vec![PageDef {
            slug: "pill-radius",
            title: "Pills that hold a sentence: chips and badges that wrap",
            about: "0.9.0: --pill-radius is half a one-line chip, so one line is a pill and wrapped text is a rounded box.",
            frame: Frame::Gallery,
            view: pills,
        }],
        Area::Existing => vec![PageDef {
            slug: "number-width",
            title: "Number fields that are not the whole line",
            about: "0.9.0: NumberField width, narrow (8 characters), medium (16) or full.",
            frame: Frame::Gallery,
            view: number_width,
        }],
        Area::Flows => vec![PageDef {
            slug: "delete-everything-copy",
            title: "Delete everything with an app's own copy",
            about: "0.9.0: the safety-copy label and the second confirmation's text are the app's.",
            frame: Frame::Gallery,
            view: delete_copy,
        }],
        _ => Vec::new(),
    }
}

fn text(s: &str) -> String {
    s.to_string()
}

fn pills() -> AnyView {
    view! {
        {state(
            "chips-one-line",
            view! { <Chips items=vec![text("Quick"), text("Vegetarian"), text("Under 30 min")] label="Tags" /> },
        )}
        {state(
            "chips-sentences",
            view! {
                <Chips
                    items=vec![
                        text("Never forgets a promise, even a small one made years ago"),
                        text("Distrusts every stranger who offers help without asking for anything"),
                        text("Short"),
                    ]
                    label="Traits"
                />
            },
        )}
        {state(
            "badges-sentences",
            view! {
                <Badges>
                    <Badge>"A tag a person wrote with a whole sentence in it, which wraps"</Badge>
                    <Badge kind=BadgeKind::Ok>"Done"</Badge>
                </Badges>
            },
        )}
    }
    .into_any()
}

fn number_width() -> AnyView {
    let narrow = RwSignal::new("2".to_string());
    let medium = RwSignal::new("4096".to_string());
    let full = RwSignal::new("12".to_string());
    let unit = RwSignal::new("20".to_string());
    view! {
        {state(
            "number-narrow",
            view! { <NumberField label="Players" bind=narrow width=NumberWidth::Narrow id="players" /> },
        )}
        {state(
            "number-medium",
            view! { <NumberField label="Tokens" bind=medium width=NumberWidth::Medium id="tokens" /> },
        )}
        {state(
            "number-full",
            view! { <NumberField label="Servings" bind=full id="servings" /> },
        )}
        {state(
            "number-narrow-unit",
            view! {
                <NumberField
                    label="Duration"
                    bind=unit
                    unit="min"
                    width=NumberWidth::Narrow
                    id="duration"
                />
            },
        )}
    }
    .into_any()
}

fn delete_copy() -> AnyView {
    let entries = RwSignal::new(3_u32);
    view! {
        {state(
            "delete-everything-own-copy",
            view! {
                <p data-entries=move || entries.get().to_string()>
                    {move || format!("{} plans on this device.", entries.get())}
                </p>
                <DeleteEverything
                    on_delete=Callback::new(move |()| entries.set(0))
                    safety_copy=SafetyCopy::now(|| Ok(()))
                    safety_copy_label="Save a backup of my plans first"
                    second_text="Every plan and every note goes for good. Type the word below to wipe them."
                />
            },
        )}
        {state(
            "delete-everything-default-copy",
            view! {
                <DeleteEverything
                    on_delete=Callback::new(|()| ())
                    safety_copy=SafetyCopy::now(|| Ok(()))
                />
            },
        )}
    }
    .into_any()
}
