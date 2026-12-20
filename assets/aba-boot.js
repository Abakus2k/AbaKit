// aba-boot.js (aba-kit 0.4.0): puts the person's theme on <html> (data-theme, data-palette)
// before the first paint, from the aba_theme cookie that every app shares. An external file,
// because the apps' CSP allows no inline script. Served at /aba/aba-boot.js by aba-kit's theme
// router; a static app copies it next to aba-theme.css. Load it in <head>, before the
// stylesheet, without async or defer:
//
//   <script src="/aba/aba-boot.js" data-palette="ember" data-legacy-key="myapp.theme"></script>
//
// Optional attributes on the script tag: data-palette and data-scheme, the app's default (else
// what <html> already says, else nothing: aba and the system's scheme); data-legacy-key, the
// localStorage key of 0.3's ThemeSwitch, read once when no cookie exists yet and moved into it.
// A part the person never picked is left as the page has it. The same rules in Rust:
// aba_core::theme (docs/themes.md). It also offers window.abaTheme for a page's own script:
// read(), set({ scheme, palette }), apply({ scheme, palette }), domain(host).
//
// A change at run time (set, apply) also rewrites the page's meta[name=theme-color] entries to the
// bar colour of the new look, as the server's pages write them (the accent in light, the page in
// dark; one entry for a picked scheme, a light and a dark one for the system's), so the browser
// bar follows the picker without a reload. A page without such a meta keeps none, and the first
// paint (the cookie read above) leaves the page's own metas as they are.
(function () {
  "use strict";
  var NAME = "aba_theme";
  var MAX_AGE = 31536000;
  var SHARED = "abaserver.net";
  var SCHEMES = ["system", "light", "dark"];
  var PALETTES = ["aba", "ember", "ocean", "plum", "contrast"];
  // The bar colour of each palette: [light (its accent), dark (its page)]. The same values as
  // aba_core::tokens::theme_color; a test of aba-kit holds this table to the token table.
  var BAR = {
    aba: ["#2f6b3a", "#141713"],
    ember: ["#c64816", "#0b0f14"],
    ocean: ["#1d5fa8", "#0d1520"],
    plum: ["#6b3fa0", "#151019"],
    contrast: ["#00419e", "#000000"]
  };
  var root = document.documentElement;
  var tag = document.currentScript;
  var data = (tag && tag.dataset) || {};

  function known(list, word) {
    return list.indexOf(word) >= 0 ? word : undefined;
  }

  // "scheme=dark&palette=ember" -> { scheme: "dark", palette: "ember" }; unknown words are left
  // out (another app may run a newer kit).
  function parse(value) {
    var choice = {};
    String(value || "")
      .replace(/^"|"$/g, "")
      .split("&")
      .forEach(function (part) {
        var at = part.indexOf("=");
        var key = part.slice(0, at);
        var word = part.slice(at + 1);
        if (at > 0 && key === "scheme") choice.scheme = known(SCHEMES, word);
        if (at > 0 && key === "palette") choice.palette = known(PALETTES, word);
      });
    return choice;
  }

  function format(choice) {
    var parts = [];
    if (known(SCHEMES, choice.scheme)) parts.push("scheme=" + choice.scheme);
    if (known(PALETTES, choice.palette)) parts.push("palette=" + choice.palette);
    return parts.join("&");
  }

  // The cookie's choice, or null when there is no cookie.
  function read() {
    var pairs = document.cookie ? document.cookie.split(";") : [];
    for (var i = 0; i < pairs.length; i++) {
      var pair = pairs[i].replace(/^\s+/, "");
      if (pair.indexOf(NAME + "=") === 0) return parse(pair.slice(NAME.length + 1));
    }
    return null;
  }

  // The Domain of the cookie on this host: abaserver.net for every app under it, else none.
  function domain(host) {
    var name = String(host || "").toLowerCase().replace(/\.$/, "");
    return name === SHARED || /^[^.].*\.abaserver\.net$/.test(name) ? SHARED : null;
  }

  // Stores a choice; true when the browser kept it.
  function write(choice) {
    var attrs = "; Path=/; Max-Age=" + MAX_AGE + "; SameSite=Lax";
    if (location.protocol === "https:") attrs += "; Secure";
    var shared = domain(location.hostname);
    if (shared) {
      // A host-only cookie of the same name would shadow the shared one.
      document.cookie = NAME + "=; Path=/; Max-Age=0; SameSite=Lax" + (location.protocol === "https:" ? "; Secure" : "");
      attrs += "; Domain=" + shared;
    }
    document.cookie = NAME + "=" + format(choice) + attrs;
    var back = read();
    return back !== null && format(back) === format(choice);
  }

  // Puts what a look names on <html>: data-theme (removed for "system") and data-palette.
  function paint(look) {
    if (look.scheme === "light" || look.scheme === "dark") root.setAttribute("data-theme", look.scheme);
    else if (look.scheme === "system") root.removeAttribute("data-theme");
    if (known(PALETTES, look.palette)) root.setAttribute("data-palette", look.palette);
  }

  // Rewrites the page's theme-color metas to the look <html> shows now: one without a media query
  // for a picked scheme, a light and a dark one for the system's. Missing ones are added after the
  // last, extra ones are removed; a page that has none keeps none.
  function bar() {
    var metas = Array.prototype.slice.call(document.querySelectorAll('meta[name="theme-color"]'));
    if (!metas.length || !document.head) return;
    var palette = known(PALETTES, root.getAttribute("data-palette")) || "aba";
    var scheme = root.getAttribute("data-theme");
    var want = scheme === "light" ? [[BAR[palette][0], null]]
      : scheme === "dark" ? [[BAR[palette][1], null]]
      : [[BAR[palette][0], "(prefers-color-scheme: light)"], [BAR[palette][1], "(prefers-color-scheme: dark)"]];
    want.forEach(function (entry, i) {
      var meta = metas[i];
      if (!meta) {
        meta = document.createElement("meta");
        meta.setAttribute("name", "theme-color");
        metas[i - 1].insertAdjacentElement("afterend", meta);
        metas[i] = meta;
      }
      meta.setAttribute("content", entry[0]);
      if (entry[1]) meta.setAttribute("media", entry[1]);
      else meta.removeAttribute("media");
    });
    metas.slice(want.length).forEach(function (meta) {
      meta.parentNode.removeChild(meta);
    });
  }

  // A change at run time: the look on <html>, then the bar colour.
  function apply(look) {
    paint(look);
    bar();
  }

  var defaults = {
    scheme: known(SCHEMES, data.scheme) || known(SCHEMES, root.getAttribute("data-theme")),
    palette: known(PALETTES, data.palette) || known(PALETTES, root.getAttribute("data-palette"))
  };

  function look(choice) {
    return {
      scheme: (choice && choice.scheme) || defaults.scheme,
      palette: (choice && choice.palette) || defaults.palette
    };
  }

  function set(changes) {
    var choice = read() || {};
    if (known(SCHEMES, changes.scheme)) choice.scheme = changes.scheme;
    if (known(PALETTES, changes.palette)) choice.palette = changes.palette;
    var kept = write(choice);
    apply(look(choice));
    return kept;
  }

  try {
    var choice = read();
    if (choice === null && data.legacyKey) {
      try {
        var old = known(SCHEMES, window.localStorage.getItem(data.legacyKey));
        if (old) {
          choice = { scheme: old };
          if (write(choice)) window.localStorage.removeItem(data.legacyKey);
        }
      } catch (refused) {
        // Storage refused (a private window, blocked site data): nothing to move.
      }
    }
    paint(look(choice));
  } catch (error) {
    // The page shows its default look; a broken cookie must not stop it.
  }

  window.abaTheme = { read: read, set: set, apply: apply, domain: domain };
})();
