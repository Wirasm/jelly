// What `jelly film` asks the page it films: where a part is, and what the page
// shows. It only reads, except that it scrolls a part into the window and gives
// it the focus. Clicks, keys and the pointer never come from here: they are the
// browser's own input, and the pointer is drawn on the film, not on the page.
(op, arg) => {
  // The page first, then inside its open shadow roots, as `jelly try` looks.
  const all = (root, sel) => [...root.querySelectorAll(sel), ...[...root.querySelectorAll("*")].flatMap((e) => (e.shadowRoot ? all(e.shadowRoot, sel) : []))];
  const page = (el) => el === document.body || el === document.documentElement;
  const sized = (el) => { const r = el.getBoundingClientRect(); return r.width > 0 && r.height > 0; };
  const visible = (el, how) => page(el) || (el.checkVisibility({ visibilityProperty: true, ...how }) && sized(el));
  const name = (el) => el.localName + (el.id ? `#${el.id}` : el.classList.length ? `.${el.classList[0]}` : "");
  const words = (s) => s.trim().replace(/\s+/g, " ");
  const active = () => { let a = document.activeElement; while (a?.shadowRoot?.activeElement) a = a.shadowRoot.activeElement; return a; };
  // Every part a selector names, or why there is none.
  const find = (sel) => { try { return all(document, sel); } catch { throw `${sel} is not a valid CSS selector`; } };
  const pick = (sel) => {
    const found = find(sel);
    if (!found.length) throw `${sel} matches nothing`;
    // A field drawn see-through over its styled twin can still be pressed.
    const el = found.find((e) => visible(e));
    if (!el) throw `${sel} is not visible`;
    return el;
  };
  // What a person reads in a part: its text, and what is typed in it.
  const reads = (el) => words([(el.matches("input, textarea, select") ? el.value : null) ?? el.innerText ?? el.textContent, ...all(el, "*").filter((e) => e.shadowRoot).flatMap((h) => [...h.shadowRoot.children].map((e) => e.innerText || ""))].join(" "));
  const inside = (x, y) => x >= 0 && y >= 0 && x < innerWidth && y < innerHeight;

  const ops = {
    // Where to press: { x, y }, with `off` when nothing can be pressed there yet.
    place({ at, x, y, scroll, target }) {
      const el = pick(at);
      if (!target && el.matches(":disabled")) throw `${at} is disabled`;
      // A link that wraps is two boxes, and the middle of both may be neither.
      const r = x == null && el.getClientRects().length > 1 ? el.getClientRects()[0] : el.getBoundingClientRect();
      const px = r.left + (x ?? r.width / 2), py = r.top + (y ?? r.height / 2);
      let off = inside(px, py) ? null : `${at} is outside the window`;
      if (!off && !target && !page(el)) {
        const hit = el.getRootNode().elementFromPoint(px, py);
        if (hit && !el.contains(hit) && !hit.contains(el) && ![...(el.labels || [])].some((l) => l.contains(hit))) off = `${at} is under ${name(hit)}`;
      }
      if (off && scroll) el.scrollIntoView({ block: "center", inline: "nearest", behavior: "smooth" });
      return { x: px, y: py, off };
    },
    // For a drop-down list, the option that `text` names, as its label or its value.
    option({ at, text }) {
      const el = pick(at);
      if (el.localName !== "select") return null;
      const option = [...el.options].find((o) => o.label === text || o.value === text);
      if (!option) throw `${at} has no option ${JSON.stringify(text)}`;
      return option.label;
    },
    chosen({ at, text }) {
      if (pick(at).selectedOptions[0]?.label !== text) throw `${at} did not take the option ${JSON.stringify(text)}`;
    },
    // Whether typing now goes to the part.
    typing({ at }) {
      const el = pick(at), a = active();
      const field = el.isContentEditable || el.matches("textarea, input:not([type]), input:is([type=text], [type=search], [type=url], [type=email], [type=tel], [type=password], [type=number])");
      if (!field) throw `${at} is not a field to type in`;
      if (el.readOnly) throw `${at} is read-only`;
      if (a !== el && !el.contains(a) && !a?.contains(el)) throw `${at} did not take the focus when it was clicked`;
    },
    // Gives the part the focus, as Tab would, unless it holds it already.
    focus({ at }) {
      const el = pick(at);
      if (page(el) || el.contains(active())) return {};
      el.focus();
      if (!el.contains(active())) throw `${at} cannot take the focus, so no key reaches it`;
      return {};
    },
    // Why each check does not hold; null for one that does.
    checks: (checks) => checks.map(({ shows, at, text }) => {
      let found;
      try { found = find(at); } catch (e) { return e; }
      const seen = found.filter((e) => visible(e, { opacityProperty: true }));
      const says = seen.filter((e) => text == null || reads(e).toLowerCase().includes(words(text).toLowerCase()));
      if (shows === says.length > 0) return null;
      if (!shows) return text == null ? `${at} is still there` : `${at} still says ${JSON.stringify(text)}`;
      if (!found.length) return `${at} matches nothing`;
      if (!seen.length) return `${at} is not visible`;
      const said = reads(seen[0]);
      return `${at} does not say ${JSON.stringify(text)}` + (page(seen[0]) ? "" : `; it says ${JSON.stringify(said.length > 80 ? said.slice(0, 80) + "…" : said)}`);
    }),
    // Ends the film on what was checked, when that is further down the page.
    look({ at }) {
      const el = pick(at), r = el.getBoundingClientRect();
      if (!page(el) && (r.bottom <= 0 || r.top >= innerHeight)) el.scrollIntoView({ block: "center", behavior: "smooth" });
    },
  };
  try { return { ok: ops[op](arg) ?? null }; } catch (e) { return { why: typeof e === "string" ? e : `the page got in the way: ${e?.message || e}` }; }
}
