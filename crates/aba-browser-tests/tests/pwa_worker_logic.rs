//! The logic of the kit's service worker (`assets/pwa/sw.js`) against fake events. The worker's
//! source, as the test server serves it, runs in the page inside a function whose `self`,
//! `caches`, `fetch` and `importScripts` are stubs, so push, a tap on a notification, the table
//! of kinds, the navigation timeout and a refused connection are driven without a second
//! browser process (DevTools' offline switch does not reach a worker's own fetch).

use aba_browser_tests::{Session, View};
use serde_json::{Value, json};

/// Builds `run(config, options)`: the worker with that config, its listeners and what it did.
const HARNESS: &str = r#"
if (!window.abaWorkerUnderTest) {
  await new Promise((done, failed) => {
    const tag = document.createElement('script');
    tag.src = '/pwa-demo/worker-under-test.js';
    tag.onload = done;
    tag.onerror = failed;
    document.head.append(tag);
  });
}
const basic = (text, status) => {
  const response = new Response(text, { status: status || 200 });
  Object.defineProperty(response, 'type', { value: 'basic' });
  return response;
};
const base = { version: 't1', app: 'Planner', shell: [], clientShell: false, navTimeoutMs: 40,
  open: '/today', icon: '/icon-192.png', tag: 'aba-push', pushScript: null,
  push: { kinds: { checkin: { title: 'Check in', body: 'Time to check in', path: '/checkin', tag: 'checkin' } }, fallback: 'checkin' } };
const run = (changes, options) => {
  options = options || {};
  const config = Object.assign({}, base, changes || {});
  const listeners = {};
  const out = { shown: [], opened: [], store: new Map(), fetched: [] };
  // As the browser's cache: a file asked for with another query is another file.
  const address = (key) => { const url = new URL(key.url); return url.pathname + url.search; };
  const cache = {
    match: async (key) => {
      const hit = out.store.get(typeof key === 'string' ? key : address(key));
      return hit ? hit.clone() : undefined;
    },
    put: async (key, value) => { out.store.set(typeof key === 'string' ? key : address(key), value); },
    keys: async () => [],
    delete: async () => true,
  };
  const fake = {
    location: { origin: 'https://app.test' },
    addEventListener: (type, fn) => { listeners[type] = fn; },
    skipWaiting: async () => {},
    registration: { showNotification: async (title, shown) => { out.shown.push({ title, options: shown }); } },
    clients: {
      matchAll: async () => options.clients || [],
      openWindow: async (url) => { out.opened.push(url); },
      claim: async () => {},
    },
  };
  if (options.abaPush) fake.abaPush = options.abaPush;
  const fakeFetch = async (request) => {
    out.fetched.push(typeof request === 'string' ? request : request.url);
    return (options.network || (() => Promise.reject(new TypeError('refused'))))(request);
  };
  window.abaWorkerUnderTest(
    fake, { open: async () => cache, keys: async () => [], delete: async () => true }, fakeFetch, () => {}, config);
  out.listeners = listeners;
  return out;
};
const push = async (worker, message, raw) => {
  const waits = [];
  worker.listeners.push({
    data: raw === undefined ? { json: () => message } : raw,
    waitUntil: (promise) => waits.push(promise),
  });
  await Promise.all(waits);
  return worker.shown[worker.shown.length - 1];
};
const tap = async (worker, path, clients) => {
  const waits = [];
  let closed = 0;
  worker.listeners.notificationclick({
    notification: { close: () => { closed += 1; }, data: path === undefined ? null : { path } },
    waitUntil: (promise) => waits.push(promise),
  });
  await Promise.all(waits);
  return closed;
};
const client = (calls, behaviour) => ({
  url: 'https://app.test/anything',
  navigate: async (url) => {
    calls.push('navigate ' + url);
    if (behaviour === 'refuse') throw new TypeError('blocked');
    return behaviour === 'null' ? null : { focus: async () => { calls.push('focus moved'); } };
  },
  focus: async () => { calls.push('focus'); },
});
const visit = async (worker, method, mode, url) => {
  let answer = null;
  worker.listeners.fetch({
    request: { url: url || 'https://app.test/today', mode, method },
    respondWith: (promise) => { answer = promise; },
    waitUntil: () => {},
  });
  return answer === null ? null : await answer;
};
const offlinePage = () => new Response('<p data-not-saved hidden>x</p>', { status: 200, headers: { 'content-type': 'text/html' } });
"#;

fn run(s: &Session, body: &str) -> Value {
    s.eval_json(&format!(
        "(async () => {{ {HARNESS} {body} }})()",
        HARNESS = HARNESS,
        body = body
    ))
}

#[test]
fn push_shows_the_words_of_the_kind_and_never_trusts_the_message() {
    let mut s = Session::new();
    s.open_page("/pwa-demo", View::phone());
    let got = run(
        &s,
        r#"
        const w = run({}, {});
        const a = await push(w, { kind: 'checkin', title: 'Evil', body: 'Personal data' });
        const unknown = await push(w, { kind: 'nope' });
        const proto = await push(w, { kind: '__proto__' });
        const unreadable = await push(w, null, null);
        const broken = await push(w, null, { json: () => { throw new SyntaxError('x'); } });
        const noFallback = run({ push: { kinds: {}, fallback: null } }, {});
        const bare = await push(noFallback, { kind: 'checkin' });
        const own = run({}, { abaPush: (m) => ({ title: 'Own', body: m.kind, path: '/own' }) });
        const ownShown = await push(own, { kind: 'x' });
        const throwing = run({}, { abaPush: () => { throw new Error('bad'); } });
        const afterThrow = await push(throwing, { kind: 'checkin' });
        const nothing = run({ push: null, pushScript: null }, {});
        return { a, unknown, proto, unreadable, broken, bare, ownShown, afterThrow,
                 pushListener: typeof w.listeners.push, none: typeof nothing.listeners.push };
        "#,
    );
    let checkin = json!({"title": "Check in", "options": {
        "body": "Time to check in", "icon": "/icon-192.png", "tag": "checkin",
        "data": {"path": "/checkin"}}});
    // The words come from the table, never from the message.
    assert_eq!(got["a"], checkin);
    assert_eq!(got["unknown"], checkin);
    assert_eq!(got["proto"], checkin);
    assert_eq!(got["unreadable"], checkin);
    assert_eq!(got["broken"], checkin);
    assert_eq!(got["afterThrow"], checkin);
    assert_eq!(
        got["bare"],
        json!({"title": "Planner", "options": {"body": "", "icon": "/icon-192.png",
            "tag": "aba-push", "data": {"path": "/today"}}})
    );
    assert_eq!(got["ownShown"]["title"], "Own");
    assert_eq!(got["ownShown"]["options"]["body"], "x");
    assert_eq!(got["ownShown"]["options"]["data"]["path"], "/own");
    assert_eq!(got["pushListener"], "function");
    assert_eq!(got["none"], "undefined");
    s.assert_clean();
}

#[test]
fn a_tap_focuses_navigates_or_opens_and_stays_in_the_app() {
    let mut s = Session::new();
    s.open_page("/pwa-demo", View::phone());
    let got = run(
        &s,
        r#"
        const calls = [];
        const w = run({}, { clients: [client(calls, 'ok')] });
        const closed = await tap(w, '/checkin');
        const afterFocus = calls.slice();

        const refused = [];
        const w2 = run({}, { clients: [client(refused, 'refuse')] });
        await tap(w2, '/checkin');

        const plain = [];
        const w3 = run({}, { clients: [client(plain, 'null')] });
        await tap(w3, '/checkin');

        const none = run({}, { clients: [] });
        await tap(none, '/checkin');

        const foreign = run({}, { clients: [] });
        await tap(foreign, 'https://evil.test/x');
        await tap(foreign, '//evil.test/x');
        await tap(foreign, undefined);

        const other = run({}, { clients: [{ url: 'https://evil.test/', navigate: async () => {} }] });
        await tap(other, '/checkin');
        return { closed, afterFocus, refusedCalls: refused, refusedOpened: w2.opened,
                 plain, noClient: none.opened, foreign: foreign.opened, other: other.opened,
                 opened: w.opened };
        "#,
    );
    assert_eq!(got["closed"], 1);
    assert_eq!(
        got["afterFocus"],
        json!(["navigate https://app.test/checkin", "focus moved"])
    );
    assert_eq!(got["opened"], json!([]));
    // A window the worker may not navigate falls back to a new one.
    assert_eq!(
        got["refusedCalls"],
        json!(["navigate https://app.test/checkin"])
    );
    assert_eq!(got["refusedOpened"], json!(["https://app.test/checkin"]));
    // A navigate that answers nothing focuses the window itself.
    assert_eq!(
        got["plain"],
        json!(["navigate https://app.test/checkin", "focus"])
    );
    assert_eq!(got["noClient"], json!(["https://app.test/checkin"]));
    // A path of another origin, or none, is the app's open path.
    assert_eq!(
        got["foreign"],
        json!([
            "https://app.test/today",
            "https://app.test/today",
            "https://app.test/today"
        ])
    );
    // A window of another origin is never navigated.
    assert_eq!(got["other"], json!(["https://app.test/checkin"]));
    s.assert_clean();
}

#[test]
fn navigations_fall_back_to_the_offline_page_on_every_failure() {
    let mut s = Session::new();
    s.open_page("/pwa-demo", View::phone());
    let got = run(
        &s,
        r#"
        const text = async (response) => response.text();
        const seed = (w) => { w.store.set('/aba/offline.html', offlinePage()); return w; };
        const hidden = (html) => html.includes('data-not-saved hidden');

        // Connection refused.
        const refused = seed(run({}, {}));
        const refusedPage = await text(await visit(refused, 'GET', 'navigate'));
        // A hanging connection: the timeout (40 ms here) ends the wait.
        const hang = seed(run({}, { network: () => new Promise(() => {}) }));
        const started = Date.now();
        const hangPage = await text(await visit(hang, 'GET', 'navigate'));
        const waited = Date.now() - started;
        // 502 and 504 from the proxy; a 500 of the app is the app's own answer.
        const bad = seed(run({}, { network: () => Promise.resolve(new Response('x', { status: 502 })) }));
        const badPage = await text(await visit(bad, 'GET', 'navigate'));
        const gw = seed(run({}, { network: () => Promise.resolve(new Response('x', { status: 504 })) }));
        const gwPage = await text(await visit(gw, 'GET', 'navigate'));
        const app500 = seed(run({}, { network: () => Promise.resolve(new Response('own', { status: 500 })) }));
        const appPage = await text(await visit(app500, 'GET', 'navigate'));
        // A live page is passed through.
        const live = seed(run({}, { network: () => Promise.resolve(basic('live page')) }));
        const livePage = await text(await visit(live, 'GET', 'navigate'));
        // A form with no connection: "Not saved" shown, status 200, never retried.
        const form = seed(run({}, {}));
        const formAnswer = await visit(form, 'POST', 'navigate');
        const formPage = await text(formAnswer.clone());
        const formFetches = form.fetched.length;
        // A form is not given up on a slow answer.
        const slow = seed(run({}, { network: () => new Promise((resolve) => setTimeout(resolve, 120, basic('saved'))) }));
        const slowPage = await text(await visit(slow, 'POST', 'navigate'));
        // No offline page stored: the browser's own error.
        const empty = run({}, {});
        const emptyAnswer = await visit(empty, 'GET', 'navigate');
        // Not the worker's: other origins, /api and any non-navigation request.
        const free = seed(run({}, {}));
        const foreign = await visit(free, 'GET', 'navigate', 'https://other.test/x');
        const api = await visit(free, 'GET', 'same-origin', 'https://app.test/api/x');
        return { refusedPage, hangPage, waited, badPage, gwPage, appPage, livePage,
                 formStatus: formAnswer.status, formPage, formFetches, slowPage,
                 emptyType: emptyAnswer.type, foreign, api,
                 hiddenKept: [hidden(refusedPage), hidden(hangPage), hidden(badPage), hidden(gwPage)],
                 hiddenForm: hidden(formPage) };
        "#,
    );
    for key in ["refusedPage", "hangPage", "badPage", "gwPage"] {
        assert_eq!(got[key], "<p data-not-saved hidden>x</p>", "{key}");
    }
    assert!(got["waited"].as_f64().unwrap() < 2000.0, "{got}");
    assert_eq!(got["appPage"], "own");
    assert_eq!(got["livePage"], "live page");
    assert_eq!(got["formStatus"], 200);
    assert_eq!(got["formPage"], "<p data-not-saved>x</p>");
    assert_eq!(got["formFetches"], 1);
    assert_eq!(got["slowPage"], "saved");
    assert_eq!(got["emptyType"], "error");
    assert_eq!(got["foreign"], Value::Null);
    assert_eq!(got["api"], Value::Null);
    s.assert_clean();
}

#[test]
fn shell_files_follow_the_version_and_a_dev_worker_goes_to_the_network_first() {
    let mut s = Session::new();
    s.open_page("/pwa-demo", View::phone());
    let got = run(
        &s,
        r#"
        const css = 'https://app.test/aba/aba-theme.css';
        const text = async (response) => response.text();
        const old = () => basic('old');
        // A versioned worker answers from the copy and does not ask the network.
        const versioned = run({ version: 'abc123' }, { network: () => Promise.resolve(basic('new')) });
        versioned.store.set('/aba/aba-theme.css', old());
        const fromCopy = await text(await visit(versioned, 'GET', 'no-cors', css));
        const askedVersioned = versioned.fetched.length;
        // A page of a new build links the file with its version: the copy of the previous build
        // has another address, so the network answers.
        const fromNewPage = await text(await visit(versioned, 'GET', 'no-cors', css + '?v=0123456789abcdef'));
        // An unversioned ("dev") worker takes the new file and keeps it for offline.
        const dev = run({ version: 'dev' }, { network: () => Promise.resolve(basic('new')) });
        dev.store.set('/aba/aba-theme.css', old());
        const fromNetwork = await text(await visit(dev, 'GET', 'no-cors', css));
        const kept = await text(dev.store.get('/aba/aba-theme.css'));
        // Offline, it answers with the copy.
        const down = run({ version: 'dev' }, {});
        down.store.set('/aba/aba-theme.css', old());
        const offlineCopy = await text(await visit(down, 'GET', 'no-cors', css));
        // A proxy's 502 is not a stylesheet: the copy again.
        const gate = run({ version: 'dev' }, { network: () => Promise.resolve(new Response('x', { status: 502 })) });
        gate.store.set('/aba/aba-theme.css', old());
        const behindGate = await text(await visit(gate, 'GET', 'no-cors', css));
        return { fromCopy, askedVersioned, fromNewPage, fromNetwork, kept, offlineCopy, behindGate };
        "#,
    );
    assert_eq!(got["fromCopy"], "old");
    assert_eq!(got["askedVersioned"], 0);
    assert_eq!(got["fromNewPage"], "new");
    assert_eq!(got["fromNetwork"], "new");
    assert_eq!(got["kept"], "new");
    assert_eq!(got["offlineCopy"], "old");
    assert_eq!(got["behindGate"], "old");
    s.assert_clean();
}
