#![cfg(unix)]

mod common;
use common::Daemon;

use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const VIEW: &str = r#"<ul id="items"></ul><input id="title" aria-label="Title"><button id="add">Add</button>
    <p id="by"></p><div id="veil" style="position:fixed;inset:300px 0 0 0;z-index:1"></div><button id="under" style="position:absolute;top:400px">Under</button>
    <script>
    add.onclick = () => jelly.do("add", { title: title.value });
    addEventListener("pointerdown", (e) => { by.textContent = `${e.pointerType} ${e.isTrusted}`; });
    jelly.onState((s) => { items.innerHTML = s.items.map((i) => `<li>${i}</li>`).join(""); });
    </script>"#;

fn make(daemon: &Daemon) {
    daemon.post("/api/jellies", json!({"name": "t:x", "view": VIEW, "verbs": "const verbs = { add(s, { title }) { s.items.push(title); } };", "state": {"items": ["Eggs"]}, "by": "test"}));
}

/// Every file under `dir` with its content.
fn files(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    std::fs::read_dir(dir).unwrap().flat_map(|f| {
        let path = f.unwrap().path();
        if path.is_dir() { files(&path) } else { BTreeMap::from([(path.clone(), std::fs::read(&path).unwrap())]) }
    }).collect()
}

/// Runs `jelly film PAGE ... --json` and answers with its exit code, its JSON and the film.
fn film(daemon: &Daemon, page: &str, args: &[&str]) -> (i32, Value, Vec<u8>) {
    let out = tempfile::tempdir().unwrap();
    let done = daemon.jelly().args(["film", page, "--json", "--name", "it", "--out"]).arg(out.path()).args(args).output().unwrap();
    let said = serde_json::from_slice(&done.stdout).unwrap_or_else(|_| json!(String::from_utf8_lossy(&done.stderr)));
    (done.status.code().unwrap(), said, std::fs::read(out.path().join("it.webm")).unwrap_or_default())
}

fn is_video(film: &[u8]) -> bool {
    film.starts_with(&[0x1A, 0x45, 0xDF, 0xA3]) && film.len() > 5000
}

/// In a film everything works as for the person, saving and a reload included,
/// and the person's jelly, its events and everything else in the home stay byte for byte the same.
#[test]
fn a_film_saves_in_its_copy_and_leaves_the_persons_jelly_alone() {
    let daemon = Daemon::start();
    make(&daemon);
    let before = files(daemon.home());

    let (code, said, video) = film(&daemon, "t:x", &["--type", "#title=Tea", "--click", "#add", "--click", ".jf-send", "--reload", "--shows", "#items=Eggs Tea", "--shows", "#add=Add", "--hides", ".jf-send"]);

    assert_eq!((code, &said["ok"], &said["why"], &said["film"]), (0, &json!(true), &json!(""), &json!("it.webm")), "{said}");
    assert!(is_video(&video));
    assert!(files(daemon.home()) == before, "the home changed");
}

/// Both ways to fail are exit 3 with a reason, and leave a film to watch.
#[test]
fn a_check_that_does_not_hold_and_a_step_that_cannot_be_done_fail_and_are_filmed() {
    let daemon = Daemon::start();
    make(&daemon);

    let (code, said, video) = film(&daemon, "t:x", &["--type", "#title=Tea", "--shows", "#items=Tea", "--hides", "#items=Eggs"]);
    assert_eq!((code, &said["ok"]), (3, &json!(false)), "{said}");
    assert_eq!(said["why"], r##"#items does not say "Tea"; it says "Eggs"; #items still says "Eggs""##);
    assert!(is_video(&video));

    let (code, said, video) = film(&daemon, "t:x", &["--click", "#add", "--click", "#under", "--shows", "#items"]);
    assert_eq!((code, &said["ok"]), (3, &json!(false)), "{said}");
    assert_eq!(said["why"], "step 2 (click #under) could not be done: #under is under div#veil");
    assert!(is_video(&video));
}

/// At an address everything is real, and a phone is used with a finger. The
/// person's own daemon is the one address refused.
#[test]
fn an_address_is_used_for_real_unless_it_is_the_persons_own_daemon() {
    let (product, own) = (Daemon::start(), Daemon::start());
    make(&product);
    let page = format!("{}/j/t:x/", product.url);

    let (code, said, _) = film(&own, &page, &["--width", "390", "--type", "#title=Tea", "--click", "#add", "--shows", "#items=Tea", "--shows", "#by=touch true"]);
    assert_eq!(code, 0, "{said}");
    let state: Value = ureq::get(&format!("{}/api/jellies/t:x/state", product.url)).call().unwrap().into_json().unwrap();
    assert_eq!(state["items"], json!(["Eggs", "Tea"]));

    let (code, said, video) = film(&product, &page.replace("127.0.0.1", "localhost"), &["--click", "#add", "--shows", "#items"]);
    assert!(code == 1 && video.is_empty() && said.as_str().unwrap().contains("the person's own daemon"), "{said}");
}
