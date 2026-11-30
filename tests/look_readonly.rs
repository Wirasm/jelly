#![cfg(unix)]

mod common;
use common::Daemon;

use serde_json::{json, Value};

/// `jelly look` renders pages in headless Chrome where nobody is looking. A view
/// that calls a verb on load, and the jelly page marking tiles as seen, must not
/// record anything as the person there.
#[test]
fn look_never_changes_anything_as_the_person() {
    let daemon = Daemon::start();
    let url = daemon.url.clone();
    let view = r#"<p id="n">loading</p><script>
        jelly.onState((s) => { document.getElementById("n").textContent = "opens " + s.opens; });
        jelly.do("open").catch(() => {});
    </script>"#;
    ureq::post(&format!("{url}/api/jellies"))
        .send_json(json!({"name": "t:x", "view": view, "verbs": "const verbs = { open(s) { s.opens++; } };", "state": {"opens": 0}, "by": "test"}))
        .unwrap();
    let look = |name: &str| {
        let out = common::jelly().args(["--url", &url, "look", name, "--text"]).output().unwrap();
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let x = look("t:x");
    // The jelly page opens the jelly an agent asked it to show, and marks it seen
    // 800 ms later.
    daemon.post("/api/jellies/page/do", json!({"verb": "show", "args": {"name": "t:x"}, "by": "test"}));
    let shown = look("page");
    let state: Value = ureq::get(&format!("{url}/api/jellies/t:x/state")).call().unwrap().into_json().unwrap();
    let page: Value = ureq::get(&format!("{url}/api/jellies/page/state")).call().unwrap().into_json().unwrap();
    assert!(x.contains(r#"text "opens 0" #n"#), "{x}");
    assert_eq!(state["opens"], 0, "{x}");
    assert!(page["seen"].as_object().is_none_or(|seen| seen.is_empty()), "{page}\n{shown}");
}
