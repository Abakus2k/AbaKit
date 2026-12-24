//! The receiver of the usage log over HTTP, behind the guard and header layers as an app has it: nothing but a
//! checked line is ever stored, who may do what, and the limits. Lines are the wire form of docs/ui-log.md.

use std::{
    collections::BTreeMap,
    io::{Read, Write},
    net::{IpAddr, SocketAddr, TcpStream},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, OnceLock},
    time::{SystemTime, UNIX_EPOCH},
};

use aba_core::uilog::Line;
use aba_kit::{
    Identity, http,
    uilog::{self, Level, People, Receiver},
};
use axum::{Router, middleware};
use tempfile::TempDir;

// ---- what the server logs ------------------------------------------------------------------------

#[derive(Clone, Default)]
struct Trace(Arc<Mutex<Vec<u8>>>);

impl Write for Trace {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Everything any test of this program writes to `tracing`, at every level.
fn trace() -> Trace {
    static TRACE: OnceLock<Trace> = OnceLock::new();
    TRACE
        .get_or_init(|| {
            let trace = Trace::default();
            let writer = trace.clone();
            tracing_subscriber::fmt()
                .with_max_level(tracing::Level::TRACE)
                .with_writer(move || writer.clone())
                .try_init()
                .expect("the only subscriber");
            trace
        })
        .clone()
}

impl Trace {
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned()
    }
}

// ---- the server ----------------------------------------------------------------------------------

struct Server {
    addr: SocketAddr,
    log: Receiver,
    root: PathBuf,
    _folder: TempDir,
    _runtime: tokio::runtime::Runtime,
}

/// A server with the receiver `make` builds for a new folder, after `prepare` has had the folder.
fn serve_after(prepare: impl FnOnce(&Path), make: impl FnOnce(&Path) -> Receiver) -> Server {
    trace();
    let folder = tempfile::tempdir().expect("a folder");
    let root = folder.path().join("usage-log");
    std::fs::create_dir_all(&root).expect("the root");
    prepare(&root);
    let log = make(&root);
    let app: Router = Router::new()
        .merge(uilog::router(log.clone()))
        .layer(middleware::from_fn(http::reject_cross_site_writes))
        .layer(middleware::from_fn(http::security_headers));
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()
        .expect("a runtime");
    let listener = runtime
        .block_on(tokio::net::TcpListener::bind("127.0.0.1:0"))
        .expect("a port");
    let addr = listener.local_addr().expect("the address");
    runtime.spawn(async move {
        let app = app.into_make_service_with_connect_info::<SocketAddr>();
        axum::serve(listener, app).await.expect("serving");
    });
    Server {
        addr,
        log,
        root,
        _folder: folder,
        _runtime: runtime,
    }
}

fn serve(make: impl FnOnce(&Path) -> Receiver) -> Server {
    serve_after(|_| {}, make)
}

/// `pantry` (full, one person), `ledger` (strict, several), `vault` (no keys, one), `overview` reads; the person is `p1`.
fn shared() -> Server {
    serve(|root| {
        Receiver::shared(root, Identity::default())
            .person("p1")
            .app("pantry", Level::Full, People::One)
            .app("ledger", Level::Strict, People::Several)
            .app("vault", Level::NoKeys, People::One)
            .reader("overview")
    })
}

fn local() -> Server {
    serve(|root| {
        Receiver::local(root, "ledger", Level::Full, People::One).host("desk.example:8080")
    })
}

// ---- a browser, as far as the receiver sees one ---------------------------------------------------

struct Answer {
    status: u16,
    headers: Vec<(String, String)>,
    body: String,
}

impl Answer {
    fn all(&self, name: &str) -> Vec<&str> {
        self.headers
            .iter()
            .filter(|(header, _)| header == name)
            .map(|(_, value)| value.as_str())
            .collect()
    }

    fn json(&self) -> serde_json::Value {
        serde_json::from_str(&self.body).unwrap_or_else(|e| panic!("{e}: {}", self.body))
    }
}

/// Sends one request and reads the whole answer.
fn send(
    addr: SocketAddr,
    method: &str,
    path: &str,
    headers: &[(&str, String)],
    body: &[u8],
) -> Answer {
    let mut request = format!(
        "{method} {path} HTTP/1.1\r\nConnection: close\r\nContent-Length: {}\r\n",
        body.len()
    );
    if !headers
        .iter()
        .any(|(name, _)| name.eq_ignore_ascii_case("host"))
    {
        request.push_str(&format!("Host: {addr}\r\n"));
    }
    for (name, value) in headers {
        request.push_str(&format!("{name}: {value}\r\n"));
    }
    request.push_str("\r\n");
    let mut stream = TcpStream::connect(addr).expect("connecting");
    stream.write_all(request.as_bytes()).expect("sending");
    // An answer may come before the whole body is read (413).
    let _ = stream.write_all(body);
    let mut raw = Vec::new();
    let _ = stream.read_to_end(&mut raw);
    let text = String::from_utf8_lossy(&raw);
    let (head, body) = text.split_once("\r\n\r\n").expect("an answer");
    let mut lines = head.lines();
    let status = lines
        .next()
        .and_then(|line| line.split(' ').nth(1))
        .and_then(|code| code.parse().ok())
        .expect("a status");
    let headers = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.trim().to_ascii_lowercase(), value.trim().to_owned()))
        .collect();
    Answer {
        status,
        headers,
        body: body.to_owned(),
    }
}

/// A device: its cookie jar and what the proxy adds to its requests.
struct Device {
    addr: SocketAddr,
    proxy: Vec<(&'static str, String)>,
    cookies: BTreeMap<String, String>,
}

impl Device {
    /// Behind the gate: the proxy names the person and the app.
    fn gated(server: &Server, user: &str, app: &str) -> Device {
        Device {
            addr: server.addr,
            proxy: vec![
                ("X-Aba-User", user.to_owned()),
                ("X-Aba-App", app.to_owned()),
            ],
            cookies: BTreeMap::new(),
        }
    }

    /// On an address without a gate, or on the person's own computer.
    fn open(server: &Server, app: &str) -> Device {
        Device {
            addr: server.addr,
            proxy: vec![("X-Aba-App", app.to_owned())],
            cookies: BTreeMap::new(),
        }
    }

    fn request(
        &mut self,
        method: &str,
        path: &str,
        extra: &[(&str, String)],
        body: &[u8],
    ) -> Answer {
        let mut headers: Vec<(&str, String)> = self.proxy.clone();
        if !self.cookies.is_empty() {
            let jar: Vec<String> = self
                .cookies
                .iter()
                .map(|(n, v)| format!("{n}={v}"))
                .collect();
            headers.push(("Cookie", jar.join("; ")));
        }
        headers.extend(extra.iter().cloned());
        let answer = send(self.addr, method, path, &headers, body);
        for line in answer.all("set-cookie") {
            let (pair, rest) = line.split_once(';').unwrap_or((line, ""));
            let (name, value) = pair.split_once('=').expect("a cookie");
            if value.is_empty() || rest.contains("Max-Age=0") {
                self.cookies.remove(name);
            } else {
                self.cookies.insert(name.to_owned(), value.to_owned());
            }
        }
        answer
    }

    fn get(&mut self, path: &str) -> Answer {
        self.request("GET", path, &[], b"")
    }

    fn post(&mut self, path: &str, body: &str) -> Answer {
        let form = [(
            "Content-Type",
            "application/x-www-form-urlencoded".to_owned(),
        )];
        self.request("POST", path, &form, body.as_bytes())
    }

    /// `POST /aba/log` with these lines.
    fn lines(&mut self, lines: &[String]) -> Answer {
        let body = lines.join("\n");
        let text = [("Content-Type", "text/plain".to_owned())];
        self.request("POST", "/aba/log", &text, body.as_bytes())
    }

    fn state(&mut self) -> serde_json::Value {
        let answer = self.get("/aba/log/state");
        assert_eq!(answer.status, 200, "{}", answer.body);
        answer.json()
    }

    /// Presses "Start recording".
    fn start(&mut self) {
        assert_eq!(self.post("/aba/log/on", "").status, 303);
        assert_eq!(
            self.cookies.get("aba_uilog").map(String::as_str),
            Some("on")
        );
    }
}

// ---- lines ---------------------------------------------------------------------------------------

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}

/// A line of the session `s`, number `n`, `ago` milliseconds back; `rest` is the event and its fields.
fn line_at(t: u64, s: &str, n: u32, rest: &str) -> String {
    format!(r#"{{"t":{t},"s":"{s}","n":{n},{rest}}}"#)
}

fn line(s: &str, n: u32, rest: &str) -> String {
    line_at(now_ms(), s, n, rest)
}

fn away(s: &str, n: u32) -> String {
    line(s, n, r#""e":"away","p":"/week","ms":183000"#)
}

const START: &str = r#""e":"start","kit":"0.13.0","win":[390,844],"in":"touch","as":"app","how":"cold","lv":"full""#;

/// Every file under `root` as one text, `devices.json` left out.
fn kept(root: &Path) -> String {
    let mut all = String::new();
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).into_iter().flatten() {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                folders.push(path);
            } else if path.file_name().is_some_and(|name| name != "devices.json") {
                all.push_str(&std::fs::read_to_string(path).expect("a file"));
            }
        }
    }
    all
}

/// The stored lines of an app.
fn stored(server: &Server, app: &str) -> Vec<String> {
    let folder = server.root.join(app);
    let mut files: Vec<PathBuf> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .map(|entry| entry.expect("an entry").path())
        .collect();
    files.sort();
    files
        .iter()
        .flat_map(|path| {
            std::fs::read_to_string(path)
                .expect("a file")
                .lines()
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect()
}

// ---- what is stored ------------------------------------------------------------------------------

#[test]
fn nothing_refused_reaches_the_file_or_the_trace() {
    let server = shared();
    let mut phone = Device::gated(&server, "p1", "pantry");
    phone.start();
    let now = now_ms();
    let refused = [
        // An unknown field, a long word, a free text, a wrong day, a page's own device.
        line(
            "aaaaaa",
            2,
            r#""e":"away","p":"/week","ms":6000,"who":"qqunknownfield""#,
        ),
        line(
            "aaaaaa",
            3,
            r#""e":"edit","p":"/week","at":"main/form1/text1","k":"text","u":"qqlongwordqqlongwordqqlongword""#,
        ),
        "qqfreetext is no line".to_owned(),
        line_at(
            now - 40 * 24 * 60 * 60 * 1000,
            "aaaaaa",
            4,
            r#""e":"away","p":"/qqoldday","ms":6000"#,
        ),
        line_at(
            now + 2 * 60 * 60 * 1000,
            "aaaaaa",
            5,
            r#""e":"away","p":"/qqfuture","ms":6000"#,
        ),
        line(
            "aaaaaa",
            6,
            r#""e":"start","d":"beef","kit":"0.13.0","win":[390,844],"in":"touch","as":"app","how":"cold","lv":"full""#,
        ),
    ];
    // The last three are whole lines: only the receiver's own rules refuse them.
    for whole in &refused[3..] {
        assert!(Line::read(whole).is_ok(), "{whole}");
    }
    let mut body = vec![away("aaaaaa", 1)];
    body.extend(refused.iter().cloned());
    assert_eq!(
        phone.lines(&body).status,
        204,
        "a refused line does not change the answer"
    );
    assert_eq!(phone.state()["refused"], 6);

    // A second copy.
    let twice = away("aaaaaa", 1);
    assert_eq!(phone.lines(std::slice::from_ref(&twice)).status, 204);
    assert_eq!(
        phone.lines(&[away("aaaaaa", 7), away("aaaaaa", 7)]).status,
        204
    );

    // A foreign origin, without the browser's own word about the request.
    let foreign = phone.request(
        "POST",
        "/aba/log",
        &[("Origin", "https://evil.example".to_owned())],
        line("aaaaaa", 8, r#""e":"away","p":"/qqforeign","ms":6000"#).as_bytes(),
    );
    assert_eq!(foreign.status, 403);

    let lines = stored(&server, "pantry");
    assert_eq!(lines.len(), 2, "{lines:?}");
    let all = kept(&server.root) + &trace().text();
    for word in [
        "qqunknownfield",
        "qqlongword",
        "qqfreetext",
        "qqoldday",
        "qqfuture",
        "qqforeign",
        "beef",
    ] {
        assert!(!all.contains(word), "{word}");
    }
}

#[test]
fn a_marker_word_in_thirty_places_of_thirty_requests_is_found_nowhere() {
    const WORD: &str = "zzmarkerword";
    let server = shared();
    let mut phone = Device::gated(&server, "p1", "pantry");
    phone.start();
    let bad_lines = [
        line("bbbbbb", 1, &format!(r#""e":"{WORD}","p":"/a","ms":6000"#)),
        line(
            "bbbbbb",
            2,
            &format!(r#""e":"away","p":"/{WORD}","ms":"{WORD}""#),
        ),
        line(
            "bbbbbb",
            3,
            &format!(r#""e":"away","p":"/A{WORD}","ms":6000"#),
        ),
        line(WORD, 4, r#""e":"away","p":"/a","ms":6000"#),
        line(
            "bbbbbb",
            5,
            &format!(r#""e":"away","p":"/a","ms":6000,"{WORD}":1"#),
        ),
        line(
            "bbbbbb",
            6,
            &format!(r#""e":"away","p":"/a","ms":6000,"note":"{WORD}""#),
        ),
        line(
            "bbbbbb",
            7,
            &format!(
                r#""e":"press","p":"/a","at":"main/{WORD}","k":"button","x":1,"y":1,"deep":0,"by":"touch","r":"none""#
            ),
        ),
        line(
            "bbbbbb",
            8,
            &format!(
                r#""e":"press","p":"/a","at":"main/button1","k":"{WORD}","x":1,"y":1,"deep":0,"by":"touch","r":"none""#
            ),
        ),
        line(
            "bbbbbb",
            9,
            &format!(r#""e":"note","p":"/a","at":"main","k":"{WORD}""#),
        ),
        line(
            "bbbbbb",
            10,
            &format!(r#""e":"wait","p":"/a","at":"main","k":"{WORD}","ms":400"#),
        ),
        line(
            "bbbbbb",
            11,
            &format!(r#""e":"away","p":"/a","ms":6000 , "x":"{WORD}""#),
        ),
        WORD.to_owned(),
        format!("{{\"{WORD}\":"),
        format!(r#"{{"t":"{WORD}"}}"#),
        format!("{}{}", away("bbbbbb", 12), WORD),
        format!("{}{}", WORD, away("bbbbbb", 13)),
    ];
    // 16 requests with a marker in a line.
    for bad in &bad_lines {
        assert_eq!(phone.lines(std::slice::from_ref(bad)).status, 204, "{bad}");
    }
    let good = away("bbbbbb", 14);
    let marker = |name: &'static str| (name, WORD.to_owned());
    let mut jar = |extra: &[(&str, String)], method: &str, path: &str, body: &str| {
        phone.request(method, path, extra, body.as_bytes()).status
    };
    // 14 more places of a request.
    jar(&[marker("User-Agent")], "POST", "/aba/log", &good);
    jar(&[marker("Referer")], "POST", "/aba/log", &good);
    jar(&[marker("X-Aba-Name")], "POST", "/aba/log", &good);
    jar(&[marker("Accept-Language")], "GET", "/aba/log", "");
    jar(&[], "GET", &format!("/aba/log?lang={WORD}"), "");
    jar(&[], "GET", &format!("/aba/log?{WORD}=1"), "");
    jar(&[], "GET", &format!("/aba/log/state?{WORD}"), "");
    jar(&[], "GET", &format!("/aba/log/{WORD}"), "");
    jar(&[], "POST", "/aba/log/on", &format!("by={WORD}"));
    jar(&[], "POST", "/aba/log/delete", &format!("what={WORD}"));
    jar(&[], "POST", "/aba/log", &format!("{good}\n{WORD}"));
    jar(
        &[("Cookie", format!("{WORD}={WORD}"))],
        "GET",
        "/aba/log/mine",
        "",
    );
    jar(
        &[("Cookie", format!("aba_uilog={WORD}"))],
        "GET",
        "/aba/log/state",
        "",
    );
    jar(
        &[("Cookie", format!("aba_uilog_id={WORD}"))],
        "POST",
        "/aba/log/off",
        "",
    );
    let all = kept(&server.root)
        + &trace().text()
        + &std::fs::read_to_string(server.root.join("devices.json")).unwrap();
    // The stored lines are the good ones only.
    assert!(!kept(&server.root).is_empty());
    assert!(!all.contains(WORD), "{all}");
}

#[test]
fn a_strict_app_takes_the_strict_fields_out_of_a_full_line() {
    let server = shared();
    let mut phone = Device::gated(&server, "p1", "ledger");
    phone.start();
    let lines = [
        line(
            "cccccc",
            1,
            r#""e":"change","p":"/book","at":"main/list7/row17","k":"select","to":3,"of":9"#,
        ),
        line(
            "cccccc",
            2,
            r#""e":"edit","p":"/book","at":"main/form1/number3","k":"number","ms":2400"#,
        ),
    ];
    assert_eq!(phone.lines(&lines).status, 204);
    let stored = stored(&server, "ledger");
    assert_eq!(stored.len(), 2, "{stored:?}");
    assert!(!stored[0].contains("\"to\""), "{}", stored[0]);
    assert!(
        stored[0].contains("main/list6/row6"),
        "bucketed: {}",
        stored[0]
    );
    assert!(!stored[1].contains("\"ms\""), "{}", stored[1]);
    // A start line that claims more than the app records is stored with the app's level.
    assert_eq!(phone.lines(&[line("cccccc", 3, START)]).status, 204);
    let text = self::stored(&server, "ledger").join("\n");
    assert!(text.contains(r#""lv":"strict""#), "{text}");
    assert!(!text.contains(r#""lv":"full""#), "{text}");
}

#[test]
fn an_app_without_keys_keeps_nothing_of_the_keyboard() {
    let server = shared();
    let mut phone = Device::gated(&server, "p1", "vault");
    phone.start();
    let press = |n, by: &str, r: &str| {
        line(
            "dddddd",
            n,
            &format!(
                r#""e":"press","p":"/a","at":"main/button1","k":"button","x":5,"y":5,"deep":0,"by":"{by}","r":"{r}""#
            ),
        )
    };
    let lines = [
        line("dddddd", 1, START),
        press(2, "touch", "live"),
        press(3, "key", "go"),
        line(
            "dddddd",
            4,
            r#""e":"keys","p":"/a","tab":3,"arrow":0,"esc":0,"cut":0,"ms":900"#,
        ),
        line(
            "dddddd",
            5,
            r#""e":"edit","p":"/a","at":"main/form1/text1","k":"text","ms":900"#,
        ),
        line(
            "dddddd",
            6,
            r#""e":"miss","p":"/a","at":"main/text","x":5,"y":5,"by":"key""#,
        ),
        line(
            "dddddd",
            7,
            r#""e":"scroll","p":"/a","in":"main","a":0,"b":50,"scr":1,"ms":500,"v":1,"turn":0,"stop":0,"end":0,"by":"key""#,
        ),
        line(
            "dddddd",
            8,
            r#""e":"close","p":"/a","at":"sheet1","k":"sheet","how":"escape","ms":500,"did":1"#,
        ),
        line("dddddd", 9, r#""e":"size","win":[390,500],"k":"keyboard""#),
        line(
            "dddddd",
            10,
            r#""e":"clip","p":"/a","at":"main/button1","k":"copy""#,
        ),
    ];
    assert_eq!(phone.lines(&lines).status, 204);
    let stored = stored(&server, "vault");
    let text = stored.join("\n");
    assert_eq!(stored.len(), 2, "the start and the tap: {text}");
    for gone in [
        "\"keys\"",
        "\"edit\"",
        "\"by\":\"key\"",
        "escape",
        "keyboard",
        "live",
        "clip",
        r#""lv":"full""#,
    ] {
        assert!(!text.contains(gone), "{gone}: {text}");
    }
}

#[test]
fn a_stored_start_line_names_the_device_and_the_cookies_are_set_again() {
    let server = shared();
    let mut phone = Device::gated(&server, "p1", "pantry");
    phone.start();
    let mut laptop = Device::gated(&server, "p1", "pantry");
    laptop.start();
    let answer = phone.lines(&[line("eeeeee", 1, START), away("eeeeee", 2)]);
    assert_eq!(answer.status, 204);
    let cookies = answer.all("set-cookie");
    assert!(
        cookies.iter().any(|c| c.starts_with("aba_uilog=on;")),
        "{cookies:?}"
    );
    let device = cookies
        .iter()
        .find(|c| c.starts_with("aba_uilog_id="))
        .expect("the device cookie");
    assert!(
        device.contains("HttpOnly") && device.contains("SameSite=Strict"),
        "{device}"
    );
    assert_eq!(laptop.lines(&[line("ffffff", 1, START)]).status, 204);
    let stored = stored(&server, "pantry");
    let devices: Vec<serde_json::Value> = stored
        .iter()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|line| line["e"] == "start")
        .collect();
    assert_eq!(devices.len(), 2);
    for start in &devices {
        assert_eq!(start["d"].as_str().map(str::len), Some(4), "{start}");
    }
    assert_ne!(devices[0]["d"], devices[1]["d"]);
    // Without a start line no cookie is set.
    assert!(
        phone
            .lines(&[away("eeeeee", 3)])
            .all("set-cookie")
            .is_empty()
    );
}

// ---- who may do what -----------------------------------------------------------------------------

#[test]
fn another_person_gets_nothing_but_their_refusal() {
    let server = shared();
    let mut other = Device::gated(&server, "p2", "pantry");
    for (method, path, body) in [
        ("GET", "/aba/log/state", ""),
        ("POST", "/aba/log/on", ""),
        ("POST", "/aba/log/on", "by=itself"),
        ("POST", "/aba/log/off", ""),
        ("GET", "/aba/log/mine", ""),
        ("POST", "/aba/log/delete", "what=all"),
        ("GET", "/aba/log", ""),
    ] {
        let answer = other.request(method, path, &[], body.as_bytes());
        assert_eq!(answer.status, 403, "{method} {path}: {}", answer.body);
        assert!(answer.all("set-cookie").is_empty());
        if path != "/aba/log" {
            assert_eq!(answer.json(), serde_json::json!({"may": false}), "{path}");
        }
    }
    assert!(
        other
            .get("/aba/log?lang=en")
            .body
            .contains("not available for this account")
    );
    let mut reader = Device::gated(&server, "p2", "overview");
    assert_eq!(reader.get("/aba/log/all").status, 403);
    // Without any person the page routes are refused too.
    let mut nobody = Device::open(&server, "pantry");
    assert_eq!(nobody.get("/aba/log/state").status, 403);
    assert_eq!(nobody.post("/aba/log/on", "by=itself").status, 403);
}

#[test]
fn a_known_device_sends_without_a_person_and_can_do_nothing_else() {
    let server = shared();
    let mut phone = Device::gated(&server, "p1", "pantry");
    phone.start();
    let mut public = Device::open(&server, "pantry");
    public.cookies = phone.cookies.clone();
    assert_eq!(public.lines(&[away("gggggg", 1)]).status, 204);
    assert_eq!(stored(&server, "pantry").len(), 1);
    assert_eq!(public.get("/aba/log/mine").status, 403);
    assert_eq!(public.post("/aba/log/delete", "what=all").status, 403);
    // A device nobody switched on: the cookie form is not enough for a shared receiver.
    let mut stranger = Device::open(&server, "pantry");
    stranger.cookies.insert("aba_uilog".into(), "on".into());
    stranger
        .cookies
        .insert("aba_uilog_id".into(), "0".repeat(32));
    assert_eq!(stranger.lines(&[away("gggggg", 2)]).status, 403);
    // The known device without the mark.
    public.cookies.remove("aba_uilog");
    assert_eq!(public.lines(&[away("gggggg", 3)]).status, 403);
    public.cookies.insert("aba_uilog".into(), "off".into());
    assert_eq!(public.lines(&[away("gggggg", 4)]).status, 403);
    assert_eq!(stored(&server, "pantry").len(), 1);
}

#[test]
fn somebody_else_on_a_recording_device_is_not_recorded() {
    let server = shared();
    let mut tablet = Device::gated(&server, "p1", "pantry");
    tablet.start();
    // The same tablet with the same cookies, somebody else signed in: in an app of several
    // people and in one that has only one by the receiver's list.
    for app in ["ledger", "pantry"] {
        let mut other = Device::gated(&server, "p2", app);
        other.cookies = tablet.cookies.clone();
        let answer = other.lines(&[line("gggggg", 1, START), away("gggggg", 2)]);
        // Taken as far as the page knows, so it drops them and never sends them again.
        assert_eq!(answer.status, 204, "{app}");
        assert!(answer.all("set-cookie").is_empty(), "{app}");
    }
    let everything = kept(&server.root);
    assert!(!everything.contains("gggggg"), "{everything}");
    // The person's own lines come in as before, in both apps.
    for app in ["ledger", "pantry"] {
        let mut own = Device::gated(&server, "p1", app);
        own.cookies = tablet.cookies.clone();
        assert_eq!(own.lines(&[away("hhhhhh", 1)]).status, 204, "{app}");
        assert_eq!(stored(&server, app).len(), 1, "{app}");
    }
}

#[test]
fn headers_from_an_untrusted_peer_count_for_nothing() {
    // The proxy is elsewhere: this peer's headers are a client's own.
    let elsewhere: IpAddr = "10.1.2.3".parse().unwrap();
    let server = serve(|root| {
        Receiver::shared(root, Identity::new(&[elsewhere], None).unwrap())
            .person("p1")
            .app("pantry", Level::Full, People::One)
            .reader("overview")
    });
    for app in ["pantry", "overview"] {
        let mut forged = Device::gated(&server, "p1", app);
        for (method, path) in [
            ("GET", "/aba/log/state"),
            ("POST", "/aba/log/on"),
            ("POST", "/aba/log"),
            ("GET", "/aba/log/all"),
            ("GET", "/aba/log"),
        ] {
            let answer = forged.request(method, path, &[], b"");
            assert_eq!(answer.status, 404, "{app} {method} {path}");
            assert!(answer.all("set-cookie").is_empty());
        }
    }
}

#[test]
fn an_app_that_was_not_named_is_404_and_two_app_headers_are_400() {
    let server = shared();
    let mut unknown = Device::gated(&server, "p1", "garage");
    assert_eq!(unknown.get("/aba/log/state").status, 404);
    assert_eq!(unknown.lines(&[away("hhhhhh", 1)]).status, 404);
    // The reader is no app: it has no log of its own.
    assert_eq!(
        Device::gated(&server, "p1", "overview")
            .get("/aba/log/state")
            .status,
        404
    );
    let mut twice = Device::gated(&server, "p1", "pantry");
    let answer = twice.request(
        "GET",
        "/aba/log/state",
        &[("X-Aba-App", "ledger".to_owned())],
        b"",
    );
    assert_eq!(answer.status, 400);
    // A path in the header is no app.
    assert_eq!(
        Device::gated(&server, "p1", "../pantry")
            .get("/aba/log/state")
            .status,
        404
    );
}

#[test]
fn a_local_receiver_answers_only_under_its_own_hosts() {
    let server = local();
    let mut here = Device {
        addr: server.addr,
        proxy: Vec::new(),
        cookies: BTreeMap::new(),
    };
    assert_eq!(here.get("/aba/log/state").status, 200);
    assert_eq!(
        here.request(
            "GET",
            "/aba/log/state",
            &[("Host", "desk.example:8080".to_owned())],
            b""
        )
        .status,
        200
    );
    for host in ["evil.example", "desk.example", "127.0.0.1.evil.example"] {
        for (method, path) in [
            ("GET", "/aba/log/state"),
            ("POST", "/aba/log/on"),
            ("GET", "/aba/log"),
            ("POST", "/aba/log"),
        ] {
            let answer = here.request(method, path, &[("Host", host.to_owned())], b"");
            assert_eq!(answer.status, 403, "{host} {method} {path}");
            assert!(answer.all("set-cookie").is_empty());
        }
    }
    // Local: the mark and a well-formed cookie, no list.
    assert_eq!(here.lines(&[away("iiiiii", 1)]).status, 403);
    here.start();
    assert_eq!(here.lines(&[line("iiiiii", 1, START)]).status, 204);
    let mut shared_cookie = Device {
        addr: server.addr,
        proxy: Vec::new(),
        cookies: BTreeMap::new(),
    };
    shared_cookie
        .cookies
        .insert("aba_uilog".into(), "on".into());
    shared_cookie
        .cookies
        .insert("aba_uilog_id".into(), "a".repeat(32));
    assert_eq!(
        shared_cookie.lines(&[away("jjjjjj", 1)]).status,
        204,
        "another app's device"
    );
    assert!(!server.root.join("devices.json").exists());
    // All is this app's log here, and no other app's: only one button to delete.
    let page = here.get("/aba/log?lang=en").body;
    assert!(page.contains("On this computer"));
    assert!(page.contains("name=\"what\" value=\"app\""));
    assert!(!page.contains("value=\"all\""), "{page}");
}

// ---- by itself -----------------------------------------------------------------------------------

#[test]
fn a_device_of_the_one_person_starts_by_itself_and_stops_when_a_second_appears() {
    let server = shared();
    let mut phone = Device::gated(&server, "p1", "pantry");
    let answer = phone.get("/aba/log/state");
    assert!(
        answer.all("set-cookie").is_empty(),
        "the GET changes nothing"
    );
    let state = answer.json();
    assert_eq!(state["may"], true);
    assert_eq!(state["on"], false);
    assert_eq!(state["by_itself"], true);
    assert_eq!(state["today"], 0);
    assert_eq!(state["last"], serde_json::Value::Null);

    let on = phone.request(
        "POST",
        "/aba/log/on",
        &[("Accept", "application/json".to_owned())],
        b"by=itself",
    );
    assert_eq!(on.status, 200);
    assert_eq!(on.json()["on"], true);
    assert_eq!(phone.cookies["aba_uilog"], "itself");
    assert!(phone.cookies.contains_key("aba_uilog_id"));
    let first = phone.cookies["aba_uilog_id"].clone();
    assert_eq!(phone.lines(&[away("kkkkkk", 1)]).status, 204);
    let state = phone.state();
    assert_eq!(
        (state["on"].clone(), state["by_itself"].clone()),
        (true.into(), false.into())
    );
    assert_eq!(state["today"], 1);
    assert!(state["last"].as_u64().unwrap() > 1_600_000_000_000);

    // Off: no more by itself.
    assert_eq!(phone.post("/aba/log/off", "").status, 303);
    assert_eq!(phone.cookies["aba_uilog"], "off");
    assert!(!phone.cookies.contains_key("aba_uilog_id"));
    let state = phone.state();
    assert_eq!(
        (state["on"].clone(), state["by_itself"].clone()),
        (false.into(), false.into())
    );
    let again = phone.post("/aba/log/on", "by=itself");
    assert_eq!(again.status, 409);
    assert!(again.all("set-cookie").is_empty());
    assert_eq!(phone.lines(&[away("kkkkkk", 2)]).status, 403);
    // A press makes it on.
    phone.start();
    assert_ne!(
        phone.cookies["aba_uilog_id"], first,
        "the old device is gone"
    );
    // An on stays on.
    assert_eq!(phone.post("/aba/log/on", "by=itself").status, 303);
    assert_eq!(phone.cookies["aba_uilog"], "on");

    // A second device that started by itself, then a second person.
    let mut tablet = Device::gated(&server, "p1", "pantry");
    assert_eq!(tablet.post("/aba/log/on", "by=itself").status, 303);
    assert_eq!(tablet.lines(&[away("llllll", 1)]).status, 204);
    server.log.set_people("pantry", People::Several);
    let before = stored(&server, "pantry");
    let refused = tablet.lines(&[away("llllll", 2), line("llllll", 3, START)]);
    assert_eq!(refused.status, 409);
    assert!(refused.all("set-cookie").is_empty());
    assert_eq!(
        stored(&server, "pantry"),
        before,
        "nothing of that request, all older lines"
    );
    let state = tablet.state();
    assert_eq!(
        (state["on"].clone(), state["by_itself"].clone()),
        (false.into(), false.into())
    );
    assert_eq!(tablet.post("/aba/log/on", "by=itself").status, 409);
    // A press is still taken.
    assert_eq!(phone.lines(&[away("kkkkkk", 3)]).status, 204);
    // Another app with one person still takes itself.
    let mut vault = Device::gated(&server, "p1", "vault");
    vault.cookies = tablet.cookies.clone();
    assert_eq!(vault.lines(&[away("mmmmmm", 1)]).status, 204);
    // Another person gets may: false, whatever the setting.
    for people in [People::One, People::Several] {
        server.log.set_people("pantry", people);
        let answer = Device::gated(&server, "p2", "pantry").get("/aba/log/state");
        assert_eq!(answer.json(), serde_json::json!({"may": false}));
    }
    server.log.set_people("garage", People::One);
}

#[test]
fn at_most_twenty_devices_are_kept() {
    let server = shared();
    let mut devices: Vec<Device> = (0..21)
        .map(|_| {
            let mut device = Device::gated(&server, "p1", "pantry");
            device.start();
            device
        })
        .collect();
    let list: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(server.root.join("devices.json")).unwrap())
            .unwrap();
    assert_eq!(list.as_array().unwrap().len(), 20);
    assert_eq!(
        devices[0].lines(&[away("nnnnnn", 1)]).status,
        403,
        "the oldest is gone"
    );
    assert_eq!(devices[20].lines(&[away("nnnnnn", 1)]).status, 204);
    assert_eq!(devices[1].lines(&[away("oooooo", 1)]).status, 204);
}

#[test]
fn a_restarted_receiver_knows_its_devices() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().to_path_buf();
    let make = move |_: &Path| {
        Receiver::shared(root.clone(), Identity::default())
            .person("p1")
            .app("pantry", Level::Full, People::One)
    };
    let first = serve(&make);
    let mut phone = Device::gated(&first, "p1", "pantry");
    phone.start();
    let second = serve(&make);
    phone.addr = second.addr;
    assert_eq!(phone.lines(&[away("pppppp", 1)]).status, 204);
}

// ---- limits and housekeeping ---------------------------------------------------------------------

#[test]
fn a_day_holds_twenty_thousand_lines() {
    let server = shared();
    let mut phone = Device::gated(&server, "p1", "pantry");
    phone.start();
    let t = now_ms();
    let many = |t: u64, name: &str| -> Vec<String> {
        (0..20_000)
            .map(|i| {
                line_at(
                    t,
                    &format!("{name}{:03}", i / 2_500),
                    i % 2_500 + 1,
                    r#""e":"away","p":"/week","ms":6000"#,
                )
            })
            .collect()
    };
    let lines = many(t, "day");
    let (most, rest) = lines.split_at(19_998);
    for request in most.chunks(400) {
        assert_eq!(phone.lines(request).status, 204);
    }
    // Four lines where two fit: the two are stored, and the page is told to stop.
    let four: Vec<String> = rest
        .iter()
        .cloned()
        .chain([away("over01", 1), away("over01", 2)])
        .collect();
    assert_eq!(phone.lines(&four).status, 429);
    assert_eq!(stored(&server, "pantry").len(), 20_000);
    let last = [line("qqqqqq", 1, r#""e":"away","p":"/week","ms":6000"#)];
    assert_eq!(phone.lines(&last).status, 429);
    assert_eq!(stored(&server, "pantry").len(), 20_000);
    assert_eq!(phone.state()["full"], true);
    assert_eq!(phone.state()["today"], 20_000);
    // A line of a full day that is past would be sent for ever: it is dropped and counted.
    let before = t - 24 * 60 * 60 * 1000;
    for request in many(before, "old").chunks(400) {
        assert_eq!(phone.lines(request).status, 204);
    }
    assert_eq!(stored(&server, "pantry").len(), 40_000);
    let refused = phone.state()["refused"].as_u64().expect("a number");
    let yesterday = [line_at(
        before,
        "rrrrrr",
        1,
        r#""e":"away","p":"/week","ms":6000"#,
    )];
    assert_eq!(phone.lines(&yesterday).status, 204, "not to be sent again");
    assert_eq!(stored(&server, "pantry").len(), 40_000);
    assert_eq!(phone.state()["refused"], refused + 1);
    // Another app is not full.
    let mut vault = Device::gated(&server, "p1", "vault");
    vault.cookies = phone.cookies.clone();
    assert_eq!(vault.lines(&last).status, 204);
}

#[test]
fn a_request_has_a_size() {
    let server = shared();
    let mut phone = Device::gated(&server, "p1", "pantry");
    phone.start();
    let many: Vec<String> = (1..=401).map(|n| away("ssssss", n)).collect();
    assert_eq!(phone.lines(&many).status, 413);
    let big = vec!["x".repeat(65 * 1024)];
    assert_eq!(phone.lines(&big).status, 413);
    assert!(stored(&server, "pantry").is_empty());
}

#[test]
fn a_file_that_cannot_be_written_gives_500() {
    let server = serve_after(
        // A file where the app's folder has to be.
        |root| std::fs::write(root.join("pantry"), "").unwrap(),
        |root| {
            Receiver::shared(root, Identity::default())
                .person("p1")
                .app("pantry", Level::Full, People::One)
        },
    );
    let mut phone = Device::gated(&server, "p1", "pantry");
    phone.start();
    assert_eq!(phone.lines(&[away("tttttt", 1)]).status, 500);
}

#[test]
fn a_day_file_of_ninety_one_days_goes_at_the_first_request() {
    let old = |days: i64| {
        let day = chrono::Local::now().date_naive() - chrono::TimeDelta::days(days);
        format!("{}.jsonl", day.format("%Y-%m-%d"))
    };
    let (gone, stays) = (old(91), old(90));
    let server = serve_after(
        |root| {
            std::fs::create_dir_all(root.join("pantry")).unwrap();
            std::fs::write(root.join("pantry").join(old(91)), "x\n").unwrap();
            std::fs::write(root.join("pantry").join(old(90)), "x\n").unwrap();
        },
        |root| {
            Receiver::shared(root, Identity::default())
                .person("p1")
                .app("pantry", Level::Full, People::One)
        },
    );
    assert!(server.root.join("pantry").join(&gone).exists());
    Device::gated(&server, "p1", "pantry").state();
    assert!(!server.root.join("pantry").join(&gone).exists());
    assert!(server.root.join("pantry").join(&stays).exists());
}

// ---- looking, taking along, deleting -------------------------------------------------------------

#[test]
fn the_export_and_the_reader_give_the_lines() {
    let server = shared();
    let mut phone = Device::gated(&server, "p1", "pantry");
    phone.start();
    let t = now_ms();
    let yesterday = t - 24 * 60 * 60 * 1000;
    let first = line_at(yesterday, "uuuuuu", 1, r#""e":"away","p":"/old","ms":6000"#);
    let second = line_at(t, "uuuuuu", 2, r#""e":"away","p":"/new","ms":6000"#);
    assert_eq!(phone.lines(&[second.clone(), first.clone()]).status, 204);
    let mine = phone.get("/aba/log/mine");
    assert_eq!(mine.status, 200);
    assert_eq!(mine.body, format!("{first}\n{second}\n"));
    assert_eq!(
        mine.all("content-disposition"),
        ["attachment; filename=\"usage-log-pantry.jsonl\""]
    );
    assert_eq!(mine.all("cache-control"), ["no-store"]);

    let mut vault = Device::gated(&server, "p1", "vault");
    vault.cookies = phone.cookies.clone();
    assert_eq!(vault.lines(&[away("vvvvvv", 1)]).status, 204);
    let day = |ms: u64| {
        chrono::DateTime::from_timestamp_millis(ms as i64)
            .unwrap()
            .with_timezone(&chrono::Local)
            .format("%Y-%m-%d")
            .to_string()
    };
    let mut reader = Device::gated(&server, "p1", "overview");
    let all = reader.get("/aba/log/all");
    assert_eq!(all.status, 200);
    let lines: Vec<&str> = all.body.lines().collect();
    assert_eq!(lines.len(), 6, "{}", all.body);
    assert_eq!(
        lines[0],
        format!(r#"{{"app":"pantry","day":"{}"}}"#, day(yesterday))
    );
    assert_eq!(lines[1], first);
    assert_eq!(lines[4], format!(r#"{{"app":"vault","day":"{}"}}"#, day(t)));
    let from = reader.get(&format!("/aba/log/all?from={}", day(t)));
    assert!(
        !from.body.contains("/old") && from.body.contains("/new"),
        "{}",
        from.body
    );
    assert_eq!(reader.get("/aba/log/all?from=yesterday").status, 400);
    // Only under the reader's id.
    assert_eq!(phone.get("/aba/log/all").status, 404);

    // Deleting: this app's, then every app's. The devices stay.
    assert_eq!(phone.post("/aba/log/delete", "what=app").status, 303);
    assert!(stored(&server, "pantry").is_empty());
    assert_eq!(stored(&server, "vault").len(), 1);
    assert_eq!(phone.state()["today"], 0);
    assert_eq!(phone.state()["last"], serde_json::Value::Null);
    assert_eq!(phone.post("/aba/log/delete", "what=all").status, 303);
    assert!(stored(&server, "vault").is_empty());
    assert_eq!(
        phone.lines(&[away("wwwwww", 1)]).status,
        204,
        "the device stays"
    );
    // What was deleted and is sent again stays deleted.
    assert_eq!(phone.lines(&[second]).status, 204);
    assert_eq!(stored(&server, "pantry").len(), 1);
}

#[test]
fn the_page_speaks_the_persons_language_and_has_no_script() {
    let server = shared();
    let mut phone = Device::gated(&server, "p1", "pantry");
    let german = phone.get("/aba/log");
    assert_eq!(german.status, 200);
    assert!(german.body.contains("<html lang=\"de\""), "{}", german.body);
    assert!(german.body.contains("Aufzeichnen starten"));
    assert!(german.body.contains("Auf diesem Gerät"));
    assert!(!german.body.contains("<script"));
    assert_eq!(german.all("cache-control"), ["no-store"]);
    assert!(!german.all("content-security-policy").is_empty());
    phone.start();
    assert_eq!(phone.lines(&[away("xxxxxx", 1)]).status, 204);
    let english = phone
        .request(
            "GET",
            "/aba/log",
            &[("Accept-Language", "en-GB,en;q=0.8".to_owned())],
            b"",
        )
        .body;
    assert!(english.contains("<html lang=\"en\""), "{english}");
    assert!(english.contains("Stop recording"));
    assert!(english.contains("1 line today, last at "), "{english}");
    // The box of lines scrolls: reached by keyboard and named; and a way back to the app.
    assert!(
        english.contains(
            r#"<pre class="log-lines log-line" tabindex="0" role="region" aria-label="My last 50 lines">"#
        ),
        "{english}"
    );
    assert!(
        english.contains(r#"<a class="btn" href="/">Back</a>"#),
        "{english}"
    );
    for (asked, back) in [
        ("/settings", "/settings"),
        ("%2Fweek%3Fday%3D2", "/week?day=2"),
        ("//elsewhere.example", "/"),
        ("https%3A%2F%2Felsewhere.example", "/"),
    ] {
        let page = phone.get(&format!("/aba/log?back={asked}")).body;
        assert!(
            page.contains(&format!(r#"<a class="btn" href="{back}">"#)),
            "{asked}: {page}"
        );
    }
    assert!(
        english.contains("&quot;away&quot;"),
        "the newest lines: {english}"
    );
    assert!(
        english.contains("value=\"all\""),
        "a shared receiver has both buttons"
    );
    assert!(
        phone
            .get("/aba/log?lang=de")
            .body
            .contains("Aufzeichnen beenden")
    );
}
