// What a person can do to a view with their own hands, in comment mode: rewrite
// a text, drag a part somewhere else, resize it, remove it, draw on it, or say
// something while pointing at several parts. No view has to be written for it.
//
// Each change is a comment: its text says it in words and its anchor carries it
// as data, so it is heard, threaded, answered, resolved and shared as one.
//
//   anchor.points  [{ selector, quote }]   other parts pointed at; `[2]` in the text is the first of them
//   anchor.hand    { do: "write", was, from, to }
//                  { do: "move", was, target: { selector, quote, was }, side: "before" | "after" }
//                  { do: "size", was, w, h }   { do: "remove", was }
//                  { do: "draw", strokes: [[x, y, x, y, …]] }   fractions of the element's box
//
// `play` makes the open ones on the page, in the order they were made, in every
// browser and in `jelly look`. The view's source is untouched: the agent takes a
// change into the view and resolves it, and it stops being played.
//
// The runtime calls this with the parts of itself it needs (see `hands` there).
(({ ui, isOurs, selectorFor, comments, openPop, closePop, setMode, reload, touches, may, redraw, fail }) => {
  const words = (s) => String(s ?? "").trim().replace(/\s+/g, " ");
  // An element's text without its spacing: the same at every width and in every
  // browser, so it tells whether a selector still finds the part it was made for.
  const print = (el) => el.textContent.replace(/\s+/g, "").slice(0, 80);
  const quote = (el) => words(el.innerText || el.textContent).slice(0, 80);
  const name = (el) => { const q = quote(el); return q ? `"${q}"` : selectorFor(el); };
  const anchorFor = (el) => ({ selector: selectorFor(el), quote: quote(el) });
  function find(selector, was) {
    let el;
    try { el = document.querySelector(selector); } catch { return null; }
    if (!el || isOurs(el) || el === document.body || el === document.documentElement) return null;
    // An id names one part, whatever it says now; a path must still lead to the same words.
    return /^#[^\s>]+$/.test(selector) || print(el) === was ? el : null;
  }

  // ---- playing the changes --------------------------------------------------

  const played = new Map(); // comment id -> { el, kind, over }; `over`: the view does not have it
  // Elements that differ from what the view made, whether played or changed just now by this person.
  const touched = new WeakSet();
  const strokesOn = [];
  let busyWith = null; // the element being changed right now, which nothing else may touch
  const open = () => comments().filter((c) => c.anchor?.hand && !c.resolved);

  const PLAY = {
    write(el, h) {
      const to = String(h.to);
      if (words(el.textContent) === words(to)) return false;
      if (words(el.textContent) !== words(h.from)) return null;
      el.textContent = to;
      return true;
    },
    move(el, h) {
      const target = h.target && find(h.target.selector, h.target.was);
      if (!target || el.contains(target)) return null;
      if ((h.side === "after" ? target.nextElementSibling : target.previousElementSibling) === el) return false;
      if (h.side === "after") target.after(el); else target.before(el);
      return true;
    },
    size(el, h) {
      const w = Math.round(+h.w), t = Math.round(+h.h);
      if (!(w > 0 && t > 0)) return null;
      const r = el.getBoundingClientRect();
      if (Math.round(r.width) === w && Math.round(r.height) === t) return false;
      setSize(el, w, t);
      return true;
    },
    remove(el) { el.style.setProperty("display", "none", "important"); return true; },
    draw: () => false,
  };
  function setSize(el, w, h) {
    if (getComputedStyle(el).display === "inline") el.style.setProperty("display", "inline-block", "important");
    for (const [k, v] of [["box-sizing", "border-box"], ["flex", "none"], ["width", `${w}px`], ["height", `${h}px`]]) el.style.setProperty(k, v, "important");
  }
  function play() {
    if (!touches || busyWith) return;
    const now = open();
    let undone = false;
    for (const [id, p] of played) {
      if (now.some((c) => c.id === id)) continue;
      played.delete(id);
      // Taken back or taken in. A newer change to the same part already replaced it.
      if (touched.has(p.el) && p.kind !== "draw" && p.el.isConnected && !now.some((c) => played.get(c.id)?.el === p.el && c.anchor.hand.do === p.kind)) undone = true;
    }
    // The page as the view made it, with the changes that are left.
    if (undone) return reload();
    for (const c of now) {
      const h = c.anchor.hand, before = played.get(c.id);
      if (!Object.hasOwn(PLAY, h.do)) continue;
      // A view may set a text again on an element it kept; anything else it draws anew.
      if (before?.el.isConnected && (h.do !== "write" || words(before.el.textContent) === words(h.to))) continue;
      const el = before?.el.isConnected ? before.el : find(c.anchor.selector, h.was);
      // `was` is the text before the change, so a text already as written is found by its new words.
      const there = el || (h.do === "write" ? find(c.anchor.selector, String(h.to).replace(/\s+/g, "").slice(0, 80)) : null);
      if (!there) { played.delete(c.id); continue; }
      const changed = PLAY[h.do](there, h);
      if (changed === null) { played.delete(c.id); continue; }
      if (changed) touched.add(there);
      played.set(c.id, { el: there, kind: h.do, over: changed || !!before?.over });
    }
    drawStrokes(now);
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
    for (const s of Array.isArray(strokes) ? strokes : []) {
      if (!Array.isArray(s)) continue;
      const line = document.createElementNS(SVG, "polyline");
      line.setAttribute("points", s.map((v, i) => (+v || 0) * (i % 2 ? r.height : r.width)).join(" "));
      svg.appendChild(line);
    }
    ui().appendChild(svg);
    return svg;
  }
  /** For `jelly look`: which open changes play over the view, which it has, and which fit nothing on it. */
  const report = () => open().filter((c) => c.anchor.hand.do !== "draw" || !played.has(c.id)).map((c) => {
    const p = played.get(c.id), id = /^#[^\s>]+$/.test(c.anchor.selector);
    // A removed part the view no longer has is a change taken in.
    const gone = c.anchor.hand.do === "remove" && id && !document.querySelector(c.anchor.selector);
    return { id: c.id, shown: p ? (p.over ? "over" : "in") : gone ? "in" : "lost" };
  });
  /** The element a comment's pin sits at: where a moved part is now, and beside a removed one. */
  function placeOf(c) {
    if (!c.anchor?.hand || c.resolved) return undefined;
    let el = played.get(c.id)?.el || null;
    while (el && !el.getClientRects().length) el = [el.nextElementSibling, el.previousElementSibling].find((s) => s?.getClientRects().length) || el.parentElement;
    return el;
  }

  // ---- making one -------------------------------------------------------------

  /** Saves a change made by hand to `el`, as `anchor` found it before the change. */
  async function keep(el, anchor, hand, text) {
    if (hand.do !== "draw") touched.add(el);
    // A second rewrite or resize of one part replaces the first.
    const first = open().find((c) => played.get(c.id)?.el === el && c.anchor.hand.do === hand.do && ["write", "size"].includes(hand.do));
    if (first && hand.do === "write") { anchor = { ...first.anchor }; delete anchor.hand; hand = { ...hand, was: first.anchor.hand.was, from: first.anchor.hand.from }; }
    try {
      await jelly.person.comment({ ...anchor, hand }, text);
      if (first) await jelly.person.resolve(first.id);
    } catch (e) { fail(e.message); reload(); }
  }
  const PLAIN = new Set(["B", "STRONG", "I", "EM", "SPAN", "CODE", "SMALL", "MARK", "U", "BR", "tspan"]);
  const writable = (el) => words(el.textContent) && [...el.querySelectorAll("*")].every((n) => PLAIN.has(n.tagName) && !n.id) && !el.matches("input, textarea, select, script, style");
  const clip = (s) => (s.length > 4000 ? s.slice(0, 4000) + "…" : s);

  function rewrite(el, x, y) {
    const anchor = anchorFor(el), was = print(el), from = words(el.textContent), kept = [...el.childNodes];
    busyWith = el;
    const p = openPop(x, y, `<div class="jf-on">New text</div><textarea aria-label="New text"></textarea>
      <div class="jf-row"><button class="jf-cancel">Cancel</button><button class="jf-send">Keep</button></div>`, () => done(false));
    const ta = p.querySelector("textarea");
    let over = false;
    function done(yes) {
      if (over) return;
      over = true;
      busyWith = null;
      const to = words(ta.value);
      if (!yes || !to || to === from) el.replaceChildren(...kept);
      else { el.textContent = to; keep(el, anchor, { do: "write", was, from, to }, `Rewrote "${clip(from)}" as "${clip(to)}"`); }
      closePop();
      setMode(true);
    }
    ta.value = from;
    ta.oninput = () => { el.textContent = ta.value; };
    ta.focus();
    ta.select();
    p.querySelector(".jf-send").onclick = () => done(true);
    p.querySelector(".jf-cancel").onclick = () => done(false);
    ta.onkeydown = (e) => { if (e.key === "Enter" && !e.shiftKey && !e.isComposing) { e.preventDefault(); done(true); } if (e.key === "Escape") { e.stopPropagation(); done(false); } };
  }

  function remove(el) {
    const anchor = anchorFor(el), was = print(el);
    closePop();
    keep(el, anchor, { do: "remove", was }, "Removed it");
    setMode(true);
  }

  /** What a tool listens to until it is over. `end` runs once, on Esc with false. */
  let tool = null;
  function begin(cursor, on, end) {
    closePop();
    setMode(false);
    tool?.end(false);
    const said = Object.assign(document.createElement("div"), { className: "jf-tool", textContent: cursor });
    ui().appendChild(said);
    const listeners = { keydown: (e) => { if (e.key === "Escape") { stop(e); finish(false); } }, ...on };
    for (const [type, fn] of Object.entries(listeners)) addEventListener(type, fn, true);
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
    const anchor = anchorFor(el), was = print(el);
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
      el.classList.remove("jf-lift");
      if (!yes || !drop) return;
      const { target, side } = drop;
      const to = { ...anchorFor(target), was: print(target) };
      if (side === "after") target.after(el); else target.before(el);
      keep(el, anchor, { do: "move", was, target: to, side }, `Moved it ${side} ${name(target)} (${to.selector})`);
    });
    busyWith = el;
    el.classList.add("jf-lift");
    ui().appendChild(line);
    line.hidden = true;
  }
  // The click a browser sends after a drag is not a click.
  function swallow() {
    addEventListener("click", stop, { capture: true, once: true });
    setTimeout(() => removeEventListener("click", stop, true), 50);
  }

  function resize(el) {
    const anchor = anchorFor(el), was = print(el), style = el.getAttribute("style"), at = el.getBoundingClientRect();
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
      if (yes) return keep(el, anchor, { do: "size", was, ...size }, `Resized it to ${size.w}×${size.h} px (was ${Math.round(at.width)}×${Math.round(at.height)})`);
      if (style === null) el.removeAttribute("style"); else el.setAttribute("style", style);
    });
    busyWith = el;
    ui().appendChild(box);
    place();
  }

  function draw(el) {
    const anchor = anchorFor(el), was = print(el), strokes = [];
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
      if (yes && drawn.length) keep(el, anchor, { do: "draw", was, strokes: drawn }, said ? `Drew on it: ${said}` : "Drew on it");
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
   *  into the anchor; `after` runs when it is sent or cancelled. */
  function compose(el, x, y, more = {}, after = () => {}) {
    const anchor = { ...anchorFor(el), ...more }, points = [], marks = [];
    const whole = el === document.body || el === document.documentElement;
    const tools = whole ? [] : [writable(el) && ["Rewrite", () => rewrite(el, x, y)], ["Move", () => move(el)], ["Resize", () => resize(el)],
      ["Draw", () => draw(el)], ["Remove", () => remove(el)]].filter(Boolean);
    let over = false;
    const end = () => { if (over) return; over = true; talk?.stop(); composing = null; marks.forEach((m) => m.remove()); after(); };
    const p = openPop(x, y, `<div class="jf-on"></div><textarea placeholder="What should change here?"></textarea>
      <div class="jf-note">Click other parts to point at them too.</div><div class="jf-tools" role="group" aria-label="Change it yourself"></div>
      <div class="jf-row">${SPEECH ? '<button class="jf-talk" aria-pressed="false">Talk</button>' : ""}<button class="jf-cancel">Cancel</button><button class="jf-send">Send</button></div>`, end);
    p.querySelector(".jf-on").textContent = anchor.quote ? `on "${anchor.quote}"` : `on ${anchor.selector}`;
    const ta = p.querySelector("textarea"), note = p.querySelector(".jf-note");
    for (const [label, run] of tools) {
      const b = Object.assign(document.createElement("button"), { textContent: label, onclick: () => { end(); run(); } });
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
    if (type === "pointerdown" && e.pointerType === "mouse" && e.button === 0 && !composing && e.target !== document.body && e.target !== document.documentElement) press = { el: e.target, x: e.clientX, y: e.clientY };
  }, true);
  addEventListener("pointermove", (e) => {
    if (!press || tool || Math.hypot(e.clientX - press.x, e.clientY - press.y) < 7) return;
    const { el } = press;
    press = null;
    move(el, true);
  }, true);
  addEventListener("pointerup", () => { press = null; }, true);
  addEventListener("dragstart", (e) => { if (press || tool) e.preventDefault(); }, true);
  addEventListener("click", (e) => {
    if (tool || !composing || !plain(e)) return;
    stop(e);
    composing.point(e.target);
  }, true);

  return { play, report, placeOf, compose, pointing: () => !!composing, busy: () => !!tool };
})
