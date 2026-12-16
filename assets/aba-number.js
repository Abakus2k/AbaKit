// aba-number.js (aba-kit 0.7.0): the arrow keys of the server-rendered number fields. A number
// field that has a step or a range (`Field::number(..).step(..)`, `.min(..)`, `.max(..)`) is an
// `input[role=spinbutton]` with `data-step`, `aria-valuemin` and `aria-valuemax`; ArrowUp and ArrowDown
// change its number by one step (Shift: ten), kept within the range, written in the separator
// the person typed (a comma stays a comma). The same rules as aba-ui's NumberField (Rust:
// `aba_ui::form::step_text`). An external file, because the apps' CSP allows no inline script.
// Served at /aba/aba-number.js by aba-kit's theme router; load it with
// `<script src="/aba/aba-number.js" defer></script>`. Without it the field is the plain text
// field it was. It never writes HTML.
(function () {
  "use strict";

  // The fewest decimals (at most nine) that give x back, up to the rounding noise of 0.1 + 0.2.
  function writtenDecimals(x) {
    if (!isFinite(x)) return 9;
    for (var places = 0; places <= 9; places++) {
      var scale = Math.pow(10, places);
      if (Math.abs(Math.round(x * scale) / scale - x) <= Math.max(Math.abs(x), 1) * 1e-12) return places;
    }
    return 9;
  }

  // The decimals a step has (0.5: one, 0.25: two), at most six.
  function decimalsOf(step) {
    for (var places = 0; places <= 6; places++) {
      var scaled = Math.abs(step) * Math.pow(10, places);
      if (Math.abs(scaled - Math.round(scaled)) < 1e-6) return places;
    }
    return 6;
  }

  // The number a text holds, a comma or a point as the separator: 0 for an empty text or a lone
  // minus, NaN for anything else that is not a number.
  function parse(dotted) {
    if (dotted === "" || dotted === "-") return 0;
    return /^-?(\d+\.?\d*|\.\d+)$/.test(dotted) ? Number(dotted) : NaN;
  }

  function limit(attribute) {
    if (attribute === null || attribute === "") return null;
    var value = Number(attribute.replace(",", "."));
    return isFinite(value) ? value : null;
  }

  // What an arrow key makes of the text, or null when nothing changes (the end of the range, or
  // not a number).
  function stepped(text, up, times, by, min, max, comma) {
    var trimmed = text.trim();
    var dotted = trimmed.replace(",", ".");
    var base = parse(dotted);
    if (isNaN(base)) return null;
    if (trimmed.indexOf(",") >= 0) comma = true;
    else if (trimmed.indexOf(".") >= 0) comma = false;
    var dot = dotted.indexOf(".");
    var typed = dot < 0 ? 0 : dotted.length - dot - 1;
    var places = Math.max(decimalsOf(by), Math.min(typed, 9));
    var lo = min === null ? -Infinity : min;
    var hi = max === null ? Infinity : max;
    if (lo > hi) {
      lo = -Infinity;
      hi = Infinity;
    }
    var delta = by * times * (up ? 1 : -1);
    var scale = Math.pow(10, Math.max(writtenDecimals(base), writtenDecimals(delta)));
    var next = Math.min(hi, Math.max(lo, Math.round((base + delta) * scale) / scale));
    if (Math.abs(next - base) <= 1e-10) return null;
    var written = next.toFixed(places);
    if (written.indexOf(".") >= 0) written = written.replace(/0+$/, "").replace(/\.$/, "");
    if (written === "-0") written = "0";
    return comma ? written.replace(".", ",") : written;
  }

  document.addEventListener("keydown", function (event) {
    var input = event.target;
    var up = event.key === "ArrowUp";
    if (!up && event.key !== "ArrowDown") return;
    if (event.ctrlKey || event.altKey || event.metaKey || event.isComposing) return;
    if (!input || input.tagName !== "INPUT" || input.getAttribute("role") !== "spinbutton") return;
    event.preventDefault();
    if (input.disabled || input.readOnly) return;
    var by = limit(input.getAttribute("data-step"));
    if (by === null || by <= 0) by = 1;
    var german = /^de/i.test(document.documentElement.lang || "");
    var next = stepped(
      input.value,
      up,
      event.shiftKey ? 10 : 1,
      by,
      limit(input.getAttribute("aria-valuemin")),
      limit(input.getAttribute("aria-valuemax")),
      german
    );
    if (next === null) return;
    input.value = next;
    input.dispatchEvent(new Event("input", { bubbles: true }));
    input.dispatchEvent(new Event("change", { bubbles: true }));
  });
})();
