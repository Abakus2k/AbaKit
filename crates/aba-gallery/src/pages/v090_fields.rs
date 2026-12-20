//! The gallery pages of 0.9.0 for fields and forms: the colour field, the text field whose label
//! only a screen reader reads and that cancels on Escape (also inside a sheet), the radio group
//! with a control beside each option, and the editor whose Save can be held with a reason and
//! that hands out its leave guard to a Cancel of the app's own. `pages(area)` returns the pages
//! this file adds to `area`; `mod.rs` appends them to the area's own pages. (The paged sheet's
//! opening focus is shown by the existing page `/flows/sheet-pager`.)

use aba_ui::*;
use leptos::prelude::*;

use super::{Area, Frame, PageDef, state};

/// The pages this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Existing => vec![
            PageDef {
                slug: "color-field",
                title: "Colour field",
                about: "0.9.0: the browser's colour input in the field frame, with an optional box \"Automatic\" and a fallback colour.",
                frame: Frame::Gallery,
                view: color_field,
            },
            PageDef {
                slug: "text-escape",
                title: "Text field: hidden label and Escape",
                about: "0.9.0: TextField hide_label and on_escape; Escape in the field does not close a sheet around it.",
                frame: Frame::Gallery,
                view: text_escape,
            },
        ],
        Area::Widgets => vec![PageDef {
            slug: "radio-trailing",
            title: "Radio group with a control beside each option",
            about: "0.9.0: RadioGroup option_trailing puts a play button outside the option's label.",
            frame: Frame::Gallery,
            view: radio_trailing,
        }],
        Area::Flows => vec![PageDef {
            slug: "editor-save-held",
            title: "Editor with Save held and a Cancel of the app's own",
            about: "0.9.0: EditorFrame can_save and save_hold, and the leave guard that a Cancel in the header asks.",
            frame: Frame::Gallery,
            view: editor_save_held,
        }],
        _ => Vec::new(),
    }
}

fn color_field() -> AnyView {
    let chosen = RwSignal::new(Some("#2f6b3a".to_string()));
    let auto = RwSignal::new(None::<String>);
    let plain = RwSignal::new(None::<String>);
    let late = RwSignal::new(Some("#111111".to_string()));
    let own = RwSignal::new(None::<String>);
    let readout = |value: RwSignal<Option<String>>| {
        move || value.get().unwrap_or_else(|| "automatic".to_string())
    };
    view! {
        {state(
            "color-chosen",
            view! {
                <ColorField
                    label="Accent colour"
                    bind=chosen
                    automatic=true
                    fallback="#2f6b3a"
                    id="color-chosen"
                    name="accent"
                    help="Used for the item's tag."
                />
                <p class="muted" data-value=readout(chosen)>
                    {readout(chosen)}
                </p>
            },
        )}
        {state(
            "color-automatic",
            view! {
                <ColorField
                    label="Tag colour"
                    bind=auto
                    automatic=true
                    fallback="#b4532a"
                    id="color-auto"
                    name="tag"
                />
                <p class="muted" data-value=readout(auto)>
                    {readout(auto)}
                </p>
            },
        )}
        {state(
            "color-loaded-late",
            view! {
                <ColorField
                    label="Colour that loads after the page"
                    bind=late
                    automatic=true
                    fallback="#b4532a"
                    id="color-late"
                    name="late"
                />
                <button
                    class="btn"
                    type="button"
                    id="color-late-load"
                    on:click=move |_| late.set(Some("#aa5500".to_string()))
                >
                    "Load the stored colour"
                </button>
                <p class="muted" data-value=readout(late)>
                    {readout(late)}
                </p>
            },
        )}
        {state(
            "color-plain-error",
            view! {
                <ColorField
                    label="Colour"
                    bind=plain
                    id="color-plain"
                    error="Pick a colour."
                />
            },
        )}
        {state(
            "color-own-words",
            view! {
                <ColorField
                    label="Colour of a label with a long name that wraps on a small phone"
                    bind=own
                    automatic_label="Derive it from the name of the label"
                    id="color-own"
                />
            },
        )}
    }
    .into_any()
}

fn text_escape() -> AnyView {
    let name = RwSignal::new("Tomato soup".to_string());
    let escapes = RwSignal::new(0_u32);
    let saves = RwSignal::new(0_u32);
    let open = RwSignal::new(false);
    let open_plain = RwSignal::new(false);
    let sheet_name = RwSignal::new("Tomato soup".to_string());
    let plain_name = RwSignal::new("Tomato soup".to_string());
    view! {
        {state(
            "rename-row",
            view! {
                <div class="row-edit" style:display="flex" style:gap="8px" style:align-items="center">
                    <TextField
                        label="Rename Tomato soup"
                        bind=name
                        hide_label=true
                        id="rename-row"
                        class="grow"
                        on_enter=Callback::new(move |_| saves.update(|n| *n += 1))
                        on_escape=Callback::new(move |()| {
                            escapes.update(|n| *n += 1);
                            name.set("Tomato soup".to_string());
                        })
                    />
                    <IconButton
                        icon=Icon::Check
                        label="Save the name"
                        on_click=Callback::new(move |_| saves.update(|n| *n += 1))
                    />
                </div>
                <p
                    class="muted"
                    data-escapes=move || escapes.get().to_string()
                    data-saves=move || saves.get().to_string()
                >
                    {move || format!("{} escapes, {} saves", escapes.get(), saves.get())}
                </p>
            },
        )}
        {state(
            "rename-in-sheet",
            view! {
                <div class="btn-row">
                    <button class="btn" type="button" data-open="rename" on:click=move |_| open.set(true)>
                        "Rename in a sheet"
                    </button>
                </div>
                <Sheet open title="Rename the dish">
                    <TextField
                        label="Dish name"
                        bind=sheet_name
                        id="sheet-rename"
                        autofocus=true
                        on_escape=Callback::new(move |()| {
                            escapes.update(|n| *n += 1);
                            sheet_name.set("Tomato soup".to_string());
                        })
                    />
                </Sheet>
            },
        )}
        {state(
            "plain-in-sheet",
            view! {
                <div class="btn-row">
                    <button class="btn" type="button" data-open="plain" on:click=move |_| open_plain.set(true)>
                        "A sheet without on_escape"
                    </button>
                </div>
                <Sheet open=open_plain title="Rename the dish">
                    <TextField label="Dish name" bind=plain_name id="sheet-plain" autofocus=true />
                </Sheet>
            },
        )}
    }
    .into_any()
}

fn radio_trailing() -> AnyView {
    let clip = RwSignal::new("bell".to_string());
    let plays = RwSignal::new(String::new());
    let play = Callback::new(move |value: String| -> AnyView {
        let label = format!("Play {value}");
        let clip_value = value.clone();
        view! {
            <IconButton
                icon=Icon::Play
                label=label
                on_click=Callback::new(move |_| plays.set(clip_value.clone()))
            />
        }
        .into_any()
    });
    let options = || {
        vec![
            RadioOption::new("bell".to_string(), "Bell"),
            RadioOption::new("chime".to_string(), "Chime").hint("A soft one"),
            RadioOption::new(
                "a-clip-with-a-long-name-that-has-to-wrap-on-a-small-phone".to_string(),
                "A clip with a long name that has to wrap on a small phone",
            ),
        ]
    };
    view! {
        {state(
            "radio-trailing",
            view! {
                <RadioGroup
                    label="Clip"
                    bind=clip
                    name="clip"
                    options=options()
                    option_trailing=play
                />
                <p class="muted" data-chosen=move || clip.get() data-played=move || plays.get()>
                    {move || format!("Chosen {}, played {}", clip.get(), plays.get())}
                </p>
            },
        )}
        {state(
            "radio-without",
            view! {
                <RadioGroup label="Clip without a control" bind=clip name="clip2" options=options() />
            },
        )}
    }
    .into_any()
}

fn editor_save_held() -> AnyView {
    let saved = RwSignal::new("Tomato soup".to_string());
    let text = RwSignal::new("Tomato soup".to_string());
    let checked = RwSignal::new(true);
    let saves = RwSignal::new(0_u32);
    let left = RwSignal::new(0_u32);
    let dirty = Signal::derive(move || text.get() != saved.get());
    // The guard is made where the Cancel is, and handed to the frame.
    let guard = LeaveGuard::new(dirty);
    view! {
        {state(
            "editor-save-held",
            view! {
                <div class="btn-row">
                    <button
                        class="btn"
                        type="button"
                        data-cancel="own"
                        on:click=move |_| {
                            guard.ask_leave(Callback::new(move |()| left.update(|n| *n += 1)));
                        }
                    >
                        "Cancel"
                    </button>
                </div>
                <EditorFrame
                    dirty
                    guard
                    on_save=Callback::new(move |()| {
                        saved.set(text.get_untracked());
                        saves.update(|n| *n += 1);
                    })
                    on_discard=Callback::new(move |()| text.set(saved.get_untracked()))
                    can_save=Signal::derive(move || checked.get())
                    save_hold="Checking the text ..."
                >
                    <TextField label="Name" bind=text id="held-name" />
                    <Checkbox label="The check passed" bind=checked id="held-check" />
                </EditorFrame>
                <p
                    class="muted"
                    data-saves=move || saves.get().to_string()
                    data-left=move || left.get().to_string()
                >
                    {move || format!("{} saves, {} times left", saves.get(), left.get())}
                </p>
            },
        )}
    }
    .into_any()
}
