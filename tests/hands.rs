#![cfg(unix)]

mod common;
use common::Daemon;

use serde_json::{json, Value};

fn jelly(d: &Daemon, args: &[&str]) -> String {
    let out = d.jelly().args(["--project", "t", "--as", "claude"]).args(args).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    String::from_utf8(out.stdout).unwrap()
}

fn make(d: &Daemon, view: &str) {
    d.post("/api/jellies", json!({"name": "t:a", "view": view, "verbs": "const verbs = {};", "state": {}, "by": "claude"}));
}

fn by_hand(d: &Daemon, selector: &str, hand: Value) {
    d.post("/api/jellies/t:a/comment", json!({"anchor": {"selector": selector, "quote": "", "hand": hand}, "text": "Did it", "by": "person"}));
}

/// The order of `words` in the outline `jelly look` prints.
fn shown(outline: &str, words: &[&str]) -> Vec<String> {
    let on_screen = &outline[outline.find("on screen").expect("an outline")..];
    let mut at: Vec<(usize, &str)> = words.iter().filter_map(|w| on_screen.find(&format!("\"{w}\"")).map(|i| (i, *w))).collect();
    at.sort();
    at.into_iter().map(|(_, w)| w.to_string()).collect()
}

/// What a person changed by hand is on the page until it is resolved, while the
/// view keeps its source. A change whose part now says something else is not
/// played on whatever sits in its place.
#[test]
fn look_shows_the_page_as_the_person_changed_it_by_hand() {
    let d = Daemon::start();
    let view = "<main><h1 id='lead'>Old lead</h1><p>One</p><p>Two</p><p>Three</p><p>Four</p></main>";
    make(&d, view);
    by_hand(&d, "#lead", json!({"do": "write", "was": "Oldlead", "from": "Old lead", "to": "<b>New</b> lead"}));
    by_hand(&d, "main:nth-of-type(1) > p:nth-of-type(3)", json!({"do": "move", "was": "Three", "side": "before", "target": {"selector": "main:nth-of-type(1) > p:nth-of-type(1)", "was": "One"}}));
    by_hand(&d, "main:nth-of-type(1) > p:nth-of-type(3)", json!({"do": "remove", "was": "Two"}));
    by_hand(&d, "main:nth-of-type(1) > p:nth-of-type(4)", json!({"do": "remove", "was": "Something else"}));
    let words = ["<b>New</b> lead", "Old lead", "One", "Two", "Three", "Four"];
    assert_eq!(shown(&jelly(&d, &["look", "a", "--text"]), &words), ["<b>New</b> lead", "Three", "One", "Four"], "a text stays text");
    let look = jelly(&d, &["look", "a", "--text"]);
    assert!(look.contains("by hand  c1, c2, c3: shown over the view, which does not have it yet"), "{look}");
    assert!(look.contains("!        c4 was changed by hand, but its part is gone or says something else now"), "{look}");
    let saved: Value = ureq::get(&format!("{}/api/jellies/t:a", d.url)).call().unwrap().into_json().unwrap();
    assert_eq!((saved["view"].as_str().unwrap(), saved["version"].as_u64()), (view, Some(1)));

    d.post("/api/jellies/t:a/shape", json!({"view": view.replace("Old lead", "&lt;b>New&lt;/b> lead"), "by": "claude"}));
    let look = jelly(&d, &["look", "a", "--text"]);
    assert!(look.contains("by hand  c1: in the view now: resolve it"), "{look}");
    d.post("/api/jellies/t:a/undo", json!({"by": "claude"}));
    for id in ["c1", "c2", "c3"] {
        jelly(&d, &["reply", "a", id, "Done", "--resolve"]);
    }
    assert_eq!(shown(&jelly(&d, &["look", "a", "--text"]), &words), ["Old lead", "One", "Two", "Three", "Four"]);
}

/// A link holder can send any anchor. None of these may run, restyle the page,
/// empty a container or stop the runtime, and each is reported.
#[test]
fn an_anchor_that_is_not_a_change_jelly_can_play_leaves_the_page_alone() {
    let d = Daemon::start();
    make(&d, "<style id='css'>h1{}</style><script id='js'></script><h1 id='lead'>Lead</h1><div id='app'><button>Go</button></div>");
    by_hand(&d, "#lead", json!({"do": "write", "was": "Lead", "from": "Lead", "to": {"toString": 1, "valueOf": 1}}));
    by_hand(&d, "#js", json!({"do": "write", "was": "", "from": "", "to": "document.body.append('ran')"}));
    by_hand(&d, "#css", json!({"do": "write", "was": "h1{}", "from": "h1{}", "to": "h1{display:none}"}));
    by_hand(&d, "#app", json!({"do": "write", "was": "Go", "from": "Go", "to": "Gone"}));
    by_hand(&d, "#lead", json!({"do": "size", "was": "Lead", "w": "1e9", "h": null}));
    let look = jelly(&d, &["look", "a", "--text"]);
    assert_eq!(shown(&look, &["Lead", "Go", "Gone", "ran"]), ["Lead", "Go"], "{look}");
    assert!(!look.contains("error "), "{look}");
    for id in ["c1", "c2", "c3", "c4", "c5"] {
        assert!(look.contains(&format!("!        {id} was changed by hand, but")), "{look}");
    }
}

#[test]
fn a_walkthrough_waits_as_an_ask_and_look_names_a_step_whose_part_is_gone() {
    let d = Daemon::start();
    make(&d, "<h1 id='lead'>Lead</h1>");
    jelly(&d, &["ask", "a", "In a minute", "--step", "#lead|This is it.", "--step", "#gone|And this | that."]);
    let look = jelly(&d, &["look", "a", "--text"]);
    assert!(look.contains(r#"a1 ask "In a minute" [walk, 2 steps]"#), "{look}");
    assert!(look.contains("a1 walks to #gone, which is not on the page"), "{look}");
    assert!(!look.contains("walks to #lead"), "{look}");
    let saved: Value = ureq::get(&format!("{}/api/jellies/t:a", d.url)).call().unwrap().into_json().unwrap();
    assert_eq!(saved["asks"][0]["steps"][1]["say"], "And this | that.");
}

#[test]
fn decided_lists_what_was_picked_and_said_in_this_project() {
    let d = Daemon::start();
    make(&d, "<p>x</p>");
    assert_eq!(jelly(&d, &["decided"]), "Nothing decided yet in project t (--all for every project).\n");
    jelly(&d, &["ask", "a", "Which hero?", "--option", "bold=Bold", "--option", "quiet=Quiet white"]);
    jelly(&d, &["ask", "a", "Still open?"]);
    d.post("/api/jellies/t:a/asks/a1/answer", json!({"option": "quiet", "text": "blue button", "by": "person:ana"}));
    // A change by hand stands until the person takes it back; an agent's resolve took it in.
    for text in ["Removed it", "Resized it", "Moved it"] {
        d.post("/api/jellies/t:a/comment", json!({"anchor": {"selector": "p", "hand": {"do": "remove", "was": "x"}}, "text": text, "by": "person"}));
    }
    d.post("/api/jellies/t:a/resolve", json!({"id": "c1", "by": "person"}));
    jelly(&d, &["reply", "a", "c2", "In the view now", "--resolve"]);
    let decided = jelly(&d, &["decided"]);
    assert!(decided.contains("p: Resized it\n") && decided.contains("p: Moved it\n") && !decided.contains("Removed it"), "{decided}");
    assert!(decided.ends_with("t:a  just now  \"Which hero?\" → Quiet white: \"blue button\" by ana\n"), "{decided}");
}
