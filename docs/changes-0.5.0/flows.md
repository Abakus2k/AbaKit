# 0.5.0 changes of the flows worker

Owner: flows (docs/conventions.md, section 13). This worker writes here what the shared files
need, which it does not edit itself; the integrator folds it in and deletes this folder.

Tasks: T53 (MessagePage, LoadView; the notice flash is the blocks worker's), T54 (all), T55
(AppFrame `full_screen`, toasts made before the frame, EditorFrame `bar_when`; the toasts' top
offset is the fields worker's), T57 issue 88 (ImagePicker). Issue lines of
D:\Workspaces\Git\AbaRoot\.claude\notes\kit-issues-2026-12-04.txt: 1, 21 (prop part), 31, 32,
33, 52, 66, 68, 73, 77 (settings part), 81, 85, 87, 88, 93, 94, 95.

## CHANGELOG.md

Lines for `## 0.5.0 (unreleased)`, grouped as the 0.4.1 section is (Layout, Behaviour and
accessibility, aba-kit (maud), Docs). A breaking change starts with **Breaking:** and says what an
app changes.

No **Breaking:** line: every change below is additive (new props with defaults that keep the 0.4
markup and behaviour, new builder methods, new functions and types). One behaviour widens, see
the AppFrame line.

### New props and functions (aba-ui)

- `MessagePage` takes a second way out (`secondary_href` and `secondary_label`: an `a.btn`, not
  primary, after the start page's link), `no_home` (no link to the start page, for a page that is
  itself the start page; without a second link or actions the row of ways out is left out),
  `extra` (a closure with more content under the line: a second sentence, a list) and `icon`
  (another icon than the kind's, `Icon::Info` for an information page that is no fault).
  `MessageKind` keeps its three kinds (an Info or Unavailable kind would break an app's
  exhaustive `match`); an information page is a kind with its own title, text and icon.
- `LoadView` takes `retry_label` (the retry button's text, "Try again" by default) and
  `actions` (a closure with the app's own ways on: after the error box's retry, and under the
  not-found block's line).
- `LoadView` over an error type without `Failure`: `described(load, |e| Described::new(..))`
  turns the app's `Load<T, E>` into a `Load<T, Described>` (`Described { message, details,
  not_found }` implements `Failure`; builders `with_details`, `with_not_found`). For an error of
  another of the app's crates, where the orphan rule forbids `impl Failure`. The impls for
  `String`, `&'static str` and an app's own types are unchanged.
- `OfflineNote` takes `retry_on_visible` (runs `on_retry` each time the page comes back to the
  front, online or not: a stored copy is refreshed) and `retry_every_ms` (while the note shows and
  the device counts as online, i.e. the app's `offline` says the server does not answer, runs
  `on_retry` every so many milliseconds; 0, the default, never).
- `SettingsSection` takes `class` (layout classes after its own) and `hidden` (a signal: the
  `hidden` attribute while true), so an app hides a section without a wrapper of its own.
- `DataSection` takes children: the import's options (merge or replace) between the line and the
  buttons.
- `try_download_text(file, mime, text) -> bool`: `download_text` that tells whether the browser
  got the file (false when the Blob or its address failed, and on the host).
  `download_text` is unchanged (it returns `()`).
- `AppFrame` takes `full_screen: Signal<bool>`: a view with its own composer (a chat). The shell
  carries `.full-screen` while true: no tab bar on a phone, the shell one screen high (`100dvh`)
  with no document scroll, `main` that high and scrolling by itself (the view fills it with
  `height: 100%`), the tab bar's room gone; from 900 px the side navigation stays.
- `AppFrame` shows the `Toasts` an app provided above it (`provide_context(Toasts::new())`
  before its own services, which then reach them with `use_toasts` although they are set up
  before the frame) instead of making new ones; its `toasts` prop still wins, and without either
  it makes new ones as before. (Before, such a service's toasts went to a `Toasts` without an
  area and never showed.)
- `EditorFrame` takes `bar_when: BarWhen` (`Dirty`, the default: the bar the whole time the form
  holds changes; `Asking`: only once a way out was held back, for a form with its own Save and
  Cancel). The guard itself is the same.
- `ImagePicker` takes `capture: Option<CameraSide>` (a second button, "Take a photo", with
  `capture="user"` or `"environment"`; its text `capture_label`), `busy: Signal<bool>` (inputs
  and Remove disabled, `aria-busy`, a small spinner in place of the first button's icon) and
  `preview: bool` (true by default; false hands a picked file to `on_file` at once without a
  `FileReader` and leaves `bind` to the app, which uploads it and shows the server's copy).
- New crate-root names of aba-ui: `BarWhen`, `CameraSide`, `Described`, `described`,
  `try_download_text`.
- A new built-in text: `texts.flows.take_photo` ("Take a photo", "Foto aufnehmen").

### Layout (aba-theme.css)

- `.shell.full-screen` (20-shell.css): one screen high (`100vh`, then `100dvh`), no overflow,
  no tab bar below 900 px, `main` at the shell's height with its own scroll and
  `overscroll-behavior: contain`, its bottom padding `16px` plus the safe area instead of the tab
  bar's room. From 900 px the side navigation shows at the shell's height.

### aba-kit (maud)

- `MessagePage::secondary(href, label)`, `::no_home()`, `::extra(Markup)` and `::icon(Icon)`,
  the twins of the Leptos props above (same fixtures).
- `settings_section(heading, body)` and `theme_section(lang, back, look)`: the settings section
  and the theme section (the theme picker under "Theme", posting to `/aba/theme` and coming back
  to `back`), matching `flows/settings-section` and `flows/settings-theme`. No script.

## README.md

- The flows table (or wherever `MessagePage`, `LoadView`, `OfflineNote`, the settings sections,
  `AppFrame`, `EditorFrame` and `ImagePicker` are listed): name the new props as in the
  CHANGELOG lines above; for `LoadView` add one sentence: "An error type of another of the app's
  crates (no `impl Failure` possible: the orphan rule) goes in through
  `described(load, |e| Described::new(text(e)).with_not_found(e.status == 404))`."
- "Add it to a client" (AppFrame): one sentence: "Services the app sets up before the frame that
  show toasts: `provide_context(Toasts::new())` first; the frame shows those toasts in its
  area."
- The maud twins table ("ui: the maud twins"): add `settings_section`, `theme_section` (module
  `settings`, aba-ui twins `SettingsSection`, `ThemeSection`, fixtures `flows/settings-section`,
  `flows/settings-theme`, `maud/settings-theme-german`); `MessagePage`'s fixtures add
  `flows/message-secondary`, `flows/message-no-home-extra`.
- The list of what a maud page cannot have ("... the confirm-in-place and the settings flows"):
  the settings section and the theme section now have twins; the data, delete-everything,
  language and about sections still need a script.

## docs/markup-contract.md

Section 3 (Flows), the rows to change:

| Flow | Fixtures | Notes |
|---|---|---|
| AppFrame | `flows/app-frame-full-screen` (+ the shell's markup and the toast area's) | ... as before; with `full_screen` the shell is `div.shell.full-screen` (the app's own classes before it); the frame shows the `Toasts` of its prop, else the ones provided above it, else new ones |
| MessagePage | `flows/message-not-found`, `message-fault`, `message-no-access`, `message-secondary`, `message-no-home-extra` | `div.message-page.<kind> > ICON + h1 + p + (extra) + div.btn-row > a.btn.primary[href] + a.btn[href]?`; built-in texts per kind; `icon` draws another icon; with `no_home` the primary link goes, and the row goes too when nothing else is in it |
| LoadView | `flows/load-not-found`, `load-failed-actions`, `load-not-found-actions` (+ `existing/spinner`, `existing/error-box-details-retry`) | loading = Spinner, failed = ErrorBox with retry (its text `retry_label`), not found = the empty block, ready = the children; `actions` go after the retry and under the not-found line; `described` turns an error without `Failure` into one |
| OfflineNote | `flows/offline-note` | as before; `retry_on_visible` retries on `visibilitychange` to visible, `retry_every_ms` while the note shows and the device counts as online |
| Settings sections | as before, plus `flows/settings-section`, `settings-section-hidden`, `settings-data-options` | a section's `class` follows its own (`settings-section danger-zone <app>`), `hidden` is the attribute; the data section's children sit between its line and its buttons |
| EditorFrame / DiscardBar | `flows/editor-dirty`, `discard-bar`, `editor-asking-quiet` | as before; with `bar_when=BarWhen::Asking` the bar shows only while a way out is held back |
| ImagePicker | `flows/image-picker`, `image-picker-chosen`, `image-picker-capture`, `image-picker-busy` | as before; `capture` adds a second `label.btn.file-btn` whose input has `capture` (`user`, `environment`); `busy`: the inputs `disabled aria-busy="true"`, Remove disabled, `span.spinner.small` in place of the first label's icon; `preview=false` changes no markup |

Section 5 (maud only):

| Piece | Fixture | Notes |
|---|---|---|
| Theme section, whole | `maud/settings-theme-german` | `theme_section` in German: the section and the picker's form in full (`flows/settings-theme` leaves the picker open) |

Section 6 (which fixture each maud twin matches), change one row and add one:

| Twin | Fixtures |
|---|---|
| message page | `flows/message-not-found`, `flows/message-fault`, `flows/message-no-access`, `flows/message-secondary`, `flows/message-no-home-extra` |
| settings section, theme section | `flows/settings-section`, `flows/settings-theme`, `maud/settings-theme-german` |

(`tests/contract_maud/flows.rs` compares all of these; the section-6 check reads the names from
this table.)

## docs/adopt-v0.4.md

Gap lines to remove or reword, new pieces to name:

- Section 2 step 5 (Settings): add "`SettingsSection` takes `class` and `hidden`; `DataSection`
  takes the import's options as children; `try_download_text` tells a refused download".
- Section 2 step 6: "a loading/error/not-found switch becomes `LoadView` with
  `impl Failure for ApiError` (`message`, `details`, `is_not_found`)" gets: "or, for an error
  type of another of the app's crates, `LoadView load=described(load, |e| ...)`; its retry text
  `retry_label`, a link back `actions`".
- Section 2 step 6, the offline paragraph: add "With `retry_on_visible` and `retry_every_ms` the
  note also retries when the app comes back to the front and while the server stays out of
  reach (AbaKitchen's own `ui::on_reconnect` goes)."
- Section 2 step 2 (AppFrame): add "A view with its own composer sets `full_screen`; services
  that show toasts and are set up before the frame use `provide_context(Toasts::new())` first."
- Section 3 step 3 (Theme picker, maud): "The settings page shows `theme_section(lang, path,
  look)` (or `theme_picker(...)` inside a `settings_section`)".
- Section 5, AbaDay's row "`plain(heading, sentence)`, personal-off notice": `MessagePage`
  (`NoAccess`, its own words, `.secondary(..)` for its second link "Back to today").
- Section 5, AbaWorkout's server row "`fault()`, `personal_off()`, upload notices":
  `MessagePage` (`Fault`; for `personal_off` its own title and text, `.icon(Icon::Info)`,
  `.extra(..)` for the second line and `.no_home()` on `/`), `Notice`; its settings card becomes
  `theme_section`.
- Section 5, AbaKitchen: "`OfflineNote`, sync note, `on_reconnect`" → `OfflineNote` (`offline`
  from its store, `on_retry`, `retry_on_visible`, `retry_every_ms`); the `on_reconnect` gap is
  closed.
- Section 5, AbaLearn: `no_pack` → `LoadView` with `retry_label` (its retry reloads the page) and
  `actions` (a link back); its import options go into `DataSection`'s children; its old
  "The browser refused the download." toast comes back with `try_download_text`.

## Kit issues and questions

1. **The shared target folder mixes the four clones' workspace crates (affects every worker of
   this wave).** Cargo names a workspace crate's artifacts and fingerprint by its path relative to
   the workspace root, so the four clones' `aba-core`, `aba-ui`, `aba-kit`, `aba-contract`,
   `aba-browser-tests` and `xtask` share one artifact and one fingerprint each in
   the shared target folder. A crate another clone built after my last edit looked
   fresh to my build, so my build used that clone's crate: seen at 10:45 (my `cargo test` linked
   another clone's aba-core without my new text key, a compile error) and at 10:50 (my
   `contract_maud` ran with another clone's aba-contract, whose `repo_root()` is
   `env!("CARGO_MANIFEST_DIR")`, and read the fixtures of
   the fields clone's `tests/contract`). The same goes for
   `cargo xtask css` (it would write another clone's assets when the xtask binary is that clone's)
   and for a test binary replaced between its build and its run (seen at 11:5x: the doc tests of
   one `cargo test --workspace` run linked another clone's aba-kit, the same run's unit and
   contract tests had passed with this clone's). A touch before the command was not enough while
   the other clones built every few minutes (a build that finished after the touch made its
   crates look fresh again). My workaround: before every cargo command, date one source file of
   every workspace crate and every changed file 20 minutes ahead (`touch -d "+20 minutes"`), so
   every command of this clone rebuilds all workspace crates from this clone whatever another
   clone built meanwhile, and run again when the output names another clone's folder. The
   results in my report come from such runs. The other clones are exposed the other way round
   (their commands may take a crate this clone built). The integrator's joined tree is one
   clone, so its run is not affected while no worker builds; a later wave should give each clone
   its own target folder for the workspace crates (registry crates can still be shared through a
   common `CARGO_HOME`, not through the target folder).
2. The integrator drops the `#[allow(unused_imports)]` above `pub use settings::*;` in
   `src/ui/mod.rs` (the module now exports `settings_section` and `theme_section`), and updates
   the module table at the top of `src/ui/mod.rs` (a row for `settings_section`,
   `theme_section`, module `settings`; `MessagePage`'s fixtures add `flows/message-secondary`,
   `flows/message-no-home-extra`).
3. The image picker's "Take a photo" button draws `Icon::Image`, because the choice worker's
   camera icon does not exist in this clone. Once both are joined, change the one `icon(Icon::Image)`
   inside `camera` in `crates/aba-ui/src/flows/image.rs` to the camera icon (`Icon::Camera`, or
   the name the choice worker gave it); the fixtures do not change (`{{*}}` for the drawing).
4. `docs/markup-contract.md` section 6 must get the two rows above before
   `every_fixture_the_contract_promises_the_maud_twins_is_compared` names them (it passes without
   them: the section only lists what must be compared).
5. The toasts in full-screen mode keep their place above the tab bar's room
   (`.toasts { bottom: calc(var(--nav-h) + var(--safe-b) + 12px) }`, 40-existing.css, the fields
   worker's), so on a phone they float about 64 px above the bottom, which is above a composer
   there. If that is not wanted, the fields worker's partial (or the integrator) adds
   `.shell.full-screen + .toasts { bottom: calc(var(--safe-b) + 76px); }` or the like; I did not
   add a rule on `.toasts` from 20-shell.css (another partial's block).
6. The flows of this worker still write some buttons by hand with the contract's classes (T41's
   note); unchanged.

## Decisions where the task left a choice

- **No new `MessageKind` variant** (Info or Unavailable): `MessageKind` is an exhaustive public
  enum in both twins and AbaDay, AbaWorkout's server and AbaGamble name its variants; an icon
  override plus the existing own title and text covers the information page additively.
- **LoadView without `Failure` (87): a mapping helper, not a blanket impl.** A blanket
  `impl<E: Display> Failure for E` overlaps the impls for `String` and `&'static str` and every
  app impl on a type that is also `Display` (coherence error); callback props on `LoadView` would
  need its `E: Failure` bound to go, which breaks every app that relies on its impl. So
  `described(load, describe) -> Signal<Load<T, Described>>` maps the app's state once, and
  `LoadView` stays as it is.
- **`download_text` keeps returning `()`; `try_download_text` returns the bool** (33). A `bool`
  return would break an app that uses the call as a closure's unit result (`on:click=move |_|
  download_text(..)`, `Callback::new(move |()| download_text(..))`), which the additive rule
  forbids when a new function does the job. The four call sites in the apps (AbaLearn twice,
  AbaGems, the gallery) are statements and keep compiling either way.
- **OfflineNote:** `retry_on_visible` retries whenever the page comes back to the front, online
  or not (AbaKitchen's `on_reconnect` refreshes then too: another device may have changed the
  list); `retry_every_ms` runs only while the note shows and the device counts as online (a
  retry while the device is offline reaches nothing; its `online` event retries then). The
  stored copy's time is not derived (issue 21's alternative): the `offline` signal stays the
  app's, so the note need not know the app's store.
- **AppFrame toasts (93):** the frame takes a `Toasts` from context instead of a wrapper
  component: no new name, and the 0.4 pattern (`provide_context`) is what the `Toasts` docs
  already say. Its `toasts` prop still wins.
- **full_screen (94):** `main` keeps the shell's side padding and gets `16px` plus the safe area
  at the bottom (the tab bar's room goes); it is a block of the shell's height with its own
  scroll, so a view fills it with `height: 100%` (a kit class takes no app rule, so `main` is
  not made a flex column). From 900 px the side navigation stays (the issue asks for the phone).
- **EditorFrame:** the enum is `BarWhen { Dirty (default), Asking }`; the guard (links, back,
  Escape, `beforeunload`) is the same in both.
- **ImagePicker:** the camera side is an enum `CameraSide { User, Environment }` (not a string);
  busy shows the spinner in the first button only (as a busy `Button`) and marks both inputs
  `aria-busy`; `preview=false` still checks size and type before handing the file over.
- **Settings maud twins:** `settings_section(heading, body)` has no `class` or `hidden` (a
  server page leaves a section out or wraps it); `theme_section` writes exactly the Leptos
  `ThemeSection` (no "applies everywhere" line, which the Leptos side does not have either).
- **Fixtures** for props only the Leptos side has are Leptos-only fixtures in `flows/`; the one
  maud-only fixture (`maud/settings-theme-german`) pins the theme section's whole markup.
