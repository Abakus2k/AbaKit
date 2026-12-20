// aba-more.js (aba-kit 0.9.0): loads the next page of a server-rendered list into the page. The
// element is aba-kit's `ScrollMore`: `div.scroll-more[data-list]` holding one link to the next
// page (`a.scroll-more-btn[href]`); `data-list` is the id of the element that holds the list's
// items, `data-margin` how many px before the window's end the page is asked for (800 without)
// and `data-loading` the link's text while a page loads. When the element comes within the margin
// of the window, or when the link is pressed, the script fetches the link's page (same origin
// only), appends the children of the element with the list's id to the list here, and takes the
// next link from that page's own element; when the page has none the element goes. It asks once
// per approach and never while a page loads; after a load it looks again, so a page that is
// still too short asks for one more. A request that fails, or a page without the list, is
// followed as the normal link it is (the page goes there). A request in flight is stopped when
// the page goes away. Scripts in the fetched page are left out.
// An external file, because the apps' CSP allows no inline script. Served at /aba/aba-more.js by
// aba-kit's theme router; load it with `<script src="/aba/aba-more.js" defer></script>`. Without
// it the element is a link to the next page. It never writes HTML (it moves the fetched page's
// own nodes) and sets no style.
(function () {
  "use strict";

  var DEFAULT_MARGIN = 800;
  var FOCUSABLE = "a[href], button:not([disabled]), input:not([disabled]):not([type=hidden]), select:not([disabled]), textarea:not([disabled]), [tabindex]";

  // A link the script may follow: http or https, and this page's own origin.
  function sameOrigin(href) {
    try {
      var url = new URL(href, window.location.href);
      return (url.protocol === "http:" || url.protocol === "https:") && url.origin === window.location.origin;
    } catch (error) {
      return false;
    }
  }

  // The first thing in `nodes` (elements) that takes the focus, or null.
  function firstFocusable(nodes) {
    for (var i = 0; i < nodes.length; i++) {
      var node = nodes[i];
      if (node.matches(FOCUSABLE)) return node;
      var inside = node.querySelector(FOCUSABLE);
      if (inside) return inside;
    }
    return null;
  }

  function setup(box) {
    var link = box.querySelector("a.scroll-more-btn");
    var listId = box.getAttribute("data-list");
    if (!link || !listId) return;
    if (typeof fetch !== "function" || typeof DOMParser === "undefined" || typeof AbortController === "undefined") return;
    var margin = parseInt(box.getAttribute("data-margin"), 10);
    if (!(margin >= 0)) margin = DEFAULT_MARGIN;
    var loadingText = box.getAttribute("data-loading") || "";
    var text = link.querySelector("span:last-child");
    var idleText = text ? text.textContent : "";
    var busy = false;
    // The ask for this approach has not been made yet.
    var armed = true;
    var controller = null;
    var observer = null;

    // The link as it looks while a page loads (a spinner, the loading text, busy and disabled for
    // a screen reader, without `disabled`, so a keyboard user who pressed it keeps the focus), or
    // as it was.
    function show(loading) {
      var spinner = link.querySelector(".spinner");
      if (loading) {
        link.setAttribute("aria-busy", "true");
        link.setAttribute("aria-disabled", "true");
        if (!spinner && text) {
          spinner = document.createElement("span");
          spinner.className = "spinner small";
          spinner.setAttribute("aria-hidden", "true");
          link.insertBefore(spinner, text);
        }
        if (text) text.textContent = loadingText;
      } else {
        link.removeAttribute("aria-busy");
        link.removeAttribute("aria-disabled");
        if (spinner) spinner.parentNode.removeChild(spinner);
        if (text) text.textContent = idleText;
      }
    }

    function stop() {
      if (observer) observer.disconnect();
      observer = null;
      if (controller) controller.abort();
      controller = null;
    }

    // Looks again: a new observation reports the element's state at once, even when it did not
    // change since the last one.
    function lookAgain() {
      if (!observer) return;
      observer.unobserve(box);
      observer.observe(box);
    }

    // Moves the children of the fetched list into ours; returns the elements that came.
    function append(from) {
      var list = document.getElementById(listId);
      var added = [];
      if (!list) return added;
      var scripts = from.querySelectorAll("script");
      for (var s = 0; s < scripts.length; s++) scripts[s].parentNode.removeChild(scripts[s]);
      while (from.firstChild) {
        var node = document.adoptNode(from.firstChild);
        list.appendChild(node);
        if (node.nodeType === 1) added.push(node);
      }
      return added;
    }

    function finish(doc, added) {
      var next = null;
      var boxes = doc.querySelectorAll(".scroll-more");
      for (var i = 0; i < boxes.length && !next; i++) {
        if (boxes[i].getAttribute("data-list") === listId) next = boxes[i].querySelector("a.scroll-more-btn[href]");
      }
      var href = next ? next.getAttribute("href") : null;
      controller = null;
      if (href && sameOrigin(href)) {
        link.setAttribute("href", href);
        busy = false;
        show(false);
        // An empty page does not ask again by itself (the person can still press the link).
        armed = added.length > 0;
        lookAgain();
        return;
      }
      // Nothing left: the element goes. Focus on its link moves to the first new control.
      var hadFocus = box.contains(document.activeElement);
      stop();
      var target = hadFocus ? firstFocusable(added) : null;
      if (box.parentNode) box.parentNode.removeChild(box);
      if (target) target.focus();
    }

    function load() {
      if (busy) return;
      var href = link.getAttribute("href");
      if (!href || !sameOrigin(href)) return;
      busy = true;
      armed = false;
      show(true);
      controller = new AbortController();
      fetch(href, { headers: { Accept: "text/html" }, credentials: "same-origin", signal: controller.signal })
        .then(function (response) {
          if (!response.ok) throw new Error("status " + response.status);
          return response.text();
        })
        .then(function (body) {
          var doc = new DOMParser().parseFromString(body, "text/html");
          var from = doc.getElementById(listId);
          if (!from || !document.getElementById(listId)) throw new Error("no list");
          var added = append(from);
          // The rows are in the page now: a failure after that must not load the next page again
          // on top of them. It only ends the loading; the link is still there to press.
          try {
            finish(doc, added);
          } catch (failure) {
            controller = null;
            busy = false;
            show(false);
          }
        })
        .catch(function (error) {
          controller = null;
          if (error && error.name === "AbortError") {
            // The page is going away (or was restored from the back-forward cache): as it was.
            busy = false;
            show(false);
            armed = true;
            return;
          }
          // The link works as a link.
          window.location.assign(href);
        });
    }

    link.addEventListener("click", function (event) {
      if (event.defaultPrevented || event.button !== 0) return;
      if (event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
      if (!sameOrigin(link.getAttribute("href"))) return;
      event.preventDefault();
      armed = false;
      load();
    });

    if ("IntersectionObserver" in window) {
      observer = new IntersectionObserver(
        function (entries) {
          // The last entry is the newest.
          var entry = entries[entries.length - 1];
          if (!entry) return;
          if (entry.isIntersecting) {
            if (armed && !busy) load();
          } else {
            armed = true;
          }
        },
        { rootMargin: margin + "px 0px " + margin + "px 0px" }
      );
      observer.observe(box);
    }

    window.addEventListener("pagehide", function () {
      if (controller) controller.abort();
    });
  }

  function start() {
    var boxes = document.querySelectorAll(".scroll-more[data-list]");
    for (var i = 0; i < boxes.length; i++) setup(boxes[i]);
  }

  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", start);
  else start();
})();
