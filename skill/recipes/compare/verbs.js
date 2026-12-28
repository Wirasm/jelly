// A wall of versions, each a running page. The person picks one.
const verbs = {
  pick(state, { id }, { by, at_ms }) {
    if (!(state.versions || []).some((v) => v.id === id)) throw new Error(`no version ${id}; there are: ${(state.versions || []).map((v) => v.id).join(", ")}`);
    state.picked = { id, by, at_ms };
  },
  unpick(state) { state.picked = null; },
};
