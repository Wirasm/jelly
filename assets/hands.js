// What a person can do to a view with their own hands, in comment mode: rewrite
// a text, drag a part somewhere else, resize it, remove it, draw on it, or say
// something while pointing at several parts. No view has to be written for it.
//
// Each change is a comment: its text says it in words and its anchor carries it
// as data, so it is heard, threaded, answered, resolved and shared as one.
//
//   anchor.points  [{ selector, quote }]   other parts pointed at; `[2]` in the text is the first of them
//   anchor.hand    { do, was, near? } and, by what was done:
//                  { do: "write", was, from, to }
//                  { do: "move", was, target: { selector, quote, was }, side: "before" | "after" }
//                  { do: "size", was, w, h }   { do: "remove", was }
//                  { do: "draw", strokes: [[x, y, x, y, …]] }   fractions of the element's box
//
// `play` makes the open ones on the page, in the order they were made, in every
// browser and in `jelly look`. The view's source is untouched: the agent takes a
// change into the view and resolves it, and it stops being played.
//
// On a wrapped app `app` (assets/wrap.js) makes the changes, with nothing but
// text and styles, and every one is taken back and shown again when the app or
// the list of changes has moved on.
//
// The runtime calls this with the parts of itself it needs (see `hands` there).
(({ app, ui, isOurs, selectorFor, comments, openPop, closePop, popped, setMode, reload, touches, may, redraw, fail }) => {
  const words = (s) => String(s ?? "").trim().replace(/\s+/g, " ");
  // An element's text without its spacing: the same at every width and in every
  // browser, so it tells whether a selector still finds the part it was made for.
  const print = (el) => el.textContent.replace(/\s+/g, "").slice(0, 80);
  let original = new WeakMap(); // a rewritten element -> its print as the view wrote it
  const was = (el) => original.get(el) ?? print(el);
  const quote = (el) => words(el.innerText || el.textContent).slice(0, 80);
  const name = (el) => { const q = quote(el); return q ? `"${q}"` : selectorFor(el); };
  /** The anchor of `el`; in an app, also its page, its source and what finds it again when a list moved. */
  const anchorFor = (el) => ({ selector: selectorFor(el), quote: quote(el), ...(app && { path: app.here(), source: app.source(el), ...mark(el) }) });
  const byId = (selector) => /^#[^\s>]+$/.test(selector);
  // What the part around it says, for one of several that say the same: which
  // row's "Delete" this is, or which icon.
  function around(el) {
    let n = el.parentElement;
    while (n && n !== document.body && print(n) === print(el)) n = n.parentElement;
    return n ? print(n) : "";
  }
  const twins = (el) => { let n = 0; for (const o of document.body.getElementsByTagName(el.tagName)) if (print(o) === print(el) && ++n > 1) return true; return false; };
  /** What finds `el` again: its text and, for a path to one of several alike, the text around it. */
  const mark = (el) => ({ was: was(el), ...(!byId(selectorFor(el)) && twins(el) && { near: around(el) }) });
  const says = (el, m) => (print(el) === m.was || was(el) === m.was) && (m.near === undefined || around(el) === m.near);
  function find(selector, m) {
    const el = at(selector, m);
    // The view, or another change taken back, may have shifted the path: then
    // the part is the only one of its kind with the same words.
    const tag = !el && (m.was || m.near) && selector.match(/([\w-]+):nth-of-type\(\d+\)$/)?.[1];
    const same = tag ? [...document.body.getElementsByTagName(tag)].filter((n) => says(n, m) && !isOurs(n)) : [];
    return el || (same.length === 1 ? same[0] : null);
  }
  function at(selector, m) {
    let el;
    try { el = document.querySelector(selector); } catch { return null; }
    if (!el || isOurs(el) || el === document.body || !document.body.contains(el) || el.closest("script, style, link, template, noscript")) return null;
    // An id names one part, whatever it says now; a path must still lead to the same words.
    return byId(selector) || says(el, m) ? el : null;
  }

  // ---- playing the changes --------------------------------------------------

  // A link holder writes the anchor, so nothing in it is used before it is
  // known to be text or a number. Null when it is not a change jelly can play.
  const isText = (...v) => v.every((x) => typeof x === "string");
  function read(c) {
    const h = c.anchor?.hand;
    if (!h || typeof h !== "object" || !isText(c.anchor.selector, h.was) || !(h.near === undefined || isText(h.near))) return null;
    const ok = {
      write: () => isText(h.from, h.to),
      move: () => h.target && isText(h.target.selector, h.target.was) && (h.target.near === undefined || isText(h.target.near)) && ["before", "after"].includes(h.side),
      size: () => [h.w, h.h].every((n) => Number.isFinite(n) && n >= 1 && n <= 10000),
      remove: () => true,
      draw: () => Array.isArray(h.strokes) && h.strokes.length <= 500 && h.strokes.every((s) => Array.isArray(s) && s.every(Number.isFinite)),
    };
    return Object.hasOwn(ok, h.do) && ok[h.do]() ? h : null;
  }

  const played = new Map(); // comment id -> { el, kind, over, seen }; `over`: the view does not have it
  // Elements that differ from what the view made, whether played or changed just now by this person.
  const touched = new WeakSet();
  const strokesOn = [];
  let busyWith = null; // the element being changed right now, which nothing else may touch
  let saving = 0;      // changes on their way to the daemon, which are on the page already
  let stale = false;   // something was taken back: the page needs the view as it was made
  const open = () => comments().filter((c) => c.anchor?.hand && !c.resolved);

  const PLAIN = new Set(["B", "STRONG", "I", "EM", "SPAN", "CODE", "SMALL", "MARK", "U", "BR", "tspan"]);
  const writable = (el) => words(el.textContent) && [...el.querySelectorAll("*")].every((n) => PLAIN.has(n.tagName) && !n.id) && !el.matches("input, textarea, select, script, style");
  const keepsLines = (el) => /^(pre|break-spaces)/.test(getComputedStyle(el).whiteSpace);
  /** An element's text as a person reads it, with its line breaks. */
  function textOf(el) {
    const pre = keepsLines(el);
    const raw = (n) => [...n.childNodes].map((k) => (k.nodeType === 3 ? (pre ? k.data : k.data.replace(/\s+/g, " ")) : k.nodeName === "BR" ? "\n" : raw(k))).join("");
    return pre ? raw(el).replace(/^\n+|\s+$/g, "") : raw(el).replace(/ *\n */g, "\n").trim();
  }
  /** Sets it as text, never as HTML. */
  function setText(el, text) {
    if (!original.has(el)) original.set(el, print(el));
    if (app) app.text(el, text);
    else if (keepsLines(el) || el.namespaceURI === SVG) el.textContent = text;
    else el.replaceChildren(...text.split("\n").flatMap((t, i) => (i ? [document.createElement("br"), t] : [t])));
  }
  function setSize(el, w, h) {
    if (app) return app.style(el, { ...(getComputedStyle(el).display === "inline" && { display: "inline-block" }), "box-sizing": "border-box", flex: "none", width: `${w}px`, height: `${h}px` });
    if (getComputedStyle(el).display === "inline") el.style.setProperty("display", "inline-block", "important");
    for (const [k, v] of [["box-sizing", "border-box"], ["flex", "none"], ["width", `${w}px`], ["height", `${h}px`]]) el.style.setProperty(k, v, "important");
  }
  // Each makes one change and says whether the view lacked it, or null when it does not fit.
  const PLAY = {
    write(el, h, others) {
      if (!writable(el)) return null;
      const now = words(textOf(el));
      if (now === words(h.to)) return false;
      // The view's own text, or what another rewrite of this part made of it.
      if (![h.from, ...others.flatMap((o) => [o.from, o.to])].some((t) => words(t) === now)) return null;
      setText(el, h.to);
      return true;
    },
    move(el, h) {
      const target = find(h.target.selector, h.target);
      if (!target || el.contains(target)) return null;
      if (app) return app.beside(target, h.side) === el ? false : app.move(el, target, h.side) || "words";
      if ((h.side === "after" ? target.nextElementSibling : target.previousElementSibling) === el) return false;
      if (h.side === "after") target.after(el); else target.before(el);
      return true;
    },
    size(el, h) {
      const w = Math.round(h.w), t = Math.round(h.h), r = el.getBoundingClientRect();
      if (Math.round(r.width) === w && Math.round(r.height) === t) return false;
      setSize(el, w, t);
      return true;
    },
    remove(el) { if (app) app.style(el, { display: "none" }); else el.style.setProperty("display", "none", "important"); return true; },
    draw: () => false,
  };
  // Whether a change made on an element the view kept is still there: a view may set a text or a style again.
  const HOLDS = {
    write: (el, h) => words(textOf(el)) === words(h.to),
    size: (el, h, p) => !p.over || el.style.width === `${Math.round(h.w)}px`,
    remove: (el) => el.style.display === "none",
    move: () => true,
    draw: () => true,
  };
  function play() {
    if (!touches || busyWith || saving) return;
    const now = open();
    if (app) return playInApp(now);
    for (const [id, p] of played) {
      if (now.some((c) => c.id === id)) { p.seen = true; continue; }
      // Just saved here, and not yet in the list this page has.
      if (!p.seen) continue;
      played.delete(id);
      // Taken back or taken in, unless a newer rewrite or resize of the part stands in its place.
      if (touched.has(p.el) && p.kind !== "draw" && p.el.isConnected
        && !(["write", "size"].includes(p.kind) && now.some((c) => played.get(c.id)?.el === p.el && c.anchor.hand.do === p.kind))) stale = true;
    }
    if (stale) {
      // Not under someone who is writing or drawing: `closePop` and the tools draw again when they end.
      if (!popped() && !tool) { stale = false; reload(); }
      return;
    }
    playAll(now);
  }
  function playInApp(now) {
    if (popped() && composing) return drawStrokes(now.filter(read)); // nothing moves under someone who points
    const key = JSON.stringify(now.map((c) => c.id));
    if (!app.holds(key, [...played.values()])) app.replay(key, () => {
      played.clear();
      original = new WeakMap();
      playAll(now);
      for (const p of played.values()) p.print = print(p.el);
    });
    else drawStrokes(now.filter(read));
  }
  function playAll(now) {
    const ready = [];
    for (const c of now) {
      const h = read(c);
      if (!h) { played.delete(c.id); continue; }
      const p = played.get(c.id);
      ready.push({ c, h, p: p?.el.isConnected ? p : null, over: !!p?.over });
    }
    for (const [i, r] of ready.entries()) {
      const { c, h, p } = r;
      // Found in turn, after the changes before it: a path is one on the page as it was then.
      // A text already as written is found by its new words.
      r.el = p?.el || find(c.anchor.selector, h) || (h.do === "write" ? find(c.anchor.selector, { was: h.to.replace(/\s+/g, "").slice(0, 80) }) : null);
      if (!r.el || app && !app.ready(r.el)) { played.delete(c.id); continue; }
      const same = ready.filter((o) => o !== r && o.h.do === h.do && (o.el || o.p?.el || find(o.c.anchor.selector, o.h)) === r.el);
      // Of several rewrites or sizes of one part, the newest is the one that shows.
      const newer = ["write", "size"].includes(h.do) && same.some((o) => ready.indexOf(o) > i);
      if (newer || p && HOLDS[h.do](r.el, h, p)) { played.set(c.id, { el: r.el, kind: h.do, over: r.over, seen: true }); continue; }
      let changed = null;
      try { changed = PLAY[h.do](r.el, h, same.map((o) => o.h)); } catch (e) { console.warn(`jelly: ${c.id} does not play: ${e.message}`); }
      if (changed === null) { played.delete(c.id); continue; }
      if (changed) touched.add(r.el);
      played.set(c.id, { el: r.el, kind: h.do, over: changed || r.over, words: changed === "words", seen: true });
    }
    drawStrokes(ready.map((r) => r.c));
  }
  function drawStrokes(now) {
    strokesOn.splice(0).forEach((s) => s.remove());
    for (const c of now) {
      const el = c.anchor.hand.do === "draw" && played.get(c.id)?.el;
      if (el && el.getClientRects().length) strokesOn.push(ink(el, c.anchor.hand.strokes));
    }
  }
  const SVG = "http://www.w3.org/2000/svg";
  /** The strokes over `el`, in jelly's layer. */
  function ink(el, strokes) {
    const r = el.getBoundingClientRect(), svg = document.createElementNS(SVG, "svg");
    svg.setAttribute("class", "jf-ink");
    svg.style.cssText = `left:${r.left + scrollX}px;top:${r.top + scrollY}px;width:${r.width}px;height:${r.height}px`;
    for (const s of strokes) {
      const line = document.createElementNS(SVG, "polyline");
      line.setAttribute("points", s.map((v, i) => v * (i % 2 ? r.height : r.width)).join(" "));
      svg.appendChild(line);
    }
    ui().appendChild(svg);
    return svg;
  }
  /** For `jelly look`: which open changes play over the view, which it has, and which fit nothing on it. */
  const report = () => open().filter((c) => c.anchor.hand.do !== "draw" || !played.has(c.id)).map((c) => {
    const p = played.get(c.id), id = read(c) && byId(c.anchor.selector);
    // A removed part the view no longer has is a change taken in.
    const gone = c.anchor.hand.do === "remove" && id && !document.querySelector(c.anchor.selector);
    return { id: c.id, shown: p ? (p.words ? "words" : p.over ? "over" : "in") : gone ? "in" : "lost" };
  });
  /** The element a change's pin sits at: the part, or what is beside a removed one.
   *  Null while the part is not on screen (another tab), undefined when the change fits nothing. */
  function placeOf(c) {
    const p = played.get(c.id);
    let el = p?.el;
    if (p && p.kind !== "remove") return el.getClientRects().length ? el : null;
    while (el && !el.getClientRects().length) el = [el.nextElementSibling, el.previousElementSibling].find((s) => s?.getClientRects().length) || el.parentElement;
    return el;
  }

  /** The part a comment is about: the one with its words, or whatever its selector finds. */
  function partOf(c) {
    const { selector, was, near } = c.anchor;
    if (!isText(selector)) return null;
    const found = isText(was) ? find(selector, { was, near }) : null;
    try { return found || document.querySelector(selector); } catch { return null; }
  }

  // ---- making one -------------------------------------------------------------

  /** Saves a change made by hand to `el`, which is on the page already. `anchor`
   *  is `el` as it was found before the change, and `undo` puts the page back. */
  async function keep(el, anchor, hand, text, undo) {
    // A second rewrite or resize of one part replaces the first.
    const first = ["write", "size"].includes(hand.do) && open().findLast((c) => played.get(c.id)?.el === el && c.anchor.hand.do === hand.do);
    if (first && hand.do === "write") hand = { ...hand, from: first.anchor.hand.from };
    if (hand.do !== "draw") touched.add(el);
    saving++;
    try {
      const ev = await jelly.person.comment({ ...anchor, hand }, text);
      played.set(ev.args.id, { el, kind: hand.do, over: true });
      if (first) await jelly.person.resolve(first.id);
    } catch (e) { undo?.(); fail(e.message); }
    saving--;
    redraw();
  }
  const clip = (s) => (s.length > 4000 ? s.slice(0, 4000) + "…" : s);

  function rewrite(el, x, y) {
    const anchor = anchorFor(el), at = mark(el), from = textOf(el), kept = [...el.childNodes];
    const back = () => (app ? app.lift() : el.replaceChildren(...kept));
    busyWith = el;
    const p = openPop(x, y, `<div class="jf-on">New text</div><textarea aria-label="New text"></textarea>
      <div class="jf-row"><button class="jf-cancel">Cancel</button><button class="jf-send">Keep</button></div>`, () => done(false));
    const ta = p.querySelector("textarea");
    let over = false;
    function done(yes) {
      if (over) return;
      over = true;
      busyWith = null;
      const to = keepsLines(el) ? ta.value.trimEnd() : ta.value.trim();
      if (!yes || !to || to === from) back();
      else { setText(el, to); keep(el, anchor, { do: "write", ...at, from, to }, `Rewrote "${clip(from)}" as "${clip(to)}"`, back); }
      closePop();
      setMode(true);
      redraw();
    }
    ta.value = from;
    ta.oninput = () => setText(el, ta.value);
    ta.focus();
    ta.select();
    p.querySelector(".jf-send").onclick = () => done(true);
    p.querySelector(".jf-cancel").onclick = () => done(false);
    ta.onkeydown = (e) => { if (e.key === "Enter" && !e.shiftKey && !e.isComposing) { e.preventDefault(); done(true); } if (e.key === "Escape") { e.stopPropagation(); done(false); } };
  }

  /** Puts `el`'s style attribute back as it is now. */
  const styleBack = (el) => { if (app) return () => app.lift(); const style = el.getAttribute("style"); return () => (style === null ? el.removeAttribute("style") : el.setAttribute("style", style)); };
  function remove(el) {
    const anchor = anchorFor(el), at = mark(el), back = styleBack(el);
    closePop();
    PLAY.remove(el);
    keep(el, anchor, { do: "remove", ...at }, "Removed it", back);
    setMode(true);
  }

  /** What a person means when they grab `el`: the card, row or group it is in,
   *  one of several alike, not the words under the pointer. */
  function whole(el) {
    const kind = (n) => `${n.localName}.${[...n.classList].find((c) => !c.startsWith("jf-")) || ""}`;
    for (let n = el; n && n !== document.body; n = n.parentElement) {
      if (n.localName === "svg") return n;
      const row = ["LI", "TR"].includes(n.tagName) || n.children.length > 0 && !getComputedStyle(n).display.startsWith("inline");
      if (!row || ![...n.parentElement.children].some((s) => s !== n && kind(s) === kind(n))) continue;
      // A whole chapter of the page is more than anyone grabs by a word of it.
      return n.getBoundingClientRect().height > innerHeight * 0.7 ? el : n;
    }
    return el;
  }
  // A custom element that draws its parts in a shadow root is one part from out here.
  const sealed = (el) => !!el.shadowRoot || el.localName.includes("-") && !el.firstElementChild;

  /** What a tool listens to until it is over. `end` runs once, on Esc with false. */
  let tool = null;
  function begin(cursor, on, end) {
    closePop();
    setMode(false);
    tool?.end(false);
    const said = Object.assign(document.createElement("div"), { className: "jf-tool", textContent: cursor });
    ui().appendChild(said);
    const listeners = { keydown: (e) => { if (e.key === "Escape") { stop(e); finish(false); } }, ...on };
    for (const [type, fn] of Object.entries(listeners)) addEventListener(type, fn, { capture: true, passive: false });
    function finish(yes) {
      if (tool?.end !== finish) return;
      tool = null;
      busyWith = null;
      for (const [type, fn] of Object.entries(listeners)) removeEventListener(type, fn, true);
      said.remove();
      end(yes);
      setMode(true);
      redraw();
    }
    tool = { end: finish };
    return finish;
  }
  const stop = (e) => { e.preventDefault(); e.stopImmediatePropagation(); };

  // Where a part dropped at (x, y) goes: before or after an element. Among its
  // own siblings when the pointer is over them, else beside the nearest part
  // that is not running text.
  function dropAt(el, x, y) {
    let hit = document.elementsFromPoint(x, y).find((n) => !isOurs(n) && !el.contains(n));
    if (!hit || hit === document.documentElement) return null;
    const home = el.parentElement;
    if (hit !== home && home.contains(hit)) while (hit.parentElement !== home) hit = hit.parentElement;
    else while (hit.parentElement && hit !== document.body && getComputedStyle(hit).display.startsWith("inline")) hit = hit.parentElement;
    if (hit === home || hit === document.body || hit.contains(el)) {
      // In a gap: the closest child.
      const far = (n) => { const r = n.getBoundingClientRect(); return Math.hypot(Math.max(r.left - x, 0, x - r.right), Math.max(r.top - y, 0, y - r.bottom)); };
      hit = [...hit.children].filter((n) => !isOurs(n) && n !== el && !n.contains(el) && n.getClientRects().length).sort((a, b) => far(a) - far(b))[0];
      if (!hit) return null;
    }
    const r = hit.getBoundingClientRect();
    const beside = [hit.previousElementSibling, hit.nextElementSibling].some((s) => { const b = s?.getBoundingClientRect(); return b && b.width && b.top < r.bottom - 2 && b.bottom > r.top + 2; });
    const after = beside ? x > r.left + r.width / 2 : y > r.top + r.height / 2;
    return { target: hit, side: after ? "after" : "before", beside, r };
  }
  function move(el, dragged) {
    const anchor = anchorFor(el), at = mark(el), home = el.parentElement, next = el.nextSibling;
    const line = Object.assign(document.createElement("div"), { className: "jf-drop" });
    let drop = null;
    const aim = (e) => {
      drop = dropAt(el, e.clientX, e.clientY);
      line.hidden = !drop;
      if (!drop) return;
      const { r, side, beside } = drop, end = side === "after";
      line.style.cssText = beside ? `left:${(end ? r.right : r.left) - 2}px;top:${r.top}px;width:4px;height:${r.height}px`
        : `left:${r.left}px;top:${(end ? r.bottom : r.top) - 2}px;width:${r.width}px;height:4px`;
    };
    const finish = begin(dragged ? "Drop it where it should go · Esc" : "Click where it should go · Esc", {
      pointermove: aim,
      pointerdown: stop, mousedown: stop,
      pointerup: (e) => { stop(e); if (dragged) { aim(e); swallow(); finish(true); } },
      click: (e) => { stop(e); if (!dragged) { aim(e); finish(true); } },
    }, (yes) => {
      line.remove();
      if (app) app.outline(null); else el.classList.remove("jf-lift");
      if (!yes || !drop) return;
      const { target, side } = drop;
      // Where it is already.
      if ((app ? app.beside(target, side) : side === "after" ? target.nextElementSibling : target.previousElementSibling) === el) return;
      const to = { ...anchorFor(target), ...mark(target) }, words = `Moved it ${side} ${name(target)} (${to.selector})`;
      if (app) { if (!app.move(el, target, side)) note("Your agent hears where it goes. This page cannot show it there yet."); }
      else if (side === "after") target.after(el); else target.before(el);
      keep(el, anchor, { do: "move", ...at, target: to, side }, words, () => (app ? app.lift() : home.insertBefore(el, next?.parentNode === home ? next : null)));
    });
    busyWith = el;
    if (app) app.outline(el); else el.classList.add("jf-lift");
    ui().appendChild(line);
    line.hidden = true;
  }
  function note(text) {
    const said = Object.assign(document.createElement("div"), { className: "jf-tool", textContent: text });
    ui().appendChild(said);
    setTimeout(() => said.remove(), 5000);
  }
  // The click a browser sends after a drag is not a click, and not a comment.
  let dropped = false;
  function swallow() {
    dropped = true;
    addEventListener("click", stop, { capture: true, once: true });
    setTimeout(() => { dropped = false; removeEventListener("click", stop, true); }, 50);
  }

  function resize(el) {
    const anchor = anchorFor(el), found = mark(el), back = styleBack(el), at = el.getBoundingClientRect();
    const box = Object.assign(document.createElement("div"), { className: "jf-box" });
    box.innerHTML = "<i></i>";
    const place = () => { const r = el.getBoundingClientRect(); box.style.cssText = `left:${r.left}px;top:${r.top}px;width:${r.width}px;height:${r.height}px`; };
    let from = null, size = null;
    const finish = begin("Drag the corner · Esc", {
      pointerdown: (e) => { stop(e); if (box.contains(e.composedPath()[0])) from = { x: e.clientX, y: e.clientY }; },
      mousedown: stop, click: stop, scroll: place,
      pointermove: (e) => {
        if (!from) return;
        size = { w: Math.max(8, Math.round(at.width + e.clientX - from.x)), h: Math.max(8, Math.round(at.height + e.clientY - from.y)) };
        setSize(el, size.w, size.h);
        place();
      },
      pointerup: (e) => { stop(e); if (from) { swallow(); finish(!!size); } },
    }, (yes) => {
      box.remove();
      if (yes) return keep(el, anchor, { do: "size", ...found, ...size }, `Resized it to ${size.w}×${size.h} px (was ${Math.round(at.width)}×${Math.round(at.height)})`, back);
      back();
    });
    busyWith = el;
    ui().appendChild(box);
    place();
  }

  function draw(el) {
    const anchor = anchorFor(el), at = mark(el), strokes = [];
    let line = null, svg = null, last = null;
    const show = () => { svg?.remove(); svg = ink(el, strokes); };
    const inPop = (e) => e.composedPath().some((n) => n.classList?.contains("jf-pop"));
    const finish = begin("Draw on it, then press Keep · Esc", {
      pointerdown: (e) => { if (inPop(e)) return; stop(e); line = []; strokes.push(line); last = null; add(e); },
      mousedown: (e) => { if (!inPop(e)) stop(e); }, click: (e) => { if (!inPop(e)) stop(e); },
      touchmove: (e) => { if (!inPop(e)) e.preventDefault(); },
      pointermove: (e) => { if (line) add(e); },
      pointerup: (e) => { if (line) { stop(e); line = null; } },
    }, (yes) => {
      svg?.remove();
      const said = words(p.querySelector("textarea").value);
      closePop();
      const drawn = strokes.filter((s) => s.length > 2);
      if (yes && drawn.length) keep(el, anchor, { do: "draw", ...at, strokes: drawn }, said ? `Drew on it: ${said}` : "Drew on it");
    });
    function add(e) {
      // A link sends at most 64 KB: a point every few pixels, and an end to it.
      if (last && Math.hypot(e.clientX - last.x, e.clientY - last.y) < 4 || strokes.flat().length > 6000) return;
      last = { x: e.clientX, y: e.clientY };
      const r = el.getBoundingClientRect(), part = (v, size) => +(v / (size || 1)).toFixed(3);
      line.push(part(e.clientX - r.left, r.width), part(e.clientY - r.top, r.height));
      show();
    }
    const r = el.getBoundingClientRect();
    const p = openPop(r.left, Math.min(r.bottom, innerHeight - 130), `<textarea rows="1" placeholder="What does it mean? (optional)"></textarea>
      <div class="jf-row"><button class="jf-cancel">Cancel</button><button class="jf-send">Keep</button></div>`, () => finish(false));
    p.querySelector(".jf-send").onclick = () => finish(true);
    p.querySelector(".jf-cancel").onclick = () => finish(false);
  }

  // ---- saying one, while pointing ------------------------------------------------

  let composing = null; // { points, point(el) } while a new comment is open
  /** A comment on `el`: words, spoken or typed, or one of the tools. `more` goes
   *  into the anchor; `after` runs when it is over, with true when a tool took its place. */
  function compose(el, x, y, more = {}, after = () => {}) {
    const anchor = { ...anchorFor(el), ...more }, points = [], marks = [];
    const only = el === document.body || el === document.documentElement || sealed(el);
    const tools = only ? [] : [writable(el) && ["Rewrite", () => rewrite(el, x, y)], ["Move", () => move(whole(el))], !(el.closest("svg") && el.localName !== "svg") && ["Resize", () => resize(el)],
      ["Draw", () => draw(el)], ["Remove", () => remove(el)]].filter(Boolean);
    // Beside the part, or over its right end, so the parts around it stay in reach to point at.
    if (el !== document.body && el !== document.documentElement) {
      const r = el.getBoundingClientRect(), W = document.documentElement.clientWidth;
      if (r.right + 310 < W) { x = r.right + 12; y = r.top - 10; }
      else if (r.left > 310) { x = r.left - 302; y = r.top - 10; }
      else { x = W - 298; y = Math.min(y, r.bottom); }
    }
    let over = false;
    const end = (tool) => { if (over) return; over = true; talk?.stop(); composing = null; marks.forEach((m) => m.remove()); after(!!tool); };
    const p = openPop(x, y, `<div class="jf-on"></div><textarea placeholder="What should change here?"></textarea>
      <div class="jf-note">Click other parts to point at them too.</div><div class="jf-tools" role="group" aria-label="Change it yourself"></div>
      <div class="jf-row">${SPEECH ? '<button class="jf-talk" aria-pressed="false">Talk</button>' : ""}<button class="jf-cancel">Cancel</button><button class="jf-send">Send</button></div>`, end);
    p.querySelector(".jf-on").textContent = anchor.quote ? `on "${anchor.quote}"` : `on ${anchor.selector}`;
    const ta = p.querySelector("textarea"), note = p.querySelector(".jf-note");
    for (const [label, run] of tools) {
      const b = Object.assign(document.createElement("button"), { textContent: label, onclick: () => { end(true); run(); } });
      p.querySelector(".jf-tools").appendChild(b);
    }
    const badge = (at, n) => {
      const r = at.getBoundingClientRect(), m = Object.assign(document.createElement("div"), { className: "jf-marker point", textContent: n });
      m.style.left = Math.max(2, r.left - 8) + scrollX + "px";
      m.style.top = Math.max(2, r.top - 8) + scrollY + "px";
      ui().appendChild(m);
      marks.push(m);
    };
    badge(el, 1);
    let talk = null;
    composing = { point(at) {
      if (points.length >= 8) return;
      points.push(anchorFor(at));
      const token = `[${points.length + 1}]`;
      badge(at, points.length + 1);
      if (talk) return talk.point(token);
      const before = ta.value.slice(0, ta.selectionStart);
      ta.setRangeText(`${before && !/\s$/.test(before) ? " " : ""}${token} `, ta.selectionStart, ta.selectionEnd, "end");
      ta.focus();
    } };
    const send = () => {
      talk?.stop();
      jelly.person.comment({ ...anchor, ...(points.length && { points }) }, ta.value).then(closePop, (e) => { note.textContent = e.message; });
    };
    const button = p.querySelector(".jf-talk");
    if (button) button.onclick = async () => {
      if (talk) { talk.stop(); talk = null; }
      else {
        button.disabled = true;
        talk = await listen(ta, (s) => { note.textContent = s; }, () => over, () => { talk = null; button.textContent = "Talk"; button.setAttribute("aria-pressed", "false"); });
        button.disabled = false;
      }
      button.textContent = talk ? "Stop" : "Talk";
      button.setAttribute("aria-pressed", String(!!talk));
      ta.focus();
    };
    p.querySelector(".jf-send").onclick = send;
    p.querySelector(".jf-cancel").onclick = closePop;
    ta.onkeydown = (e) => { if (e.key === "Enter" && !e.shiftKey && !e.isComposing) { e.preventDefault(); send(); } if (e.key === "Escape") { e.stopPropagation(); closePop(); } };
    ta.focus();
  }

  // Speech becomes text on this machine or not at all: a browser that would send
  // the sound to a server gets no Talk button. A share link's frame has no microphone.
  const Speech = window.SpeechRecognition || window.webkitSpeechRecognition;
  const SPEECH = may.talk && Speech && typeof Speech.available === "function" && "processLocally" in Speech.prototype;
  /** Writes what is said into `ta` until `stop`. A part pointed at lands between the words said then. */
  async function listen(ta, say, gone, ended) {
    let lang, has = "unavailable";
    const which = () => ({ langs: [lang], processLocally: true });
    try {
      // The first of the person's languages this browser can hear on this machine.
      for (lang of navigator.languages) { has = await Speech.available(which()); if (has !== "unavailable") break; }
      if (has === "unavailable") { say(`This browser cannot turn ${navigator.language} speech into text on this machine. Your system's dictation works in this field.`); return null; }
      if (has !== "available") { say(`Getting the ${lang} speech model for this browser. It is needed once…`); if (!(await Speech.install(which()))) throw new Error("the speech model did not install"); }
    } catch (e) { say(`Could not start listening: ${e.message}`); return null; }
    if (gone()) return null;
    let kept = ta.value.trim(), heard = [], tokens = [], on = true;
    const text = () => {
      const out = [...heard];
      // From the last, so a token does not shift the ones before it.
      for (const t of [...tokens].reverse()) out.splice(Math.min(t.after, out.length), 0, t.token);
      return [kept, ...out].filter(Boolean).join(" ");
    };
    const write = () => { ta.value = text(); ta.scrollTop = ta.scrollHeight; };
    const r = new Speech();
    Object.assign(r, { lang, processLocally: true, continuous: true, interimResults: true });
    r.onresult = (e) => { if (!on) return; heard = words([...e.results].map((x) => x[0].transcript).join(" ")).split(" ").filter(Boolean); write(); };
    r.onerror = (e) => { if (["no-speech", "aborted"].includes(e.error)) return; on = false; say({ "not-allowed": "The browser did not allow the microphone.", "audio-capture": "No microphone was found." }[e.error] || `Stopped listening: ${e.error}`); };
    // A long silence ends a session; what was said stays and a new one goes on.
    r.onend = () => { kept = text(); heard = []; tokens = []; if (on) { try { r.start(); return; } catch {} } ended(); };
    r.start();
    say(`Listening in ${new Intl.DisplayNames("en", { type: "language" }).of(lang)}, on this machine. Click parts while you talk.`);
    return {
      point(token) { tokens.push({ after: heard.length, token }); write(); },
      stop() { if (!on) return; on = false; r.stop(); say("Click other parts to point at them too."); },
    };
  }

  // ---- the pointer in comment mode -------------------------------------------------

  let press = null;
  const plain = (e) => may.act && !isOurs(e.target);
  for (const type of ["pointerdown", "mousedown"]) addEventListener(type, (e) => {
    if (tool || !plain(e) || !(composing || may.commenting())) return;
    // The view does not act on it, and an open comment keeps the caret.
    e.preventDefault();
    e.stopImmediatePropagation();
    if (type === "pointerdown" && e.pointerType === "mouse" && e.button === 0 && !composing && e.target !== document.body && e.target !== document.documentElement && !sealed(e.target)) press = { el: e.target, x: e.clientX, y: e.clientY };
  }, true);
  addEventListener("pointermove", (e) => {
    if (!press || tool || Math.hypot(e.clientX - press.x, e.clientY - press.y) < 7) return;
    const { el } = press;
    press = null;
    move(whole(el), true);
  }, true);
  addEventListener("pointerup", () => { press = null; }, true);
  addEventListener("dragstart", (e) => { if (press || tool) e.preventDefault(); }, true);
  addEventListener("click", (e) => {
    if (tool || !composing || !plain(e)) return;
    stop(e);
    composing.point(e.target);
  }, true);

  return { play, report, print, placeOf, partOf, compose, pointing: () => !!composing, busy: () => !!tool || dropped };
})
