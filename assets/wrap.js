// What is different when the page is not a view but a running app (`jelly
// wrap`). The app's framework owns every element: it keeps references to them
// and will move, change and remove them later, and an element or a text that is
// not where the framework left it makes React throw and Svelte lose its place.
//
// So jelly never adds, moves or removes a node of the app's. A change made by
// hand is shown with two things a framework puts up with: the characters of a
// text that is there, and inline styles. Each one written is remembered with
// what it replaced, so it can be taken back exactly. What cannot be shown that
// way (a card dragged into another list) is a pin and words.
//
// The runtime calls this with the parts of itself it needs (see `app` there).
(({ css, redraw, print, busy }) => {
  const sheet = (text) => { const s = new CSSStyleSheet(); s.replaceSync(text); return s; };
  const adopt = (s, on) => { document.adoptedStyleSheets = [...document.adoptedStyleSheets.filter((x) => x !== s), ...(on ? [s] : [])]; };

  // ---- jelly's own layer -------------------------------------------------------

  // In a shadow root, where the app's styles do not reach, with sheets the
  // app's Content-Security-Policy does not stop. As a popover it is over
  // everything the app has.
  let layer = null, root = null;
  function ui() {
    if (!layer) {
      layer = document.createElement("jelly-ui");
      layer.popover = "manual";
      layer.style.cssText = "all:initial;display:block;position:absolute;inset:0 auto auto 0;width:0;height:0;margin:0;border:0;padding:0;overflow:visible;background:none";
      const shadow = layer.attachShadow({ mode: "open" });
      shadow.adoptedStyleSheets = [sheet(css)];
      root = shadow.appendChild(Object.assign(document.createElement("div"), { className: "jy jf-app" }));
    }
    raise();
    return root;
  }
  /** Beside <body>, or in the modal dialog that is open: a browser lets nothing outside that be used. */
  function raise() {
    if (!layer) return;
    const home = [...document.querySelectorAll("dialog:modal")].at(-1) || document.documentElement;
    if (layer.parentNode === home && layer.isConnected) return;
    const focused = layer.shadowRoot.activeElement;
    home.appendChild(layer);
    layer.showPopover?.();
    focused?.focus({ preventScroll: true });
  }

  // What is done in jelly's layer is not done in the app: no shortcut of the
  // app's fires while a comment is typed, no dialog closes because the click was
  // "outside" it, and none pulls the focus back. This listener comes before
  // any of the app's and ends the event, after jelly's own handlers had it.
  const OWN = ["keydown", "keyup", "keypress", "beforeinput", "input", "paste", "copy", "cut", "pointerdown", "pointerup", "mousedown", "mouseup", "click", "dblclick", "contextmenu",
    "touchstart", "touchend", "focus", "blur", "focusin", "focusout"];
  function isolate() {
    for (const type of OWN) addEventListener(type, (e) => {
      if (busy() || !layer) return;
      // The app's field does not hear that it lost the focus to jelly.
      if (e.target !== layer) { if (e.relatedTarget === layer) e.stopImmediatePropagation(); return; }
      const path = e.composedPath(), inside = path.slice(0, path.indexOf(layer));
      // A link to another page of the app is the app's own to follow.
      if (type === "click" && inside.some((n) => n.localName === "a")) return;
      e.stopImmediatePropagation();
      // The browser itself closes a dialog on Escape.
      if (type === "keydown" && e.key === "Escape") e.preventDefault();
      for (const n of inside) n[`on${type}`]?.(e);
    }, { capture: true, passive: false });
  }

  // The part under the pointer, outlined from jelly's layer: a class on it would be the app's to lose.
  const line = Object.assign(document.createElement("div"), { className: "jf-outline" });
  let lined = null;
  const crosshair = sheet("* { cursor: crosshair !important }");
  function outline(el) {
    lined = el;
    if (!el) return line.remove();
    const r = el.getBoundingClientRect();
    line.style.cssText = `left:${r.left - 4}px;top:${r.top - 4}px;width:${r.width + 8}px;height:${r.height + 8}px`;
    if (!line.isConnected) ui().appendChild(line);
  }

  // ---- where in the app ----------------------------------------------------------

  // An app that routes in the fragment has its route there.
  const here = () => location.pathname + location.search + (/^#!?\//.test(location.hash) ? location.hash : "");

  const own = (el, kind) => { const k = Object.keys(el).find((k) => k.startsWith(kind)); return k && el[k]; };
  /** The source of an element, as far as a dev build of its framework says. */
  function source(el) {
    for (let n = el; n; n = n.parentElement) {
      // Svelte: the file and line of the tag.
      const loc = n.__svelte_meta?.loc;
      if (loc) return `${loc.file}:${loc.line}`;
      const fiber = own(n, "__reactFiber$");
      if (fiber) return react(fiber);
    }
  }
  // React 19 keeps no line, but which component made the element, which made
  // that one, and the stack of the call, whose file is the source file in Vite.
  function react(fiber) {
    const names = [];
    for (let o = fiber._debugOwner; o && names.length < 4; o = o._debugOwner || o.owner) {
      const name = o.name || o.type?.displayName || o.type?.name;
      if (name && name !== names.at(-1)) names.push(name);
    }
    if (!names.length) return undefined;
    const frames = String(fiber._debugStack?.stack || "").split("\n").slice(1).map((f) => f.match(/https?:\/\/[^/]+\/((?!node_modules|@)[^?:)]+\.[jt]sx?)\b/)?.[1]);
    const file = frames.find((f) => f && !f.includes("node_modules"));
    return `${file && !file.startsWith("_next/") ? `${file}, ` : ""}component ${names.join(" in ")}`;
  }

  // ---- showing changes made by hand ------------------------------------------------

  const texts = new Map();  // text node -> { was, now }
  const styles = new Map(); // element -> Map(property -> { was: [value, priority], now })
  const rows = new Map();   // parent -> { kids: as the app has them, order: as the person moved them, show }
  // An app that takes a change in may write the very text jelly put there. Only
  // the writing tells that it is the app's now, and not jelly's to take back.
  const written = new MutationObserver((records) => heard(records));
  written.observe(document, { subtree: true, characterData: true });
  function heard(records) {
    for (const { target } of records) if (texts.delete(target)) dirty = true;
  }
  /** Does jelly's own writing, which is not the app's. */
  function mine(write) {
    heard(written.takeRecords());
    write();
    written.takeRecords();
  }
  let last = "", dirty = true, loaded = false, loadedAt = 0;

  // Not before the framework has taken over the server's page: React finds
  // any text that differs and makes the page again.
  const begin = () => (window.requestIdleCallback || setTimeout)(() => { loaded = true; loadedAt = Date.now(); dirty = true; redraw(); }, { timeout: 1000 });
  if (document.readyState === "complete") begin(); else addEventListener("load", begin);
  // Taking a page over changes nothing on it, so nothing tells when it is done.
  let again = null;
  function ready(el) {
    if (loaded && (Date.now() - loadedAt > 5000 || taken(el))) return true;
    if (loaded) again ??= setTimeout(() => { again = null; dirty = true; redraw(); }, 150);
    return false;
  }
  /** Whether React has taken over this part of the page; it does so in parts, some of them later. */
  function taken(el) {
    for (let n = el; n; n = n.parentNode) {
      if (own(n, "__reactFiber$")) return n === el || !!own(n, "__reactProps$")?.dangerouslySetInnerHTML;
      if (own(n, "__reactContainer$")) return false;
    }
    return !window.__next_f;
  }

  const has = (el, name) => el.style.getPropertyPriority(name) && el.style.getPropertyValue(name);
  function style(el, props) {
    const put = styles.get(el) || new Map();
    styles.set(el, put);
    for (const [name, value] of Object.entries(props)) {
      const was = put.get(name)?.was || [el.style.getPropertyValue(name), el.style.getPropertyPriority(name)];
      el.style.setProperty(name, value, "important");
      put.set(name, { was, now: has(el, name) });
    }
  }
  function unstyle(el, name) {
    const put = styles.get(el), s = put?.get(name);
    if (!s) return;
    put.delete(name);
    if (has(el, name) !== s.now) return; // the app wrote its own since
    if (s.was[0]) el.style.setProperty(name, ...s.was); else el.style.removeProperty(name);
    if (!el.getAttribute("style")) el.removeAttribute("style");
  }
  /** The text of `el`, in the first of its text nodes; the others stay, empty. False when it has none. */
  function text(el, value) {
    const nodes = [], all = document.createTreeWalker(el, NodeFilter.SHOW_TEXT);
    while (all.nextNode()) nodes.push(all.currentNode);
    if (!nodes.length) return false;
    const first = nodes.find((n) => (texts.get(n)?.was ?? n.data).trim()) || nodes[0];
    mine(() => {
      for (const n of nodes) {
        const was = texts.get(n)?.was ?? n.data;
        n.data = n === first ? value : "";
        texts.set(n, { was, now: n.data });
      }
    });
    if (value.includes("\n") && !/^(pre|break-spaces)/.test(getComputedStyle(el).whiteSpace)) style(el, { "white-space": "pre-line" });
    return true;
  }
  /** Takes back every one that is still jelly's. What the app wrote since is the app's. */
  function lift() {
    mine(() => { for (const [n, t] of texts) if (n.data === t.now) n.data = t.was; });
    for (const [el, put] of styles) for (const name of [...put.keys()]) unstyle(el, name);
    texts.clear(); styles.clear(); rows.clear();
    dirty = true;
  }

  /** The elements of `el`'s parent as the person has ordered them. */
  const orderOf = (el) => rows.get(el.parentElement)?.order || [...el.parentElement.children];
  const beside = (target, side) => { const all = orderOf(target); return all[all.indexOf(target) + (side === "after" ? 1 : -1)]; };
  /** Shows `el` before or after `target` without moving either. False when styles cannot. */
  function move(el, target, side) {
    const parent = el.parentElement;
    if (target.parentElement !== parent) return false;
    const kids = [...parent.children], had = rows.get(parent), order = (had?.order || kids).filter((k) => k !== el);
    order.splice(order.indexOf(target) + (side === "after" ? 1 : 0), 0, el);
    const show = /flex|grid/.test(getComputedStyle(parent).display) ? byOrder : byPlace, row = { kids, order, show };
    return steady(() => {
      if (show(row, [el, target, side])) return rows.set(parent, row), true;
      if (had) had.show(had); else for (const k of kids) for (const name of ["order", "translate"]) unstyle(k, name);
      return false;
    });
  }
  function byOrder({ order }, moved) {
    order.forEach((k, i) => style(k, { order: String(i) }));
    if (!moved) return true;
    // A part with a place of its own in a grid stays there whatever its order.
    const [el, target, side] = moved, cs = getComputedStyle(el.parentElement);
    const [p, q] = (side === "after" ? [target, el] : [el, target]).map((n) => n.getBoundingClientRect());
    return /reverse/.test(cs.flexDirection) || cs.direction === "rtl" || p.top < q.top - 1 || p.left < q.left - 1;
  }
  /** One under another: each is shifted to where the new order puts it, with the gaps left where they are. */
  function byPlace({ kids, order }) {
    for (const k of kids) unstyle(k, "translate");
    if ([...kids[0].parentElement.childNodes].some((n) => n.nodeType === 3 && n.data.trim())) return false;
    const at = new Map();
    for (const k of kids) {
      const cs = getComputedStyle(k);
      if (!k.getClientRects().length || /absolute|fixed/.test(cs.position)) continue;
      if (cs.translate !== "none" || cs.float !== "none") return false;
      at.set(k, k.getBoundingClientRect());
    }
    const were = [...at.values()];
    if (were.some((r, i) => i && r.top < were[i - 1].bottom - 1)) return false;
    let top = were[0]?.top;
    order.filter((k) => at.has(k)).forEach((k, i) => {
      const r = at.get(k);
      style(k, { translate: `0px ${Math.round((top - r.top) * 100) / 100}px` });
      top += r.height + (were[i + 1] ? were[i + 1].top - were[i].bottom : 0);
    });
    return true;
  }

  /** Whether what was shown for these changes still stands: the app wrote over
   *  none of it, and nothing around it settled into something new since. */
  function holds(key, shown) {
    return !dirty && key === last
      && [...texts].every(([n, t]) => n.data === t.now) && [...styles].every(([el, put]) => [...put].every(([name, s]) => has(el, name) === s.now))
      && [...rows].every(([p, r]) => p.children.length === r.kids.length && r.kids.every((k, i) => p.children[i] === k))
      && shown.every((s) => s.el.isConnected && print(s.el) === s.print);
  }
  // Without transitions: a place or a size measured in the middle of one is
  // neither, and `transition: all` moves even an order step by step.
  const still = sheet("*, *::before, *::after { transition: none !important }");
  let steadied = 0;
  function steady(fn) {
    if (!steadied++) adopt(still, true);
    try { return fn(); } finally {
      if (!--steadied) { void document.documentElement.offsetWidth; adopt(still, false); }
    }
  }
  /** Shows them all again from what the app has now. `show` sees the app's own page first. */
  function replay(key, show) {
    steady(() => {
      lift();
      show();
      // What was removed or resized after a move changed the places it was made from.
      for (const row of rows.values()) row.show(row);
    });
    last = key;
    dirty = false;
  }

  return { ui, raise, layer: () => layer, isolate, outline, outlined: () => lined, aim: (on) => adopt(crosshair, on), sheet, here, source, ready, style, text, lift, move, beside, holds, replay,
    changed: () => { dirty = true; }, shown: () => loaded && !again, settled: () => loaded && Date.now() - loadedAt > 1500 };
})
