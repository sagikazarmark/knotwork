//! Accessibility plumbing that needs the DOM: the shell-level live
//! regions ([`Announcer`]) and one small script ([`A11Y_JS`]) for focus
//! management Dioxus has no API for — modal focus trap and return, F6 region
//! cycling and the toolbar's roving tabindex (WAI-ARIA APG).

use dioxus::prelude::*;

use super::ctl::{now_ms, use_ctl};
use super::lifecycle::{DocCtl, sleep_ms};
use crate::core::announce::Coalescer;

/// Expand the same modifier in keycaps, tooltips and translated instructions.
pub(super) fn shortcut_label(text: &str) -> String {
    #[cfg(target_arch = "wasm32")]
    static APPLE: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| {
        web_sys::window()
            .and_then(|w| w.navigator().platform().ok())
            .is_some_and(|p| p.starts_with("Mac") || matches!(p.as_str(), "iPhone" | "iPad" | "iPod"))
    });
    #[cfg(target_arch = "wasm32")]
    let apple = *APPLE;
    #[cfg(not(target_arch = "wasm32"))]
    let apple = cfg!(target_vendor = "apple");
    text.replace("Mod+", if apple { "⌘+" } else { "Ctrl+" })
}

/// Installed once at start-up (idempotent).
///
/// * **Dialogs**: the last `[role=dialog][aria-modal=true]` in the DOM traps
///   Tab / Shift+Tab; when one appears, focus moves into it (its
///   `[autofocus]` element, else the first focusable) and the opener is
///   remembered; when it disappears focus returns to the opener — the modal
///   routes share the Editor's layout, so it is normally still there; when
///   a route change did replace it (a dialog opened from a full page), to
///   the element with the same `id`, `href` or label — and finally to the
///   canvas.
/// * **F6 / Shift+F6** cycle the `[data-f6]` regions in document order
///   (header → tools → canvas → inspector → status).
/// * **Toolbar**: one orientation-aware tab stop; arrows/Home/End move
///   between controls. Native fields and composition keep their keys.
/// * **Studio disclosures**: native details owns visibility. Command menus
///   use `data-studio-menu=true`; option forms use `data-testid=popover`.
/// * **Inspector**: explicit `data-inspector-open` clicks focus their target
///   after render; unconsumed Escape activates `data-inspector-close`, whose
///   Rust click handler owns closing. The aside must not handle Escape itself:
///   fields consume it first, then dropdowns, then the inspector. Focus returns
///   to a visible opener.
pub const A11Y_JS: &str = r#"
if (!window.__knotA11y) {
  window.__knotA11y = true;
  var SEL = 'a[href], button:not([disabled]), summary, input:not([disabled]):not([type=hidden]), select:not([disabled]), textarea:not([disabled]), [contenteditable]:not([contenteditable=false]), [tabindex]';
  var DROPDOWN = 'details.studio-dropdown';
  var MODAL = '[role=dialog][aria-modal=true]';
  var modalInert = new Set();
  var isolationWrites = new WeakMap();
  var writeInert = function (el, value) {
    if (el.inert === value) return;
    isolationWrites.set(el, (isolationWrites.get(el) || 0) + 1);
    el.inert = value;
  };
  var activeDialog = null;
  // Structural exclusion is cheap, but is NOT a substitute for CSS visibility.
  // Check every closed details ancestor (including one outside an open details).
  // Only modal discovery may ignore inert that this manager owns.
  var exposed = function (el, ignoreModalInert) {
    if (!el || !el.isConnected) return false;
    for (var p = el; p; p = p.parentElement) {
      if (p.hasAttribute('hidden') || (p.inert && !(ignoreModalInert && modalInert.has(p)))) return false;
      if (p.matches('dialog:not([open])')) return false;
      if (p.matches('details:not([open])') && p !== el) {
        var s = p.querySelector(':scope > summary');
        if (!s || !s.contains(el)) return false;
      }
    }
    return true;
  };
  // These reads can flush whole-canvas style. Use only after isolation writes,
  // on actual focus discovery or on a relevant visibility transition.
  var shown = function (el) {
    if (!exposed(el, false)) return false;
    if (el.checkVisibility) return el.checkVisibility({ visibilityProperty: true, checkVisibilityCSS: true });
    var visibility = getComputedStyle(el).visibility;
    return visibility !== 'hidden' && visibility !== 'collapse' && el.getClientRects().length > 0;
  };
  var available = function (el) {
    return el && el.isConnected && !el.matches(':disabled, [aria-disabled=true]') && shown(el);
  };
  var nativeField = function (el) {
    return !!el.closest('input, select, textarea') || el.isContentEditable;
  };
  var focusables = function (root) {
    return Array.prototype.filter.call(root.querySelectorAll(SEL), function (el) {
      return available(el) && el.getAttribute('tabindex') !== '-1';
    });
  };
  var topDialog = function () {
    return activeDialog && shown(activeDialog) ? activeDialog : null;
  };
  var dialogEntry = function (d) {
    var auto = d.querySelector('[autofocus]');
    var entry = available(auto) ? auto : null;
    if (!entry) {
      for (var el of d.querySelectorAll(SEL)) {
        if (el.getAttribute('tabindex') !== '-1' && available(el)) { entry = el; break; }
      }
    }
    if (!entry) { setTabindex(d, '-1'); entry = d; }
    return entry;
  };
  var describe = function (el) {
    if (!el || el === document.body) return null;
    // A command launching a modal disappears inside its closed details.
    var menu = el.closest(DROPDOWN);
    if (menu) el = menu.querySelector('summary') || el;
    return { el: el, id: el.id, href: el.getAttribute('href'), label: el.getAttribute('aria-label') || (el.textContent || '').trim() };
  };
  var find = function (d) {
    if (!d) return null;
    if (available(d.el)) return d.el;
    if (d.id) { var e = document.getElementById(d.id); if (available(e)) return e; }
    if (d.href) {
      var links = document.querySelectorAll('a[href]');
      for (var a of links) if (a.getAttribute('href') === d.href && available(a)) return a;
    }
    if (d.label) {
      var all = document.querySelectorAll('button, a[href], summary');
      for (var i = 0; i < all.length; i++) {
        var l = all[i].getAttribute('aria-label') || (all[i].textContent || '').trim();
        if (l === d.label && available(all[i])) return all[i];
      }
    }
    return null;
  };
  var stack = [];
  var lastFocus = null;
  var lost = function () {
    var a = document.activeElement;
    return !a || a === document.body || !available(a);
  };
  // Returns focus once the route that closed the dialog has re-rendered.
  var restore = function (opener, tries) {
    if (topDialog()) return;
    if (lost()) {
      var t = find(opener) || canvas();
      if (t) t.focus();
    }
    if (tries > 0) setTimeout(function () { restore(opener, tries - 1); }, 60);
  };
  var isolate = function (d) {
    var nextInert = new Set();
    if (d) {
      // An inline nested dialog must isolate its own siblings, not the outer
      // dialog's entire backdrop. Shared Modal uses an immediate .modal parent.
      var branch = d.parentElement && d.parentElement.matches('.modal') ? d.parentElement : d;
      while (branch && branch !== document.body) {
        var parent = branch.parentElement;
        if (!parent) break;
        Array.prototype.forEach.call(parent.children, function (sibling) {
          if (sibling !== branch && sibling instanceof HTMLElement && (!sibling.inert || modalInert.has(sibling)) &&
              !sibling.matches('#announcer-polite, #announcer-assertive, script, style, link')) {
            nextInert.add(sibling);
          }
        });
        branch = parent;
      }
    }
    modalInert.forEach(function (el) { if (!nextInert.has(el)) writeInert(el, false); });
    nextInert.forEach(function (el) { writeInert(el, true); });
    modalInert = nextInert;
  };
  var syncDialogs = function () {
    var previousFocus = document.activeElement;
    var openingFrom = describe(previousFocus);
    var candidates = Array.prototype.filter.call(document.querySelectorAll(MODAL), function (el) {
      return exposed(el, true);
    });
    var rejected = new Set();
    var d = null;
    // Batch scroll locking and isolation BEFORE the first style read. Changing
    // the root scroll variables after shown() would restyle the whole drawing
    // a second time when dialogEntry checks the initial focus target.
    document.documentElement.classList.toggle('knot-modal-open', candidates.length > 0);
    // Normally the last mounted dialog is visible. CSS-hidden routes still
    // need verification: reject and
    // undo their tentative isolation synchronously, before focus can move.
    for (var i = candidates.length - 1; i >= 0; i--) {
      isolate(candidates[i]);
      if (shown(candidates[i])) { d = candidates[i]; break; }
      rejected.add(candidates[i]);
    }
    if (!d) {
      isolate(null);
      if (candidates.length) document.documentElement.classList.remove('knot-modal-open');
    }
    activeDialog = d;
    // A rejected CSS-hidden candidate may have temporarily isolated the current
    // focus. Preserve the exact control (including a menu item), not its summary.
    if (rejected.size && previousFocus !== document.body && (!d || d.contains(previousFocus)) &&
        lost() && available(previousFocus)) previousFocus.focus({ preventScroll: true });
    if (!d && stack.length) {
      // Closing an entire nested stack must return to the original shell
      // opener, not first focus the canvas on behalf of a removed inner opener.
      var opener = stack[0].opener;
      stack = [];
      restore(opener, 10);
    }
    while (stack.length && stack[stack.length - 1].dialog !== d &&
      (stack.some(function (s) { return s.dialog === d; }) ||
       candidates.indexOf(stack[stack.length - 1].dialog) < 0 || rejected.has(stack[stack.length - 1].dialog))) {
      var s = stack.pop();
      if (d && stack.length === 0) {
        // Re-created or replaced by another dialog (Export → Print): keep the opener.
        stack.push({ dialog: d, opener: s.opener });
        if (!d.contains(document.activeElement)) dialogEntry(d).focus();
        continue;
      }
      var target = find(s.opener);
      if (target && d.contains(target)) target.focus();
      else dialogEntry(d).focus();
    }
    // A control that became disabled (a busy button) dropped focus to <body>:
    // keep it in the dialog so Esc and Tab still work.
    if (d && stack.length && stack[stack.length - 1].dialog === d &&
        (!d.contains(document.activeElement) || !available(document.activeElement))) {
      dialogEntry(d).focus();
    }
    if (d && (!stack.length || stack[stack.length - 1].dialog !== d)) {
      // Submitting a parent form can disable its submitter before the
      // confirmation mounts. Remember that dialog's last focused control.
      var parent = stack[stack.length - 1];
      var origin = openingFrom && !d.contains(previousFocus) ? openingFrom : null;
      stack.push({ dialog: d, opener: origin || (parent && parent.lastFocus) || lastFocus });
      if (!d.contains(document.activeElement)) {
        dialogEntry(d).focus();
      }
    }
  };
  var rove = function () {
    var bars = document.querySelectorAll('[role=toolbar]');
    var stops = [];
    for (var b = 0; b < bars.length; b++) {
      if (!available(bars[b])) continue;
      var items = toolbarItems(bars[b]);
      if (!items.length) continue;
      var cur = items.filter(function (e) { return e.getAttribute('tabindex') === '0'; });
      var keep = cur.length ? cur[0] : (bars[b].__last && items.indexOf(bars[b].__last) >= 0 ? bars[b].__last : items[0]);
      items.forEach(function (e) { stops.push([e, e === keep ? '0' : '-1']); });
    }
    // Finish visibility reads for every toolbar before invalidating style.
    // Adoption can replace several toolbars in one mutation batch.
    stops.forEach(function (s) { setTabindex(s[0], s[1]); });
  };
  // Writes only changes: a write invalidates style even when the value is the same.
  var setTabindex = function (el, v) { if (el.getAttribute('tabindex') !== v) el.setAttribute('tabindex', v); };
  var toolbarItems = function (bar) {
    return Array.prototype.filter.call(bar.querySelectorAll(SEL), function (el) {
      var overlay = el.closest('[data-testid=popover], [role=dialog], [role=menu]');
      var trigger = el.tagName === 'SUMMARY' && el.parentElement === overlay;
      return el.closest('[role=toolbar]') === bar && (!overlay || trigger) && available(el);
    });
  };
  var canvas = function () {
    var el = document.querySelector('[data-testid=canvas-wrap]');
    return available(el) ? el : null;
  };
  var summary = function (menu) { return menu.querySelector(':scope > summary'); };
  var closeDropdown = function (menu, focus) {
    menu.open = false;
    var trigger = summary(menu);
    if (trigger) trigger.setAttribute('aria-expanded', 'false');
    if (focus && available(trigger)) trigger.focus();
  };
  var closeOthers = function (keep) {
    document.querySelectorAll(DROPDOWN + '[open]').forEach(function (menu) {
      if (menu !== keep) closeDropdown(menu, false);
    });
  };
  var menuItems = function (menu) {
    return Array.prototype.filter.call(menu.querySelectorAll('[role=menuitem], [role=menuitemcheckbox], [role=menuitemradio], [role=menu] a[href], [role=menu] button'), available);
  };
  // A wrapped header or a scrolled workspace can put the trigger anywhere.
  // Anchor to its painted bounds, reserving room for the keyboard outline.
  var placeDropdown = function (menu) {
    var panel = menu.querySelector(':scope > .knot-popover');
    if (!panel || !menu.closest('.shell.studio')) return;
    var trigger = summary(menu).getBoundingClientRect();
    var work = menu.closest('.studio-work');
    var bounds = (work || document.documentElement).getBoundingClientRect();
    var gap = 6, top = Math.max(0, bounds.top) + gap;
    var bottom = Math.min(innerHeight, bounds.bottom) - gap;
    var above = trigger.top - gap - top, below = bottom - trigger.bottom - gap;
    var up = above > below;
    var end = menu.closest('.studio-header-actions, .studio-context, .studio-status');
    var width = panel.getBoundingClientRect().width;
    var left = Math.max(gap, Math.min(end ? trigger.right - width : trigger.left,
      document.documentElement.clientWidth - width - gap));
    var style = panel.style;
    style.left = left + 'px';
    style.maxHeight = Math.max(0, up ? above : below) + 'px';
    style.top = up ? 'auto' : trigger.bottom + gap + 'px';
    style.bottom = up ? innerHeight - trigger.top + gap + 'px' : 'auto';
  };
  var positionOpen = function () {
    document.querySelectorAll(DROPDOWN + '[open]').forEach(placeDropdown);
  };
  var syncDropdowns = function () {
    document.querySelectorAll(DROPDOWN).forEach(function (menu) {
      var trigger = summary(menu);
      if (trigger && trigger.getAttribute('aria-expanded') !== String(menu.open)) {
        // The open-attribute observer runs before paint. Waiting for the
        // native toggle task can show an unpositioned panel for one frame.
        if (menu.open) placeDropdown(menu);
        trigger.setAttribute('aria-expanded', String(menu.open));
      }
      if (menu.open && available(menu) && menu.dataset.studioMenu === 'true') menuItems(menu).forEach(function (item) {
        if (!item.matches('[role=menuitem], [role=menuitemcheckbox], [role=menuitemradio]')) item.setAttribute('role', 'menuitem');
        setTabindex(item, '-1');
      });
    });
  };
  var inspectorOpener = null;
  var inspectorWasOpen = false;
  var pendingInspector = null;
  var syncInspector = function () {
    // Modal isolation is temporary, not an inspector close. Keep its opener and
    // pending request until the modal releases the shell.
    if (activeDialog) return;
    var inspector = document.getElementById('studio-inspector');
    var open = available(inspector);
    if (pendingInspector && open && !topDialog()) {
      var target = document.getElementById(pendingInspector);
      if (available(target) && inspector.contains(target)) {
        // Returning to a scrolled category should not jump to its first field.
        // Focus a fully visible control, or the labelled region if none fits.
        const retained = target.matches('.studio-inspector-body') && target.scrollTop > 0;
        const bounds = target.getBoundingClientRect();
        var control = target.matches(SEL) ? target : focusables(target).find(function (el) {
          if (!retained) return true;
          const r = el.getBoundingClientRect();
          return r.top >= bounds.top && r.bottom <= bounds.bottom;
        });
        if (!retained && target.id === 'studio-analysis-panel')
          control = target.querySelector('#validity-heading');
        if (!control) { target.setAttribute('tabindex', '-1'); control = target; }
        control.focus({ preventScroll: true });
        // Enlarged, stacked inspectors can start entirely below the work area.
        // Scroll only the outer workspace, retaining each panel's scroll offset.
        const work = inspector.closest('.studio-work');
        if (work && work.scrollHeight > work.clientHeight) {
          const panel = inspector.getBoundingClientRect(), area = work.getBoundingClientRect();
          if (panel.bottom > area.bottom || panel.top < area.top)
            work.scrollTop += panel.top - area.top - Math.max(0, area.height - panel.height);
        }
        if (!retained) control.scrollIntoView({block: 'nearest', inline: 'nearest'});
        pendingInspector = null;
      }
    }
    if (inspectorWasOpen && !open) {
      pendingInspector = null;
      // A resize must not steal focus from somewhere else in the shell.
      if (lost() || (inspector && inspector.contains(document.activeElement))) {
        var opener = find(inspectorOpener) || canvas();
        if (opener) {
          opener.focus({ preventScroll: true });
          opener.scrollIntoView({block: 'nearest', inline: 'nearest'});
        }
      }
    }
    inspectorWasOpen = open;
  };
  document.addEventListener('pointerdown', function (e) {
    // Route modals are siblings of the shell; retain touch/pen sizing globally.
    if (e.pointerType === 'touch' || e.pointerType === 'pen') document.documentElement.classList.add('knot-coarse');
    document.querySelectorAll(DROPDOWN + '[open]').forEach(function (menu) {
      if (!menu.contains(e.target)) closeDropdown(menu, false);
    });
  }, true);
  document.addEventListener('toggle', function (e) {
    if (!e.target.matches(DROPDOWN)) return;
    if (e.target.open) closeOthers(e.target);
    syncDropdowns();
  }, true);
  document.addEventListener('scroll', function (e) {
    if (e.target.matches?.('.studio-work, .shell.studio')) positionOpen();
  }, true);
  var playbackOpener = null;
  var syncPlayback = function () {
    if (!playbackOpener || topDialog()) return;
    var player = document.querySelector('.studio-stage [data-testid=playback]');
    if (player) {
      var first = player.querySelector('[data-testid=playback-stage]') || player.querySelector('button');
      if (available(first)) {
        first.focus({ preventScroll: true });
        player.scrollIntoView({ block: 'nearest' });
      }
    } else {
      restore(playbackOpener, 0);
      playbackOpener = null;
    }
  };
  document.addEventListener('click', function (e) {
    var playback = e.target.closest('[data-playback-toggle]');
    if (playback && !document.querySelector('.studio-stage [data-testid=playback]')) {
      playbackOpener = describe(playback);
    }
    var opener = e.target.closest('button[data-inspector-open], a[data-inspector-open], summary[data-inspector-open]');
    if (opener && available(opener)) {
      // Internal category buttons must not replace the external return target.
      if (!opener.closest('#studio-inspector')) inspectorOpener = describe(opener);
      pendingInspector = opener.getAttribute('data-inspector-open');
      requestAnimationFrame(syncInspector);
    }
    var closer = e.target.closest('[data-inspector-close]');
    if (closer) requestAnimationFrame(syncInspector);
    var menu = e.target.closest(DROPDOWN);
    if (!menu) return;
    var trigger = summary(menu);
    if (trigger && trigger.contains(e.target)) {
      if (!menu.open) closeOthers(menu);
      // Keyboard/AT activation of a native summary generates a zero-detail click.
      if (!menu.open && menu.dataset.studioMenu === 'true' && e.detail === 0) {
        requestAnimationFrame(function () {
          var first = menuItems(menu)[0];
          if (menu.open && first && document.activeElement === trigger) first.focus();
        });
      }
      return;
    }
    var command = e.target.closest('[role=menuitem], [role=menuitemcheckbox], [role=menuitemradio], [role=menu] a[href], [role=menu] button');
    if ((menu.dataset.studioMenu === 'true' && available(command)) || e.target.closest('[data-studio-dismiss]')) {
      // Before the Rust command renders a modal, establish a visible opener.
      lastFocus = describe(trigger);
      var opener = lastFocus;
      closeDropdown(menu, false);
      // Links activate during keydown. Focusing summary synchronously would
      // let the remaining Enter keypress reopen it (buttons activate later).
      requestAnimationFrame(function () { restore(opener, 0); });
    }
  }, true);
  var dropdownEscape = function (e) {
    if (e.key !== 'Escape' || e.defaultPrevented || e.isComposing || e.keyCode === 229) return false;
    var d = topDialog();
    var menus = Array.prototype.filter.call(document.querySelectorAll(DROPDOWN + '[open]'), function (menu) {
      return available(menu) && (!d || d.contains(menu));
    });
    var menu = menus.pop();
    if (!menu) return false;
    e.preventDefault();
    e.stopPropagation();
    closeDropdown(menu, true);
    return true;
  };
  // Native fields keep their own Escape (notably QuantityField's draft revert).
  // The inspector must not close in a Rust ancestor key handler: that would run
  // before this fallback. Instead, activate its existing Rust close button only
  // after fields and the innermost dropdown had the chance to consume the key.
  // Non-field and native select dropdown Escape is intercepted in capture below.
  document.addEventListener('keydown', function (e) {
    if (e.key !== 'Escape' || e.defaultPrevented || e.isComposing || e.keyCode === 229) return;
    if (dropdownEscape(e) || topDialog()) return;
    var inspector = e.target.closest('#studio-inspector');
    var closer = inspector && inspector.querySelector('[data-inspector-close]');
    if (available(inspector) && available(closer)) {
      e.preventDefault();
      e.stopPropagation();
      closer.click();
    }
  });
  // MutationObserver callbacks are already batched per task; no
  // requestAnimationFrame (paused in hidden or background windows).
  var schedule = function () { syncDialogs(); syncDropdowns(); syncInspector(); rove(); };
  var holds = function (n, selector) { return n.nodeType === 1 && (n.matches(selector) || !!n.querySelector(selector)); };
  var affects = function (r, selector, contents) {
    var t = r.target;
    if (t instanceof SVGElement) return false;
    // Ancestor visibility changes matter even under a currently hidden ancestor.
    // Internal content updates cannot reveal that ancestor.
    if (r.type === 'attributes' && holds(t, selector)) return true;
    // A control becoming hidden/inert can invalidate the toolbar's Tab stop or
    // the modal's focus. Exclude its ancestors, not the control itself, for that
    // transition; churn beneath a separate hidden/inert ancestor still skips.
    var ownVisibility = r.type === 'attributes' && (r.attributeName === 'hidden' || r.attributeName === 'inert');
    var exclusion = ownVisibility ? t.parentElement : t;
    if (exclusion && exclusion.closest && exclusion.closest('[hidden], [inert]')) return false;
    if (contents && t.closest && t.closest(selector)) return true;
    return Array.prototype.some.call(r.addedNodes, function (n) { return holds(n, selector); }) ||
      Array.prototype.some.call(r.removedNodes, function (n) { return holds(n, selector); });
  };
  new MutationObserver(function (records) {
    // Our isolation has already been synchronized in this task. In particular,
    // a CSS-hidden candidate's tentative inert/undo must not schedule itself.
    records = records.filter(function (r) {
      // Canvas class/style updates are numerous and cannot affect these HTML
      // focus boundaries. Reject before reading attributes or scanning concerns.
      if (r.target instanceof SVGElement) return false;
      var writes = r.attributeName === 'inert' && isolationWrites.get(r.target);
      if (writes) {
        isolationWrites.set(r.target, writes - 1);
        return false;
      }
      return r.type !== 'attributes' || r.oldValue !== r.target.getAttribute(r.attributeName);
    });
    // Keep each concern independent. In particular, replacing inspector tables
    // or toggling their disabled fields does not change the aside's visibility.
    // Pending focus is the exception: its target can arrive in a later render.
    var dialogs = records.some(function (r) {
      return affects(r, MODAL, true) || (r.type === 'attributes' && r.target === activeDialog) ||
        (activeDialog && r.type === 'childList' && r.target.contains(activeDialog));
    });
    var inspector = records.some(function (r) {
      return affects(r, '#studio-inspector', !!pendingInspector);
    });
    if (dialogs) syncDialogs();
    if (playbackOpener && records.some(function (r) {
      return r.type === 'childList' && affects(r, '[data-testid=playback]', false);
    })) syncPlayback();
    if (records.some(function (r) { return affects(r, DROPDOWN, true); })) syncDropdowns();
    if (inspector || (dialogs && pendingInspector)) syncInspector();
    if (records.some(function (r) { return affects(r, '[role=toolbar]', true); })) rove();
  }).observe(document.body, { childList: true, subtree: true, attributes: true, attributeOldValue: true,
    attributeFilter: ['disabled', 'hidden', 'inert', 'open', 'aria-hidden', 'aria-orientation', 'class', 'style', 'role', 'aria-modal'] });
  // CSS media queries can hide a focused control without any DOM mutation.
  window.addEventListener('resize', schedule);
  window.addEventListener('resize', positionOpen);
  schedule();
  document.addEventListener('focusin', function (e) {
    closeOthers(e.target.closest(DROPDOWN));
    var dialog = e.target.closest && e.target.closest(MODAL);
    if (!dialog) lastFocus = describe(e.target);
    else {
      var entry = stack.find(function (s) { return s.dialog === dialog; });
      if (entry) entry.lastFocus = describe(e.target);
    }
    var bar = e.target.closest && e.target.closest('[role=toolbar]');
    if (!bar) return;
    var items = toolbarItems(bar);
    if (items.indexOf(e.target) < 0) return;
    bar.__last = e.target;
    items.forEach(function (el) { setTabindex(el, el === e.target ? '0' : '-1'); });
  }, true);
  document.addEventListener('keydown', function (e) {
    // Do not prevent default: the browser must perform text undo/redo. Capture
    // only these shortcuts, leaving the fields' Dioxus Enter/Escape handlers live.
    if (nativeField(e.target) && (e.ctrlKey || e.metaKey) && ['z', 'y'].indexOf(e.key.toLowerCase()) >= 0) {
      e.stopPropagation();
      return;
    }
    if (e.isComposing || e.keyCode === 229) { e.stopPropagation(); return; }
    // Studio selects have no draft-revert handler. Capture their Escape before
    // a dialog's ancestor handler; text inputs still reach QuantityField first.
    // A select with a custom Escape can opt into the field-first bubble path.
    var captureEscape = !nativeField(e.target) || (e.target.matches('select') && !e.target.hasAttribute('data-escape-owner'));
    if (captureEscape && dropdownEscape(e)) return;
    var d = topDialog();
    if (e.key === 'Escape' && e.isTrusted && d) {
      // The finding button disappears during review. Escape can arrive
      // before focus is restored, or after Tab has reached a field or the footer.
      var owner = d.querySelector('[data-output-review]') || d;
      if (!owner.contains(document.activeElement) && !e.target.hasAttribute('data-escape-owner')) {
        e.preventDefault();
        e.stopPropagation();
        owner.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', code: 'Escape', bubbles: true }));
        return;
      }
    }
    var menu = e.target.closest(DROPDOWN + '[data-studio-menu=true]');
    if (menu && !nativeField(e.target) && !e.altKey && !e.ctrlKey && !e.metaKey) {
      var trigger = summary(menu);
      if (e.target === trigger && ['ArrowDown', 'ArrowUp'].indexOf(e.key) >= 0) {
        e.preventDefault(); e.stopPropagation();
        closeOthers(menu);
        // Use the native activation path so the Document menu refreshes Recent.
        if (!menu.open) { trigger.click(); placeDropdown(menu); }
        var choices = menuItems(menu);
        var choice = e.key === 'ArrowUp' ? choices[choices.length - 1] : choices[0];
        if (choice) choice.focus();
        return;
      }
      if (menu.open && ['ArrowDown', 'ArrowUp', 'Home', 'End'].indexOf(e.key) >= 0) {
        var choices = menuItems(menu), k = choices.indexOf(e.target);
        if (choices.length) {
          e.preventDefault(); e.stopPropagation();
          var j = e.key === 'Home' ? 0 : e.key === 'End' ? choices.length - 1
            : (k + (e.key === 'ArrowDown' ? 1 : choices.length - 1)) % choices.length;
          choices[j].focus();
        }
        return;
      }
      if (menu.open && e.key === 'Tab') {
        // Menu items are not Tab stops. Move to the trigger before the browser
        // performs its normal forward/backward Tab step outside the closed menu.
        closeDropdown(menu, true);
      }
    }
    if (e.key === 'Tab' && d) {
      var f = focusables(d);
      if (!f.length) { e.preventDefault(); setTabindex(d, '-1'); d.focus(); return; }
      var first = f[0], last = f[f.length - 1];
      if (f.indexOf(document.activeElement) < 0) { e.preventDefault(); (e.shiftKey ? last : first).focus(); }
      else if (e.shiftKey && document.activeElement === first) { e.preventDefault(); last.focus(); }
      else if (!e.shiftKey && document.activeElement === last) { e.preventDefault(); first.focus(); }
      return;
    }
    if (e.key === 'F6' && !d) {
      var regions = Array.prototype.filter.call(document.querySelectorAll('[data-f6]'), available);
      if (!regions.length) return;
      e.preventDefault(); e.stopPropagation();
      var i = regions.findIndex(function (r) { return r.contains(document.activeElement); });
      var n = regions.length;
      var next = regions[i < 0 ? (e.shiftKey ? n - 1 : 0) : (i + (e.shiftKey ? n - 1 : 1)) % n];
      var target = next.matches(SEL) && next.getAttribute('tabindex') !== '-1' ? next
        : focusables(next)[0];
      if (!target) { next.setAttribute('tabindex', '-1'); target = next; }
      target.focus();
      return;
    }
    var bar = e.target.closest && e.target.closest('[role=toolbar]');
    var vertical = bar && bar.getAttribute('aria-orientation') === 'vertical';
    var prev = vertical ? 'ArrowUp' : 'ArrowLeft', next = vertical ? 'ArrowDown' : 'ArrowRight';
    if (bar && !e.altKey && !e.ctrlKey && !e.metaKey && [prev, next, 'Home', 'End'].indexOf(e.key) >= 0) {
      if (nativeField(e.target)) return;
      var items = toolbarItems(bar);
      var k = items.indexOf(e.target);
      if (k < 0) return;
      e.preventDefault(); e.stopPropagation();
      var j = e.key === 'Home' ? 0 : e.key === 'End' ? items.length - 1
        : (k + (e.key === next ? 1 : items.length - 1)) % items.length;
      items[j].focus();
    }
  }, true);
}
return true;
"#;

/// Installs [`A11Y_JS`] once the DOM exists.
pub fn use_a11y_script() {
    use_effect(|| {
        let _ = document::eval(A11Y_JS);
    });
}

/// The shell's live regions: a polite region for edit
/// results, coalesced to one message per 300 ms (latest wins), and an
/// assertive one for errors. Both live above the Router so they survive
/// route changes; toasts are mirrored into them.
#[component]
pub fn Announcer() -> Element {
    let ctl = use_ctl();
    let doc = try_use_context::<DocCtl>();
    let mut coalescer = use_hook(|| CopyValue::new(Coalescer::default()));
    let mut polite: Signal<(u64, String)> = use_signal(|| (0, String::new()));
    let mut assertive: Signal<(u64, String)> = use_signal(|| (0, String::new()));
    let mut serial = use_hook(|| CopyValue::new(0u64));
    let mut speak = move |text: String| {
        let now = now_ms();
        let out = coalescer.write().offer(text, now);
        if let Some(t) = out {
            *serial.write() += 1;
            polite.set((*serial.peek(), t));
        } else if let Some(w) = coalescer.peek().wait_ms(now) {
            spawn(async move {
                sleep_ms(w.ceil() as u32 + 1).await;
                let out = coalescer.write().flush(now_ms());
                if let Some(t) = out {
                    *serial.write() += 1;
                    polite.set((*serial.peek(), t));
                }
            });
        }
    };
    let announcement =
        use_memo(
            move || if ctl.has_document() { ctl.session.read().ui.announcement.clone() } else { (0, String::new()) },
        );
    use_effect(move || {
        let (n, text) = announcement();
        if n > 0 && !text.is_empty() {
            speak(text);
        }
    });
    let notice = use_memo(move || if ctl.has_document() { ctl.session.read().ui.notice.clone() } else { None });
    use_effect(move || {
        if let Some(n) = notice() {
            *serial.write() += 1;
            assertive.set((*serial.peek(), n));
        }
    });
    let toast = use_memo(move || doc.and_then(|d| d.ui.read().toast.clone()));
    use_effect(move || {
        if let Some(t) = toast() {
            if t.error {
                *serial.write() += 1;
                assertive.set((*serial.peek(), t.text));
            } else {
                speak(t.text);
            }
        }
    });
    // Repeating the same message must still change the DOM so assistive tech
    // re-reads it; a `key` on a lone child is not honoured in release builds, so
    // alternate a trailing no-break space by serial parity instead.
    let mark = |n: u64, text: String| if n % 2 == 1 { text + "\u{a0}" } else { text };
    let (pn, ptext) = polite();
    let (an, atext) = assertive();
    let (ptext, atext) = (mark(pn, ptext), mark(an, atext));
    rsx! {
        div { id: "announcer-polite", class: "sr-only", aria_live: "polite", aria_atomic: "true",
            span { "{ptext}" }
        }
        div { id: "announcer-assertive", class: "sr-only", aria_live: "assertive", aria_atomic: "true",
            span { "{atext}" }
        }
    }
}
