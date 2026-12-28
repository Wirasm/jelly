---
name: jelly
description: Show things to the person instead of writing walls of text. Use jelly whenever a picture, a prototype, a live dashboard, a plan, a diff, a comparison or a choice between options would explain better than prose, and whenever you need the person to choose. Also use it to read what the person did or said in a jelly, to change one while it runs, or when they say "show me" or "jelly".
---

# jelly

A jelly is a live web page you make and the person uses while it runs. You see
everything they do in it, and either of you can change it at any time. It can be
anything a browser can show: a prototype, a decision with its options, a month
of their work played back, a machine they can open, a dashboard that stays.

**The page is yours.** What it looks like and what it is made of is your call,
every time. Four things are fixed:

- They can trust it: real data, real proof, what you do not know said plainly, and
  a made-up example called one.
- They react, they do not author: give them things to pick, press, move or doubt,
  never an empty field to fill.
- What they decide goes through a verb or an ask, so you hear it and they can undo it.
- You looked at it and used it before you said it was ready.

Beside this file: `reference.md` has every command in detail, read the part you
need. `craft.md` has techniques for worlds, light, motion, time and sound, read
it before you build something ambitious.

## The loop

```bash
jelly make plan --from ./plan --about "One line: why this exists"   # view.html, and if you need them verbs.js, state.json, assets/
jelly look plan                      # what it looks like, desktop and phone, and what is broken: open the png it prints
jelly try plan --click "#add"        # use it as they would; nothing is saved
jelly shape plan --view ./plan/view.html   # change it while it is open
jelly ask plan "Which one?" --option a="Small|Ships today" --option b="Whole|Two weeks" --recommend a --why "…" --at "#choice"
jelly hear --wait plan               # in the background: returns when they press Send. Then `jelly hear` says what they did
```

Work in a scratch folder, not in their repo, but run `jelly` from the repo: a
jelly belongs to that project. A new jelly appears on their jelly page by itself
(http://127.0.0.1:7878). Say its name in your reply. `jelly show plan` takes over
their screen, so only when they ask to see it.

## The page and its state

```html
<h1 id="count"></h1><button id="add">Add</button>
<script>
jelly.onState((state) => { count.textContent = state.n; });   // now, and after every change by anyone
add.onclick = () => jelly.do("add", { by: 1 });                // runs a verb
</script>
```

```js
const verbs = { add(state, args, { by, at_ms }) { state.n += args.by; } };   // verbs.js: change state, or throw to refuse
```

You run the same verbs: `jelly do plan add '{"by":1}'`. Read with `jelly state
plan /n`, write with `jelly set plan --at /n 3`. Keep in state what you both need
and what they decided; which tab is open stays in the page. Give the parts that
matter an `id`: comments, questions and hand changes point at them. CDN imports,
canvas and WebGL work. A view can change every jelly on this machine, so load
only scripts you trust.

## Make it worth looking at

Decide what they should know or decide after five seconds, in one sentence, and
make that the first and largest thing. Then take the strongest form the question
deserves, not a page of headings and cards:

| They want to know | A form that shows it |
| --- | --- |
| Where does it go wrong, or slow? | Their real history played back, so the stoppage is something they watch happen |
| What if we did it another way? | A model that first reproduces what really happened, then runs under their rule |
| How does this work? | One journey into it, driven by a real event |
| Which one should I pick? | Each option running, side by side, to use for a minute |
| Did you do it, and does it work? | Films of it being used, next to the same try failing on the version before |

Dig in the real data until it surprises you, find the one picture that is that
finding, make it rough, look, be harsh, and look again. A quick question gets a
small page.

**Their product looks like their product.** Build its screens from its own
stylesheets and markup, never from jelly's look. `jelly capture
http://localhost:3000/settings --out /tmp/shots` saves a running page as a png and
one HTML file to start from. Raspberry and the blob are jelly's own.

## Ask

Do the thinking first. Two options or more, what each gains and costs, the one you
recommend and why. `jelly decided` lists what they already settled: read it before
you ask. When seeing is easier than reading, `jelly ask NAME --spec spec.json`
shows each option with a live preview. To draw the question in your own view, put
`data-ask="a1"` on an element and call `jelly.person.answer("a1", { option: "a" })`
from it; `jelly.person.onAsk(fn)` runs when anything about it changes. When a page takes explaining, walk them
through it: `jelly ask plan "The plan in a minute" --step "#lead|We ship on Friday."
--step "#risk|This is what I am least sure of."`

## Hear

`jelly hear` lists what they did: picks, answers, comments, and changes they made
by hand. In comment mode a person can rewrite, move, resize, remove or draw on any
part of any jelly. The page already shows it; your source does not. Put it in the
view (`jelly shape`), or in the state when the text comes from there (`jelly set`),
then `jelly reply plan c4 "In the view now." --resolve`.
Their exact words are the decision. If you think it is wrong, reply with why and
leave it open.

When you cannot answer a comment without them, reply with what you know and ask
the rest with `jelly ask`, pinned to the same part.

**Taking over a jelly another agent made:** `jelly hear` and `jelly waiting` say what
the person did and what is open, `jelly decided --json` what each answer meant,
`jelly look plan` shows it, and `jelly pull plan ./plan` gives you its files to edit.
Leave the next agent a line with `jelly note plan "…"`.

In Codex use `jelly hear --wake plan` and end your turn.

## Work on their running app

When the thing to change already runs, do not rebuild it as a jelly. Put jelly on it:

```bash
jelly wrap app http://localhost:5173       # prints the address to give them
jelly look app --on /pricing               # one route, desktop and phone
jelly ask app "Which headline?" --on / --at "#hero-title" --option …
```

They use their app as normal, and comment on it or change it by hand on any route.
`jelly hear` gives the route, the words and, where the framework tells, the source
file. Make the change in the app's source, let `jelly look app --on PATH` say "in the
app now", then `jelly reply app c3 "Done" --resolve`. More in `reference.md`.

## Prove

They judge proof, not code. `jelly film` uses a page with a real mouse and ends in
a check that decides:

```bash
jelly film plan --type "#title=Tea" --click "#add" --reload --shows "#items=Tea" --out /tmp/films
jelly film http://localhost:3000/cart --width 390 --click ".add" --shows "#total=12 kr" --out /tmp/films
```

A jelly is filmed on a copy; at an address the clicks are real. Film the version
before with the same steps: if it passes there too, the check is too weak. Say
what nobody has seen work.

Never drive their own jelly page with a browser script: every click there is
recorded as the person. `try` and `film` are safe.

## Examples to start from

`jelly recipes` lists ready pages: `review` (your proof, and how you got there),
`compare` (prototypes side by side, live), `plan`, `triage`, `map`, `scope`,
`timeline`, `monitor`, `quiz`. `jelly recipes NAME` is its guide and `jelly make X
--recipe NAME --state my.json` makes one. Take one when it fits, change it freely,
and skip it when the question deserves its own form.

## When something is off

`jelly doctor` says what is wrong and the command that fixes it. `jelly ls` lists
this project's jellies. `jelly --help`
and `jelly COMMAND --help` cover the rest: live data on a timer (`feed`), a link
for another person (`share`), files (`asset`), notes for the next agent (`note`).
When `jelly hear` says this skill is behind, run `jelly update` and read it again.
