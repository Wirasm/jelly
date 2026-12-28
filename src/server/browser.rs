//! Headless Chrome: finding it, taking turns with it, and driving one page of
//! it over the DevTools protocol. `look`, `try`, `capture` and `film` all use it.

use super::*;

/// A browser the daemon can drive headless: JELLY_CHROME, or the usual installs.
pub(super) fn chrome() -> Option<String> {
    let mut candidates = vec![
        std::env::var("JELLY_CHROME").unwrap_or_default(),
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome".into(),
        "/Applications/Chromium.app/Contents/MacOS/Chromium".into(),
        "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge".into(),
        "/Applications/Brave Browser.app/Contents/MacOS/Brave Browser".into(),
        "/usr/bin/google-chrome".into(),
        "/usr/bin/chromium".into(),
        "/usr/bin/chromium-browser".into(),
    ];
    // Windows installs go under one of the program folders, which the environment names.
    for (folder, install) in [
        ("ProgramFiles", r"Google\Chrome\Application\chrome.exe"),
        ("ProgramFiles(x86)", r"Google\Chrome\Application\chrome.exe"),
        ("LOCALAPPDATA", r"Google\Chrome\Application\chrome.exe"),
        ("LOCALAPPDATA", r"Chromium\Application\chrome.exe"),
        ("ProgramFiles(x86)", r"Microsoft\Edge\Application\msedge.exe"),
        ("ProgramFiles", r"BraveSoftware\Brave-Browser\Application\brave.exe"),
    ] {
        if let Some(root) = std::env::var_os(folder) {
            candidates.push(std::path::Path::new(&root).join(install).to_string_lossy().into_owned());
        }
    }
    candidates.into_iter().find(|c| !c.is_empty() && std::path::Path::new(c).exists())
}

/// Every jelly daemon on the machine shares a few browser slots. Without a cap,
/// several agents (or the test suite) starting light and dark renders at once
/// starve each other until renders hit their time limit. Each slot is a lock
/// file in the temp dir, so the cap holds across processes; a crashed daemon's
/// lock goes with it.
pub(super) async fn browser_slot() -> Result<std::fs::File, String> {
    let slots = std::thread::available_parallelism().map_or(4, |n| n.get()).div_ceil(2).max(2);
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        for i in 0..slots {
            let path = std::env::temp_dir().join(format!("jelly-browser-slot-{i}.lock"));
            if let Ok(file) = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(&path) {
                if file.try_lock().is_ok() {
                    return Ok(file);
                }
            }
        }
        if Instant::now() >= deadline {
            return Err("waited 60 s for a free browser: too many renders are running on this machine".into());
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// Starts headless Chrome with a window of this size, light or dark, does `work`
/// with its one page, which is empty, and closes it. `work` also gets the
/// browser's own temp folder, gone when this returns.
pub(super) async fn with_browser<T>(bin: &str, (width, height): (u32, u32), dark: bool, limit: Duration, work: impl AsyncFnOnce(&mut Devtools, &std::path::Path) -> Result<T, String>) -> Result<T, String> {
    // The time limit starts once there is a browser slot.
    let _slot = browser_slot().await?;
    // Chrome refuses a profile another Chrome is using (exit 21), so each browser
    // gets its own. A fresh profile starts as fast as a used one.
    static BROWSERS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = BROWSERS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let profile = std::env::temp_dir().join(format!("jelly-chrome-{}-{n}", std::process::id()));
    let mut cmd = tokio::process::Command::new(bin);
    // WebGL views get the machine's GPU, or SwiftShader, Chrome's software GPU,
    // where there is none. Forcing SwiftShader (`--use-angle=swiftshader`) holds
    // the page's clock back a second or more per render, and long enough under
    // load for renders to hit their time limit. `--disable-gpu` would leave
    // WebGL views with no context at all.
    cmd.args(["--headless=new", "--enable-unsafe-swiftshader", "--hide-scrollbars", "--no-first-run", "--no-default-browser-check", "--mute-audio"])
        .arg(format!("--user-data-dir={}", profile.display()))
        // Headless Chrome follows the machine's appearance unless told; 0 is dark, 1 light.
        .arg(format!("--blink-settings=preferredColorScheme={}", if dark { 0 } else { 1 }));
    if cfg!(windows) {
        // On Windows `--window-size` is the outer size, so the page comes out narrower than
        // asked and its snapshot is refused; a fullscreen window on a screen of that size is exact.
        cmd.arg(format!("--screen-info={{{width}x{height}}}")).arg("--start-fullscreen");
    } else {
        cmd.arg(format!("--window-size={width},{height}"));
    }
    // Port 0: Chrome picks a free port and writes it to the profile.
    cmd.args(["--remote-debugging-port=0", "about:blank"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .kill_on_drop(true);
    let result = match cmd.spawn() {
        Ok(mut child) => {
            let result = tokio::time::timeout(limit, async { work(&mut Devtools::open(&mut child, &profile).await?, &profile).await }).await
                .unwrap_or_else(|_| Err(format!("the browser took longer than {} s", limit.as_secs())));
            let _ = child.kill().await;
            result
        }
        Err(e) => Err(format!("could not run the browser: {e}")),
    };
    // Best effort: a leftover folder in the temp dir harms nothing.
    let _ = tokio::fs::remove_dir_all(&profile).await;
    result
}

/// One connection to a browser's DevTools socket, attached to one page once `session` is set.
pub(super) struct Devtools {
    ws: tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>,
    id: u64,
    session: Option<String>,
    /// Events that came while waiting for an answer, by method.
    events: Vec<String>,
    /// When to give up on an answer. Without it only the limit of `with_browser` holds.
    pub(super) patience: Option<Instant>,
    /// Where the pictures of a screencast go, once there is one.
    pub(super) reel: Option<Reel>,
    /// Dialogs the page opened: `alert "Saved"`. An open one stops the page, so
    /// each is answered at once: OK to a confirm, Cancel to a prompt.
    pub(super) dialogs: Vec<String>,
    /// What the page threw, once `Runtime.enable` was called.
    pub(super) errors: Vec<String>,
}

/// The pictures of a screencast, on disk: when each was on screen, in seconds
/// since 1970, and its file.
pub(super) struct Reel {
    pub(super) dir: std::path::PathBuf,
    pub(super) frames: Vec<(f64, std::path::PathBuf)>,
}

impl Reel {
    pub(super) fn add(&mut self, at: f64, base64: &str) -> Result<(), String> {
        use base64::Engine as _;
        let bytes = base64::engine::general_purpose::STANDARD.decode(base64).map_err(|e| format!("unreadable picture from the browser: {e}"))?;
        let path = self.dir.join(format!("{:05}.jpg", self.frames.len()));
        std::fs::write(&path, bytes).map_err(|e| format!("could not write {}: {e}", path.display()))?;
        self.frames.push((at, path));
        Ok(())
    }
}

impl Devtools {
    /// Connects to a browser that is starting, and attaches to its page.
    async fn open(child: &mut tokio::process::Child, profile: &std::path::Path) -> Result<Self, String> {
        // The file holds the port, then the browser's socket path. It is there a
        // moment before the browser answers, and on a busy machine a long one.
        let mut cdp = loop {
            if let Ok(Some(status)) = child.try_wait() {
                return Err(format!("the browser failed ({status})"));
            }
            if let Some((port, path)) = tokio::fs::read_to_string(profile.join("DevToolsActivePort")).await.ok().as_deref().and_then(|s| s.split_once('\n')) {
                if !path.trim().is_empty() {
                    if let Ok(cdp) = Devtools::connect(&format!("ws://127.0.0.1:{port}{}", path.trim())).await { break cdp; }
                }
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        };
        let targets = cdp.call("Target.getTargets", json!({})).await?;
        let page = targets["targetInfos"].as_array().into_iter().flatten().find(|t| t["type"] == "page").ok_or("the browser opened no page")?;
        cdp.attach(&page["targetId"]).await?;
        Ok(cdp)
    }

    async fn attach(&mut self, page: &Value) -> Result<(), String> {
        let attached = self.call("Target.attachToTarget", json!({ "targetId": page, "flatten": true })).await?;
        self.session = attached["sessionId"].as_str().map(String::from);
        Ok(())
    }

    /// Opens a second page and drives that one from here on.
    pub(super) async fn new_page(&mut self, url: &str) -> Result<(), String> {
        self.session = None;
        let page = self.call("Target.createTarget", json!({ "url": url })).await?;
        self.attach(&page["targetId"]).await
    }

    async fn connect(socket: &str) -> Result<Self, String> {
        // A full-page screenshot comes back as one message of several megabytes.
        let config = tokio_tungstenite::tungstenite::protocol::WebSocketConfig::default().max_message_size(None).max_frame_size(None);
        let (ws, _) = tokio_tungstenite::connect_async_with_config(socket, Some(config), false).await
            .map_err(|e| format!("could not reach the browser: {e}"))?;
        Ok(Devtools { ws, id: 0, session: None, events: Vec::new(), patience: None, reel: None, dialogs: Vec::new(), errors: Vec::new() })
    }

    async fn send(&mut self, method: &str, params: Value) -> Result<u64, String> {
        use futures_util::SinkExt;
        self.id += 1;
        let mut msg = json!({ "id": self.id, "method": method, "params": params });
        if let Some(s) = &self.session { msg["sessionId"] = json!(s); }
        self.ws.send(tokio_tungstenite::tungstenite::Message::text(msg.to_string())).await.map_err(|e| format!("lost the browser: {e}"))?;
        Ok(self.id)
    }

    /// Sends one command and waits for its answer.
    pub(super) async fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        let id = self.send(method, params).await?;
        loop {
            let m = self.next().await?;
            if m["id"] == id {
                if let Some(e) = m.get("error") { return Err(format!("the browser refused {method}: {}", e["message"])); }
                return Ok(m["result"].clone());
            }
            if let Some(event) = m["method"].as_str() { self.events.push(event.into()); }
        }
    }

    /// What a script in the page gives, waiting for it when it is a promise.
    pub(super) async fn eval(&mut self, script: &str) -> Result<Value, String> {
        let said = self.call("Runtime.evaluate", json!({ "expression": script, "awaitPromise": true, "returnByValue": true })).await?;
        if let Some(e) = said.get("exceptionDetails") {
            return Err(thrown(e).unwrap_or_else(|| "its script failed".into()));
        }
        Ok(said["result"]["value"].clone())
    }

    /// The events that came since last asked, by method.
    pub(super) fn came(&mut self) -> Vec<String> {
        std::mem::take(&mut self.events)
    }

    /// Forgets the events that came, so `event` waits for a new one.
    pub(super) fn forget(&mut self) {
        self.events.clear();
    }

    /// Waits for the event `method`, or takes it if it already came.
    pub(super) async fn event(&mut self, method: &str) -> Result<(), String> {
        if let Some(i) = self.events.iter().position(|e| e == method) {
            self.events.remove(i);
            return Ok(());
        }
        while self.next().await?["method"] != method {}
        Ok(())
    }

    /// Lets the page run for this long, and takes what it sends meanwhile.
    pub(super) async fn run(&mut self, time: Duration) -> Result<(), String> {
        let until = Instant::now() + time;
        while let Some(m) = self.read(Some(until)).await? {
            if let Some(event) = m["method"].as_str() { self.events.push(event.into()); }
        }
        Ok(())
    }

    /// The next message from the browser: an answer or an event.
    async fn next(&mut self) -> Result<Value, String> {
        self.read(self.patience).await?.ok_or_else(|| "the page did not answer in time".into())
    }

    /// The next message, or `None` when none came by `until`. Only the wait for
    /// it is ever cut short, so no picture is lost halfway.
    async fn read(&mut self, until: Option<Instant>) -> Result<Option<Value>, String> {
        use tokio_tungstenite::tungstenite::Message;
        loop {
            let message = match until {
                Some(until) => match tokio::time::timeout_at(until, self.ws.next()).await {
                    Ok(message) => message,
                    Err(_) => return Ok(None),
                },
                None => self.ws.next().await,
            };
            match message {
                Some(Ok(Message::Text(t))) => {
                    let m: Value = serde_json::from_str(t.as_str()).map_err(|e| format!("unreadable message from the browser: {e}"))?;
                    if !self.take(&m).await? { return Ok(Some(m)); }
                }
                Some(Ok(_)) => {}
                Some(Err(e)) => return Err(format!("lost the browser: {e}")),
                None => return Err("the browser closed".into()),
            }
        }
    }

    /// Deals with what cannot wait for whoever reads next: a picture, which the
    /// browser wants acknowledged before it sends more, and a dialog.
    async fn take(&mut self, m: &Value) -> Result<bool, String> {
        let p = &m["params"];
        match m["method"].as_str() {
            Some("Page.screencastFrame") => {
                if let Some(reel) = &mut self.reel {
                    reel.add(p["metadata"]["timestamp"].as_f64().unwrap_or_else(|| now_ms() as f64 / 1000.0), p["data"].as_str().unwrap_or_default())?;
                }
                self.send("Page.screencastFrameAck", json!({ "sessionId": p["sessionId"] })).await?;
            }
            Some("Page.javascriptDialogOpening") => {
                let kind = p["type"].as_str().unwrap_or("dialog");
                let said = match kind { "confirm" => ", answered OK", "prompt" => ", cancelled", _ => "" };
                if self.dialogs.len() < 10 { self.dialogs.push(format!("{kind} {:?}{said}", clip(p["message"].as_str().unwrap_or(""), 200))); }
                self.send("Page.handleJavaScriptDialog", json!({ "accept": kind != "prompt" })).await?;
            }
            Some("Runtime.exceptionThrown") => {
                let error = clip(&thrown(&p["exceptionDetails"]).unwrap_or_default(), 300);
                if self.errors.len() < 10 && !error.is_empty() && !self.errors.contains(&error) { self.errors.push(error); }
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}

/// The first line of what a page threw.
fn thrown(e: &Value) -> Option<String> {
    let said = e["exception"]["description"].as_str().or(e["exception"]["value"].as_str()).or(e["text"].as_str())?;
    said.lines().next().map(String::from)
}
