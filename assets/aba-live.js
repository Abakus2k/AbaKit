// aba-live.js (aba-kit 0.13.0): keeps the parts of a server-rendered page up to date. The elements
// are aba-kit's `LivePage` (`div.live-page[data-made][data-every][data-stale][data-stale-text]`, the
// line about the page's age and a `role=status` region) and its `LivePart`s
// (`div.live-part[data-live=KEY][data-say?]`, the pieces that change).
//
// A chain of timeouts asks for the page's own address (without the hash, `cache: no-cache`, same
// origin) every `data-every` seconds, at least 5, while the page is visible; a page brought back
// asks at once when it is time. A request is stopped after 15 s and when the page goes away. An
// answer that is none (no network, not 2xx, a redirect to another path such as a login, not HTML,
// no `.live-page`) changes nothing and says nothing; the age says it.
//
// A part is put in again when the server's HTML of it differs from what the server sent the last
// time (never from the page as it is: an opened fold is no change); the ids the kit counts by
// itself are left out of that comparison. Only the part's children are replaced, scripts taken out.
// A part is held back, for the next round, while it holds the focus, a selected text, an open
// dialog or popover, a pressed pointer or a field the person has changed. A changed field holds
// nothing back any more once the server's page shows it as the person left it. A `details` with an
// id keeps what the person opened or closed, a `.table-wrap` its sideways scroll and a log
// (`.log-lines`) the place it was scrolled to. When the server
// sends other keys, the page reloads, once: not while the person edits, and not again within a
// minute for the same keys (then the parts both have are exchanged). A part that changed sends a
// bubbling `aba:live` event with its key in `detail`.
//
// The age is `data-made` of the last good answer, against the device's clock put right by that
// answer's `Date` header. Over `data-stale` seconds (at least 120) the line says it, counting the
// minutes, and `.live-page` has the class `stale`. While a round is due or under way the age is not
// judged anew: the answer says it. The status region says a part's `data-say` when it changes, and
// the line once when it begins; it is emptied a few seconds later.
//
// An external file, because the apps' CSP allows no inline script. Served at /aba/aba-live.js by
// aba-kit's theme router; load it with `<script src="/aba/aba-live.js" defer></script>`. Without it
// the page is complete and stands still. It never writes HTML (it moves the fetched page's own
// nodes) and sets no style.
(function () {
  "use strict";

  var LEAST_EVERY = 5;
  var LEAST_STALE = 120;
  var TIMEOUT = 15000;
  var AGE_EVERY = 60000;
  var SAID_FOR = 5000;
  var RELOAD_MEMORY = 60000;
  var STORE = "aba-live:";
  // The ids aba-kit counts by itself (`ui::uid`) and what hangs from one (`chart-3-title`).
  var KIT_ID = /^((?:row-value|tile-name|tile-more|sideview|gauge|readout|pointer|track|chart|tip|f|p|m|s|t)-)([0-9]+)((?:-[a-z]+)*)$/;
  var ID_REFS = ["aria-labelledby", "aria-describedby", "aria-controls", "aria-owns", "for", "list", "headers"];
  var FIELDS = "input, select, textarea";
  // Fields one types or picks into: the focus in one of them is editing.
  var TYPED = "textarea, select, input:not([type=button]):not([type=submit]):not([type=reset]):not([type=checkbox]):not([type=radio]):not([type=image])";

  // The live parts under `root` in page order: their keys, the element of each, and the first key
  // that is there twice (or null).
  function partsOf(root) {
    var found = { keys: [], map: Object.create(null), twice: null };
    var parts = root.querySelectorAll(".live-part[data-live]");
    for (var i = 0; i < parts.length; i++) {
      var key = parts[i].getAttribute("data-live");
      if (key in found.map) {
        if (found.twice === null) found.twice = key;
        continue;
      }
      found.map[key] = parts[i];
      found.keys.push(key);
    }
    return found;
  }

  // Gives every id under `root` that `name` changes its new form, also where it is pointed to.
  function renameIds(root, name) {
    var map = Object.create(null);
    var any = false;
    var ids = root.querySelectorAll("[id]");
    var i, j;
    for (i = 0; i < ids.length; i++) {
      var old = ids[i].getAttribute("id");
      var now = name(old);
      if (now !== old) {
        map[old] = now;
        ids[i].setAttribute("id", now);
        any = true;
      }
    }
    if (!any) return;
    function renamed(id) {
      return id in map ? map[id] : id;
    }
    var all = root.querySelectorAll("*");
    for (i = 0; i < all.length; i++) {
      var attributes = all[i].attributes;
      for (j = 0; j < attributes.length; j++) {
        var attribute = attributes[j];
        var value = attribute.value;
        var next = value;
        if (ID_REFS.indexOf(attribute.name) >= 0) next = value.split(/\s+/).map(renamed).join(" ");
        else if ((attribute.name === "href" || attribute.name === "xlink:href") && value.charAt(0) === "#") next = "#" + renamed(value.slice(1));
        else if (value.indexOf("url(#") >= 0) {
          next = value.replace(/url\(#([^)]*)\)/g, function (whole, id) {
            return "url(#" + renamed(id) + ")";
          });
        }
        if (next !== value) attribute.value = next;
      }
    }
  }

  function start() {
    var page = document.querySelector(".live-page");
    if (!page || !window.fetch || !window.DOMParser || !window.AbortController) return;
    var line = page.querySelector(".live-page-text");
    var region = page.querySelector("[role=status]");
    if (!line || !region) return;
    var here = partsOf(document);
    if (here.twice !== null) {
      console.error('aba-live: two parts of this page have the key "' + here.twice + '"; nothing is refreshed.');
      return;
    }

    var every = Math.max(LEAST_EVERY, parseInt(page.getAttribute("data-every"), 10) || 30) * 1000;
    var staleAfter = Math.max(LEAST_STALE, parseInt(page.getAttribute("data-stale"), 10) || 180);
    var staleText = page.getAttribute("data-stale-text") || "";
    var made = parseFloat(page.getAttribute("data-made"));
    var offset = 0; // the server's clock less this device's, in ms
    var isStale = false;
    var staleSaid = "";
    var queue = []; // what the status region says next
    var hush = null; // empties the status region again

    var inert = document.implementation.createHTMLDocument("");
    var copies = Object.create(null); // what the server sent last, per key
    var said = Object.create(null); // the words last said (or there at the start), per key
    var pressed = Object.create(null); // pointer id to the element it went down on
    var touched = []; // fields the person has changed

    var timer = null;
    var controller = null;
    var running = false;
    var away = false; // the page is on its way out (or in the back-forward cache)
    var reloading = false;

    // What a part is compared by: its HTML, without the open state of the folds that keep their
    // own, and with the kit's counted ids numbered from one.
    function comparable(part) {
      var copy = inert.importNode(part, true);
      var open = copy.querySelectorAll("details[id][open]");
      for (var i = 0; i < open.length; i++) open[i].removeAttribute("open");
      var numbers = Object.create(null);
      var count = 0;
      renameIds(copy, function (id) {
        var match = KIT_ID.exec(id);
        if (!match) return id;
        var base = match[1] + match[2];
        if (!(base in numbers)) numbers[base] = ++count;
        return match[1] + "~" + numbers[base] + match[3];
      });
      return copy.innerHTML;
    }

    here.keys.forEach(function (key) {
      copies[key] = comparable(here.map[key]);
      said[key] = here.map[key].getAttribute("data-say") || "";
    });

    // ---- what the person is doing ------------------------------------------------------------

    function differs(field) {
      if (field.type === "checkbox" || field.type === "radio") return field.checked !== field.defaultChecked;
      if (field.tagName === "SELECT") {
        var chosen = false;
        var i;
        for (i = 0; i < field.options.length; i++) chosen = chosen || field.options[i].defaultSelected;
        // Without a `selected` in the page the first option is the one the server showed.
        if (!chosen && !field.multiple) return field.selectedIndex > 0;
        for (i = 0; i < field.options.length; i++) {
          if (field.options[i].selected !== field.options[i].defaultSelected) return true;
        }
        return false;
      }
      return field.value !== field.defaultValue;
    }

    // The field of `there` (the fetched page or part) that is `field` of `here`: by its id, or as
    // the n-th of its name, type and, for a box or radio, value. The kit's counted ids differ at
    // every rendering and say nothing.
    function twinOf(field, here, there) {
      var id = field.getAttribute("id");
      var name = field.getAttribute("name");
      var ticked = field.type === "checkbox" || field.type === "radio";
      function alike(other) {
        return other.tagName === field.tagName && other.type === field.type && (!ticked || other.value === field.value);
      }
      function among(root, found) {
        return Array.prototype.filter.call(root.querySelectorAll(FIELDS), found);
      }
      if (id && !KIT_ID.test(id)) {
        return among(there, function (other) {
          return other.getAttribute("id") === id && alike(other);
        })[0];
      }
      if (!name) return undefined;
      function named(other) {
        return other.getAttribute("name") === name && alike(other);
      }
      return among(there, named)[among(here, named).indexOf(field)];
    }

    // Whether `twin`, as the server wrote it, stands as `field` stands now.
    function shows(twin, field) {
      if (field.type === "checkbox" || field.type === "radio") return twin.defaultChecked === field.checked;
      if (field.tagName !== "SELECT") return twin.defaultValue === field.value;
      var server = Array.prototype.filter.call(twin.options, function (option) {
        return option.defaultSelected;
      });
      if (!field.multiple) server = server.length ? server.slice(-1) : Array.prototype.slice.call(twin.options, 0, 1);
      var mine = Array.prototype.filter.call(field.options, function (option) {
        return option.selected;
      });
      function values(options) {
        return JSON.stringify(Array.prototype.map.call(options, function (option) {
          return option.value;
        }));
      }
      return values(server) === values(mine);
    }

    // A changed field that the server now shows as the person left it is the server's: it holds
    // neither its part nor a reload back.
    function settle(fetched, next) {
      touched = touched.filter(function (field) {
        if (!document.contains(field)) return false;
        var part = field.closest(".live-part[data-live]");
        var there = part ? next.map[part.getAttribute("data-live")] : fetched;
        if (!there) return true;
        var twin = twinOf(field, part || document, there);
        return !(twin && shows(twin, field));
      });
    }

    function holdsChanged(root) {
      for (var i = 0; i < touched.length; i++) {
        if (root.contains(touched[i]) && differs(touched[i])) return true;
      }
      return false;
    }

    function changedByHand(event) {
      var field = event.target;
      if (!field || !field.matches || !field.matches(FIELDS)) return;
      touched = touched.filter(function (other) {
        return document.contains(other) && other !== field;
      });
      touched.push(field);
    }

    function holdsPopover(root) {
      try {
        return root.querySelector(":popover-open") !== null;
      } catch (error) {
        return false;
      }
    }

    function selectionIn(node) {
      var selection = window.getSelection ? window.getSelection() : null;
      if (!selection || selection.isCollapsed) return false;
      if (!node) return true;
      for (var i = 0; i < selection.rangeCount; i++) {
        if (selection.getRangeAt(i).intersectsNode(node)) return true;
      }
      return false;
    }

    function pressedIn(node) {
      for (var id in pressed) {
        if (!node || node.contains(pressed[id])) return true;
      }
      return false;
    }

    function inUse(part) {
      var focus = document.activeElement;
      if (focus && focus !== document.body && part.contains(focus)) return true;
      return selectionIn(part) || pressedIn(part) || part.querySelector("dialog[open]") !== null || holdsPopover(part) || holdsChanged(part);
    }

    // Whether a reload would take something from the person.
    function busy() {
      var focus = document.activeElement;
      if (focus && focus.matches && (focus.matches(TYPED) || focus.isContentEditable)) return true;
      return selectionIn(null) || pressedIn(null) || document.querySelector("dialog[open]") !== null || holdsPopover(document) || holdsChanged(document);
    }

    // ---- the page's age and what is said -----------------------------------------------------

    function setClock(date) {
      var at = date ? Date.parse(date) : NaN;
      offset = isNaN(at) ? 0 : at - Date.now();
    }

    function checkAge() {
      var age = (Date.now() + offset) / 1000 - made;
      if (age > staleAfter) {
        var text = staleText.split("{n}").join(String(Math.floor(age / 60)));
        if (line.textContent !== text) line.textContent = text;
        if (!isStale) {
          isStale = true;
          page.classList.add("stale");
          staleSaid = text;
          queue.push(text);
        }
      } else if (isStale) {
        isStale = false;
        page.classList.remove("stale");
        line.textContent = "";
        if (region.textContent.indexOf(staleSaid) >= 0) region.textContent = "";
      }
    }

    function speak() {
      if (!queue.length) return;
      var sentence = queue.length === 1 ? queue[0] : queue.map(function (text) {
        return text.replace(/[\s.;]+$/, "");
      }).join("; ");
      queue = [];
      // Heard once, then gone: a reader that reads the page finds the line alone, with the minutes
      // of now.
      window.clearTimeout(hush);
      hush = window.setTimeout(function () {
        region.textContent = "";
      }, SAID_FOR);
      if (region.textContent !== sentence) {
        region.textContent = sentence;
        return;
      }
      // The same words again: an emptied region is heard anew.
      region.textContent = "";
      window.setTimeout(function () {
        region.textContent = sentence;
      }, 100);
    }

    function due() {
      return Date.now() - ended >= every;
    }

    function ageTick() {
      // Hidden, or with a round under way or due: the answer is waited for, and says the age.
      if (document.visibilityState !== "hidden" && !running && !due()) {
        checkAge();
        speak();
      }
      window.setTimeout(ageTick, AGE_EVERY);
    }

    // Back at the front. A round that is due is asked at once, and says the age with its answer.
    function comeBack() {
      if (!running && !due()) {
        checkAge();
        speak();
      }
      schedule();
    }

    // ---- the parts ---------------------------------------------------------------------------

    function replace(part, fresh) {
      var open = Object.create(null);
      var folds = part.querySelectorAll("details[id]");
      var i;
      for (i = 0; i < folds.length; i++) open[folds[i].id] = folds[i].open;
      var scrolled = [];
      var wraps = part.querySelectorAll(".table-wrap");
      for (i = 0; i < wraps.length; i++) scrolled.push(wraps[i].scrollLeft);
      var logged = [];
      var logs = part.querySelectorAll(".log-lines");
      for (i = 0; i < logs.length; i++) logged.push([logs[i].scrollTop, logs[i].scrollHeight]);

      var drop = fresh.querySelectorAll("script");
      for (i = 0; i < drop.length; i++) drop[i].parentNode.removeChild(drop[i]);
      // A new element with `autofocus` must not take the focus.
      var focusing = fresh.querySelectorAll("[autofocus]");
      for (i = 0; i < focusing.length; i++) focusing[i].removeAttribute("autofocus");
      folds = fresh.querySelectorAll("details[id]");
      for (i = 0; i < folds.length; i++) {
        if (folds[i].id in open) folds[i].open = open[folds[i].id];
      }

      while (part.firstChild) part.removeChild(part.firstChild);
      // A counted id that another part of the page holds gets a tail, so no id is there twice.
      renameIds(fresh, function (id) {
        if (!KIT_ID.test(id)) return id;
        var free = id;
        while (document.getElementById(free)) free += "-again";
        return free;
      });
      while (fresh.firstChild) part.appendChild(document.adoptNode(fresh.firstChild));

      wraps = part.querySelectorAll(".table-wrap");
      for (i = 0; i < wraps.length && i < scrolled.length; i++) {
        if (scrolled[i]) wraps[i].scrollLeft = scrolled[i];
      }
      logs = part.querySelectorAll(".log-lines");
      for (i = 0; i < logs.length && i < logged.length; i++) {
        var top = logged[i][0];
        // At 0 it follows the newest line. Above it (a negative place, counted from the end) the
        // lines that are read stay where they are, however many came below them.
        if (top) logs[i].scrollTop = top < 0 ? top - (logs[i].scrollHeight - logged[i][1]) : top;
      }
    }

    // Puts the parts of `next` that changed into the page, and queues what they say.
    function exchange(next) {
      var mine = partsOf(document);
      var changed = [];
      mine.keys.forEach(function (key) {
        var part = mine.map[key];
        var fresh = next.map[key];
        if (!fresh) return;
        var copy = comparable(fresh);
        if (copy !== copies[key]) {
          if (inUse(part)) return;
          replace(part, fresh);
          copies[key] = copy;
          changed.push(part);
        }
        var words = fresh.getAttribute("data-say") || "";
        if (words !== said[key]) {
          said[key] = words;
          if (words) {
            part.setAttribute("data-say", words);
            queue.push(words);
          } else {
            part.removeAttribute("data-say");
          }
        }
      });
      changed.forEach(function (part) {
        part.dispatchEvent(new CustomEvent("aba:live", { bubbles: true, detail: part.getAttribute("data-live") }));
      });
    }

    // Reloads for another set of keys, unless the person is in the middle of something or the page
    // reloaded for the same set within the last minute. True when it reloads.
    function reloadFor(keys) {
      if (busy()) return false;
      var set = keys.slice().sort().join("\n");
      try {
        var store = STORE + window.location.pathname;
        var seen = JSON.parse(window.sessionStorage.getItem(store) || "{}");
        var now = Date.now();
        Object.keys(seen).forEach(function (other) {
          if (!(now - seen[other] < RELOAD_MEMORY)) delete seen[other];
        });
        if (Object.prototype.hasOwnProperty.call(seen, set)) return false;
        seen[set] = now;
        window.sessionStorage.setItem(store, JSON.stringify(seen));
      } catch (error) {
        // Without a memory a reload could go round and round.
        return false;
      }
      reloading = true;
      window.location.reload();
      return true;
    }

    function use(body) {
      if (reloading || away) return;
      var fetched = new DOMParser().parseFromString(body, "text/html");
      var newPage = fetched.querySelector(".live-page");
      if (!newPage) return;
      var next = partsOf(fetched);
      if (next.twice !== null) return;
      var stamp = parseFloat(newPage.getAttribute("data-made"));
      if (!isNaN(stamp)) made = stamp;
      settle(fetched, next);
      var mine = partsOf(document);
      var other = mine.keys.length !== next.keys.length || !mine.keys.every(function (key) {
        return key in next.map;
      });
      if (other && reloadFor(next.keys)) return;
      exchange(next);
    }

    // ---- the rounds --------------------------------------------------------------------------

    var ended = Date.now();

    function schedule() {
      window.clearTimeout(timer);
      if (away || reloading || running || document.visibilityState === "hidden") return;
      var wait = Math.min(every, Math.max(0, ended + every - Date.now()));
      timer = window.setTimeout(round, wait);
    }

    function round() {
      if (running || away || reloading || document.visibilityState === "hidden") return;
      running = true;
      var mine = new AbortController();
      controller = mine;
      var limit = window.setTimeout(function () {
        mine.abort();
      }, TIMEOUT);
      function done() {
        window.clearTimeout(limit);
        controller = null;
        running = false;
        ended = Date.now();
        checkAge();
        speak();
        schedule();
      }
      window
        .fetch(window.location.href.split("#")[0], {
          cache: "no-cache",
          mode: "same-origin",
          credentials: "same-origin",
          headers: { Accept: "text/html" },
          signal: mine.signal
        })
        .then(function (response) {
          setClock(response.headers.get("date"));
          if (!response.ok) throw new Error("status " + response.status);
          if (response.redirected && new URL(response.url).pathname !== window.location.pathname) throw new Error("another page");
          if (!/^\s*(text\/html|application\/xhtml\+xml)\b/i.test(response.headers.get("content-type") || "")) throw new Error("not a page");
          return response.text();
        })
        .then(use)
        .then(done, done);
    }

    document.addEventListener("input", changedByHand, true);
    document.addEventListener("change", changedByHand, true);
    document.addEventListener(
      "pointerdown",
      function (event) {
        pressed[event.pointerId] = event.target;
      },
      true
    );
    function release(event) {
      delete pressed[event.pointerId];
    }
    function releaseAll() {
      pressed = Object.create(null);
    }
    window.addEventListener("pointerup", release, true);
    window.addEventListener("pointercancel", release, true);
    window.addEventListener(
      "pointermove",
      function (event) {
        // A release that was never heard (a menu, a drag out of the window).
        if (event.buttons === 0) delete pressed[event.pointerId];
      },
      true
    );
    window.addEventListener("contextmenu", releaseAll, true);
    window.addEventListener("blur", releaseAll);
    window.addEventListener("dragend", releaseAll, true);

    document.addEventListener("visibilitychange", function () {
      if (document.visibilityState === "hidden") {
        window.clearTimeout(timer);
        releaseAll();
        return;
      }
      comeBack();
    });
    window.addEventListener("pagehide", function () {
      away = true;
      window.clearTimeout(timer);
      if (controller) controller.abort();
    });
    window.addEventListener("pageshow", function (event) {
      if (!event.persisted) return;
      away = false;
      releaseAll();
      comeBack();
    });

    // A page that is old already (a file written long ago) asks at once; the line comes with the
    // answer, for the device's clock alone may be wrong.
    if ((Date.now() + offset) / 1000 - made > staleAfter) ended = 0;
    window.setTimeout(ageTick, AGE_EVERY);
    schedule();
  }

  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", start);
  else start();
})();
