// aba-chart.js (aba-kit 0.6.0): the read-out of the server-rendered charts (docs/charts.md):
// the tooltip on hover, tap and drag, the crosshair that snaps to the nearest x, and the keys.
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

  function chartOf(target) {
    return target && target.closest ? target.closest("figure.chart") : null;
  }

  function onPointer(e) {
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
    // A touch that lands outside the shown chart puts its read-out away.
    if (active && active.kind === "touch" && !active.chart.contains(e.target)) {
      hide(active.chart);
      active = null;
    }
    onPointer(e);
  }

  function onKey(e) {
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

  function onFocusOut(e) {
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
    if (!document.querySelector("figure.chart .chart-hit")) return;
    prepare();
    document.addEventListener("pointermove", onPointer);
    document.addEventListener("pointerdown", onDown);
    document.addEventListener("keydown", onKey);
    document.addEventListener("focusout", onFocusOut);
    document.documentElement.addEventListener("pointerleave", function () {
      if (active && active.kind === "mouse") {
        hide(active.chart);
        active = null;
      }
    });
  }

  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", start);
  else start();
})();
