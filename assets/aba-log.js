// aba-log.js (aba-kit 0.13.0): the usage log of a server-rendered page. It records what is pressed and what changes
// on the screen, never a text, and sends the lines to `/aba/log` on the page's own address (docs/ui-log.md). The
// rules are those of `aba_core::uilog` (Recorder, tables, cases); the waiting lines in `localStorage` have the same
// form as a browser app's, so both can send each other's.
//
// aba-kit writes the tag only on a page whose device records, or, behind `theme::log_asks`, on one without a mark:
// `<script src="/aba/aba-log.js" defer data-kit="0.13.0" data-asks></script>` with `data-route` on `<html>`. Without
// them it does nothing but offer `window.abaLog` (the recorder and the tables) to tests. Nothing is done when
// `fetch`, `sessionStorage` or `MutationObserver` is missing. An error in it switches the log off, never the page.
//
// A page change is a page load: session, line number and last route live in `sessionStorage`. It never reads a text,
// value, name, id or address of the page: only classes, roles, types, numbers and `data-ui`, checked. Served at
// /aba/aba-log.js by aba-kit's theme router; no inline code.
(function () {
"use strict";

var ZONES = [["sheet","dialog.sheet"],["viewer","dialog.photos-full"],["menu",".menu-list"],["more",".nav-more-list"],["toast",".toasts"],["dock",".dock,.fab"],["strip",".shell-strip,.strip"],["bar","nav.nav"],["head",".page-head,.sheet-head"]];
var BLOCKS = [["card",".card,.settings-section"],["form","form:not(.btn-form)"],["table","table"],["list",".rows,.tiles,.log-lines,.lamps,.day-groups,.photo-strip,ul:not(.nav-list),ol"],["fold","details:not(.menu):not(.nav-more-menu)"],["tabs","[role=tablist]"]];
var KINDS = [["switch","[role=switch],label.toggle"],["hold",".hold-btn"],["chip",".chip,.chip-input,.chip-remove"],["tab","[role=tab],a.nav-link,summary.nav-link"],["row",".row-main"],["tile",".tile"],["picture",".photos-open,.photo-strip-item a"],["stepper",".stepper button"],["radio",".segmented button,[role=radio],input[type=radio],label.radio-card,label.star"],["check","[role=checkbox],input[type=checkbox],label.check-line"],["select","select"],["slider","input[type=range]"],["file","input[type=file],label.file-btn,label.file-drop-zone"],["date","input[type=date],input[type=time],input[type=datetime-local],input[type=month],input[type=week]"],["number","input[type=number],input[role=spinbutton]"],["button","input[type=submit],input[type=button],input[type=reset]"],["text","input,textarea"],["iconbutton",".icon-btn"],["fold","summary"],["button",".btn,button,[role=button]"],["link","a"]];
var VARIANTS = [["danger-text",".danger-text"],["danger",".danger"],["primary",".primary"],["ghost",".ghost"],["practice",".practice"]];
var LAYS = [["badge",".badge"],["picture","img,.avatar"],["text","p,span,h1,h2,h3,h4,dt,dd,label"],["row",".row,tr"],["card",".card"]];
var SIDE_FROM = 900;

// ---- the rules -------------------------------------------------------------------------------

var BLOCK = /^(card|form|table|list|fold|tabs)(\d+)$/;
function clamp(v, a, b) { return v < a ? a : v > b ? b : v; }
function pct(v) { return clamp(Math.round(v) || 0, 0, 100); }
function ten(v) { return clamp(Math.round(v * 10) || 0, 0, 999) / 10; }
function ms(a, b) { return clamp(Math.round(b - a), 0, 864e5); }
function inc(n) { return n < 999 ? n + 1 : 999; }
function pos(v) { return v > 0 ? Math.min(v, 999) : undefined; }
function side(w) { return [clamp(w[0], 1, 1e4), clamp(w[1], 1, 1e4)]; }
function holds(a, b) { return b === a || b.indexOf(a + "/") === 0; }
function down(n) { return n < 2 ? 1 : n < 6 ? 2 : n < 21 ? 6 : 21; }
function strict(at) {
  var p = at.split("/"), m = BLOCK.exec(p[1] || "");
  if (m) {
    p[1] = m[1] + down(+m[2]);
    var e = /^([a-z]+)(\d+)$/.exec(p[2] || "");
    if (e && (m[1] === "list" || m[1] === "table")) p[2] = e[1] + down(+e[2]);
  }
  return p.join("/");
}
function noEnd(at) { var p = at.split("/"); return p.slice(0, BLOCK.test(p[1] || "") ? 2 : 1).join("/"); }
function topOf(f) {
  return f.view > 0 && isFinite(f.top) && isFinite(f.full) ? clamp(f.top, 0, Math.max(f.full - f.view, 0)) : null;
}

// One session. Facts go in with their time, written lines go into `out`; the state that outlives a page is `s`.
function Recorder(start, session, level, now) {
  var s = {lv: level, s: session, n: 0, start: start, t0: now, "in": start && start["in"], page: start && start.p,
    since: now, pp: 0, pd: 0, presses: 0, active: 0, act: null, anchor: now, last: 0, tok: 6e4, tokAt: now,
    lost: 0, back: null};
  var out, press = null, run = null, slide = null, keys = null, size = null, cause = null, lastPress = null;
  var mutAt = null, hidden = null, ended = false, waits = [], layers = [], tops = [];

  function after(t) { return s.lv !== "nokeys" || t - s.anchor <= 1000; }
  function act(t) {
    if (s.act !== null && t - s.act <= 1e4) s.active += Math.max(t - s.act, 0);
    s.act = t;
  }
  function forLevel(ev) {
    if (s.lv === "full") return ev;
    var nk = s.lv === "nokeys", e = ev.e;
    if (e === "clip" || (nk && (ev.by === "key" || e === "edit" || e === "keys" || (e === "close" && ev.how === "escape") ||
      (e === "size" && ev.k === "keyboard")))) return null;
    if (e === "miss") ev.at = noEnd(ev.at);
    if (ev.at) ev.at = strict(ev.at);
    if (e === "scroll") ev["in"] = strict(ev["in"]);
    if (ev.from) ev.from = strict(ev.from);
    if (e === "change") ev.to = undefined;
    if (e === "edit") ev.ms = undefined;
    if (nk && ev.r === "live") ev.r = "change";
    return ev;
  }
  function put(now, t, ev) {
    if (now > s.tokAt) { s.tok = Math.min(s.tok + (now - s.tokAt) * 2, 6e4); s.tokAt = now; }
    var e = ev.e;
    if (e !== "end" && (s.n >= 3000 || s.tok < 1e3 || (!/^(go|open|close|fault)$/.test(e) &&
      (s.tok < 1e4 || (s.tok < 3e4 && /^(scroll|keys|size|miss)$/.test(e)))))) { s.lost++; return; }
    s.tok = Math.max(s.tok - 1e3, 0);
    s.n++;
    s.last = Math.max(clamp(Math.floor(t), 16e11, 41024448e5), s.last);
    var line = {t: s.last, s: s.s, n: s.n}, k, lost = Math.min(s.lost, 999999);
    for (k in ev) line[k] = ev[k];
    if (lost) { line.lost = lost; s.lost -= lost; }
    out.push(JSON.stringify(line));
  }
  function emit(now, t, ev) {
    ev = forLevel(ev);
    if (!ev) return;
    flush(now);
    put(now, t, ev);
  }
  function begin() {
    var a = s.start;
    if (!a) return;
    s.start = null;
    put(s.t0, s.t0, {e: "start", b: a.b, kit: a.kit, win: side(a.win), "in": a["in"], as: a.as, how: a.how, lv: s.lv,
      ms: a.ms === undefined ? undefined : Math.min(a.ms, 864e5)});
  }
  function flush(now) {
    var p = press;
    if (!p) return;
    press = null;
    var ev = p.ev, many = p.count > 1;
    ev.r = p.result || (p.mutated ? (p.liveBefore ? "live" : "change") : "none");
    ev.lag = p.lag;
    ev.rep = many ? p.count : undefined;
    ev.ms = many ? ms(p.first, p.last) : undefined;
    ev.held = p.held;
    ev.swipe = p.swipe;
    emit(now, p.first, ev);
  }
  function endRun(now) {
    var r = run;
    if (!r) return;
    run = null;
    if (r.moved < 0.1 * r.view) return;
    emit(now, r.first, {e: "scroll", p: r.page, "in": r.at, a: r.a, b: r.b, scr: ten(r.moved / r.view), ms: ms(r.first, r.last),
      v: ten(r.speed), turn: r.turns, stop: r.stops, end: r.end ? 1 : 0, by: r.by});
  }
  function endSlide(now) {
    var x = slide;
    if (!x) return;
    slide = null;
    if (x.kept) emit(now, x.first, {e: "change", p: x.page, at: x.at, k: x.k, u: x.u, to: x.to, of: x.of});
  }
  function elsewhere(at, now) { if (slide && (!slide.kept || !holds(slide.at, at))) endSlide(now); }
  function endKeys(now) {
    var k = keys;
    if (!k) return;
    keys = null;
    emit(now, k.first, {e: "keys", p: k.page, tab: k.tab, arrow: k.arrow, esc: k.esc, cut: k.cut, ms: ms(k.first, k.last)});
  }
  function endSize(now) {
    var z = size;
    if (!z) return;
    size = null;
    emit(now, z.last, {e: "size", win: z.win, k: z.k});
  }
  function waited(now, w) {
    var d = ms(w.since, now);
    if (d >= 300) emit(now, w.since, {e: "wait", p: w.page, at: w.at, k: w.k, ms: d});
  }
  function due() {
    var best = null;
    function c(t, f) { if (best === null || t < best[0]) best = [t, f]; }
    if (press) c(press.last + 1501, flush);
    if (run) c(run.last + 1000, endRun);
    if (slide) c(slide.last + 800, endSlide);
    if (keys) c(keys.last + 2000, endKeys);
    if (size) c(size.last + 500, endSize);
    return best;
  }
  function tick(now, o) {
    out = o || out;
    if (ended) return;
    begin();
    var d;
    while ((d = due()) && d[0] <= now) d[1](d[0]);
  }
  function drain(now) {
    flush(now);
    var list = [];
    if (run) list.push([run.first, endRun]);
    if (slide) list.push([slide.first, endSlide]);
    if (keys) list.push([keys.first, endKeys]);
    if (size) list.push([size.last, endSize]);
    list.sort(function (a, b) { return a[0] - b[0]; });
    list.forEach(function (x) { x[1](now); });
  }
  function changed(now) {
    if (press && !press.off && !press.typed && !press.changed && now - press.first <= 600) {
      press.changed = true;
      var lag = Math.round(now - press.first);
      if (lag >= 201) press.lag = Math.min(lag, 6e4);
    }
  }
  function followed(now, outcome) {
    changed(now);
    if (press && !press.typed && !press.result && now - press.first <= 600) press.result = outcome;
  }
  // Where the box `at` stood; one that was never seen stood at its top.
  function stand(at, top) {
    for (var i = 0; i < tops.length; i++) {
      if (tops[i][0] === at) { var was = tops[i][1]; tops[i][1] = top; return was; }
    }
    if (tops.length === 32) tops.shift();
    tops.push([at, top]);
    return 0;
  }
  function forgetTops(at) { tops = tops.filter(function (x) { return !holds(at, x[0]); }); }

  var on = {
    press: function (now, f) {
      endRun(now);
      endKeys(now);
      elsewhere(f.at, now);
      var key = [s.page, f.at, f.k, f.u, !!f.held, !!f.swipe, !!f.off].join("|");
      if (press && press.key === key && now - press.last <= 1500 && press.count < 999) {
        press.count++;
        press.last = now;
      } else {
        flush(now);
        press = {key: key, first: now, last: now, count: 1, off: !!f.off, typed: s.lv === "nokeys" && /^(text|number|date)$/.test(f.k),
          result: f.off ? "off" : undefined, liveBefore: mutAt !== null && now - mutAt <= 1000, held: f.held ? 1 : undefined,
          swipe: f.swipe ? 1 : undefined,
          ev: {e: "press", p: s.page, at: f.at, k: f.k, v: f.v, i: f.i, u: f.u, x: pct(f.x), y: pct(f.y), deep: ten(f.deep), by: f.by}};
      }
      s.presses = inc(s.presses);
      s.pp = inc(s.pp);
      layers.forEach(function (l) { if (holds(l.at, f.at)) l.did = inc(l.did); });
      lastPress = [f.at, now];
      s.anchor = now;
      act(now);
    },
    miss: function (now, f) {
      endRun(now);
      endKeys(now);
      elsewhere(f.at, now);
      s.anchor = now;
      act(now);
      emit(now, now, {e: "miss", p: s.page, at: f.at, x: pct(f.x), y: pct(f.y), by: f.by});
    },
    mutated: function (now) {
      changed(now);
      if (press && !press.typed && now - press.first <= 600) press.mutated = true;
      mutAt = now;
    },
    busy: function (now) { followed(now, "busy"); },
    went: function (now, f) {
      var step = f.how === "back" || f.how === "forward";
      var how = f.how === "back" && s.back === f.to ? "forward" : f.how;
      s.back = how === "back" ? s.page : null;
      if (step && s["in"] === "touch") s.anchor = now;
      followed(now, "go");
      endRun(now);
      endSlide(now);
      if (after(now)) emit(now, now, {e: "go", p: s.page, to: f.to, how: how, ms: ms(s.since, now), deep: s.pd, did: s.pp});
      s.page = f.to;
      s.since = now;
      s.pp = 0;
      s.pd = 0;
      forgetTops("main");
    },
    opened: function (now, f) {
      followed(now, "open");
      endRun(now);
      var at = f.at;
      var from = f.from || (lastPress && now - lastPress[1] <= 600 && !holds(at, lastPress[0]) ? lastPress[0] : undefined);
      if (after(now)) emit(now, now, {e: "open", p: s.page, at: at, k: f.k, u: f.u, from: from});
      layers = layers.filter(function (l) { return l.at !== at || l.k !== f.k; });
      if (layers.length === 32) layers.shift();
      layers.push({at: at, k: f.k, since: now, did: 0});
      forgetTops(at);
    },
    cause: function (now, f) {
      if (f.cause === "back" && s["in"] === "touch") s.anchor = now;
      cause = [f.cause, now];
    },
    closed: function (now, f) {
      followed(now, "close");
      endRun(now);
      endSlide(now);
      var at = f.at, layer, i;
      for (i = layers.length - 1; i >= 0; i--) {
        if (layers[i].at === at && layers[i].k === f.k) { layer = layers.splice(i, 1)[0]; break; }
      }
      var how = cause && now - cause[1] <= 400 ? cause[0] :
        lastPress && now - lastPress[1] <= 400 && holds(at, lastPress[0]) ? "action" : "code";
      cause = null;
      if (after(now)) emit(now, now, {e: "close", p: s.page, at: at, k: f.k, how: how, ms: layer ? ms(layer.since, now) : 0,
        did: layer ? layer.did : 0});
      forgetTops(at);
    },
    set: function (now, f) {
      followed(now, "change");
      var to = pos(f.to), of = pos(f.of);
      if (f.k === "slider" || f.k === "stepper") {
        if (slide && slide.at === f.at) { slide.last = now; slide.to = to; slide.of = of; return; }
        endSlide(now);
        slide = {first: now, last: now, page: s.page, at: f.at, k: f.k, u: f.u, to: to, of: of, kept: after(now)};
      } else {
        endSlide(now);
        if (after(now)) emit(now, now, {e: "change", p: s.page, at: f.at, k: f.k, u: f.u, to: to, of: of});
      }
    },
    edited: function (now, f) {
      emit(now, now, {e: "edit", p: s.page, at: f.at, k: f.k, u: f.u, ms: f.ms === undefined || f.ms === null ? undefined : ms(0, f.ms)});
    },
    scrolled: function (now, f) {
      var top = topOf(f);
      if (top === null) return;
      var at = f.at, view = f.view, range = Math.max(f.full - view, 0);
      function along(t) { return range > 0 ? pct(t / range * 100) : 0; }
      var before = stand(at, top), d = top - before;
      if (!d) return;
      var by = f.by || (run && run.at === at && now - run.last < 300 ? run.by : undefined);
      if (!by) return;
      if (run && run.at !== at) endRun(now);
      var dn = d > 0, far = Math.abs(d);
      if (run) {
        if (now - run.last >= 500) run.stops = inc(run.stops);
        if (dn !== run.down) run.turns = inc(run.turns);
        run.down = dn;
        run.moved += far;
        run.last = now;
        run.b = along(top);
        run.view = view;
        run.recent = run.recent.filter(function (m) { return now - m[0] < 100; });
        run.recent.push([now, far]);
      } else {
        run = {at: at, page: s.page, by: by, first: now, last: now, a: along(Math.min(before, range)), b: along(top),
          view: view, moved: far, down: dn, turns: 0, stops: 0, speed: 0, recent: [[now, far]], end: false};
      }
      var sum = 0;
      run.recent.forEach(function (m) { sum += m[1]; });
      run.speed = Math.max(run.speed, sum / view / 0.1);
      run.end = run.end || range - top <= 1;
      if (at === "main") s.pd = Math.max(s.pd, along(top));
      act(now);
    },
    waits: function (now, f) {
      if (f.k === "button") followed(now, "busy");
      waits = waits.filter(function (w) { return w.id !== f.id; });
      if (after(now) && waits.length < 32) waits.push({id: f.id, page: s.page, at: f.at, k: f.k, since: now});
    },
    waited: function (now, f) {
      for (var i = 0; i < waits.length; i++) {
        if (waits[i].id === f.id) { waited(now, waits.splice(i, 1)[0]); return; }
      }
    },
    noted: function (now, f) { if (after(now)) emit(now, now, {e: "note", p: s.page, at: f.at, k: f.k}); },
    fault: function (now, f) { if (after(now)) emit(now, now, {e: "fault", p: s.page, k: f.k}); },
    key: function (now, f) {
      keys = keys || {first: now, last: now, page: s.page, tab: 0, arrow: 0, esc: 0, cut: 0};
      keys.last = now;
      var name = f.key === "escape" ? "esc" : f.key === "shortcut" ? "cut" : f.key;
      keys[name] = inc(keys[name]);
    },
    clip: function (now, f) { emit(now, now, {e: "clip", p: s.page, at: f.at, k: f.k}); },
    sized: function (now, f) { size = {last: now, win: side(f.win), k: f.k}; },
    hidden: function (now) {
      drain(now);
      hidden = now;
      s.act = null;
    },
    shown: function (now) {
      if (hidden === null) return;
      var d = ms(hidden, now);
      hidden = null;
      s.act = null;
      if (d >= 5000) emit(now, now, {e: "away", p: s.page, ms: d});
    }
  };

  return {
    s: s,
    feed: function (now, name, f, o) {
      out = o;
      if (ended) return;
      tick(now);
      if (s.lv === "nokeys") {
        if (name === "scrolled" && f.by === "key") {
          var top = topOf(f);
          if (top !== null) stand(f.at, top);
          return;
        }
        if ((f.by === "key" && (name === "press" || name === "miss")) || name === "key" || name === "edited" || name === "clip" ||
          (name === "cause" && f.cause === "escape") || (name === "sized" && f.k === "keyboard")) return;
      }
      on[name](now, f);
    },
    tick: tick,
    nextTick: function () { var d; return ended ? null : s.start ? s.t0 : (d = due()) ? d[0] : null; },
    addLost: function (n) { s.lost += n; },
    // A press that leads to another page: what follows it is `go`.
    followed: followed,
    // A part of the page that refreshed by itself: presses near it are `live`.
    live: function (now) {
      mutAt = now;
      if (press && !press.typed && now - press.first <= 600) press.mutated = press.liveBefore = true;
    },
    leave: function (now, o) {
      out = o;
      if (ended) return;
      tick(now);
      drain(now);
      waits.splice(0).forEach(function (w) { waited(now, w); });
      emit(now, now, {e: "end", p: s.page, ms: ms(s.t0, now), act: ms(0, s.active), press: s.presses});
      ended = true;
    }
  };
}

window.abaLog = {recorder: Recorder, tables: {zones: ZONES, blocks: BLOCKS, kinds: KINDS, variants: VARIANTS, lays: LAYS, side: SIDE_FROM}};

// ---- the page --------------------------------------------------------------------------------

var root = document.documentElement, tag = document.currentScript, route = root.getAttribute("data-route");
if (!route || !tag || !window.fetch || !window.MutationObserver) return;
var local, session;
try { local = window.localStorage; session = window.sessionStorage; } catch (e) { return; }
if (!local || !session) return;

var LOG = "/aba/log", WAITING = "aba-uilog:", DAY = "aba-uilog.day", PRESS = "aba-uilog.press", TAB = "aba-uilog.tab";
var REST = 18e5;
var asks = tag.hasAttribute("data-asks"), kit = tag.getAttribute("data-kit");

function get(k) { try { return local.getItem(k); } catch (e) { return null; } }
function set(k, v) { try { local.setItem(k, v); return true; } catch (e) { return false; } }
function del(k) { try { local.removeItem(k); } catch (e) {} }
function keys() {
  var a = [], i, k;
  for (i = 0; i < local.length; i++) { k = local.key(i); if (k.indexOf(WAITING) === 0) a.push(k); }
  return a;
}
function linesOf(text) { return (text || "").split("\n").filter(function (l) { return l && l.length <= 512; }); }
function mark() { var m = /(?:^|;)\s*aba_uilog=(itself|on|off)\s*(?:;|$)/.exec(document.cookie); return m ? m[1] : null; }
function records() { var m = mark(); return m === "on" || (m === "itself" && get(PRESS) === null); }
function today() {
  var d = new Date();
  return d.getFullYear() + "-" + ("0" + (d.getMonth() + 1)).slice(-2) + "-" + ("0" + d.getDate()).slice(-2);
}
function dayCount() {
  var v = (get(DAY) || "").split(":");
  return v[0] === today() ? +v[1] || 0 : 0;
}

// ---- what waits and how it goes (the same form as aba-ui's outbox) ---------------------------

var own, ended = null, sending = false, sentAt = Date.now(), failures = 0, retryAt = 0, asked403 = false;

function forget() {
  keys().forEach(del);
  del(DAY);
  del(PRESS);
  ended = "end";
}
function newest(a) {
  for (var i = a.length - 1; i >= 0; i--) {
    try { return JSON.parse(a[i]).t || 0; } catch (e) {}
  }
  return 0;
}
function entries() { return keys().map(function (k) { var a = linesOf(get(k)); return {k: k, a: a, t: newest(a)}; }); }
function store(e) {
  if (!e.a.length) { del(e.k); return true; }
  return set(e.k, e.a.join("\n") + "\n");
}
// Over 256 KiB, or a full storage: the oldest lines go, never the one being kept. How many went.
function trim(mine, total) {
  var all = entries().filter(function (e) { return e.k !== own; });
  all.push({k: own, a: mine, t: newest(mine)});
  all.sort(function (a, b) { return a.t - b.t; });
  var free = total > 262144 ? total - 258048 : 4096, lost = 0;
  for (;;) {
    var freed = 0, gone = 0, ok = true;
    all.forEach(function (e) {
      var keep = e.k === own ? 1 : 0;
      while (freed < free && e.a.length > keep) { freed += e.a.shift().length + 1; gone++; }
    });
    lost += gone;
    all.forEach(function (e) { ok = store(e) && ok; });
    if (ok) return lost;
    if (!gone) { del(own); return lost + 1; }
    free = 4096;
  }
}
function push(line) {
  if (ended === "press" || ended === "end" || !records()) return 0;
  var count = dayCount();
  if (count >= 1e4) return 1;
  set(DAY, today() + ":" + (count + 1));
  var mine = (get(own) || "") + line + "\n", total = mine.length;
  keys().forEach(function (k) { if (k !== own) total += (get(k) || "").length; });
  if (total <= 262144 && set(own, mine)) return 0;
  return trim(linesOf(mine), total);
}
// Of the entries other sessions left the oldest, then this page's own.
function batch(now) {
  var e = entries().filter(function (x) { return x.a.length && (x.k === own || x.t + 6e4 < now); })
    .sort(function (a, b) { return (a.k === own) - (b.k === own) || a.t - b.t; })[0];
  if (!e) return null;
  var a = [], bytes = 0, i;
  for (i = 0; i < e.a.length && i < 50; i++) {
    bytes += e.a[i].length + 1;
    if (bytes > 16384) break;
    a.push(e.a[i]);
  }
  return {k: e.k, a: a, rest: e.a.length - a.length};
}
function takes() { return !ended && !sending && records() && dayCount() <= 1e4; }
function free(now) { return now >= retryAt && takes(); }
function send(now) {
  var b = free(now) && batch(now);
  if (!b) return;
  sending = true;
  sentAt = now;
  fetch(LOG, {method: "POST", body: b.a.join("\n") + "\n", headers: {"Content-Type": "text/plain"}, keepalive: true,
    credentials: "same-origin"}).then(function (r) { answered(r.redirected ? 0 : r.status, b); }, function () { answered(500, b); });
}
function answered(status, b) {
  sending = false;
  if (status === 204) {
    failures = 0;
    retryAt = 0;
    var sent = {};
    b.a.forEach(function (l) { sent[l] = 1; });
    store({k: b.k, a: linesOf(get(b.k)).filter(function (l) { return !sent[l]; })});
    if (b.rest || b.k !== own) send(Date.now());
  } else if (status === 403) {
    ended = "unknown";
    if (asks && !asked403) {
      asked403 = true;
      ask().then(function (ok) { if (ok) { ended = null; failures = retryAt = 0; send(Date.now()); } else stop(); });
    }
  } else if (status === 409) {
    forget();
    set(PRESS, "1");
    ended = "press";
    stop();
  } else if (status === 429) {
    set(DAY, today() + ":10001");
  } else if (status === 408 || status >= 500) {
    retryAt = Date.now() + [3e4, 12e4, 3e5][Math.min(failures++, 2)];
  } else {
    ended = "end";
  }
  // The next try, or the retry after a server in trouble: an idle page has nothing else that would set the timer.
  safe(schedule);
}
// The state of the receiver, or null for anything that is not one.
function state(method, path, body) {
  var o = {method: method, credentials: "same-origin", cache: "no-store", headers: {Accept: "application/json"}};
  if (body) { o.body = body; o.headers["Content-Type"] = "application/x-www-form-urlencoded"; }
  return fetch(path, o).then(function (r) { return r.status === 200 && !r.redirected ? r.json() : null; })
    .catch(function () { return null; });
}
// Asks once; switches the device on when the server says the app may by itself.
function ask() {
  return state("GET", LOG + "/state").then(function (got) {
    if (!got || got.may !== true) return false;
    if (got.on) return true;
    if (!got.by_itself) return false;
    return state("POST", LOG + "/on", "by=itself").then(function (after) { return !!after && after.may === true; });
  }).then(function (ok) { if (ok) del(PRESS); return ok; });
}

// ---- places ----------------------------------------------------------------------------------

var ALL_KINDS = KINDS.map(function (k) { return k[1]; }).join(",");
function match(el, table) {
  for (var i = 0; i < table.length; i++) if (el.matches(table[i][1])) return table[i];
  return null;
}
function upTo(el, table, stopAt) {
  for (; el && el !== stopAt && el.nodeType === 1; el = el.parentElement) {
    var found = match(el, table);
    if (found) return [el, found[0], found[1]];
  }
  return null;
}
// The zone of `el`: its element, its word and its selectors.
function zoneOf(el) {
  for (; el && el.nodeType === 1; el = el.parentElement) {
    var found = match(el, ZONES);
    if (found && !(found[0] === "head" && el.closest("dialog.sheet"))) return [el, found[0], found[1]];
  }
  return [document.body, "main", ""];
}
function zoneText(zone) {
  var w = zone[1];
  if (w === "bar" && innerWidth >= SIDE_FROM) return "side";
  if (w === "sheet" || w === "viewer" || w === "menu") {
    return w + (Array.prototype.indexOf.call(document.querySelectorAll(zone[2]), zone[0]) + 1);
  }
  return w;
}
// The number of `el` among the elements of `from` that are of the same word and in the same zone.
function numberOf(el, from, selector, zone, word, table) {
  var all = from.querySelectorAll(selector), n = 0, i;
  for (i = 0; i < all.length; i++) {
    var other = match(all[i], table);
    if (other && other[0] === word && zoneOf(all[i])[0] === zone) {
      n++;
      if (all[i] === el) return Math.min(n, 99);
    }
  }
  return 1;
}
function blockOf(from, zone) {
  var found = upTo(from, BLOCKS, zone[0]);
  if (!found) return null;
  return [found[0], found[1], numberOf(found[0], zone[0], found[2], zone[0], found[1], BLOCKS)];
}
function place(zone, block, end) {
  return zoneText(zone) + (block ? "/" + block[1] + block[2] : "") + (end ? "/" + end : "");
}
// The place of the control `el` of kind `word`. A fold's own `details` is no block of its summary.
function placeOf(el, word) {
  var zone = zoneOf(el), from = el.parentElement;
  if (word === "fold" && el.tagName === "SUMMARY") from = from.parentElement;
  var block = blockOf(from, zone);
  var n = numberOf(el, block ? block[0] : zone[0], ALL_KINDS, zone[0], word, KINDS);
  return place(zone, block, word + n);
}
// A box (a part that scrolls, a note): its zone and the block it is or is in.
function boxPlace(el) {
  var zone = zoneOf(el);
  return place(zone, el === zone[0] ? null : blockOf(el, zone));
}
function uiName(v) {
  var m = /^([a-z0-9-]{1,24})\.([0-9a-f]{4})$/.exec(v || "");
  if (!m) return undefined;
  var x = 7, i;
  for (i = 0; i < m[1].length; i++) x = (x * 31 + m[1].charCodeAt(i)) % 65521;
  return ("000" + x.toString(16)).slice(-4) === m[2] ? m[1] : undefined;
}
// A password field, also one that the page shows as text for a moment: its `autocomplete` still says what it is.
function quiet(el) { return el.closest(".ui-quiet,input[type=password],input[autocomplete$=password]") !== null; }
function typing(el) {
  return el.matches("textarea,select,input:not([type=button]):not([type=submit]):not([type=reset]):not([type=checkbox]):not([type=radio])") ||
    el.isContentEditable === true;
}

// ---- the session -----------------------------------------------------------------------------

var rec, seen, hand = null, build, out = [], timer, dead = false, watcher;
var gone = false; // left for another page: nothing is written until the browser brings this one back

function keep() {
  try { session.setItem(TAB, JSON.stringify({s: rec.s, seen: seen, hand: hand, b: build})); } catch (e) {}
}
function flushOut() {
  var i, lost;
  // Switched off in another tab or app: what waits goes, and this page records no more.
  if (mark() === "off") {
    out.length = 0;
    forget();
    stop();
    return;
  }
  for (i = 0; i < out.length; i++) {
    lost = push(out[i]);
    if (lost) rec.addLost(lost);
  }
  if (out.length) {
    out.length = 0;
    var mine = linesOf(get(own));
    if (mine.length >= 50) send(Date.now());
  }
  keep();
}
function schedule() {
  clearTimeout(timer);
  if (dead) return;
  var t = rec.nextTick(), now = Date.now();
  if (takes() && keys().length) {
    var d = Math.max(sentAt + 3e4, retryAt);
    t = t === null ? d : Math.min(t, d);
  }
  if (t !== null) timer = setTimeout(run, Math.max(t - now, 0) + 1);
}
function run() {
  safe(function () {
    if (gone) return;
    var now = Date.now();
    rec.tick(now, out);
    flushOut();
    if (now - sentAt >= 3e4 && now >= retryAt) { sentAt = now; send(now); }
    schedule();
  });
}
function safe(f) {
  if (dead) return;
  try { f(); } catch (e) { stop(); }
}
function stop() {
  dead = true;
  clearTimeout(timer);
  if (watcher) watcher.disconnect();
}
function newSession() {
  var sid = ("00000" + Math.floor(Math.random() * 2176782336).toString(36)).slice(-6);
  var nav = performance.getEntriesByType("navigation")[0];
  build = undefined;
  hand = null;
  own = WAITING + sid;
  rec = Recorder({p: route, win: [innerWidth, innerHeight], "in": matchMedia("(pointer: coarse)").matches ? "touch" : "mouse",
    as: matchMedia("(display-mode: standalone)").matches ? "app" : "tab", how: nav && nav.type === "reload" ? "reload" : "cold",
    kit: kit, ms: Math.round(performance.now())}, sid, "full", Date.now());
  seen = Date.now();
}
// The tab's session as it was left, or a new one; a tab that rested 30 minutes ends the old one.
function resume(type) {
  var now = Date.now(), saved = null;
  try { saved = JSON.parse(session.getItem(TAB)); } catch (e) {}
  if (saved && saved.s) {
    own = WAITING + saved.s.s;
    rec = Recorder(null, saved.s.s, "full", saved.s.t0);
    var k;
    for (k in saved.s) rec.s[k] = saved.s[k];
    seen = saved.seen;
    hand = saved.hand;
    build = saved.b;
    if (now - seen <= REST) {
      if (rec.s.page !== route) {
        var how = type === "back_forward" ? "back" : hand && now - hand.t < 6e4 ?
          (hand.z === "bar" || hand.z === "side" ? "tab" : hand.z === "more" ? "more" : "link") : "code";
        rec.feed(now, "went", {to: route, how: how}, out);
      }
      hand = null;
      seen = now;
      flushOut();
      return Promise.resolve();
    }
    rec.leave(seen, out);
    flushOut();
  }
  newSession();
  return fetch("/api/version", {credentials: "same-origin"}).then(function (r) { return r.ok ? r.json() : null; })
    .catch(function () { return null; }).then(function (v) {
      var m = /^[0-9a-f]{8}/.exec(v && v.git_sha || "");
      if (m && rec.s.start) rec.s.start.b = build = m[0];
    });
}
// A fact of this page. A tab that rested starts again first.
function fact(name, f) {
  safe(function () {
    if (gone) return;
    var now = Date.now();
    if (now - seen > REST) {
      rec.leave(seen, out);
      flushOut();
      var b = build;
      newSession();
      build = rec.s.start.b = b;
      rec.s.start.ms = undefined; // no page load began this one
    }
    rec.feed(now, name, f, out);
    seen = now;
    flushOut();
    schedule();
  });
}
// The page changed by itself: that is no use of the tab, so it neither ends its rest nor writes. Only a line that
// became due meanwhile is kept.
function stirred() {
  if (gone) return;
  rec.feed(Date.now(), "mutated", {}, out);
  if (!out.length) return;
  flushOut();
  schedule();
}
function notes() {
  var all = document.querySelectorAll(".toast,.notice,.error-box"), i;
  for (i = 0; i < all.length; i++) {
    var el = all[i];
    if (quiet(el)) continue;
    var k = el.matches(".error,.error-box") ? "error" : el.matches(".warn") ? "warning" : "info";
    fact("noted", {at: boxPlace(el), k: k});
  }
}

// ---- what is listened to ---------------------------------------------------------------------

var down_ = null, input = [0, undefined], lastControl = null, lastClick = 0, focused = [null, 0], size = [innerWidth, innerHeight, devicePixelRatio];

function listen(target, type, f, capture) {
  target.addEventListener(type, function (e) { safe(function () { f(e); }); }, {capture: capture !== false, passive: true});
}
function control(el) {
  var found = upTo(el, KINDS);
  if (!found) return null;
  var label = found[0].tagName === "INPUT" && found[0].closest("label");
  var kind = label && match(label, KINDS);
  return kind ? [label, kind[0]] : found;
}
function pressed(e, el, found, by, off) {
  var c = found[0], k = found[1];
  var variant = match(c, VARIANTS), r = c.getBoundingClientRect();
  var x = e.detail === 0 ? r.left + r.width / 2 : e.clientX, y = e.detail === 0 ? r.top + r.height / 2 : e.clientY;
  var sheet = c.closest("dialog.sheet");
  var deep = sheet ? r.top - sheet.getBoundingClientRect().top + sheet.scrollTop : r.top + scrollY;
  var at = placeOf(c, k);
  hand = {z: zoneText(zoneOf(c)), t: Date.now()};
  fact("press", {at: at, k: k, v: variant ? variant[0] : undefined, u: uiName(c.getAttribute("data-ui")), x: x / innerWidth * 100,
    y: y / innerHeight * 100, deep: Math.max(deep, 0) / innerHeight, by: by, off: off});
}
function click(e) {
  var el = e.target;
  if (!e.isTrusted || el.nodeType !== 1 || quiet(el)) return;
  var found = control(el), label = el.closest("label");
  var by = e.detail === 0 ? "key" : down_ && Date.now() - down_[1] < 3000 ? down_[0] : "mouse";
  if (el.tagName === "DIALOG" && el.matches("dialog.sheet,dialog.photos-full")) { fact("cause", {cause: "outside"}); return; }
  if (el.closest(".sheet-head button")) fact("cause", {cause: "button"});
  if (!found) {
    if (label && label.control) return;
    if (!window.getSelection().isCollapsed) return;
    var zone = zoneOf(el), lay = upTo(el, LAYS, zone[0]);
    fact("miss", {at: place(zone, blockOf(el, zone), lay ? lay[1] : "empty"), x: e.clientX / innerWidth * 100,
      y: e.clientY / innerHeight * 100, by: by});
    return;
  }
  var now = Date.now();
  if (found[0] === lastControl && now - lastClick < 50) return;
  lastControl = found[0];
  lastClick = now;
  pressed(e, el, found, by, found[0].matches(":disabled,[aria-disabled=true]"));
}
function pointerUp(e) {
  var el = e.target;
  if (el.nodeType !== 1 || quiet(el)) return;
  var found = control(el);
  // A disabled control gets no click.
  if (found && found[0].matches(":disabled")) pressed(e, el, found, down_ ? down_[0] : "mouse", true);
}
function changedField(e) {
  var el = e.target;
  if (el.nodeType !== 1 || quiet(el)) return;
  var found = control(el);
  // Typing says nothing until the field is left; only a slider tells on its way.
  if (!found || (e.type !== "change" && el.type !== "range")) return;
  var k = found[1], at = placeOf(found[0], k), u = uiName(found[0].getAttribute("data-ui"));
  var type = el.type, to, of;
  if (type === "range") {
    var min = +el.min || 0, max = el.max ? +el.max : 100;
    fact("set", {at: at, k: k, u: u, to: Math.min(10, Math.floor((el.value - min) / (max - min) * 10) + 1), of: 10});
    return;
  }
  if (type === "checkbox" || type === "radio" || el.tagName === "SELECT") {
    if (type === "checkbox") { to = el.checked ? 2 : 1; of = 2; }
    else if (type === "radio") {
      var group = [].filter.call(document.querySelectorAll("input[type=radio]"), function (r) { return r.name === el.name && r.form === el.form; });
      to = group.indexOf(el) + 1;
      of = group.length;
    } else { to = el.selectedIndex + 1; of = el.options.length; }
    fact("set", {at: at, k: k, u: u, to: to, of: of});
  } else {
    var edit = k === "file" || k === "number" || k === "date" ? k : "text";
    fact("edited", {at: at, k: edit, u: u, ms: focused[0] === el ? Date.now() - focused[1] : undefined});
  }
}
function scrolled(e) {
  var el = e.target === document ? document.scrollingElement : e.target;
  if (el.nodeType !== 1 || el.abaWaits || quiet(el)) return;
  // A field scrolls with what is typed into it: its length would show.
  if (el !== document.scrollingElement && (el.matches("textarea,input") || el.isContentEditable === true)) return;
  el.abaWaits = true;
  var by = Date.now() - input[0] < 300 ? input[1] : undefined;
  setTimeout(function () {
    safe(function () {
      el.abaWaits = false;
      var moved = Date.now() - input[0] < 300 ? input[1] : by;
      fact("scrolled", {at: el === document.scrollingElement ? "main" : boxPlace(el), top: el.scrollTop, view: el.clientHeight,
        full: el.scrollHeight, by: moved});
    });
  }, 100);
}
function moved(kind) { return function () { input = [Date.now(), kind]; }; }
function layer(el, open) {
  var at, k, u = uiName(el.getAttribute("data-ui"));
  if (el.tagName === "DIALOG") {
    var zone = zoneOf(el);
    if (zone[0] !== el) return;
    k = zone[1];
    at = zoneText(zone);
  } else if (el.matches(".nav-more-menu")) {
    k = at = "more";
  } else if (el.matches(".menu")) {
    k = "menu";
    var list = el.querySelector(".menu-list");
    at = list ? zoneText(zoneOf(list)) : "menu1";
  } else {
    k = "fold";
    var summary = el.querySelector("summary");
    if (!summary) return;
    at = placeOf(summary, "fold");
  }
  if (open) fact("opened", {at: at, k: k, u: u});
  else fact("closed", {at: at, k: k});
}
function toggled(e) {
  var el = e.target;
  if (el.tagName !== "DETAILS" || quiet(el) || el.abaOpen === el.open) return;
  el.abaOpen = el.open;
  layer(el, el.open);
}
function mutated(records) {
  safe(function () {
    var changed = false, i;
    for (i = 0; i < records.length; i++) {
      var t = records[i].target;
      if (t.nodeType !== 1) t = t.parentElement;
      if (!t || t.closest(".live-part,.live-page,.ui-quiet")) continue;
      changed = true;
      if (records[i].attributeName === "open" && t.tagName === "DIALOG" && !quiet(t)) layer(t, t.open);
    }
    if (changed) stirred();
  });
}
function resized() {
  if (innerWidth === size[0] && innerHeight === size[1] && devicePixelRatio === size[2]) return;
  var k = devicePixelRatio !== size[2] ? "zoom" : (innerWidth > innerHeight) !== (size[0] > size[1]) ? "turn" :
    innerWidth === size[0] && document.activeElement && typing(document.activeElement) ? "keyboard" : "window";
  size = [innerWidth, innerHeight, devicePixelRatio];
  fact("sized", {win: [innerWidth, innerHeight], k: k});
}
function leaving() {
  safe(function () {
    var now = Date.now();
    rec.feed(now, "hidden", {}, out);
    flushOut();
    retryAt = 0;
    send(now);
  });
}
function keyDown(e) {
  var el = e.target;
  if (el.nodeType !== 1 || quiet(el)) return;
  var key = e.key === "Escape" ? "escape" : e.key === "Tab" ? "tab" : /^Arrow/.test(e.key) ? "arrow" : null;
  if (key === "escape") fact("cause", {cause: "escape"});
  // A key in a field moves nothing that is recorded: the page may follow the caret.
  if (typing(el)) return;
  input = [Date.now(), "key"];
  // A held key counts once; Enter and Space press what has the focus.
  if (e.repeat) return;
  if (!key && e.defaultPrevented && !/^(Shift|Enter| )$/.test(e.key)) key = "shortcut";
  if (key) fact("key", {key: key});
}
function record() {
  [].forEach.call(document.querySelectorAll("details"), function (d) { d.abaOpen = d.open; });
  listen(document, "pointerdown", function (e) { down_ = [e.pointerType || "mouse", Date.now()]; input = [Date.now(), e.pointerType === "touch" ? "touch" : "mouse"]; });
  listen(document, "touchstart", moved("touch"));
  listen(document, "touchmove", moved("touch"));
  listen(document, "wheel", moved("mouse"));
  listen(document, "pointerup", pointerUp);
  listen(document, "click", click);
  // After the page's own handlers: a link or a form that goes elsewhere.
  listen(window, "click", function (e) {
    var a = !e.defaultPrevented && e.target.nodeType === 1 && e.target.closest("a[href]");
    if (a && !a.hasAttribute("download") && a.target !== "_blank" && a.getAttribute("href").charAt(0) !== "#") rec.followed(Date.now(), "go");
  }, false);
  listen(window, "submit", function (e) { if (!e.defaultPrevented) rec.followed(Date.now(), "go"); }, false);
  listen(window, "keydown", keyDown, false);
  listen(document, "change", changedField);
  listen(document, "input", changedField);
  listen(document, "focusin", function (e) { focused = [e.target, Date.now()]; });
  listen(document, "scroll", scrolled);
  listen(document, "toggle", toggled);
  listen(document, "copy", function (e) { clipped(e, "copy"); });
  listen(document, "paste", function (e) { clipped(e, "paste"); });
  listen(document, "aba:live", function (e) {
    rec.live(Date.now());
    // The script of the live parts opens the folds of the new content again: that is no `open` of the person's.
    // This runs before the browser's `toggle` for it.
    [].forEach.call(e.target.querySelectorAll("details"), function (d) { d.abaOpen = d.open; });
  });
  listen(window, "resize", resized);
  listen(window, "error", function (e) { fact("fault", {k: e.target && e.target !== window ? "file" : "script"}); });
  listen(window, "unhandledrejection", function () { fact("fault", {k: "script"}); });
  listen(document, "visibilitychange", function () {
    if (document.hidden) leaving();
    else fact("shown", {});
  });
  listen(window, "pagehide", function () { leaving(); gone = true; });
  // Back from the browser's memory, which is back or forward: the session went on without this page.
  listen(window, "pageshow", function (e) {
    if (!e.persisted) return;
    gone = false;
    resume("back_forward").then(schedule);
  });
  listen(window, "online", function () { failures = retryAt = 0; send(Date.now()); });
  watcher = new MutationObserver(mutated);
  watcher.observe(root, {childList: true, subtree: true, attributes: true, characterData: true});
}
function clipped(e, kind) {
  var el = e.target.nodeType === 1 ? e.target : e.target.parentElement;
  if (el && !quiet(el)) fact("clip", {at: boxPlace(el), k: kind});
}
// Records from now on.
function begin() {
  safe(function () {
    var nav = performance.getEntriesByType("navigation")[0];
    var ready = resume(nav && nav.type);
    record();
    ready.then(function () {
      safe(function () {
        rec.tick(Date.now(), out);
        flushOut();
        notes();
        send(Date.now());
        schedule();
      });
    });
  });
}

safe(function () {
  var m = mark();
  if (m === "on" || (m === "itself" && get(PRESS) === null)) begin();
  else if (m === "off") {
    if (get(DAY) !== null) forget();
  } else if (asks && !session.getItem("aba-uilog.asked")) {
    session.setItem("aba-uilog.asked", "1");
    ask().then(function (ok) { if (ok) begin(); });
  }
});
})();
