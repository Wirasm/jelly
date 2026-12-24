// A review of proof. The agent fills in claims, stops and films; the person doubts and decides.
const claim = (state, id) => {
  const c = [...(state.claims || []), ...(state.unseen || [])].find((c) => c.id === id);
  if (!c) throw new Error(`no claim ${id}; there are: ${[...(state.claims || []), ...(state.unseen || [])].map((c) => c.id).join(", ")}`);
  return c;
};
const verbs = {
  // ---- the person ----
  // Not convinced by one claim, and what would convince them.
  doubt(state, { id, want }, { by, at_ms }) {
    const c = claim(state, id);
    c.doubt = { want: String(want || "").trim() || "Show me more", by, at_ms };
    state.decision = null;
  },
  trust(state, { id }) { claim(state, id).doubt = null; },
  decide(state, { id }, { by, at_ms }) {
    if (!(state.options || []).some((o) => o.id === id)) throw new Error(`no option ${id}`);
    state.decision = { id, by, at_ms };
  },
  reopen(state) { state.decision = null; },

  // ---- the agent ----
  // New proof for a claim at a stop: { id, stop, proof: { ok, why, film | image | output } }. Answers its doubt.
  prove(state, { id, stop, proof, note }, { by, at_ms }) {
    if (!proof || typeof proof.ok !== "boolean") throw new Error("proof needs ok: true or false");
    if (!(state.stops || []).some((s) => s.id === stop)) throw new Error(`no stop ${stop}`);
    let c = claim(state, id);
    // Something nobody had seen work is a claim like the others once it is shown.
    if (state.unseen?.includes(c)) { state.unseen = state.unseen.filter((u) => u !== c); state.claims.push(c); }
    (c.proof ||= {})[stop] = proof;
    if (c.doubt) c.answered = { want: c.doubt.want, note: note || "", by, at_ms };
    c.doubt = null;
  },
  // One more stop on the way: { id, when, did, found }.
  stop(state, s) { if (!s.id || !s.did) throw new Error("a stop needs id and did"); state.stops.push(s); },
  done(state, { note }, { by, at_ms }) { state.done = { note: note || "", by, at_ms }; },
};
