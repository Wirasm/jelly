# compare

**Use when** the person has to choose between prototypes, takes or designs by using them. Every version runs live on one wall, side by side.

Each version is a page of its own, made any way you like. The wall adds only
what comparing needs: all of them at once, one large with the others beside it,
or all in the same place so that what differs jumps out (Flip); desktop or phone
size; every version moved to the same moment with one press; comment and pick.

```bash
jelly make invite-inline --from ./inline      # each version is a jelly, with its own state and verbs
jelly make invite-sheet --from ./sheet
jelly make invite --recipe compare --state state.json --about "Inviting a teammate: two takes"
jelly look invite && jelly try invite --click "#v-sheet .pick"
jelly hear --wait invite                      # in the background: wakes you when they pick
```

```json
{ "question": "Which way to invite a teammate?", "size": "desktop",
  "recommend": "inline", "why": "Two steps instead of three, and the list stays in view.",
  "moments": [{ "id": "empty", "label": "Nobody invited" }, { "id": "sent", "label": "Sent" }],
  "versions": [{ "id": "inline", "label": "Inline row", "note": "The form is a row in the list", "src": "shop:invite-inline" },
               { "id": "sheet", "label": "Sheet", "note": "The form slides over the list", "src": "shop:invite-sheet" }] }
```

- `src` is a jelly's full id, a page added with `jelly asset` (`assets/a.html`,
  as in the example) or an address. Make it a jelly when you want comments: a
  comment lands on that jelly, on the part they clicked, and `jelly hear` has it.
  `jelly shape` one version and it changes on the wall. A wall of other jellies
  works on this daemon, not on a share link: share the versions themselves.
- `moments` is what makes a comparison fair: the same situation in every version.
  A page is brought to a moment by its address, `#sent`; listen for `hashchange`
  and read `location.hash` on load. Pick the moments that decide it, such as the
  empty state, the error and the crowded one, not the steps of a tour.
- Versions that differ in one idea each teach more than three polished cousins.
  Say that idea in `note`. Include the one you would not have built.
- When the versions are for the person's product, they are made of the product:
  its stylesheets, its markup, `jelly capture` of the real screen.

You hear `pick {"id":"sheet"}`. Which version, size or moment they look at stays
in their tab.
