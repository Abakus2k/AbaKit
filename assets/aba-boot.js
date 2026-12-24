// aba-boot.js (aba-kit 0.4.0): puts the person's theme on <html> (data-theme, data-palette)
// before the first paint, from the aba_theme cookie that every app shares, or from this app's own
// cookie (aba_theme_app) when the person overrode the shared theme here. An external file,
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
//   read()                    the choice that counts here (the app's own, else the shared one), or null
//   set({ scheme, palette })  picks: for this app only while it has its own theme, else for every app
//   own()                     whether this app has its own theme
//   setOwn(true | false)      gives it one (it starts as the look shown now) or takes it away
//   apply({ scheme, palette }), domain(host), ownName(host)
// set and setOwn answer true when the browser kept the cookie.
//
// A change at run time (set, setOwn, apply) also rewrites the page's meta[name=theme-color] entries to the
// bar colour of the new look, as the server's pages write them (the accent in light, the page in
// dark; one entry for a picked scheme, a light and a dark one for the system's), so the browser
// bar follows the picker without a reload. A page without such a meta keeps none, and the first
// paint (the cookie read above) leaves the page's own metas as they are.
(function () {
  "use strict";
  var NAME = "aba_theme";
  var OWN = "aba_theme_app";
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

  // The name of this app's own cookie. Cookies do not separate ports, so the port is part of it;
  // 80 and 443 count as none, because a browser leaves them out and a proxy may write them.
  function ownName(host) {
    var found = /^(?:\[[^\]]*\]|[^:\[\]]*):([0-9]+)$/.exec(String(host || "").trim());
    var port = found ? Number(found[1]) : 0;
    return port > 0 && port <= 65535 && port !== 80 && port !== 443 ? OWN + "_" + port : OWN;
  }

  var MINE = ownName(location.host);

  // The choice in the cookie of that name, or null when there is no such cookie.
  function find(name) {
    var pairs = document.cookie ? document.cookie.split(";") : [];
    for (var i = 0; i < pairs.length; i++) {
      var pair = pairs[i].replace(/^\s+/, "");
      if (pair.indexOf(name + "=") === 0) return parse(pair.slice(name.length + 1));
    }
    return null;
  }

  // This app's own theme; null while it follows the shared one (or when nothing in it is readable).
  function mine() {
    var choice = find(MINE);
    return choice && (choice.scheme || choice.palette) ? choice : null;
  }

  // The choice that counts here, or null when there is no cookie.
  function read() {
    return mine() || find(NAME);
  }

  // The Domain of the cookie on this host: abaserver.net for every app under it, else none.
  function domain(host) {
    var name = String(host || "").toLowerCase().replace(/\.$/, "");
    return name === SHARED || /^[^.].*\.abaserver\.net$/.test(name) ? SHARED : null;
  }

  // The attributes of a cookie line that lives for `age` seconds.
  function attributes(age) {
    return "; Path=/; Max-Age=" + age + "; SameSite=Lax" + (location.protocol === "https:" ? "; Secure" : "");
  }

  function kept(name, choice) {
    var back = find(name);
    return back !== null && format(back) === format(choice);
  }

  // Stores a choice for every app; true when the browser kept it.
  function write(choice) {
    var shared = domain(location.hostname);
    // A host-only cookie of the same name would shadow the shared one.
    if (shared) document.cookie = NAME + "=" + attributes(0);
    document.cookie = NAME + "=" + format(choice) + attributes(MAX_AGE) + (shared ? "; Domain=" + shared : "");
    return kept(NAME, choice);
  }

  // Stores this app's own theme, both parts; never with a Domain. True when the browser kept it.
  function writeMine(choice) {
    document.cookie = MINE + "=" + format(choice) + attributes(MAX_AGE);
    return kept(MINE, choice);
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

  // The look <html> shows now, both parts named.
  function shown() {
    return {
      scheme: known(SCHEMES, root.getAttribute("data-theme")) || "system",
      palette: known(PALETTES, root.getAttribute("data-palette")) || "aba"
    };
  }

  function set(changes) {
    var own = mine();
    var choice = own || find(NAME) || {};
    if (known(SCHEMES, changes.scheme)) choice.scheme = changes.scheme;
    if (known(PALETTES, changes.palette)) choice.palette = changes.palette;
    if (own) {
      // An own theme always holds both parts.
      var now = shown();
      choice = { scheme: choice.scheme || now.scheme, palette: choice.palette || now.palette };
    }
    var stored = own ? writeMine(choice) : write(choice);
    apply(look(choice));
    return stored;
  }

  function setOwn(on) {
    if (on) return mine() !== null || writeMine(shown());
    document.cookie = MINE + "=" + attributes(0);
    var back = look(find(NAME));
    apply({ scheme: back.scheme || "system", palette: back.palette || "aba" });
    return mine() === null;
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

  window.abaTheme = {
    read: read,
    set: set,
    own: function () {
      return mine() !== null;
    },
    setOwn: setOwn,
    apply: apply,
    domain: domain,
    ownName: ownName
  };
})();
