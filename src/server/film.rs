//! `jelly film`: uses a page with real input, records it, and ends in checks that
//! decide whether it worked. All of it runs in the CLI, as `jelly capture` does,
//! so the daemon gains no route that opens an address.

use super::browser::*;
use super::webm::{webm, Chunk};
use super::*;
use std::path::{Path as FilePath, PathBuf};

/// A film is as long as what happens in it, so what happens in it is bounded.
const FILM_LIMIT: Duration = Duration::from_secs(60);
/// How long a step waits for its part to be there and to hold still.
const PART_LIMIT: Duration = Duration::from_secs(5);
/// How long the page may take to answer one step, besides the time the step needs.
const ANSWER_LIMIT: Duration = Duration::from_secs(8);
/// How long the checks may take to come true after the last step.
const CHECK_LIMIT: Duration = Duration::from_secs(4);
/// How long making the video may take.
const ENCODE_LIMIT: Duration = Duration::from_secs(90);
/// How far apart the pointer's moves are.
const TICK: Duration = Duration::from_millis(12);

const FILM: &str = include_str!("../../assets/film.js");
const ENCODE: &str = include_str!("../../assets/film-encode.js");

/// A part of the page, and where in it to press when the middle will not do:
/// `#card` or `#card@30,14`, in pixels from its top left corner.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Part {
    at: String,
    spot: Option<(f64, f64)>,
}

impl From<&str> for Part {
    fn from(s: &str) -> Self {
        let spot = s.rsplit_once('@').and_then(|(at, spot)| {
            let (x, y) = spot.split_once(',')?;
            Some((at.to_string(), (x.trim().parse().ok()?, y.trim().parse().ok()?)))
        });
        match spot {
            Some((at, spot)) if !at.is_empty() => Part { at, spot: Some(spot) },
            _ => Part { at: s.into(), spot: None },
        }
    }
}

impl std::fmt::Display for Part {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.at)?;
        self.spot.map_or(Ok(()), |(x, y)| write!(f, "@{x},{y}"))
    }
}

/// One thing `jelly film` does. Click, type and press mean what they mean in `jelly try`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Step {
    Click(Part),
    /// Replaces what the field holds.
    Type(Part, String),
    /// Types at the caret, wherever that is.
    Write(String),
    Press(String, Key),
    Drag(Part, Part),
    Wait(Duration),
    Reload,
}

impl std::fmt::Display for Step {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Click(at) => write!(f, "click {at}"),
            Self::Type(at, text) => write!(f, "type {at} {text:?}"),
            Self::Write(text) => write!(f, "write {text:?}"),
            Self::Press(at, key) => write!(f, "press {at} {}", key.name),
            Self::Drag(from, to) => write!(f, "drag {from} to {to}"),
            Self::Wait(time) => write!(f, "wait {}", time.as_secs_f64()),
            Self::Reload => f.write_str("reload"),
        }
    }
}

/// A key as the browser wants it: its name, its code and the text it writes.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Key {
    name: String,
    code: u32,
    text: String,
}

impl Key {
    /// A key by the name it has in the browser: `Enter`, `ArrowDown`, `a`.
    pub(crate) fn named(name: &str) -> Result<Key, String> {
        const NAMED: [(&str, u32, &str); 14] = [("Enter", 13, "\r"), ("Tab", 9, ""), ("Escape", 27, ""), ("Backspace", 8, ""), ("Delete", 46, ""), ("Space", 32, " "),
            ("ArrowLeft", 37, ""), ("ArrowUp", 38, ""), ("ArrowRight", 39, ""), ("ArrowDown", 40, ""), ("Home", 36, ""), ("End", 35, ""), ("PageUp", 33, ""), ("PageDown", 34, "")];
        if let Some((name, code, text)) = NAMED.iter().find(|k| k.0 == name) {
            return Ok(Key { name: name.to_string(), code: *code, text: text.to_string() });
        }
        let mut letters = name.chars();
        match (letters.next(), letters.next()) {
            (Some(c), None) => Ok(Key::letter(c)),
            _ => Err(format!("{name:?} is not a key jelly film can press: give one letter or one of {}", NAMED.map(|k| k.0).join(", "))),
        }
    }

    fn letter(c: char) -> Key {
        if c == '\n' { return Key { name: "Enter".into(), code: 13, text: "\r".into() }; }
        let code = if c.is_ascii_alphanumeric() || c == ' ' { c.to_ascii_uppercase() as u32 } else { 0 };
        Key { name: c.into(), code, text: c.into() }
    }
}

/// What must be true at the end: the page shows a part, or does not; with
/// `text`, a part that says it.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub(crate) struct Check {
    pub(crate) shows: bool,
    pub(crate) at: String,
    pub(crate) text: Option<String>,
}

/// How a film ended.
pub(crate) struct Outcome {
    /// Why it failed, or `None`: every step was done and every check holds.
    pub(crate) why: Option<String>,
    pub(crate) seconds: f64,
    pub(crate) dialogs: Vec<String>,
    pub(crate) errors: Vec<String>,
}

/// Films `url` in a window this wide and writes the video to `out`. It is an
/// error only when there is no film: a step that cannot be done and a check that
/// does not hold are outcomes, and the film shows them. With `visit`, `url` is in
/// a wrapped app: it is filmed as it is, without jelly on it, and what the steps
/// do there is real.
pub(crate) async fn film(url: &str, visit: Option<&Visit>, width: u32, steps: &[Step], checks: &[Check], out: &FilePath) -> Result<Outcome, String> {
    let bin = chrome().ok_or("no Chrome, Chromium, Edge or Brave found; set JELLY_CHROME to a browser binary")?;
    // The same phone as `jelly try` has, with a finger.
    let touch = width <= 500;
    let height = if touch { 844 } else { 900 };
    let limit = FILM_LIMIT + ANSWER_LIMIT * 3 + CHECK_LIMIT + ENCODE_LIMIT;
    with_browser(&bin, (width.max(500), height), false, limit, async |cdp, temp| {
        let scale = if touch { 2.0 } else { 1.5 };
        let dir = temp.join("film");
        std::fs::create_dir_all(&dir).map_err(|e| format!("could not make {}: {e}", dir.display()))?;
        cdp.call("Page.enable", json!({})).await?;
        cdp.call("Runtime.enable", json!({})).await?;
        cdp.call("Emulation.setDeviceMetricsOverride", json!({ "width": width, "height": height, "deviceScaleFactor": scale, "mobile": touch })).await?;
        cdp.call("Emulation.setFocusEmulationEnabled", json!({ "enabled": true })).await?;
        if touch { cdp.call("Emulation.setTouchEmulationEnabled", json!({ "enabled": true, "maxTouchPoints": 1 })).await?; }
        cdp.patience = Some(Instant::now() + ANSWER_LIMIT * 2);
        if let Some(visit) = visit { visit.enter(cdp).await?; }
        let nav = cdp.call("Page.navigate", json!({ "url": url })).await?;
        if let Some(e) = nav["errorText"].as_str().filter(|e| !e.is_empty()) {
            return Err(format!("the browser could not load {url}: {e}"));
        }
        // A frame that streams forever never finishes loading; go on without it.
        cdp.patience = Some(Instant::now() + ANSWER_LIMIT);
        let _ = cdp.event("Page.loadEventFired").await;
        cdp.run(Duration::from_millis(300)).await?;

        cdp.reel = Some(Reel { dir, frames: Vec::new() });
        cdp.patience = Some(Instant::now() + ANSWER_LIMIT);
        let start = now();
        // The browser sends a picture when the page changes, so the first and the
        // last are asked for. Every one of them: with `everyNthFrame` the last
        // change before a pause can be the one left out, and the film stands still.
        still(cdp).await?;
        cdp.call("Page.startScreencast", json!({ "format": "jpeg", "quality": 90 })).await?;
        let mut hand = Hand { cdp, touch, at: (width as f64 * 0.7, height as f64 * 0.8), down: false, marks: Vec::new(), said: Vec::new(), end: Instant::now() + FILM_LIMIT };
        hand.mark();
        let why = hand.play(steps, checks).await?;
        let (cdp, marks, said) = (hand.cdp, hand.marks, hand.said);
        let end = now();
        cdp.patience = Some(Instant::now() + Duration::from_secs(2));
        // A page that no longer answers cannot stop its own film; the pictures are here.
        let _ = cdp.call("Page.stopScreencast", json!({})).await;
        if let Some(visit) = visit { visit.leave(cdp).await?; }
        let mut frames = cdp.reel.take().expect("a film has a reel").frames;
        frames.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (dialogs, errors) = (std::mem::take(&mut cdp.dialogs), std::mem::take(&mut cdp.errors));

        let times: Vec<f64> = frames.iter().map(|f| f.0).collect();
        let shots = shots(&times, &marks, &said, start, end);
        let size = ((width as f64 * scale) as u32 & !1, (height as f64 * scale) as u32 & !1);
        cdp.patience = None;
        let ms = ((end - start) * 1000.0) as u64;
        let video = encode(cdp, temp, &frames, &shots, size, scale, touch, ms).await.map_err(|e| format!("could not make the video: {e}"))?;
        std::fs::write(out, video).map_err(|e| format!("could not write {}: {e}", out.display()))?;
        Ok(Outcome { why, seconds: ms as f64 / 1000.0, dialogs, errors })
    }).await
}

/// Adds a picture of the page as it is now.
async fn still(cdp: &mut Devtools) -> Result<(), String> {
    let shot = cdp.call("Page.captureScreenshot", json!({ "format": "jpeg", "quality": 90 })).await?;
    cdp.reel.as_mut().expect("a film has a reel").add(now(), shot["data"].as_str().unwrap_or_default())
}

fn now() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())
}

/// Where the pointer was and whether it pressed.
#[derive(Clone, Copy)]
struct Mark {
    at: f64,
    x: f64,
    y: f64,
    down: bool,
}

/// How long the film names a key or a reload, which nobody would see otherwise.
const SAID: f64 = 1.0;

/// The mouse, or on a phone the finger, and the keyboard.
struct Hand<'a> {
    cdp: &'a mut Devtools,
    touch: bool,
    at: (f64, f64),
    down: bool,
    marks: Vec<Mark>,
    /// Keys pressed and reloads, and when.
    said: Vec<(f64, String)>,
    end: Instant,
}

impl Hand<'_> {
    /// Does the steps, then sees whether the checks hold. Answers why not.
    async fn play(&mut self, steps: &[Step], checks: &[Check]) -> Result<Option<String>, String> {
        self.cdp.run(Duration::from_millis(700)).await?;
        for (i, step) in steps.iter().enumerate() {
            if let Err(e) = self.step(step).await {
                // Its last second shows where it stopped. The pictures so far are the film.
                let _ = self.cdp.run(Duration::from_millis(1500)).await;
                self.cdp.patience = Some(Instant::now() + Duration::from_secs(2));
                let _ = still(self.cdp).await;
                return Ok(Some(format!("step {} ({step}) could not be done: {e}", i + 1)));
            }
        }
        // What the last step set off has a moment to happen, wanted or not.
        self.cdp.run(Duration::from_millis(1000)).await?;
        let until = Instant::now() + CHECK_LIMIT;
        self.cdp.patience = Some(until + ANSWER_LIMIT);
        let why = loop {
            let why = match self.ask("checks", json!(checks)).await {
                Ok(said) => said.as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join("; "),
                Err(e) => e,
            };
            if why.is_empty() { break None; }
            if Instant::now() >= until { break Some(why); }
            self.cdp.run(Duration::from_millis(200)).await?;
        };
        if let Some(c) = checks.iter().find(|c| c.shows && why.is_none()) {
            let _ = self.ask("look", json!({ "at": c.at })).await;
        }
        self.cdp.run(Duration::from_millis(700)).await?;
        let _ = still(self.cdp).await;
        self.cdp.run(Duration::from_millis(1000)).await?;
        Ok(why)
    }

    async fn step(&mut self, step: &Step) -> Result<(), String> {
        let over = || format!("the film reached its limit of {} s", FILM_LIMIT.as_secs());
        let needs = if let Step::Wait(time) = step { *time } else { Duration::ZERO };
        if Instant::now() + needs > self.end { return Err(over()); }
        self.cdp.patience = Some(Instant::now() + PART_LIMIT + ANSWER_LIMIT);
        match step {
            Step::Click(part) => self.click(part).await,
            Step::Type(part, text) => {
                // A closed list takes the letters of an option. Open, it is a window
                // of the system's, which is not in the film.
                self.reach(part).await?;
                if let Some(option) = self.ask("option", json!({ "at": part.at, "text": text })).await?.as_str() {
                    self.part(&Part { at: part.at.clone(), spot: None }, "focus").await?;
                    self.write(option).await?;
                    return self.ask("chosen", json!({ "at": part.at, "text": option })).await.map(|_| ());
                }
                self.click(part).await?;
                self.ask("typing", json!({ "at": part.at })).await?;
                // The browser's own Select all, whatever keys that is on this machine.
                self.cdp.call("Input.dispatchKeyEvent", json!({ "type": "rawKeyDown", "key": "a", "commands": ["selectAll"] })).await?;
                self.cdp.call("Input.dispatchKeyEvent", json!({ "type": "keyUp", "key": "a" })).await?;
                self.cdp.run(Duration::from_millis(120)).await?;
                if text.is_empty() { return self.key(&Key::named("Backspace")?).await; }
                self.write(text).await
            }
            Step::Write(text) => self.write(text).await,
            Step::Press(at, key) => {
                self.part(&Part { at: at.clone(), spot: None }, "focus").await?;
                self.said.push((now(), key.name.clone()));
                self.cdp.run(Duration::from_millis(150)).await?;
                self.key(key).await?;
                self.cdp.run(Duration::from_millis(250)).await
            }
            Step::Drag(from, to) => {
                self.reach(from).await?;
                self.press(true).await?;
                self.cdp.run(Duration::from_millis(120)).await?;
                let moved = match self.part(to, "target").await {
                    Ok(at) => self.glide(at, Duration::from_millis(900)).await,
                    Err(e) => Err(e),
                };
                self.cdp.run(Duration::from_millis(250)).await?;
                self.press(false).await?;
                self.cdp.run(Duration::from_millis(400)).await?;
                moved
            }
            Step::Wait(time) => self.cdp.run(*time).await,
            Step::Reload => {
                self.said.push((now(), "Reload".into()));
                self.cdp.run(Duration::from_millis(300)).await?;
                self.cdp.forget();
                self.cdp.call("Page.reload", json!({})).await?;
                self.cdp.event("Page.loadEventFired").await?;
                self.cdp.run(Duration::from_millis(500)).await
            }
        }
    }

    /// Asks the page something (`assets/film.js`): its answer, or why there is none.
    async fn ask(&mut self, op: &str, arg: Value) -> Result<Value, String> {
        let said = self.cdp.eval(&format!("({FILM})({}, {arg})", json!(op))).await?;
        match said["why"].as_str() {
            Some(why) => Err(why.into()),
            None => Ok(said["ok"].clone()),
        }
    }

    /// Waits until the part can be used: it is there, in the window, under
    /// nothing else and holding still. With `focus` it gets the focus; as the
    /// `target` of a drag it may be under what is dragged, and nothing scrolls.
    async fn part(&mut self, part: &Part, why: &str) -> Result<(f64, f64), String> {
        let start = Instant::now();
        let until = (start + PART_LIMIT).min(self.end);
        let (mut was, mut scroll) = (None, false);
        loop {
            let arg = json!({ "at": part.at, "x": part.spot.map(|s| s.0), "y": part.spot.map(|s| s.1), "scroll": scroll && why != "target", "target": why == "target" });
            let found = self.ask(if why == "focus" { "focus" } else { "place" }, arg).await;
            let problem = match found {
                Ok(p) => {
                    let at = (p["x"].as_f64().unwrap_or(0.0), p["y"].as_f64().unwrap_or(0.0));
                    let still = was.is_some_and(|w: (f64, f64)| (w.0 - at.0).hypot(w.1 - at.1) < 1.0);
                    was = Some(at);
                    // What is still moving after a second moves all the time, and a person would press it.
                    match p["off"].as_str() {
                        None if still || why == "focus" || start.elapsed() > Duration::from_secs(1) => return Ok(at),
                        None => { scroll = false; None }
                        Some(off) => { scroll = still; Some(off.to_string()) }
                    }
                }
                Err(e) => Some(e),
            };
            if Instant::now() >= until { return Err(problem.unwrap_or_else(|| format!("{} is not ready", part.at))); }
            self.cdp.run(Duration::from_millis(60)).await?;
        }
    }

    /// Takes the pointer to a part at a person's speed, and follows it if it moved meanwhile.
    async fn reach(&mut self, part: &Part) -> Result<(), String> {
        let to = self.part(part, "press").await?;
        let far = (to.0 - self.at.0).hypot(to.1 - self.at.1);
        self.glide(to, Duration::from_millis((220.0 + far * 0.7).min(800.0) as u64)).await?;
        self.cdp.run(Duration::from_millis(90)).await?;
        for _ in 0..3 {
            let arg = json!({ "at": part.at, "x": part.spot.map(|s| s.0), "y": part.spot.map(|s| s.1) });
            let p = self.ask("place", arg).await?;
            let (Some(x), Some(y), None) = (p["x"].as_f64(), p["y"].as_f64(), p["off"].as_str()) else { break };
            if (x - self.at.0).hypot(y - self.at.1) < 2.0 { break; }
            self.glide((x, y), Duration::from_millis(24)).await?;
        }
        Ok(())
    }

    async fn click(&mut self, part: &Part) -> Result<(), String> {
        self.reach(part).await?;
        self.press(true).await?;
        self.cdp.run(Duration::from_millis(70)).await?;
        self.press(false).await?;
        self.cdp.run(Duration::from_millis(300)).await
    }

    fn mark(&mut self) {
        self.marks.push(Mark { at: now(), x: self.at.0, y: self.at.1, down: self.down });
    }

    async fn glide(&mut self, to: (f64, f64), time: Duration) -> Result<(), String> {
        let (from, start) = (self.at, Instant::now());
        loop {
            let k = (start.elapsed().as_secs_f64() / time.as_secs_f64()).min(1.0);
            let eased = k * k * (3.0 - 2.0 * k);
            self.at = (from.0 + (to.0 - from.0) * eased, from.1 + (to.1 - from.1) * eased);
            self.mark();
            if self.touch {
                // A finger in the air touches nothing.
                if self.down { self.finger("touchMove").await?; }
            } else {
                self.mouse("mouseMoved").await?;
            }
            if k >= 1.0 { return Ok(()); }
            self.cdp.run(TICK).await?;
        }
    }

    async fn press(&mut self, down: bool) -> Result<(), String> {
        self.down = down;
        self.mark();
        match (self.touch, down) {
            (true, true) => self.finger("touchStart").await,
            (true, false) => self.finger("touchEnd").await,
            (false, true) => self.mouse("mousePressed").await,
            (false, false) => self.mouse("mouseReleased").await,
        }
    }

    async fn mouse(&mut self, kind: &str) -> Result<(), String> {
        let held = self.down || kind == "mouseReleased";
        self.cdp.call("Input.dispatchMouseEvent", json!({ "type": kind, "x": self.at.0, "y": self.at.1, "button": if held { "left" } else { "none" }, "buttons": u8::from(self.down), "clickCount": u8::from(kind != "mouseMoved") })).await?;
        Ok(())
    }

    async fn finger(&mut self, kind: &str) -> Result<(), String> {
        let points = if kind == "touchEnd" { json!([]) } else { json!([{ "x": self.at.0, "y": self.at.1 }]) };
        self.cdp.call("Input.dispatchTouchEvent", json!({ "type": kind, "touchPoints": points })).await?;
        Ok(())
    }

    /// Types at a person's speed, and a long text faster, so it does not fill the film.
    async fn write(&mut self, text: &str) -> Result<(), String> {
        let pause = Duration::from_millis((4000 / text.chars().count().max(1) as u64).min(45));
        self.cdp.patience = Some(Instant::now() + Duration::from_secs(5) + ANSWER_LIMIT);
        for c in text.chars() {
            self.key(&Key::letter(c)).await?;
            self.cdp.run(pause).await?;
        }
        self.cdp.run(Duration::from_millis(250)).await
    }

    async fn key(&mut self, key: &Key) -> Result<(), String> {
        let mut event = json!({ "type": if key.text.is_empty() { "rawKeyDown" } else { "keyDown" }, "key": if key.name == "Space" { " " } else { &key.name }, "windowsVirtualKeyCode": key.code, "text": key.text, "unmodifiedText": key.text });
        self.cdp.call("Input.dispatchKeyEvent", event.clone()).await?;
        event["type"] = json!("keyUp");
        event["text"] = json!("");
        self.cdp.call("Input.dispatchKeyEvent", event).await?;
        Ok(())
    }
}

/// One picture of the video: which frame of the page it shows, when, and the pointer on it.
#[derive(Debug, PartialEq)]
struct Shot {
    frame: usize,
    ms: u64,
    x: f64,
    y: f64,
    down: bool,
    said: Option<String>,
}

/// The video's pictures, 30 a second at most and only where something changed:
/// the browser sends a frame when the page changes, and the last one holds until then.
fn shots(frames: &[f64], marks: &[Mark], said: &[(f64, String)], start: f64, end: f64) -> Vec<Shot> {
    let mut out: Vec<Shot> = Vec::new();
    let last = ((end - start) * 30.0).floor() as u64;
    for tick in 0..=last {
        let at = start + tick as f64 / 30.0;
        let frame = frames.partition_point(|f| *f <= at).saturating_sub(1);
        let i = marks.partition_point(|m| m.at <= at).saturating_sub(1);
        let mark = marks[i];
        // Between two marks of one move, the pointer is between their places.
        let (x, y) = match marks.get(i + 1) {
            Some(next) if next.at - mark.at < 0.1 && at > mark.at => {
                let k = (at - mark.at) / (next.at - mark.at);
                (mark.x + (next.x - mark.x) * k, mark.y + (next.y - mark.y) * k)
            }
            _ => (mark.x, mark.y),
        };
        // A press is shown a moment longer than it lasts, or nobody sees it.
        let down = marks[..=i].iter().rev().take_while(|m| m.down || at - m.at < 0.2).any(|m| m.down);
        let said = said.iter().rev().find(|s| s.0 <= at && at < s.0 + SAID).map(|s| s.1.clone());
        let changed = out.last().is_none_or(|s| s.frame != frame || s.x != x || s.y != y || s.down != down || s.said != said);
        if changed || tick == last { out.push(Shot { frame, ms: tick * 1000 / 30, x, y, down, said }); }
    }
    out
}

/// The video, made by the browser that took the pictures (`assets/film-encode.js`).
#[allow(clippy::too_many_arguments)]
async fn encode(cdp: &mut Devtools, temp: &FilePath, frames: &[(f64, PathBuf)], shots: &[Shot], (width, height): (u32, u32), scale: f64, touch: bool, ms: u64) -> Result<Vec<u8>, String> {
    use base64::Engine as _;
    let base64 = base64::engine::general_purpose::STANDARD;
    // Chrome gives its encoder to secure pages only, and a file is one.
    let page = temp.join("encode.html");
    std::fs::write(&page, format!("<!doctype html><script>{ENCODE}</script>")).map_err(|e| e.to_string())?;
    let url = url::Url::from_file_path(&page).map_err(|_| format!("{} has no address", page.display()))?;
    cdp.new_page(url.as_str()).await?;
    let until = Instant::now() + ANSWER_LIMIT;
    while cdp.eval("!!window.film").await.ok() != Some(json!(true)) {
        if Instant::now() > until { return Err("its page did not load".into()); }
        cdp.run(Duration::from_millis(20)).await?;
    }
    cdp.eval(&format!("film.open({width}, {height}, {scale})")).await?;
    for part in shots.chunk_by(|a, b| a.frame == b.frame) {
        let picture = std::fs::read(&frames[part[0].frame].1).map_err(|e| e.to_string())?;
        let moments: Vec<Value> = part.iter().map(|s| json!([s.ms, s.x, s.y, s.down, s.said])).collect();
        cdp.eval(&format!("film.add(\"{}\", {}, {touch})", base64.encode(picture), json!(moments))).await?;
    }
    let made = cdp.eval("film.close()").await?;
    let chunks = made.as_array().into_iter().flatten().map(|c| {
        let data = base64.decode(c["data"].as_str().unwrap_or_default()).map_err(|e| e.to_string())?;
        Ok(Chunk { ms: c["ms"].as_u64().unwrap_or(0), key: c["key"] == true, data })
    }).collect::<Result<Vec<Chunk>, String>>()?;
    if chunks.is_empty() { return Err("the browser made no video".into()); }
    Ok(webm(width, height, ms, &chunks))
}

/// A copy of a jelly to film: a daemon of its own in this process, on a home that
/// is removed with it. In it everything works and is saved as in the real one, a
/// comment, a Send, a reload, while the person's jelly is only ever read.
pub(crate) struct Copy {
    home: PathBuf,
    store: Store,
    from: String,
}

impl Copy {
    /// Reads the jelly from the daemon at `from`, with the others of its project,
    /// which its view may show or read.
    pub(crate) fn of(from: &str, name: &str) -> Result<Copy, String> {
        let read = |name: &str| -> Result<crate::store::Jelly, String> {
            let j = crate::get(&format!("{from}/api/jellies/{name}"))?;
            serde_json::from_value(j).map_err(|e| format!("could not read {name}: {e}"))
        };
        let mut jellies = vec![read(name)?];
        let project = jellies[0].project().to_string();
        if !project.is_empty() {
            for other in crate::get(&format!("{from}/api/jellies"))?.as_array().into_iter().flatten().filter(|j| j["project"] == project.as_str()) {
                // One removed since the list was made is no part of the film.
                if let Some(other) = other["name"].as_str().filter(|n| *n != name) { jellies.extend(read(other).ok()); }
            }
        }
        // An agent at work on it is not part of what is filmed.
        for j in &mut jellies { j.working = None; }
        let home = std::env::temp_dir().join(format!("jelly-film-{}", random_token().map_err(|_| "could not name a temporary folder")?));
        let store = Store::copied(&home, jellies).map_err(|e| format!("{}: {e}", home.display()))?;
        let copy = Copy { home, store, from: from.into() };
        if !project.is_empty() {
            if let Ok(design) = ureq::get(&format!("{from}/api/projects/{project}/design")).call() {
                let dir = copy.store.project_dir(&project).map_err(|e| e.to_string())?;
                let text = design.into_string().map_err(|e| e.to_string())?;
                std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(dir.join("DESIGN.md"), text)).map_err(|e| format!("{}: {e}", dir.display()))?;
            }
        }
        Ok(copy)
    }

    /// Serves the copy while `work` runs with its address, then removes it.
    pub(crate) async fn during<T>(self, work: impl AsyncFnOnce(String) -> Result<T, String>) -> Result<T, String> {
        let Copy { home, store, from } = self;
        let served = async {
            let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await.map_err(|e| e.to_string())?;
            let port = listener.local_addr().map_err(|e| e.to_string())?.port();
            let app = Arc::new(App { copy_of: Some(from), ..App::new(store) });
            // None of what a daemon does by itself: no feeds, relay, wakes or updates.
            let serving = tokio::spawn(async move { axum::serve(listener, router(app)).await });
            let result = work(format!("http://127.0.0.1:{port}")).await;
            serving.abort();
            result
        }.await;
        let _ = std::fs::remove_dir_all(&home);
        served
    }
}

/// A file of a jelly a film's copy does not hold: read from the daemon the copy was made of.
pub(super) async fn original_asset(from: &str, name: &str, file: &str) -> Option<Vec<u8>> {
    let url = format!("{from}/j/{name}/assets/{file}");
    tokio::task::spawn_blocking(move || {
        let mut bytes = Vec::new();
        std::io::Read::read_to_end(&mut ureq::get(&url).call().ok()?.into_reader(), &mut bytes).ok()?;
        Some(bytes)
    }).await.ok()?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spot_is_split_from_its_selector_and_an_at_sign_in_one_is_not() {
        assert_eq!(Part::from("#a@30,-14.5"), Part { at: "#a".into(), spot: Some((30.0, -14.5)) });
        for whole in ["#a", "[href='mailto:a@b.c']", "[x='a@1,2']"] {
            assert_eq!(Part::from(whole), Part { at: whole.into(), spot: None });
        }
    }

    /// The page's pictures come when they come: each is held until the next, a
    /// moment where nothing changed makes no picture, and the last one ends the film.
    #[test]
    fn a_picture_is_held_until_the_page_or_the_pointer_changes() {
        let mark = |at: f64, x: f64, down: bool| Mark { at, x, y: 0.0, down };
        // The pointer rests at 0, moves to 30 between 1.0 and 1.05, and presses at 2.
        let marks = [mark(0.0, 0.0, false), mark(1.0, 0.0, false), mark(1.05, 30.0, false), mark(2.0, 30.0, true), mark(2.02, 30.0, false)];
        let shots = shots(&[0.01, 0.5], &marks, &[(2.5, "Enter".into())], 0.0, 4.0);
        let at = |ms: u64| shots.iter().rev().find(|s| s.ms <= ms).unwrap();
        assert_eq!((at(0).frame, at(490).frame, at(510).frame), (0, 0, 1));
        assert!(at(1040).x > 0.0 && at(1040).x < 30.0 && at(1100).x == 30.0);
        assert!(!at(1900).down && at(2100).down && !at(2400).down, "a press is seen after it is over");
        assert_eq!((at(2400).said.as_deref(), at(2600).said.as_deref(), at(3600).said.as_deref()), (None, Some("Enter"), None));
        assert_eq!(shots.last().unwrap().ms, 4000);
        assert!(shots.len() < 14, "{shots:?}");
    }
}
