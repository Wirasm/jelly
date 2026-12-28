# Craft: making a world in one page

Techniques that held up in real jellies. Take what the piece needs.

## Getting to the picture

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

A world with real data behind it is a quarter of an hour to an hour of your work:
say so and start, rather than offering a lesser page.

## Seeing your own work

- Give the view a way to stand still: `?at=16500` jumps to a moment and stops the
  clock. Then one script takes the same four moments after every change, and you
  compare like with like. Without it you only ever see the opening second.
- Shoot with the real GPU, in motion and at rest, and open every image. Crop to
  the part you are judging. Also shoot the ugliest moment: the empty one, the
  crowded one, the phone.
- Judge in this order: what does the eye meet first, is the whole story in frame,
  does text sit on something quiet, is there one light, and only then details.
- Move the camera before you add anything. Most weak first renders are a good
  scene seen from the wrong place.

## Light and depth without cost

- One key light with a direction, one ambient far darker than feels safe, and
  small warm sources that matter. Darkness is what makes them glow.
- Glow needs no bloom pass: an additive quad at each light with two exponentials
  (`exp(-d*d*7.) + exp(-d*3.2)`), and a second one flat on the ground or water.
- Put the few real light positions in a uniform array and let every material add
  them. Snow, wood and water then belong to one scene.
- Something translucent glows from inside: brighten by how close the line of sight
  passes to a point in it, not by its surface.
- Give one colour one meaning (this needs you; this is your click) and use it
  nowhere else. The eye follows it without a label.
- Fog to the sky's own colour gives distance and hides where the ground ends.
- Procedural surfaces: a height function used both for the mesh and to place
  things on it; noise in the shader for grain; Voronoi cell edges for cracks.
- A phone is not a narrow desktop. Turn the camera: a river that runs left to
  right on a desk runs away from you on a phone.

## Many things, smoothly

- One `InstancedMesh` per kind. A thousand objects moved on the CPU each frame is
  fine; a thousand draw calls is not. Bend and sway in the vertex shader.
- Trailing parts (tentacles, ribbons, smoke) need no rope simulation: keep a few
  seconds of each body's path in a texture and let every point along the part
  read further back in time.
- Place what matters by its position on screen, label included, and convert to
  3D from there. Names then never leave the frame or sit on each other.
- An event is one expanding shell of light that every material reads.
- Measure frames while it plays, and a blank page first: a busy machine or a
  headless browser may be the slow part. When the average passes 21 ms, lower
  the pixel ratio a step; people see dropped frames before they see softness.
- Do nothing when `document.hidden`. With `prefers-reduced-motion`, keep the
  piece and calm the drift. Without WebGL, say the finding in words.
- Put libraries and data in `assets/`, so the jelly works offline and next month.

- To go from one scene into the next without a cut, zoom about the one point both
  share, and compare the last frame of one with the first of the next in numbers.
  The eye forgives a seam in review that it catches in use.
- To find the slow part, remove one kind of drawing at a time and compare the
  best times, not the averages. Full-screen soft gradients cost more than
  thousands of lines.

## Time and truth

- Real history has long empty stretches and sudden crowds. Run through nothing
  quickly, and let a real stoppage last long enough to be felt.
- Draw the line of time from the same data, always visible, and let them drag it.
- A model to play with: reduce the past to durations and rules, replay it, and
  count how many real outcomes it reproduces before you let anyone change a rule.
  Show that count beside the controls. Name what it cannot know.
- Report the rule's cost in the same breath as its gain.
- Words are part of the picture: one short title that changes with what is
  happening, one sentence under it. Take the sentence from the data (an error
  message, a count), not from your summary.

## Sound

Off until asked, made with Web Audio, never a loop someone notices. Filtered
noise is wind or water; a sine with two inharmonic partials is a bell. Tie each
sound to one event in the data, and let silence mean something too.
