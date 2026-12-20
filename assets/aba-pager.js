// aba-pager.js (aba-kit 0.9.0): the keys and the swipe of a server-rendered pager. The element is
// aba-kit's `Pager`: `div.sheet-pager` with an `a[rel=prev]` and an `a[rel=next]` (a link missing
// at an end of the list is an `a[aria-disabled]` without `href`). The left and the right arrow key
// follow the previous and the next link, and so does a quick swipe sideways with a finger or a
// pen (at least 60 px, clearly more sideways than up or down, under 600 ms): a swipe to the left
// goes to the next item, a swipe to the right to the previous one; a page that is written right to
// left (`dir=rtl`) turns both round. The keys keep to their own: a text field, a slider, a radio
// group, a tab list, a menu, a scrolling region that moves sideways, an open dialog and any key
// with a modifier are left alone, and so is a swipe that starts in one of those.
// An external file, because the apps' CSP allows no inline script. Served at /aba/aba-pager.js by
// aba-kit's theme router; load it with `<script src="/aba/aba-pager.js" defer></script>`. Without
// it the pager is two links. It only follows a link that is there (a plain page load); it writes
// no HTML and sets no style.
(function () {
  "use strict";

  var MIN_DISTANCE = 60;
  var MAX_MS = 600;
  var RATIO = 1.5;
  // Roles whose own keys or moves use the arrows.
  var OWN_ROLES = /^(slider|spinbutton|textbox|searchbox|combobox|listbox|option|radio|radiogroup|tab|tablist|menu|menubar|menuitem|menuitemradio|menuitemcheckbox|tree|treeitem|grid|gridcell|scrollbar)$/;
  var leaving = false;

  // The href of the neighbour `rel` ("prev" or "next") in the page's first pager, or null at an end.
  function neighbour(rel) {
    var link = document.querySelector('.sheet-pager a[rel="' + rel + '"][href]');
    return link ? link.getAttribute("href") : null;
  }

  function hasPager() {
    return document.querySelector(".sheet-pager a[rel]") !== null;
  }

  function rtl() {
    return window.getComputedStyle(document.documentElement).direction === "rtl";
  }

  // Whether `el` or something around it uses the arrows or the sideways moves itself.
  function usesItsOwn(el) {
    for (var node = el; node && node.nodeType === 1; node = node.parentNode) {
      var tag = node.tagName;
      if (tag === "TEXTAREA" || tag === "SELECT" || tag === "VIDEO" || tag === "AUDIO") return true;
      if (tag === "INPUT" && !/^(button|submit|reset|image|checkbox)$/i.test(node.type)) return true;
      if (node.isContentEditable) return true;
      if (OWN_ROLES.test(node.getAttribute("role") || "")) return true;
      if (node.scrollWidth > node.clientWidth + 1 && /^(auto|scroll)$/.test(window.getComputedStyle(node).overflowX)) {
        return true;
      }
    }
    return false;
  }

  function go(backwards) {
    if (leaving) return;
    // In a right-to-left page the arrow on the left is the way forward.
    var href = neighbour(backwards !== rtl() ? "prev" : "next");
    if (href === null) return;
    leaving = true;
    window.location.assign(href);
  }

  document.addEventListener("keydown", function (event) {
    var backwards = event.key === "ArrowLeft";
    if (!backwards && event.key !== "ArrowRight") return;
    if (event.defaultPrevented || event.isComposing) return;
    if (event.ctrlKey || event.altKey || event.metaKey || event.shiftKey) return;
    if (!hasPager() || document.querySelector("dialog[open]")) return;
    if (usesItsOwn(event.target)) return;
    var href = neighbour(backwards !== rtl() ? "prev" : "next");
    if (href === null) return;
    event.preventDefault();
    go(backwards);
  });

  // Where and when a press that may become a swipe started.
  var from = null;

  document.addEventListener("pointerdown", function (event) {
    from = null;
    if (!event.isPrimary || event.pointerType === "mouse" || !hasPager()) return;
    // A sideways move while pinch-zoomed in is a pan, not a swipe to the next item.
    if (window.visualViewport && window.visualViewport.scale > 1.01) return;
    if (document.querySelector("dialog[open]") || usesItsOwn(event.target)) return;
    from = { x: event.clientX, y: event.clientY, at: event.timeStamp };
  });

  document.addEventListener("pointerup", function (event) {
    var start = from;
    from = null;
    if (!start || !event.isPrimary) return;
    var dx = event.clientX - start.x;
    var dy = event.clientY - start.y;
    var ms = event.timeStamp - start.at;
    if (ms < 0 || ms >= MAX_MS) return;
    if (Math.abs(dx) < MIN_DISTANCE || Math.abs(dx) < RATIO * Math.abs(dy)) return;
    // A finger moving to the left brings the next item.
    go(dx > 0);
  });

  document.addEventListener("pointercancel", function () {
    from = null;
  });

  // A page restored from the back-forward cache can move again.
  window.addEventListener("pageshow", function () {
    leaving = false;
  });
})();
