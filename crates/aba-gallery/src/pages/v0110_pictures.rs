//! The gallery pages of the pictures of 0.11.0: the strip that the browser scrolls, the full
//! screen on its own, the image picker's preview in the picture's shape and the upright covers.
//! The lists here can be changed from the page, so a browser test can see what stays where.

use aba_ui::*;
use leptos::prelude::*;

use super::{Area, Frame, PageDef, state};

/// The pages this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    let page = |slug, title, about, view| PageDef {
        slug,
        title,
        about,
        frame: Frame::Gallery,
        view,
    };
    match area {
        Area::Data => vec![
            page(
                "picture-strip",
                "Picture strip",
                "0.11.0: pictures side by side that the browser scrolls and snaps, with dots or a counter.",
                strip as fn() -> AnyView,
            ),
            page(
                "picture-full",
                "Full screen pictures",
                "0.11.0: the full screen on its own, with a save link and the app's own content under the picture.",
                full,
            ),
            page(
                "picture-picker",
                "Picture preview",
                "0.11.0: the image picker's preview whole and in the picture's shape.",
                picker,
            ),
        ],
        Area::Widgets => vec![page(
            "portrait-covers",
            "Upright covers",
            "0.11.0: cards with an upright cover that shows the whole picture.",
            covers,
        )],
        _ => Vec::new(),
    }
}

/// An invented picture: a coloured field of `width` by `height` with a number on it.
fn drawn(number: usize, width: u32, height: u32) -> String {
    const COLOURS: [&str; 6] = ["c9d8c5", "b7c7e0", "e0c8a8", "d8c5d6", "c5d8d8", "dcd8b0"];
    let colour = COLOURS[number % COLOURS.len()];
    let (x, y) = (width / 2, height / 2);
    format!(
        "data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg' width='{width}' \
         height='{height}' viewBox='0 0 {width} {height}'%3E%3Crect width='{width}' \
         height='{height}' fill='%23{colour}'/%3E%3Ccircle cx='{x}' cy='{y}' r='90' \
         fill='%235a6f99'/%3E%3Ctext x='30' y='110' font-size='100'%3E{number}%3C/text%3E%3C/svg%3E"
    )
}

/// A picture that cannot be decoded.
const BROKEN: &str = "data:image/png;base64,AAAA";

/// Picture `number`: wide and upright by turns, with its size where `sized` says so.
fn one(number: usize, sized: bool) -> Picture {
    let (width, height) = if number.is_multiple_of(2) {
        (600, 900)
    } else {
        (1200, 800)
    };
    let picture = Picture::new(drawn(number, width, height), format!("Picture {number}"))
        .file_name(format!("picture-{number}.svg"));
    if sized {
        picture.size(width, height)
    } else {
        picture
    }
}

fn first(n: usize, sized: bool) -> Vec<Picture> {
    (1..=n).map(|i| one(i, sized)).collect()
}

/// The buttons that change a list of pictures: what a chat does while its pictures come in.
#[component]
fn Changes(
    name: &'static str,
    pictures: RwSignal<Vec<Picture>>,
    index: RwSignal<usize>,
) -> impl IntoView {
    // Numbers only grow, so a new picture has a source of its own.
    let last = StoredValue::new(10_usize);
    let next = move || {
        last.update_value(|n| *n += 1);
        one(last.get_value(), true)
    };
    let button = move |what: &'static str, label: &'static str, run: Callback<()>| {
        view! {
            <button class="btn" type="button" id=format!("{name}-{what}") on:click=move |_| run.run(())>
                {label}
            </button>
        }
    };
    view! {
        <div class="btn-row">
            {button("add", "Add at the end", Callback::new(move |()| {
                pictures.update(|all| all.push(next()));
            }))}
            {button("prepend", "Add in front", Callback::new(move |()| {
                pictures.update(|all| all.insert(0, next()));
            }))}
            {button("replace", "Make the second again", Callback::new(move |()| {
                let fresh = next();
                pictures.update(|all| {
                    if let Some(second) = all.get_mut(1) {
                        *second = fresh;
                    }
                });
            }))}
            {button("drop", "Remove the shown one", Callback::new(move |()| {
                let at = index.get_untracked();
                pictures.update(|all| {
                    if at < all.len() {
                        all.remove(at);
                    }
                });
            }))}
            {button("empty", "Remove all", Callback::new(move |()| pictures.set(Vec::new())))}
            {button("third", "Show the third", Callback::new(move |()| index.set(2)))}
        </div>
        <p class="hint">"Index: " <span id=format!("{name}-at")>{move || index.get()}</span></p>
    }
}

fn strip() -> AnyView {
    let pictures = RwSignal::new(first(3, true));
    let index = RwSignal::new(0_usize);
    let many = RwSignal::new(first(7, false));
    view! {
        {state(
            "strip",
            view! {
                <PictureViewer label="Pictures of a message" pictures index strip=true />
                <Changes name="strip" pictures index />
            },
        )}
        {state(
            "strip-many",
            view! {
                <PictureViewer
                    label="Seven pictures"
                    pictures=many
                    strip=true
                    save=true
                    max_zoom=3.0
                    footer=Callback::new(move |at: usize| {
                        view! { <p class="hint" id="many-about">{format!("Place {}", at + 1)}</p> }
                            .into_any()
                    })
                />
            },
        )}
    }
    .into_any()
}

fn full() -> AnyView {
    view! {
        {state("full", view! { <Opened /> })}
        {state("versions", view! { <Versions /> })}
        {state("in-sheet", view! { <InSheet /> })}
    }
    .into_any()
}

/// The full screen opened by the page, with everything it offers.
#[component]
fn Opened() -> impl IntoView {
    let pictures = RwSignal::new(first(4, true));
    let index = RwSignal::new(0_usize);
    let open = RwSignal::new(false);
    // The app's toasts: the full screen shows them itself.
    let toasts = Toasts::new();
    provide_context(toasts);
    let footer = Callback::new(move |at: usize| {
        let about = pictures.with_untracked(|all| all.get(at).map(|p| p.alt.clone()));
        view! {
            <p class="hint" id="full-about">
                {format!("Place {}: {}", at + 1, about.unwrap_or_default())}
            </p>
            <div class="btn-row">
                <button
                    class="btn"
                    type="button"
                    id="full-discard"
                    on:click=move |_| {
                        pictures.update(|all| {
                            if at < all.len() {
                                all.remove(at);
                            }
                        });
                        toasts.info("Picture discarded".to_string());
                    }
                >
                    "Discard"
                </button>
                <input type="text" id="full-note" aria-label="Note" />
            </div>
        }
        .into_any()
    });
    view! {
        <div class="btn-row">
            <button class="btn" type="button" id="full-open" on:click=move |_| open.set(true)>
                "Look at the pictures"
            </button>
        </div>
        <Changes name="full" pictures index />
        <FullScreenPictures
            open
            label="Made pictures"
            pictures
            index
            save=true
            max_zoom=4.0
            footer=footer
        />
    }
}

/// Pictures with a small and a large version, some of which do not load.
#[component]
fn Versions() -> impl IntoView {
    let open = RwSignal::new(false);
    let pictures = vec![
        Picture::new(drawn(1, 300, 200), "Both versions").full(drawn(2, 1200, 800)),
        Picture::new(drawn(3, 300, 200), "No large version").full(BROKEN),
        Picture::new(BROKEN, "No small version").full(drawn(4, 1200, 800)),
        Picture::new(BROKEN, "No version at all"),
    ];
    view! {
        <div class="btn-row">
            <button class="btn" type="button" id="versions-open" on:click=move |_| open.set(true)>
                "Look at the versions"
            </button>
        </div>
        <FullScreenPictures open label="Versions" pictures save=true />
    }
}

/// The full screen over a sheet that pages: a swipe on the pictures is not the sheet's.
#[component]
fn InSheet() -> impl IntoView {
    let sheet = RwSignal::new(false);
    let open = RwSignal::new(false);
    let item = RwSignal::new(2_usize);
    view! {
        <div class="btn-row">
            <button class="btn" type="button" id="in-sheet-open" on:click=move |_| sheet.set(true)>
                "Open a sheet"
            </button>
        </div>
        <Sheet
            open=sheet
            title=Signal::derive(move || format!("Item {}", item.get()))
            on_prev=Callback::new(move |()| item.update(|n| *n -= 1))
            on_next=Callback::new(move |()| item.update(|n| *n += 1))
            has_prev=true
            has_next=true
        >
            <button class="btn" type="button" id="in-sheet-look" on:click=move |_| open.set(true)>
                "Look at the pictures"
            </button>
            <FullScreenPictures open label="Pictures in a sheet" pictures=first(3, true) />
        </Sheet>
    }
}

fn picker() -> AnyView {
    view! {
        {state("contain", view! { <Picker name="contain" fit=PreviewFit::Contain /> })}
        {state("shaped", view! { <Picker name="shaped" fit=PreviewFit::Contain aspect="2 / 3" /> })}
        {state("plain", view! { <Picker name="plain" fit=PreviewFit::Cover /> })}
        {state("closing", view! { <Closing /> })}
    }
    .into_any()
}

/// A picker over its own picture; with `aspect` a preview of that shape.
#[component]
fn Picker(
    name: &'static str,
    fit: PreviewFit,
    #[prop(optional)] aspect: Option<&'static str>,
) -> impl IntoView {
    let picture = RwSignal::new(None::<String>);
    let picked = match aspect {
        Some(aspect) => view! { <ImagePicker bind=picture fit=fit aspect=aspect /> }.into_any(),
        None => view! { <ImagePicker bind=picture fit=fit /> }.into_any(),
    };
    view! { <div id=format!("picker-{name}")>{picked}</div> }
}

/// A picker that the page can close, as a sheet is closed while a large file is still read.
#[component]
fn Closing() -> impl IntoView {
    let shown = RwSignal::new(true);
    let picture = RwSignal::new(None::<String>);
    let files = RwSignal::new(0_u32);
    view! {
        <Show when=move || shown.get()>
            <ImagePicker
                bind=Bind::new(picture, move |v| picture.set(v))
                on_file=Callback::new(move |_| files.update(|n| *n += 1))
            />
        </Show>
        <div class="btn-row">
            <button
                class="btn"
                type="button"
                id="closing-toggle"
                on:click=move |_| shown.update(|s| *s = !*s)
            >
                "Close or open the picker"
            </button>
        </div>
        <p class="hint">
            "Files handed over: " <span id="closing-files">{move || files.get()}</span>
        </p>
    }
}

fn covers() -> AnyView {
    view! {
        {state(
            "portraits",
            view! {
                <CoverTiles label="People" shape=CoverShape::Portrait>
                    <CoverTile
                        href="#ada"
                        title="Ada Example"
                        about="An upright picture"
                        cover=|| {
                            view! {
                                <Avatar
                                    name="Ada Example"
                                    src=drawn(1, 600, 900)
                                    size=AvatarSize::Fill
                                    decorative=true
                                />
                            }
                        }
                    />
                    <CoverTile
                        href="#ben"
                        title="Ben Sample"
                        about="A wide picture, whole"
                        cover=|| {
                            view! { <ImageWithFallback src=drawn(2, 900, 600) alt="" fill=true /> }
                        }
                    />
                    <CoverTile
                        href="#cleo"
                        title="Cleo"
                        cover=|| {
                            view! { <Avatar name="Cleo" size=AvatarSize::Fill decorative=true /> }
                        }
                    />
                </CoverTiles>
            },
        )}
    }
    .into_any()
}
