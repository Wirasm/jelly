---
name: jelly
description: Show things to the person instead of writing walls of text. Use jelly whenever a picture, a prototype, a live dashboard, a plan, a diff, a comparison or a choice between options would explain better than prose, and whenever you need the person to choose. Also use it to read what the person did or said in a jelly, to change one while it runs, or when they say "show me" or "jelly".
---

# jelly

A jelly is anything a browser can be, made by you for one person and alive while
they use it: a place, a machine they can open, a month of their work played back,
a decision they can live through before they make it, a prototype, a plan. Every jelly appears on the person's jelly page at
http://127.0.0.1:7878. They click it, answer your questions and comment on any
part of it, and you hear all of it.

**The page is yours.** What it looks like, how it is laid out, what it is made
of and what a person can do in it is your call, every time. Nothing in this
guide is a template to fill in. What is fixed is short:

- They can trust it: real data, real proof, and what you do not know said plainly.
- They react, they do not author: give them things to pick, press, move or doubt,
  never an empty field to fill.
- What they decide goes through a verb or an ask, so you hear it and they can undo it.
- You looked at it, and used it with `jelly try`, before you said it was ready.

Everything else here is what has worked. Break it when you have something better.

**A prototype looks like their product, not like jelly.** When you show a
feature, a screen or a flow for the person's project, build it from that
project's own stylesheets, tokens, components and markup. Read its DESIGN.md or
component code first. jelly has no component library on purpose; what it gives
you is a wall, the `compare` recipe, that runs your versions side by side.

When the product is running, start a mock from its real screen:

```bash
jelly capture http://localhost:3000/settings --out /tmp/shots --name settings   # settings.png, and settings.html: the page as one file, styles inline, nothing that runs
```

Read the png to see what is there. Change the HTML to show your proposal and
use it as a preview, an exhibit or a version in `compare`, so the person judges
the change on the screen they know. The page is loaded with no login, and its
pictures and fonts stay at the product's addresses.

**What is jelly's looks like jelly.** jelly has one stylesheet for its own
parts: the Comment and Send buttons, the pins, the stack of questions, the jelly
page, and the frames and tools in the recipes. Raspberry and the blob are
jelly's, so a person can tell jelly's part from the jellyware at a glance. Use
it only for what is jelly's:

- A page you make that is not the person's product (a plan, a report, a board)
  has a look of its own: see "What a good jelly is". Raspberry and the blob
  stay jelly's. When you want jelly's own neutral page, write
  `<html class="jy">` and use the tokens, `var(--jy-page)`, `var(--jy-card)`,
  `var(--jy-ink)`, `var(--jy-muted)`, `var(--jy-line)`, `var(--jy-good)`,
  `var(--jy-warn)`, `var(--jy-bad)`; they follow light and dark by themselves.
  That is a choice, not the default.
- A frame around the person's product: put it in a shadow root with
  `<style>${jelly.css}</style>` and build it from `jy-bar`, `jy-chip`,
  `jy-btn`, `jy-action` (the one thing to press), `jy-tag`, `jy-dot` and
  `jy-mark` (the blob). The product's screens get none of it.
- Never use raspberry or the blob inside the person's product.

**Show, then let them react.** Do the thinking first: lay out the options, what
each gains and costs, what each looks like, and which you recommend and why.
Give at least two options, three or more when you can; a recommendation without
alternatives or a reason is refused. Never hand the person an empty question.

The first `jelly` command starts the daemon if it is not running. `jelly use
ADDRESS` saves another machine's daemon for every command on this one; `--url`
and `JELLY_URL` override it per command or shell. The jelly page is then at that
address. A daemon on another machine answers only at the address its person
gave it with `jelly trust`. While another daemon is in use, jelly never starts
one here: if it does not answer, say so; do not start one yourself. `jelly use`
prints the daemon in use and where it came from.
The png paths `look` and `try` print are on this machine either way.

When something about jelly does not work, run `jelly doctor`: one line per
check, each failing line with the command that fixes it. `jelly update` installs
the latest release and writes this skill again. Read it again afterwards, and
whenever `jelly hear` says your skill is behind: commands and `window.jelly`
may have changed.

## Choose the form before the layout

You can draw, model, animate, simulate, compose sound and write shaders, all in
code, in one page. A page of headings, cards and a chart is the form you fall
into, not one you chose. Before you write any HTML, ask what would make this
person see it, and take the strongest form the question deserves:

| They want to know | A form that shows it |
| --- | --- |
| Where does it go wrong, or slow? | Play their real history back as a place, so the stoppage is something they watch happen |
| What if we did it another way? | A model of their real past that first reproduces what happened, then runs again under their rule |
| How does this work? | One continuous journey into it, driven by a real event, each part found inside the last |
| What is going on right now? | A habitat they can leave open: each thing alive, what needs them rising to the surface |
| Which one should I pick? | Each option as something to use or live in for a minute, with the consequence arriving |
| Is this right? | They predict, then the real code runs and answers |
| Did you do it, and does it work? | Films of it being used, next to the same try failing on the version before, along the route you really took |

These are not a menu. The best form is usually one that belongs to this subject
and no other. How to get there:

1. **Dig until the data surprises you.** Read the database, the log, the git
   history, the code. Keep asking why until you have one true sentence the
   person does not know. A factory's run log held this: for more than half
   of the time its work took, nothing in the whole factory was running.
2. **Find the one picture that is that sentence.** Work that floats and then
   stops, in December: a river that freezes. The picture carries the truth, or
   it is decoration. If another subject could wear it, look again.
3. **Make the whole thing rough, then look at it and be harsh.** Render it, open
   the png, and say what an art director would throw out: framing, light, what
   the eye meets first, text over noise. Fix that, and look again. Plan for six
   rounds. The first is competent; the fourth is where it becomes theirs.
4. **Let them do something in it** that a picture could not: change a rule,
   scrub time, open a part, tell you which one they want.
5. **Say how far to trust it, inside it.** A model shows how well it reproduces
   what really happened. What you measured and what you assumed look different.

`craft.md`, beside this file, holds techniques for worlds, light, motion and
sound that hold 60 frames a second. Read it before you build one.

Match the size to the question. One tap, one fact or a quick look stays small:
make it good and move on. Give something they will come back to, decide by, or
show to others what it deserves. A world with real data behind it is a quarter
of an hour to an hour of your work: say so and start, rather than offering a
lesser page.

## Whatever the form

A jelly is read before it is used. Before you write a view, write one sentence:
what the person should know or decide after five seconds with it. If you cannot
write it, you are not ready to draw.

- **Lead with that sentence.** The answer, the outcome or the decision you need
  is the first thing on the page, in words, and the largest. A title names the
  page ("Contributor leaderboard"); a lead says what is true ("Two maintainers
  merge 90% of the pull requests").
- **One thing is plainly first**, at every moment. The answer, then the evidence
  for it, then the detail for who wants it.
- **What needs the person sits beside the answer.** An ask or a pick goes where
  they read first, never at the end of the page.
- **Show where a picture is shorter.** A diagram for structure, a chart for a
  trend, a mock for a screen. A table is detail, not an opening.
- **Give it a look, on purpose.** The project's design when the jelly is about
  the project (`jelly design`). Otherwise choose: a typeface, a type scale with
  clear steps (the lead at least twice the body size), one accent, room around
  the first thing. A page of equal cards in muted grey is what you get by not
  choosing.
- **Clear before impressive.** A handsome page that hides the answer fails the
  same way as a plain one.

Then read it as the person will: `jelly look`, open the png, and say what you
take from it at a glance. If that is not your sentence, change the page.

## Make a jelly

Write three files in a scratch folder, never in the person's repo. Run `jelly`
from the repo all the same: a jelly belongs to the project you make it in, and
`jelly hear` shows the project you run it from.

- `view.html`: any page. `window.jelly` exists before your scripts run. CDN
  imports, canvas, WebGL and fetches to public APIs all work. A view runs on the
  daemon's own origin, so it and every script it loads can read and change every
  jelly in every project, as the person or as you: load only scripts you trust
  with that.
- `verbs.js`: `const verbs = { add(state, args, { by, at_ms }) { … } };`. Verbs
  are how the view and the person change state; a button in the view and you
  call the same verb. Change `state` in place or return a new one; throw to refuse. A verb runs
  at most 1 second, with no network, files or processes. Use `const verbs = {};`
  for a page that only shows.
- `state.json`: the starting state.

```bash
jelly make plan --view view.html --verbs verbs.js --state state.json --about "One line: why this exists"
jelly make plan --from ./folder        # the same three files (and assets/) from a folder
jelly do plan add '{"title":"…"}'   # run a verb; '@args.json' or - for big args
jelly set plan --at /title '"Fixed"'  # write state yourself; `jelly set plan @state.json` replaces it
jelly shape plan --view v2.html     # new view or verbs, same state; open pages keep scroll and focus
jelly undo plan                       # undo the last change to view, verbs or state
jelly state plan /items               # read state, or the part at a JSON pointer
```

In the view:

```js
// this jelly
jelly.onState((state, event) => render(state)); // now, and after every change by anyone
jelly.do("add", { title });                   // runs a verb; rejects with its error
jelly.do("pos", { x }, { quiet: true });        // the same, not counted on Send (timers, game loops)
jelly.asset("shot.png");                        // URL of a file added with `jelly asset`
// other jellies
jelly.other("plan").onState((state) => …);      // its state, live; .state is a promise, .open() shows it
// the person
jelly.person.asks;                              // asks on this jelly; open ones have no .answer or .unasked
jelly.person.onAsk(() => …);                    // now, and when asks or comments change
jelly.who(vote.by);                             // "you", another person's name, or the agent's
```

People write as `person`, or `person:<name>` once they set a name, so several
people on one jelly stay apart; in verbs, a person is
`by === "person" || by.startsWith("person:")`.

Keep in state what you and the person both need: what they decided and what you
show them. You both see the same thing, and it outlives a reshape. Make a verb
for a change you need to hear or they may want to undo. What only helps them
look around (which tab is open, which row is unfolded, where a walkthrough
stands) is not a decision: keep it in the page, or call its verb with
`{ quiet: true }` when it should outlive a reshape. Give elements stable `id`s: questions and comments point at
them, and `jelly shape` keeps the focused field and scrolled boxes by id. A
standalone jelly has a Comment button 10px from the bottom right; if a fixed
control sits there, move it with
`:root { --jelly-comment-inset: auto 10px 78px auto; }` (CSS `inset` order; set
it on `:root`, not on `body`).

On the jelly page a jelly is open full size, and keys typed in it also drive
the page: `n` (the next jelly that waits on the person), `c` and Esc. Keys typed into a field stay in the view,
and so does Enter on a button or link. On a share link the person can act on,
`c` toggles comment mode. A view that uses one of these keys itself keeps it by
calling `preventDefault()` in its `keydown` listener, only when it used the key:
an Esc that closed the view's own panel stays in the view, and the next Esc,
with nothing left to close, closes the full view.

## Look before you show

```bash
jelly look plan                     # desktop + phone, light + dark: outline, problems, one side-by-side png
jelly try plan --click "#add" --type "#title=Tea" --press "#title=Enter"   # use it; nothing is saved
jelly look plan --compare v12       # what your change did since v12; --save NAME keeps a version longer
jelly look plan --at "#chart"       # the close look: a png of that part alone at full size, wherever it is on the page
jelly look plan --text              # one width, no screenshot; --width 390 for one width with a png
jelly look plan --poster            # save a screenshot as the jelly page's thumbnail
jelly show plan                    # only when they ask to see it: opens it full size on every jelly page they have open
jelly show sketch.html             # the same for one HTML file: a jelly named `sketch`, no verbs or state
```

**`jelly show` takes over their screen, so run it only when the person asks
you to pull something up** ("show me", "open the plan"). It replaces whatever
jelly they are reading, on every jelly page they have open. A jelly you make or
change appears on their jelly page by itself, marked new, and an ask reaches
them as a notification: say the jelly's name in your reply and let them open it.
`jelly show` with no name closes the one that is open.

Run `jelly look` before you focus a jelly or ask about it, read its png, and fix
every `error` and `!` line. A png of a long page reaches you scaled down, too
small to judge type or a diagram by: look at the part you are judging with
`--at`. The `reads` line says how many words and pictures the first screen and
the whole page hold, and the smallest text: nothing to fix by itself, but a
first screen of 300 words and no picture is rarely what you meant. Problems come with a selector you can paste into
`try` and `--at`. A `failed` line means that part of the page was not checked
(the browser did not finish): look again, and report it if it keeps failing.
With `--json`, every one of these lines is in `problems`, so an empty
`problems` means the whole page was checked and nothing was found. A jelly with buttons or fields is not ready until `try` has
used one and its verb shows under `calls`: `look` only loads the page, and a
broken button looks fine until someone clicks it. Use `try`, not a browser
driver: your clicks there are never recorded as the person. An `alert`, `confirm` or
`prompt` the page opens prints as a `dialog` line; a confirm is answered OK and
a prompt cancelled. After a change, `--compare`
against the version you started from marks problems you made as `new:`.

While you rebuild a jelly the person is looking at, say so: `jelly working plan
"rebuilding the header"`, then `jelly working plan --done`.

## Film it, as proof

`try` tells you it works. A film lets the person see it: a real mouse and
keyboard, recorded, ending in checks that decide.

```bash
jelly film plan --type "#title=Tea" --click "#add" --reload --shows "#items=Tea" --out /tmp/films --name add-tea
jelly film http://localhost:3000/cart --width 390 --click ".add" --shows "#total=12 kr" --hides ".error" --out /tmp/films   # your product, on a phone, with a finger
```

- Steps run in the order given: `--click`, `--type` and `--press` as in `try`,
  `--write TEXT` (at the caret, keeping what is there), `--drag "#card=#done"`,
  `--wait SECONDS`, `--reload`. `#card@30,14` presses that spot of the part.
- Checks, at least one: `--shows` and `--hides`, each `SELECTOR` or
  `SELECTOR=TEXT`; `body=TEXT` is the whole page. CSS says order:
  `--shows "#b + #a"`.
- Exit 0 passed, 3 filmed and failed (the reason is on the first line), 1 no film.
  `--json` prints `ok`, `why` and `film`, a `proof` for the `review` recipe.
- A jelly is filmed on a copy: saving and a reload work in it, and the person's
  jelly stays as it is. At an address the clicks are real, and what they save stays: put
  the data back before you film the same steps again.
- Film the version before with the same steps. If it passes there too, the
  check is too weak: sharpen it. And watch the film before you show it.

## Ask the person

One question, pinned to the part of a jelly it is about:

```bash
jelly ask plan "Which hero?" --option bold="Bold gradient" --option quiet="Quiet white|Swaps to a plain hero" \
  --recommend quiet --why "The button stands out more" --at "#hero" --wait --timeout 300
# blocks; prints: a1 answered: quiet · "keep the button blue". Exit 2 on timeout.
jelly ask plan "Check the footer links" --seen --at "#footer"   # they answer "seen" or a word
jelly unask plan a1                                     # when it no longer applies
```

The question shows as a card in jelly's stack of questions, fixed over the
bottom of the page, and `--at` puts a pin on that element. The stack is the
plain default. When the question deserves better, draw it in the view: a
slider, a swipe deck, two buttons on the thing itself. Put `data-ask="<id>"` on
the element you draw it in and jelly leaves that ask to you:

```js
jelly.person.onAsk(() => {
  for (const a of jelly.person.asks.filter((a) => !a.answer && !a.unasked)) draw(a); // <div data-ask="${a.id}">…
});
jelly.person.answer(a.id, { option: "quiet", text: "keep the button blue" });
```

When the choice is easier to make by seeing each option, make an ask page: one
or more questions, each with two to four options side by side and a live
preview of each.

```bash
jelly ask sharing --spec spec.json --json    # prints the round and a `since` token
jelly hear --wait sharing --since seq:57 --json     # returns when they press Send; then `jelly hear` lists the answers
```

```json
{ "title": "Sharing a jelly", "context": "Why this matters, in a short paragraph.",
  "questions": [{ "id": "host", "question": "Where should shared jellies live?",
    "recommend": "relay", "why": "One sentence on why",
    "options": [{ "id": "relay", "label": "A small hosted relay", "does": "One or two sentences.",
      "gains": ["…"], "costs": ["…"], "effort": "M · two days",
      "preview": "<!doctype html>… any HTML: a mockup, an animation, a chart …" }] }] }
```

Make every preview real and different; each runs live in a sandbox. Each answer
event names its question (`args.title`), round (`args.group`, e.g. `round-1`),
`args.option` and `args.text`. An answer in words such as "none of these" means
ask a better round. Asking the same name again starts a new round and withdraws
the questions earlier rounds left open. When you acted on the answers: `jelly do sharing applied
'{"note":"Built in 3f2a1c"}'`.

The same spec on a jelly you made keeps its view: `jelly ask plan --spec
round.json` only adds the round's asks, each pinned to `#q-<question id>`, and
your view draws them (`data-ask`) with everything an option carries: `a.options[i].preview`,
`gains`, `costs`, `effort`. Use it when the questions belong inside a jelly, such
as a plan that asks in rounds and keeps what was decided. An ask you added with
`jelly ask plan "…"` stays through new rounds.

### Walk them through it

When a page takes explaining, do not write the explanation above it: point at
each part and say it there.

```bash
jelly ask plan "The plan in a minute" --step "#lead|We can ship on Friday, without login." \
  --step "#login|This is why: it fails in Safari." --step "#risk|This is what I am least sure of."
```

They start it from the stack of questions, and read or listen while each part
lights up. Three to six steps, one or two spoken sentences each, in the order
you would show it to someone at your desk; say what the page does not.
Getting to the end answers the ask with `seen`. They can stop at any step and
say something: you hear it as a comment on that part, `said at step 2 of
walkthrough a1`. `jelly look` marks a step whose part is not on the page.

### What they already decided

`jelly decided` lists every answered ask in this project, newest first, with the
option picked and their words, and every change they made by hand. Read it before you ask: a question they have
answered costs them more than the one you save by guessing right. It covers
jellies that still exist.

## Hear the person

```bash
jelly hear                  # what they did in this project since you last asked
jelly waiting               # asks that wait on them, and their comments, which wait on you
jelly reply plan c3 "Split it into two steps." --resolve   # done; without --resolve the thread stays open
jelly reply plan c3 "Split it into three steps." --edit    # your last reply on c3 was wrong: they see this text instead, marked edited
jelly unreply plan c3                                      # take your last reply on c3 back
jelly hear --wait plan              # returns when they press Send in plan: they are done for now
jelly hear --wait plan --every --since seq:42 --timeout 60 --json   # returns on the first change by anyone but you
jelly hear --wake plan              # Codex: returns at once; their Send starts your next turn
```

**They change the page themselves.** In comment mode a person can rewrite a text,
drag a part elsewhere, resize it, remove it or draw on it, in any jelly, with
nothing for you to build. Each is a comment that says what they did, marked
`by hand`:

```
plan: commented c4 on #cta "Buy": Moved it before "Reviews" (#reviews) · by hand (move)
plan: commented c5 on #lead "Old title": Rewrote "Old title" as "New title" · by hand (write)
plan: commented c6 on #login "Login": put this under [2] and make it smaller · [2] is #risk "Risks"
```

- The page already shows it, to everyone and in `jelly look`, but your view does
  not have it. Put it in the source (or in the state, when the text comes from
  there), `jelly shape`, then `jelly reply plan c4 "In the view now." --resolve`.
  In that order: resolving first shows the old page again. `jelly look` has a
  `by hand` line with what the view still lacks and what you can resolve, and a
  `!` line for a change whose part you reworded or removed, which the page no
  longer shows: take it in from its words.
- It is a decision about that part, not a hint. Keep their exact words. Ask what
  follows from it: a renamed button is usually renamed in the code too.
- When you think it is wrong, reply with why and leave it open. Do not resolve
  it to make it go away.
- A drawing is in the png: `jelly look plan --at "#login"`.
- `[2]` in a comment is another part they clicked while writing or talking.
  Spoken text can hold a misheard word; the parts are exact.

A question in a comment is done when you answered it: reply with `--resolve`.
They still see the answer, and a word back opens the thread again. Leave a
thread open only while you need something from them.

Correct a wrong reply with `--edit` rather than a second reply, so the person
reads one answer. `--edit` and `unreply` reach the last reply on that thread
written under your name (`JELLY_AS` or `--as`), and are refused when there is none.

`jelly hear` prints one line per thing the person did, except that many calls
of one verb by one person on one jelly show as one line, where the last call
falls: `ana pos ×212, last {"progress":0.84}`. A game or a slider can call a
verb several times a second. To follow each call as it happens, stream
`jelly events NAME`.

**Let them hand the turn back.** Once the person has done anything in a jelly,
it shows a Send button with a count ("3 changes · Send"). They work through the
jelly, press it once, and a waiting `jelly hear --wait` returns. Start that wait
in the background before you end your turn and it wakes you; then run `jelly
hear` for what they did. In Codex nothing keeps running after your turn, so
run `jelly hear --wake plan` and end your turn: the daemon queues a message to
your session when they press Send. Do not wake on every click: use `--every` only for a
jelly where each change matters at once. A view can draw its own button: mark it
`data-send`, call `jelly.person.send()`, and read `jelly.person.unsent` (or
`jelly.person.onUnsent(fn)`). A view sends by itself when an action is the
decision, as the compare recipe does on a pick. Every verb call a person's page
makes counts toward Send, and the count should read as what they decided. A call
that is not a decision (looking around, a timer, a game reporting positions)
passes `{ quiet: true }` as the third argument of `jelly.do`; it still changes
state and reaches `jelly hear`. jelly's button sits bottom left
and moves up when it would lie on one of the view's buttons, links or fields.
Place it yourself with `:root { --jelly-send-inset: auto auto 78px 10px; }`.

**Know if anyone is looking.** `jelly look` has a `screen` line, and `ask` and
`show` say when nobody has the jelly open. Then `jelly open plan` opens it in
their browser and prints the address: say so in the terminal instead of waiting
on a page nobody sees. If `ask` says their
browser showed a notification, the person has been told: wait for the answer.

A question the person asks about a whole jelly arrives like a comment, marked
"on the whole jelly"; answer it with `jelly reply`, and they read it in that jelly's header.

`ask`, `do` and `shape` print `since seq:N`; pass it to `hear --wait
--since` to catch anything after your change. `hear --wait` exits 2 on timeout,
with nothing on stdout. With `--json` it prints the one event that ended the
wait: `jelly`, `kind`, `by`, and `seq` (wait again from there with `--since
seq:N`). A Send has `kind` `send` and the number of changes it hands back in
`args`. With `--every` it is the first change: a `do` with `verb` and `args`,
an `answer` with `args.id`, `args.option` and `args.text`. It holds no state;
read that with `jelly state NAME`. In a
script, add `--json` instead of parsing text. `hear` takes it only with
`--wait`; `feed` takes it and prints text; `share`, `unshare`, `pr`, `asset`, `pull`, `dev`, `design`,
`recipes`, `open`, `relay`, `takedown`, `trust`, `serve`, `setup` and `update` refuse it.

**Put the decision where the code is.** When the jelly settled something about
a pull request, post it there:

```bash
jelly pr plan --dry-run     # prints the comment and where it would go; posts nothing
jelly pr plan               # posts it on the current branch's pull request
jelly pr plan 42            # or on that one: a number, a URL or a branch
```

The comment lists each answered ask with the option picked, who picked it and
their words, the asks still open, the comments with your replies, the view-only
link if you shared one with `jelly share plan --link`, and the page as text.
Read the dry run first: everyone with access to the pull request reads it.
Running it again replaces your earlier comment. It goes through `gh` as the
person, and has no screenshot.

If several agents share the jelly page, set `JELLY_AS=<your name>` so each has
its own inbox and its changes are attributed. `--mine` on `hear` or `waiting`
shows only your jellies; plain `jelly hear` is where you hear the person act on
a jelly another agent made.

## Recipes, for routine work

Ready pages for jobs that come back every day and should look the same each time.
They are the floor, not the ceiling: when the question deserves a form of its own,
do not start from one. Read the guide, make the jelly with your own state, and
change the view and verbs as the job needs.

```bash
jelly recipes                                  # each recipe and when to use it
jelly recipes plan                             # its guide: the state it expects, its verbs
jelly make plan --recipe plan --state my.json --about "Plan: …"
jelly recipes plan --out /tmp/plan             # its files, to edit; then jelly make plan --from /tmp/plan
```

- `review`: the person must judge work you did. Your proof as films they can
  doubt, and how you got there: each version on the way and what broke it.
  No diff to read.
- `plan`: work with more than three steps. A live track they can
  reorder, veto or gate while you work.
- `triage`: ten to a hundred items to agree on. You sort them into
  lanes; they correct the ones you were unsure of.
- `map`: how a system fits together. Layers, nodes, wires and traces
  that play step by step.
- `scope`: a tradeoff between many parts. Items in or out, levers, and a
  date and capacity bar that move as they play.
- `timeline`: why something happened. Evidence on a time axis,
  competing explanations, and they say which they believe.
- `monitor`: something that runs for minutes or hours. Live charts fed by
  `jelly do`, with pause, stop and limits your loop obeys.
- `compare`: prototypes, takes or designs to choose between. Every version
  is a page of its own, made any way you like, live on one wall: side by side,
  large, flipped in place, all at the same moment.
- `quiz`: several people answer in rounds against a clock while you run it.
  Join by name, vote, reveal, scores; you write later rounds from the answers.

## More

```bash
jelly ls                         # this project's jellies; --all for every project
jelly move plan launch           # the jelly is launch:plan now; "" for no project
jelly project                    # every project and how many jellies it holds
jelly project launch             # an empty project, to move jellies into
jelly project demo --move launch # rename it, or merge it into launch: every jelly in it is launch:name now
jelly project launch --rm        # remove it; it must hold no jelly
jelly find three issues          # the person named a jelly loosely: which one, and its state
jelly serve --temp               # a throwaway daemon (free port, fresh home); use its URL as JELLY_URL
jelly trust https://mini.example.ts.net   # on the daemon's machine: it also answers requests that come by that address, behind the person's proxy; "" trusts none
jelly use https://mini.example.ts.net     # on the other machines: every jelly command there uses that daemon; "" goes back to this machine's
jelly pull plan ./plan           # the full jelly into a folder: view.html, verbs.js, state.json, assets/
jelly dev plan ./plan            # shape the jelly on every save in that folder
jelly asset plan shot.png demo.mp4   # files beside the jelly; the view uses assets/shot.png
jelly asset plan --rm shot.png       # remove one
jelly note plan "Cards move next→doing→done; the person decides."   # for the next agent
jelly feed prs refresh --every 120 -- gh pr list --json number,title   # the daemon runs it on a timer and passes the JSON to the verb
jelly feed prs --rm              # `jelly feed` lists feeds; `jelly look prs` says how the last run went
jelly share plan                 # one read-only HTML file, state and assets baked in; prints where
jelly share plan --to ana@example.com   # a live link for Ana: she uses it from her phone, you hear person:ana@example.com
jelly share plan --link          # a live view-only link: anyone watches, nobody acts
jelly share quiz --pin           # a room on a call: a 6-digit PIN and a join page; people type it with their email
jelly share race --pin           # while that PIN works: race joins the same room, no new PIN; people in it open race with one tap
jelly share plan --to ana@example.com --days 7   # links work for a day unless you say more; sharing again makes it last longer
jelly unshare quiz --pin         # ends the PIN for its whole room; people already in stay; the next --pin makes a new one
jelly unshare plan --to ana@example.com # only Ana's links stop (PIN joiners too); `jelly unshare plan` stops them all
jelly takedown <link>            # a reported share on your relay, by its link or share id: deleted there, every link stops
jelly design                     # the repo's DESIGN.md; views can link /p/<project>/design.css
jelly keep plan                  # keep it; jellies nobody keeps are archived after a quiet week and removed 30 days later
jelly unkeep plan                # stop keeping it
jelly rm plan
```

Through a link, one change (a verb call with its args, an answer, a comment)
holds at most 64 KB, and a comment, reply or answer 10,000 characters; more is
refused with a message for the person. Keep what a shared view sends small:
an id and a few fields, not a drawing or a file.

A jelly's full name is `project:name`; the project is the git repo you run in
(or `--project`). The person can move a jelly to another project on the jelly
page, which changes its name: when a name you remember is gone, `jelly find`
it. A short name means a jelly of the project you are in, in the CLI and in
`jelly.other`; outside a project, the jelly with no project. For any other
jelly, use the full name; a jelly with no project is reached from a repo with
`--project ""`. A short name that only another project has is refused with the
full name to use.

A project is only a name. You are in the one named after your repo unless you
say otherwise, and you can work in any other:

```bash
jelly --project hiring make plan --from ./scratch --about "…"   # hiring:plan, from any repo
jelly do hiring:plan add '{"title":"…"}'    # a full name works from anywhere
jelly --project hiring hear                   # what the person did in hiring
```

Plain `jelly hear` covers your repo's project only, so after you make a jelly in
another project, hear it with `--project` or wait on it by its full name.

Live data: verbs have no network, so push it in from your turn, a script or a
loop with `jelly do`.
