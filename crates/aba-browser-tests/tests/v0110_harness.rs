//! 0.11.0: the harness on an app's own build (`Session::app`: the app's `sw.js`, manifest and
//! `/aba/pwa.js` are served, not the harness's demo), and the title an `AppFrame` without one
//! takes from its navigation, in headless Chrome under the production CSP.

use std::path::Path;

use aba_browser_tests::{Session, View, server};

/// A small app as a build leaves it: a page, its own register script, service worker and
/// manifest, and a `/aba/pwa.js` of its own. All invented.
fn app_build() -> tempfile::TempDir {
    let dist = tempfile::tempdir().expect("a folder");
    let file = |name: &str, content: &str| {
        let path = dist.path().join(name);
        std::fs::create_dir_all(path.parent().unwrap_or(Path::new("."))).expect("a folder");
        std::fs::write(path, content).expect("a file of the app");
    };
    file(
        "index.html",
        "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
         <link rel=\"icon\" href=\"data:,\"><title>Harbour</title>\
         <link rel=\"manifest\" href=\"/manifest.webmanifest\">\
         <script src=\"/aba/pwa.js\" defer></script><script src=\"/boot.js\" defer></script>\
         </head><body><h1 id=\"app\">Harbour</h1></body></html>\n",
    );
    file(
        "aba/pwa.js",
        "document.documentElement.dataset.pwa = 'the app';\n",
    );
    file("boot.js", "navigator.serviceWorker.register('/sw.js');\n");
    file("manifest.webmanifest", "{ \"name\": \"Harbour\" }\n");
    file(
        "sw.js",
        "// The app's own worker.\n\
         self.addEventListener('install', () => self.skipWaiting());\n\
         self.addEventListener('activate', (e) => e.waitUntil(self.clients.claim()));\n\
         self.addEventListener('fetch', (e) => {\n\
         \u{20} if (new URL(e.request.url).pathname === '/from-worker') {\n\
         \u{20}   e.respondWith(new Response('the app worker answered'));\n\
         \u{20} }\n\
         });\n",
    );
    dist
}

/// The text a fetch of `path` answers.
fn fetched(s: &Session, path: &str) -> String {
    s.eval(&format!(
        "fetch('{path}', {{ cache: 'no-store' }}).then((r) => r.text())"
    ))
}

#[test]
fn an_apps_own_worker_manifest_and_register_script_are_served() {
    let dist = app_build();
    let mut s = Session::app(dist.path());
    s.open_page("/", View::phone());
    assert_eq!(s.text("#app"), "Harbour");
    // Its /aba/pwa.js ran, not the harness's.
    assert_eq!(
        s.eval::<String>("document.documentElement.dataset.pwa || ''"),
        "the app"
    );
    // Its worker controls the page and answers.
    s.wait_until("navigator.serviceWorker.controller !== null", 20_000);
    assert_eq!(fetched(&s, "/from-worker"), "the app worker answered");
    assert!(fetched(&s, "/sw.js").starts_with("// The app's own worker."));
    assert!(fetched(&s, "/manifest.webmanifest").contains("\"Harbour\""));
    // What the build does not have is still the kit's.
    assert!(fetched(&s, "/aba/aba-theme.css").contains(".btn"));
    s.assert_clean();
}

#[test]
fn a_server_started_as_before_keeps_its_own_demo_routes() {
    let dist = app_build();
    let mut s = Session::app(dist.path());
    let addr = s
        .block_on(server::start(dist.path().to_path_buf(), 0))
        .expect("a second server");
    s.open_url(&format!("http://{addr}/"), View::phone());
    let worker = fetched(&s, "/sw.js");
    assert!(!worker.starts_with("// The app's own worker."), "{worker}");
    assert!(fetched(&s, "/manifest.webmanifest").contains("Planner"));
    // A file no route answers is the build's either way.
    assert!(fetched(&s, "/boot.js").contains("register('/sw.js')"));
}

#[test]
fn a_frame_without_a_title_names_the_document_by_the_current_entry() {
    let mut s = Session::new();
    s.open("/flows/app-frame-title", View::phone().lang("en"));
    let title = |s: &Session| -> String { s.eval("document.title") };
    assert_eq!(title(&s), "Tide table · Harbour");
    s.click("#frame-to-log");
    s.wait_until("document.title === 'Log book · Harbour'", 3_000);
    // The entry's words change: the document's follow.
    s.click("#frame-rename");
    s.wait_until("document.title === 'Measurements · Harbour'", 3_000);
    s.assert_clean();
}
