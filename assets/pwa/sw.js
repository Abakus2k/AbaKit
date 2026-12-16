// The service worker of an app on aba-kit (`aba_kit::pwa`). Plain JavaScript: a browser runs a
// service worker only as JS. It is served at /sw.js (scope /, Cache-Control: no-cache) and
// registered by /aba/pwa.js, never inline.
//
// A site that cannot link the crate copies this file, /aba/pwa.js and /aba/offline.html as they
// are (assets/pwa/ in the kit) and edits the lines between the two `aba:settings` markers of
// each; nothing else. aba-kit's router writes those lines from the app's `Pwa`.
//
// What it does:
// 1. Stores a small shell at install: the offline page, the theme's stylesheet and boot script,
//    the register script, the manifest and the files the app names (`shell`: its icons). A
//    client-side app (`clientShell`) also stores its index.html with every file that names, as a
//    whole; a server-rendered app does not: the shell stays opt-in.
// 2. Navigations go to the network first. After `navTimeoutMs` without an answer, on a network
//    error and on a 502 to 504 the person gets the offline page (a client-side app: its stored
//    shell, marked with <meta name="aba-offline">). A form sent while offline gets the offline
//    page with its "Not saved" line and is never retried.
// 3. Web Push (when `push` or `pushScript` is set): a push message becomes a notification whose
//    words are written here (the message carries only a kind word, never personal data), and a
//    tap on it focuses a window of the app and opens the path the app names.
//
// Never stored or answered from the cache: pages of a server-rendered app, /api/*, any
// non-GET request, and anything the shell list does not name. Every page of such an app stays
// the network's.

'use strict';

// aba:settings:begin (the lines an app edits)
const CONFIG = {"version":"dev","app":"App","shell":[],"clientShell":false,"navTimeoutMs":3500,"open":"/","icon":"/icon-192.png","tag":"aba-push","push":null,"pushScript":null};
// aba:settings:end

const CACHE_PREFIX = 'aba-pwa-';
const CACHE = CACHE_PREFIX + CONFIG.version;
const OFFLINE = '/aba/offline.html';
const BASE = [OFFLINE, '/aba/aba-theme.css', '/aba/aba-boot.js', '/aba/pwa.js', '/manifest.webmanifest'];
const STATIC = new Set(BASE.concat(CONFIG.shell));

// An app's own push handler: a script of its own (same origin) that sets
// `self.abaPush = (message) => ({ title, body, tag, path }) or null`, or adds listeners itself.
// It runs while the worker starts, as a browser requires of every listener.
if (CONFIG.pushScript) {
  try {
    importScripts(CONFIG.pushScript);
  } catch (error) {
    // A missing script leaves the kit's own handler.
  }
}

self.addEventListener('install', (event) => {
  // A worker without its offline page is not installed; the browser tries again next visit. The
  // new worker takes over at once: the page that runs keeps what it loaded.
  event.waitUntil(install().then(() => self.skipWaiting()));
});

self.addEventListener('activate', (event) => {
  // Only this worker's own older caches go; an app's other caches stay.
  event.waitUntil(
    caches
      .keys()
      .then((names) => Promise.all(names
        .filter((name) => name.startsWith(CACHE_PREFIX) && name !== CACHE)
        .map((name) => caches.delete(name))))
      .then(() => self.clients.claim()),
  );
});

self.addEventListener('fetch', (event) => {
  const request = event.request;
  const url = new URL(request.url);
  if (url.origin !== self.location.origin) return;
  if (request.mode === 'navigate') {
    event.respondWith(navigate(event, url));
  } else if (request.method === 'GET' && isShellPath(url.pathname)) {
    event.respondWith(shellFile(request));
  }
});

// A whole, same-origin answer of the server (not a redirect to a sign-in, not a proxy's page).
function usable(response) {
  return response.ok && response.type === 'basic' && !response.redirected;
}

// A client-side route (index.html): no file extension and not the server's own.
function isAppRoute(path) {
  return !/^\/(api|aba)(\/|$)/.test(path) && !path.split('/').pop().includes('.');
}

function isShellPath(path) {
  if (STATIC.has(path)) return true;
  return CONFIG.clientShell && !path.startsWith('/api/') && !isAppRoute(path);
}

async function install() {
  const cache = await caches.open(CACHE);
  await put(cache, OFFLINE, true);
  await Promise.all(BASE.slice(1).concat(CONFIG.shell).map((url) => put(cache, url, false)));
  if (CONFIG.clientShell) await storeClientShell(cache, await fetch('/', { cache: 'no-cache' }));
}

// One shell file; a missing optional one only means it comes from the network.
async function put(cache, url, required) {
  try {
    const response = await fetch(url, { cache: 'no-cache' });
    if (!usable(response)) throw new Error(url + ': ' + response.status);
    await cache.put(url, response);
  } catch (error) {
    if (required) throw error;
  }
}

// The index.html of a client-side app and every file it names, stored as a whole: one that
// cannot be downloaded fails the install, so the previous shell stays.
async function storeClientShell(cache, index) {
  if (!usable(index)) throw new Error('index.html: ' + index.status);
  const html = await index.clone().text();
  const named = new Set();
  for (const found of html.matchAll(/(?:src|href|data-js|data-wasm)="(\/[^"/][^"]*)"/g)) {
    named.add(found[1]);
  }
  await Promise.all([...named].map(async (url) => {
    if (await cache.match(url, { ignoreVary: true })) return;
    const response = await fetch(url, { cache: 'no-cache' });
    if (!usable(response)) throw new Error(url + ': ' + response.status);
    await cache.put(url, response);
  }));
  await cache.put('/', index);
  const keep = new Set(BASE.concat(CONFIG.shell, [...named], ['/']));
  for (const request of await cache.keys()) {
    const url = new URL(request.url);
    if (!keep.has(url.pathname + url.search)) await cache.delete(request);
  }
}

// A stored file of the shell: the copy, else the network. An app that never set a version
// ("dev") gets a worker whose bytes never change, so its install never reruns: there the
// network comes first and the copy only answers when the network cannot.
async function shellFile(request) {
  const cache = await caches.open(CACHE);
  if (CONFIG.version === 'dev') {
    try {
      const fresh = await fetch(request);
      if (usable(fresh)) {
        const url = new URL(request.url);
        await cache.put(url.pathname + url.search, fresh.clone());
        return fresh;
      }
    } catch (error) {
      // Offline: the copy below.
    }
    return (await cache.match(request, { ignoreVary: true })) || fetch(request);
  }
  const stored = await cache.match(request, { ignoreVary: true });
  return stored || fetch(request);
}

async function navigate(event, url) {
  const request = event.request;
  const get = request.method === 'GET';
  try {
    const network = fetch(request);
    // A form that was sent has no timeout: its answer may still come, and "Not saved" is
    // only true when the request failed.
    const response = get ? await within(network, CONFIG.navTimeoutMs) : await network;
    // 502 to 504: the proxy answers, the app does not.
    if (response && !(response.status >= 502 && response.status <= 504)) {
      if (get && CONFIG.clientShell && isAppRoute(url.pathname) && usable(response)) {
        event.waitUntil(refreshIndex(response.clone()).catch(() => {}));
      }
      return response;
    }
  } catch (error) {
    // No connection.
  }
  return offline(get, url);
}

// The answer of `promise`, or null after `ms` (a tailnet address can hang on a mobile network
// instead of failing).
function within(promise, ms) {
  return Promise.race([promise, new Promise((resolve) => setTimeout(resolve, ms, null))]);
}

async function offline(get, url) {
  const cache = await caches.open(CACHE);
  if (get && CONFIG.clientShell && isAppRoute(url.pathname)) {
    const index = await cache.match('/', { ignoreVary: true });
    if (index) return marked(index);
  }
  const page = await cache.match(OFFLINE, { ignoreVary: true });
  if (!page) return Response.error();
  if (get) return page;
  return rewritten(page, (html) => html.replace('data-not-saved hidden', 'data-not-saved'), 200);
}

// The stored index.html, marked so the app knows it opened offline (a <meta>, not a script).
function marked(index) {
  return rewritten(index, (html) => html.replace('<head>', '<head><meta name="aba-offline" content="1">'), 200);
}

async function rewritten(stored, change, status) {
  const html = change(await stored.text());
  const headers = new Headers(stored.headers);
  headers.delete('content-length');
  headers.delete('content-encoding');
  return new Response(html, { status, headers });
}

// A client-side app's new index.html, and the files it names that are not stored yet.
async function refreshIndex(index) {
  const cache = await caches.open(CACHE);
  await storeClientShell(cache, index);
}

// Web Push.
if (CONFIG.push || CONFIG.pushScript) {
  self.addEventListener('push', (event) => {
    let message = {};
    try {
      message = event.data.json() || {};
    } catch (error) {
      // A message without a readable body is the fallback kind.
    }
    // A push must show a notification (userVisibleOnly), so this always does.
    const spec = notificationFor(message);
    event.waitUntil(self.registration.showNotification(String(spec.title || CONFIG.app), {
      body: String(spec.body || ''),
      icon: spec.icon || CONFIG.icon,
      tag: spec.tag || CONFIG.tag,
      data: { path: spec.path || CONFIG.open },
    }));
  });

  self.addEventListener('notificationclick', (event) => {
    event.notification.close();
    const path = (event.notification.data && event.notification.data.path) || CONFIG.open;
    const target = sameOrigin(path);
    event.waitUntil((async () => {
      const open = await self.clients.matchAll({ type: 'window', includeUncontrolled: true });
      for (const client of open) {
        if (new URL(client.url).origin === self.location.origin && 'navigate' in client) {
          let shown;
          try {
            shown = (await client.navigate(target)) || client;
          } catch (error) {
            // A window the worker may not navigate: open a new one below.
            break;
          }
          try {
            await shown.focus();
          } catch (error) {
            // The page is at the path; the browser may refuse to raise it.
          }
          return undefined;
        }
      }
      return self.clients.openWindow(target);
    })());
  });
}

// The words of a message: the app's own handler first, then the table of kinds, then the
// fallback kind, then the app's name.
function notificationFor(message) {
  let spec = null;
  if (typeof self.abaPush === 'function') {
    try {
      spec = self.abaPush(message);
    } catch (error) {
      // Its failure leaves the table.
    }
  }
  const push = CONFIG.push || {};
  const kinds = push.kinds || {};
  const own = (kind) => (typeof kind === 'string' && Object.prototype.hasOwnProperty.call(kinds, kind)) ? kinds[kind] : null;
  return spec || own(message.kind) || own(push.fallback) || { title: CONFIG.app };
}

// A path of this app, absolute; anything else is the app's open path.
function sameOrigin(path) {
  const origin = self.location.origin;
  const url = new URL(String(path), origin);
  return (url.origin === origin ? url : new URL(CONFIG.open, origin)).href;
}
