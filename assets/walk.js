// A walkthrough: the agent points at one part of the view at a time and says
// something about it. It is a seen ask with `steps` ({ at: selector, say }), so
// it waits on the person and reaches them as any ask does, and getting to the end
// answers it. At any step the person can say something; that is a comment on the
// step's part, with `anchor.walk` naming the ask and the step.
//
// The runtime calls this with the parts of itself it needs (see `walk` there).
(({ app, onRoute, ui, isOurs, compose, may, closePop, popped, redraw }) => {
  // Only voices on this machine: another would send the words to a server.
  const synth = window.speechSynthesis;
  const voice = () => {
    const local = (synth?.getVoices() || []).filter((v) => v.localService);
    const want = (document.documentElement.lang || navigator.language).toLowerCase(), base = want.split("-")[0];
    return local.find((v) => v.lang.toLowerCase() === want) || local.find((v) => v.lang.toLowerCase().split("-")[0] === base);
  };
  // Chrome loads them after the first call, when a card may already be drawn.
  synth?.getVoices();
  synth?.addEventListener?.("voiceschanged", () => redraw());
  let now = null; // { ask, i, aloud, card, light }
  const left = new Map(); // ask id -> the step it was closed at, to go on from there
  let turn = 0;
  let speaking = false;
  // The browser has one voice for all its tabs, so only our own words are cut off.
  const hush = () => { if (speaking) synth.cancel(); speaking = false; };
  const partOf = (step) => { try { const el = document.querySelector(step.at); return el && !isOurs(el) && el.getClientRects().length ? el : null; } catch { return null; } };

  function start(ask, aloud) {
    end();
    closePop();
    const light = Object.assign(document.createElement("div"), { className: "jf-light" });
    const card = Object.assign(document.createElement("div"), { className: "jf-walk" });
    card.setAttribute("role", "dialog");
    card.setAttribute("aria-label", ask.title);
    card.innerHTML = `<div class="jf-walk-say" aria-live="polite"></div><div class="jf-row"><span class="jf-walk-at"></span>
      ${may.act ? '<button data-go="say">Say something</button>' : ""}<button data-go="back">Back</button><button class="jf-send" data-go="next"></button><button data-go="end" aria-label="Close the walkthrough">✕</button></div>`;
    card.onclick = (e) => { const go = e.composedPath()[0].closest("[data-go]")?.dataset.go; if (go) ({ say, back: () => step(-1), next: () => step(1), end })[go](); };
    ui().append(light, card);
    now = { ask, i: left.get(ask.id) || 0, aloud, card, light };
    show();
  }
  function end() {
    turn++;
    hush();
    if (now) left.set(now.ask.id, now.i);
    now?.card.remove();
    now?.light.remove();
    now = null;
  }
  function step(by) {
    const { ask, i } = now;
    if (i + by >= ask.steps.length) {
      end();
      left.delete(ask.id);
      if (may.act && !ask.answer) jelly.person.answer(ask.id, {}).catch(console.error);
      return;
    }
    now.i = Math.max(0, i + by);
    show();
  }
  function show() {
    const { ask, i, aloud, card } = now, s = ask.steps[i], el = partOf(s), mine = ++turn;
    card.querySelector(".jf-walk-say").textContent = s.say;
    card.querySelector(".jf-walk-at").textContent = `${i + 1} of ${ask.steps.length}${el ? "" : " · this part is not on screen now"}`;
    card.querySelector('[data-go="back"]').disabled = i === 0;
    const next = card.querySelector('[data-go="next"]');
    next.textContent = i + 1 === ask.steps.length ? "Done" : "Next";
    next.focus({ preventScroll: true });
    el?.scrollIntoView({ block: el.getBoundingClientRect().height > innerHeight * 0.6 ? "start" : "center" });
    place();
    hush();
    if (!aloud) return;
    const u = new SpeechSynthesisUtterance(s.say);
    u.voice = voice();
    if (u.voice) u.lang = u.voice.lang;
    // Goes on by itself, but the last step waits: Done is the person's to press.
    speaking = true;
    u.onerror = () => { if (turn === mine) speaking = false; };
    u.onend = () => setTimeout(() => { if (turn === mine) speaking = false; if (turn === mine && now && now.i + 1 < ask.steps.length) step(1); }, 500);
    synth.speak(u);
  }
  /** Lights the step's part and sets the card below it, or above, or over the bottom of the page. */
  function place() {
    if (!now) return;
    // The app went to another page.
    if (!onRoute(now.ask)) return end();
    const { card, light } = now, el = partOf(now.ask.steps[now.i]);
    const r = el?.getBoundingClientRect(), h = card.offsetHeight, w = card.offsetWidth, W = document.documentElement.clientWidth;
    light.hidden = !r;
    if (r) light.style.cssText = `left:${r.left - 6}px;top:${r.top - 6}px;width:${r.width + 12}px;height:${r.height + 12}px`;
    const below = r && r.bottom + 14 + h < innerHeight, above = r && r.top - 14 - h > 0;
    card.style.top = `${below ? r.bottom + 14 : above ? r.top - 14 - h : innerHeight - h - 12}px`;
    card.style.left = `${Math.max(8, Math.min(r ? r.left : (W - w) / 2, W - w - 8))}px`;
  }
  function say() {
    const { ask, i, aloud, card, light } = now, el = partOf(ask.steps[i]) || document.body, r = card.getBoundingClientRect();
    turn++;
    hush();
    card.hidden = light.hidden = true;
    const here = now;
    compose(el, r.left, Math.min(r.top, innerHeight - 220), { ...(!partOf(ask.steps[i]) && { selector: ask.steps[i].at, quote: "" }), walk: { ask: ask.id, step: i + 1 } }, (tool) => {
      if (now !== here) return;
      // Changing the part by hand needs the page: the walkthrough starts again at this step.
      if (tool) return end();
      card.hidden = false;
      // Aloud, it waits here: the person had something to say about this step.
      now.aloud = false;
      show();
      now.aloud = aloud;
    });
  }
  addEventListener("scroll", place, true);
  addEventListener("resize", place);
  addEventListener("keydown", (e) => {
    const field = e.composedPath()[0];
    // In an app, keys are the app's unless the card has the focus.
    if (app && !isOurs(e.target)) return;
    if (!now || now.card.hidden || popped() || field.isContentEditable || field.matches?.("input, textarea, select") || e.metaKey || e.ctrlKey || e.altKey) return;
    const go = { // Not past the end: Done answers the ask, so it is pressed on purpose.
      ArrowRight: () => now.i + 1 < now.ask.steps.length && step(1), ArrowLeft: () => step(-1), Escape: end }[e.key];
    if (!go) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    go();
  }, true);
  return { start, place, aloud: () => !!voice(), missing: (ask) => (ask.steps || []).filter((s) => !partOf(s)).map((s) => s.at) };
})
