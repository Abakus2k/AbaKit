// aba-chart.js (aba-kit 0.6.0, tips 0.8.0): the read-out of the server-rendered charts
// (docs/charts.md): the tooltip on hover, tap and drag, the crosshair that snaps to the nearest x,
// and the keys. Since 0.8.0 also the tips of the dot pair, the ranked bars and the heat tiles
// (`.has-tips`): a pointer over, a tap on or the focus in a `[data-i]` element shows its template.
// An external file, because the apps' CSP allows no inline script. Served at /aba/aba-chart.js
// by aba-kit's theme router. Without it every chart still works (titles and the Values table).
// It never writes HTML: it clones the chart's own <template> rows.
(function () {
  "use strict";

  // The shown x of each chart: an index into its .chart-hit groups.
  var current = new WeakMap();
  // The chart the pointer is on, with the kind of pointer ("mouse" hides on leaving, a touch stays).
  var active = null;
  var GAP = 12;

  function hitsOf(chart) {
    return Array.prototype.slice.call(chart.querySelectorAll(".chart-hit"));
  }

  function templateFor(chart, hit) {
    var i = hit.getAttribute("data-i");
    var all = chart.querySelectorAll("template[data-i]");
    for (var k = 0; k < all.length; k++) {
      if (all[k].getAttribute("data-i") === i) return all[k];
    }
    return null;
  }

  // The x (client pixels) of the middle of a hit group's band.
  function centre(hit) {
    var band = hit.querySelector(".chart-band") || hit;
    var r = band.getBoundingClientRect();
    return r.left + r.width / 2;
  }

  function nearest(hits, clientX) {
    var best = -1;
    var gap = Infinity;
    for (var k = 0; k < hits.length; k++) {
      var d = Math.abs(centre(hits[k]) - clientX);
      if (d < gap) {
        gap = d;
        best = k;
      }
    }
    return best;
  }

  function hide(chart) {
    var hits = hitsOf(chart);
    for (var k = 0; k < hits.length; k++) hits[k].classList.remove("on");
    var tip = chart.querySelector(".chart-tip");
    if (tip) {
      tip.hidden = true;
      tip.replaceChildren();
    }
    current.delete(chart);
  }

  // The text of the read-out for the screen reader: the heading, then each shown row.
  function spoken(tip) {
    var parts = [];
    var head = tip.querySelector(".chart-tip-head");
    if (head) parts.push(head.textContent.trim());
    var rows = tip.querySelectorAll(".chart-tip-row");
    for (var k = 0; k < rows.length; k++) {
      var name = rows[k].querySelector(".chart-tip-name");
      var value = rows[k].querySelector(".chart-tip-value");
      parts.push(
        ((name ? name.textContent.trim() : "") + " " + (value ? value.textContent.trim() : "")).trim()
      );
    }
    return parts.join(", ");
  }

  // Shows the read-out of hit group k. clientY is null for the keys.
  function show(chart, k, clientY, speak) {
    var hits = hitsOf(chart);
    if (k < 0 || k >= hits.length) return;
    var previous = current.get(chart);
    if (previous !== undefined && hits[previous]) hits[previous].classList.remove("on");
    hits[k].classList.add("on");
    current.set(chart, k);
    var tip = chart.querySelector(".chart-tip");
    var template = templateFor(chart, hits[k]);
    var plot = chart.querySelector(".chart-plot");
    if (!tip || !template || !plot) return;
    tip.replaceChildren(template.content.cloneNode(true));
    // A line the legend switched off takes no part in the read-out.
    var keys = chart.querySelectorAll(".chart-key");
    for (var j = 0; j < keys.length; j++) {
      var toggle = keys[j].querySelector(".chart-toggle");
      if (!toggle || toggle.checked) continue;
      var rows = tip.querySelectorAll(".chart-tip-row");
      for (var r = 0; r < rows.length; r++) {
        if (rows[r].getAttribute("data-s") === keys[j].getAttribute("data-s")) rows[r].remove();
      }
    }
    tip.hidden = false;
    var box = plot.getBoundingClientRect();
    var frame = chart.getBoundingClientRect();
    var tw = tip.offsetWidth;
    var th = tip.offsetHeight;
    var x = centre(hits[k]) - box.left;
    var left = x + GAP;
    if (left + tw > frame.right - box.left) left = x - GAP - tw;
    var lo = frame.left - box.left;
    var hi = frame.right - box.left - tw;
    left = Math.max(lo, Math.min(left, Math.max(lo, hi)));
    var top = 8;
    if (clientY !== null) {
      top = clientY - box.top - th - GAP;
      if (top < 0) top = clientY - box.top + 2 * GAP;
    }
    tip.style.setProperty("--tip-x", Math.round(left) + "px");
    tip.style.setProperty("--tip-y", Math.round(top) + "px");
    if (speak) {
      var live = chart.querySelector(".chart-live");
      if (live) live.textContent = spoken(tip);
    }
  }

  // ---- Tips of the dot pair, the ranked bars and the heat tiles (.has-tips) ------------------
  // The hit elements carry data-i, the tip box (.chart-tip) and the live region are children of
  // the host (the figure, or the heat tiles' wrapper), one <template data-i> per hit holds the
  // tip's rows. The tip is placed in px from the host's padding box through the CSSOM
  // (--tip-x, --tip-y), above the hit element (below where there is no room above) and held
  // inside the viewport with an 8 px margin. The Leptos twin does the same in Rust.

  var MARGIN = 8;
  // The index shown in each host, and the last host with a tip and how it was opened.
  var shown = new WeakMap();
  var tipOpen = null;

  function tipHostOf(target) {
    return target && target.closest ? target.closest(".has-tips") : null;
  }

  function isHit(el) {
    return el.hasAttribute("data-i") && el.tagName !== "TEMPLATE";
  }

  // The hit element at or above `target`, inside `host`.
  function hitAt(host, target) {
    var el = target && target.closest ? target.closest("[data-i]") : null;
    return el && isHit(el) && host.contains(el) ? el : null;
  }

  function hitsOfIndex(host, i) {
    var all = host.querySelectorAll('[data-i="' + i + '"]');
    return Array.prototype.filter.call(all, isHit);
  }

  function templateOf(host, i) {
    var all = host.querySelectorAll("template[data-i]");
    for (var k = 0; k < all.length; k++) {
      if (all[k].getAttribute("data-i") === String(i)) return all[k];
    }
    return null;
  }

  // The indexes that have a tip, in the order they stand.
  function tipOrder(host) {
    var all = host.querySelectorAll("template[data-i]");
    var order = [];
    for (var k = 0; k < all.length; k++) order.push(parseInt(all[k].getAttribute("data-i"), 10));
    return order;
  }

  function childTip(host) {
    for (var k = 0; k < host.children.length; k++) {
      if (host.children[k].classList.contains("chart-tip")) return host.children[k];
    }
    return null;
  }

  // Where the tip goes, in viewport px: `anchor` is the hit element's box, `w` and `h` the tip's,
  // `pointerX` the pointer's x (null for a key: the box's middle). Above the box where there is
  // room, else below it; always inside the viewport with MARGIN.
  function placeTip(anchor, w, h, pointerX, vw, vh) {
    var cx = pointerX === null ? anchor.left + anchor.width / 2 : pointerX;
    var left = Math.max(MARGIN, Math.min(cx - w / 2, Math.max(MARGIN, vw - MARGIN - w)));
    var top = anchor.top - h;
    if (top < MARGIN) {
      var below = anchor.bottom;
      top = below + h <= vh - MARGIN ? below : Math.max(MARGIN, top);
    }
    return { left: left, top: top };
  }

  // The text for the screen reader: the head, then each row (name and value), then the app's extra.
  function tipSpoken(tip) {
    var parts = [spoken(tip)];
    var extra = tip.querySelector(".chart-tip-extra");
    if (extra) parts.push(extra.textContent.replace(/\s+/g, " ").trim());
    return parts.filter(Boolean).join(", ");
  }

  function tipHide(host) {
    var on = host.querySelectorAll("[data-i].on");
    for (var k = 0; k < on.length; k++) on[k].classList.remove("on");
    var tip = childTip(host);
    if (tip) {
      tip.hidden = true;
      tip.replaceChildren();
    }
    var live = host.querySelector(".chart-live");
    if (live) live.textContent = "";
    shown.delete(host);
    if (tipOpen && tipOpen.host === host) tipOpen = null;
  }

  // Shows the tip of index i. `pointerX` is the pointer's x or null (a key or the focus), `kind`
  // is "mouse", "touch" or "key", `speak` writes the live region.
  function tipShow(host, i, pointerX, kind, speak) {
    var hits = hitsOfIndex(host, i);
    var template = templateOf(host, i);
    var tip = childTip(host);
    if (!hits.length || !template || !tip) return;
    if (tipOpen && tipOpen.host !== host) tipHide(tipOpen.host);
    var on = host.querySelectorAll("[data-i].on");
    for (var k = 0; k < on.length; k++) on[k].classList.remove("on");
    for (var j = 0; j < hits.length; j++) hits[j].classList.add("on");
    if (kind === "key" && hits[0].scrollIntoView) hits[0].scrollIntoView({ block: "nearest" });
    tip.replaceChildren(template.content.cloneNode(true));
    tip.hidden = false;
    var frame = host.getBoundingClientRect();
    var at = placeTip(
      hits[0].getBoundingClientRect(),
      tip.offsetWidth,
      tip.offsetHeight,
      pointerX,
      document.documentElement.clientWidth,
      document.documentElement.clientHeight
    );
    tip.style.setProperty("--tip-x", Math.round(at.left - frame.left - host.clientLeft) + "px");
    tip.style.setProperty("--tip-y", Math.round(at.top - frame.top - host.clientTop) + "px");
    shown.set(host, i);
    tipOpen = { host: host, kind: kind };
    if (speak) {
      var live = host.querySelector(".chart-live");
      if (live) live.textContent = tipSpoken(tip);
    }
  }

  function tipPointer(e, host) {
    var kind = e.pointerType === "mouse" ? "mouse" : "touch";
    if (e.type === "pointermove" && kind === "touch" && e.buttons === 0) return;
    // The tip stays while the pointer is on it.
    if (e.target.closest && e.target.closest(".chart-tip") && host.contains(e.target)) return;
    var hit = hitAt(host, e.target);
    if (!hit) {
      if (kind === "mouse" || e.type === "pointerdown") tipHide(host);
      return;
    }
    // A tap on a tile that is a link follows the link.
    if (kind === "touch" && hit.querySelector("a[href]")) return;
    var i = parseInt(hit.getAttribute("data-i"), 10);
    if (shown.get(host) === i && tipOpen && tipOpen.kind === kind) return;
    tipShow(host, i, e.clientX, kind, kind === "touch");
  }

  function tipKey(e, host) {
    if (e.ctrlKey || e.altKey || e.metaKey) return;
    var at = shown.get(host);
    if (e.key === "Escape") {
      if (at !== undefined) {
        e.preventDefault();
        tipHide(host);
      }
      return;
    }
    if (e.target !== host) return;
    var order = tipOrder(host);
    if (!order.length) return;
    var grid = host.classList.contains("heat-wrap");
    var pos = at === undefined ? -1 : order.indexOf(at);
    var last = order.length - 1;
    var forward = e.key === "ArrowDown" || (grid && e.key === "ArrowRight");
    var back = e.key === "ArrowUp" || (grid && e.key === "ArrowLeft");
    var next;
    if (forward) next = pos < 0 ? 0 : Math.min(pos + 1, last);
    else if (back) next = pos < 0 ? last : Math.max(pos - 1, 0);
    else if (e.key === "Home") next = 0;
    else if (e.key === "End") next = last;
    else return;
    e.preventDefault();
    tipShow(host, order[next], null, "key", true);
  }

  // A tile that is a link shows its tip while it has the focus.
  function tipFocusIn(e, host) {
    if (e.target === host) return;
    var hit = hitAt(host, e.target);
    if (hit) tipShow(host, parseInt(hit.getAttribute("data-i"), 10), null, "key", true);
  }

  function tipFocusOut(e, host) {
    if (e.relatedTarget && host.contains(e.relatedTarget)) return;
    if (host.matches && host.matches(":hover")) return;
    tipHide(host);
  }

  function chartOf(target) {
    return target && target.closest ? target.closest("figure.chart") : null;
  }

  function onPointer(e) {
    var host = tipHostOf(e.target);
    if (host) {
      tipPointer(e, host);
      return;
    }
    // A mouse that left every tip host puts its tip away.
    if (tipOpen && tipOpen.kind === "mouse" && e.pointerType === "mouse") tipHide(tipOpen.host);
    var plot = e.target && e.target.closest ? e.target.closest(".chart-plot") : null;
    var chart = chartOf(plot);
    if (!chart || !chart.querySelector(".chart-hit")) {
      if (active && active.kind === "mouse") {
        hide(active.chart);
        active = null;
      }
      return;
    }
    if (e.type === "pointermove" && e.pointerType !== "mouse" && e.buttons === 0) return;
    if (active && active.chart !== chart) hide(active.chart);
    active = { chart: chart, kind: e.pointerType === "mouse" ? "mouse" : "touch" };
    var k = nearest(hitsOf(chart), e.clientX);
    if (k >= 0 && k !== current.get(chart)) show(chart, k, e.clientY, false);
  }

  function onDown(e) {
    // A touch that lands outside the host of the shown tip puts the tip away.
    if (tipOpen && tipOpen.kind === "touch" && !tipOpen.host.contains(e.target)) tipHide(tipOpen.host);
    // A touch that lands outside the shown chart puts its read-out away.
    if (active && active.kind === "touch" && !active.chart.contains(e.target)) {
      hide(active.chart);
      active = null;
    }
    onPointer(e);
  }

  function onKey(e) {
    var host = tipHostOf(e.target);
    if (host) {
      tipKey(e, host);
      return;
    }
    var chart = chartOf(e.target);
    // Only the focused figure itself: a legend checkbox keeps its own keys.
    if (!chart || e.target !== chart || e.ctrlKey || e.altKey || e.metaKey) return;
    var hits = hitsOf(chart);
    if (!hits.length) return;
    var at = current.get(chart);
    var next;
    if (e.key === "ArrowRight") next = at === undefined ? 0 : Math.min(at + 1, hits.length - 1);
    else if (e.key === "ArrowLeft") next = at === undefined ? hits.length - 1 : Math.max(at - 1, 0);
    else if (e.key === "Home") next = 0;
    else if (e.key === "End") next = hits.length - 1;
    else if (e.key === "Escape") {
      if (at !== undefined) {
        e.preventDefault();
        hide(chart);
        var live = chart.querySelector(".chart-live");
        if (live) live.textContent = "";
      }
      return;
    } else return;
    e.preventDefault();
    show(chart, next, null, true);
  }

  function onFocusIn(e) {
    var host = tipHostOf(e.target);
    if (host) tipFocusIn(e, host);
  }

  function onFocusOut(e) {
    var host = tipHostOf(e.target);
    if (host) {
      tipFocusOut(e, host);
      return;
    }
    var chart = chartOf(e.target);
    if (!chart || e.target !== chart) return;
    if (!(active && active.chart === chart)) hide(chart);
  }

  // A drag across a touch screen must move the read-out, not scroll the page sideways.
  function prepare() {
    var plots = document.querySelectorAll("figure.chart .chart-plot");
    for (var k = 0; k < plots.length; k++) plots[k].style.setProperty("touch-action", "pan-y");
  }

  function start() {
    if (!document.querySelector("figure.chart .chart-hit, .has-tips")) return;
    prepare();
    document.addEventListener("pointermove", onPointer);
    document.addEventListener("pointerdown", onDown);
    document.addEventListener("keydown", onKey);
    document.addEventListener("focusin", onFocusIn);
    document.addEventListener("focusout", onFocusOut);
    document.documentElement.addEventListener("pointerleave", function () {
      if (tipOpen && tipOpen.kind === "mouse") tipHide(tipOpen.host);
      if (active && active.kind === "mouse") {
        hide(active.chart);
        active = null;
      }
    });
  }

  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", start);
  else start();
})();
