# review

**Use when** the person has to judge work you did. They judge the proof and how you got there, not the code.

They cannot see your work happen, and "tests pass" is your word. So show it
happening, show where it failed on the way, and say what nobody has seen work.
The code is one link at the bottom.

This page is one form for that: a contact sheet of films, with your route as a
line that climbs from version to version. Use it, change it, or make a better
one. What a review must do, in any form:

1. **Lead with the verdict**, and put what is not proven beside the decision.
2. **Proof they can see.** A film of it being used, the two screens, the command
   with its real output. A check decides whether it worked, not you.
3. **The same proof on the version before.** A film that also passes on the old
   version proves nothing. Watching it fail there is what makes it proof.
4. **The way there, from the record**: git, your own session log, the test runs.
   Where you were wrong, what found it, what changed. Not a tidy story.
5. **How each proof could be wrong**, and what more would convince them, as
   things they can press.

```bash
jelly make review --recipe review --state state.json --about "Review: <the outcome>"
jelly asset review first-drag.webm now-drag.webm      # the films
jelly look review && jelly try review --click "[data-film]" --click "[data-want]"
```

## State

| Key | What goes in it |
| --- | --- |
| `lead`, `sub` | The verdict in one sentence. Then what the work is for and how the proof was made. |
| `stops[]` | The versions on the way, oldest first: `id`, `when` ("After 18 minutes"), `did` ("An agent attacked it"), `found` (what was wrong and what found it). |
| `claims[]` | What should be true for the person: `id`, `say`, `how` (what is done, and what counts as passed), `wrong` (how this could still be wrong), `more[]` (what would convince them), and `proof`. |
| `claims[].proof` | By stop id: `{"ok": false, "why": "the words left the card behind", "film": "v1-drag.webm"}`. `film`, `image` or `output` (text). A stop you did not try it on has none, and says so. |
| `unseen[]` | What nobody has seen work: `id`, `say`, `how`, `more[]`. They sit among the films as blank frames. |
| `ask`, `options[]`, `recommend` | The decision: `id`, `label`, `note`. |
| `code` | `{"label", "href"}`. |

## Filming

`jelly film` uses the real thing with a real mouse, records it and ends in checks:

```bash
jelly film http://localhost:3000/board --drag "#card=#done" --reload --shows "#done=Card" --out films --name now-drag --json
```

What it prints is the `proof`: `ok`, `why` and `film`. Add the file with `jelly
asset`. Exit 3 means it was filmed and failed, which is what you want of the
version before: build that commit in a worktree, run it on another port and film
the same steps there, on the same data as it was before any film. A film that passes on both proves nothing; make the check
say what was broken. A change to a jelly needs no address: `jelly film NAME`
films a copy. `jelly film --help` has the steps.

For work with no screen, `output` is the film: the command and what it printed,
before and after.

Watch the films yourself. One made for this recipe showed a pin that ignored
presses, which 27 passing checks had not.

## What you hear

- `doubt {"id", "want"}`: they are not convinced, and what would do it. Get that
  proof, then `jelly do review prove '{"id":"drag","stop":"v5","proof":{"ok":true,"film":"phone-drag.webm"},"note":"On a phone"}'`.
  `prove` also turns something `unseen` into a claim, and `ok: false` is an answer too.
- `decide {"id"}`, which also presses Send. Do it, then `jelly do review done '{"note":"Merged as 3f2a1c."}'`.
- A new version on the way: `jelly do review stop '{"id","when","did","found"}'`.

Reviewing someone else's change works the same way: `stops` are the base and
their branch, and each claim comes from what the change says it does.
