//! `jelly wrap`: the person's own running app, served on a port of its own with
//! jelly on top. Everything on that port goes to the app, except `/__jelly`.
//!
//! The app's scripts run on the same origin as `/__jelly`, so whatever it
//! answers, the app can do. They are treated as hostile to every other jelly:
//! `/__jelly` is a router of its own (`inside`) that knows one jelly, takes only
//! what a person can do on a page, and only as a person. The daemon's router is
//! never served here.

use super::look::random_token;
use super::*;
use crate::store::{valid_path, Wrap};
use axum::body::Body;
use axum::http::{HeaderMap, HeaderName, HeaderValue, Uri};
use hyper_util::client::legacy::{connect::HttpConnector, Client};
use hyper_util::rt::{TokioExecutor, TokioIo};
use std::sync::LazyLock;

/// Where jelly's own routes are on a wrap's port.
const BASE: &str = "/__jelly";
/// On every request a wrap passes on. The daemon and other wraps refuse it, so
/// a wrap can never be a way into jelly, by whatever name it reaches it.
pub(super) const PASSED_ON: &str = "x-jelly-wrap";
/// On every request of a browser jelly drives (`Visit`): the token of the
/// `jelly look` render it is, or anything else for the app without jelly on it.
/// A header, because an address with it would change what the app shows, and
/// would be lost at the first redirect.
pub(super) const RENDER: &str = "x-jelly-render";
pub(super) const NO_SHARE: &str = "the relay cannot reach it, so it cannot be shared";
/// What one request to `/__jelly` may hold.
const SAID: usize = 16 * 1024;
/// How many bytes of comments one wrap holds. Each new one writes them all again,
/// so an app that comments without end would slow the daemon for every jelly.
const HELD: usize = 2 << 20;

/// One wrap's port. Which jelly and which app it serves is read from the store
/// for each request, so pointing it elsewhere, moving it and removing it need
/// nothing here.
#[derive(Clone)]
struct At {
    app: Shared,
    port: u16,
}

impl At {
    fn jelly(&self) -> Result<(String, Wrap), ApiError> {
        let store = self.app.store.lock().expect("store lock");
        let j = store.wrapped_at(self.port).ok_or_else(|| Error::NotFound("on this port any more: its wrap was removed".into()))?;
        Ok((j.name.clone(), j.wrap.clone().expect("wrapped_at found it by its wrap")))
    }

    fn name(&self) -> Result<String, ApiError> {
        Ok(self.jelly()?.0)
    }
}

// ---- the port -------------------------------------------------------------------

/// Opens every wrap again when the daemon starts, each on the port it had.
pub(super) async fn start(app: &Shared) {
    let ports: Vec<u16> = app.store.lock().expect("store lock").list().filter_map(|j| Some(j.wrap.as_ref()?.port)).collect();
    for port in ports {
        if let Err(e) = open(app, port).await {
            let _ = writeln!(std::io::stderr().lock(), "jelly: a wrap is not served: {e}");
        }
    }
}

/// Serves the wrap on `port` until no jelly has it.
async fn open(app: &Shared, port: u16) -> Result<(), String> {
    let bound = async {
        // Browsers try `localhost` as ::1 first, so a server there would take the wrap's place.
        if tokio::net::TcpListener::bind(("::1", port)).await.is_err_and(|e| e.kind() == std::io::ErrorKind::AddrInUse) {
            return Err(std::io::Error::from(std::io::ErrorKind::AddrInUse));
        }
        tokio::net::TcpListener::bind(("127.0.0.1", port)).await
    }.await.map_err(|e| format!("port {port}: {e}"));
    app.wraps.lock().expect("wraps lock").insert(port, bound.as_ref().map(|_| ()).map_err(Clone::clone));
    let listener = bound?;
    let at = At { app: app.clone(), port };
    let mut events = app.events.subscribe();
    tokio::spawn(async move {
        let ended = async {
            // A receiver that fell behind has missed events, not the end of them.
            while !matches!(events.recv().await, Err(broadcast::error::RecvError::Closed)) {
                if at.jelly().is_err() { break; }
            }
        };
        tokio::select! { _ = axum::serve(listener, router(at.clone())) => {}, _ = ended => {} }
        at.app.wraps.lock().expect("wraps lock").remove(&port);
    });
    Ok(())
}

/// The ports ever given to a wrap, by port, with the jelly and the app each was
/// given to. An app can leave a service worker and storage behind on an origin,
/// which would then run on the next app there. So a port stays with its first two.
fn given(home: &std::path::Path) -> std::collections::BTreeMap<u16, String> {
    std::fs::read(home.join("wrap-ports.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// A port near the app's own, which nothing uses and no other wrap had.
async fn new_port(app: &Shared, name: &str, url: &url::Url) -> Result<u16, ApiError> {
    let home = app.store.lock().expect("store lock").home().to_path_buf();
    let mut ports = given(&home);
    let whose = format!("{name} {}", url.origin().ascii_serialization());
    let theirs = url.port_or_known_default().unwrap_or(80);
    let first = if theirs < 50_000 { theirs + 10_000 } else { theirs - 10_000 };
    for port in (first..=u16::MAX).take(1000) {
        // Its own port, which a `jelly rm` a moment ago may still be closing.
        for _ in 0..50 {
            if ports.get(&port) != Some(&whose) || !app.wraps.lock().expect("wraps lock").contains_key(&port) { break; }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        if ports.get(&port).is_some_and(|had| *had != whose) || app.wraps.lock().expect("wraps lock").contains_key(&port) { continue; }
        // The store does not have the wrap yet, so this only tries the port.
        if tokio::net::TcpListener::bind(("127.0.0.1", port)).await.is_err() || tokio::net::TcpListener::bind(("::1", port)).await.is_err_and(|e| e.kind() == std::io::ErrorKind::AddrInUse) { continue; }
        ports.insert(port, whose);
        crate::store::write_atomic(&home.join("wrap-ports.json"), &serde_json::to_vec(&ports).expect("ports serialize"))
            .map_err(|e| ApiError::Internal(format!("could not save the wrap's port: {e}")))?;
        return Ok(port);
    }
    Err(ApiError::Internal(format!("no free port near {first}")))
}

#[derive(Deserialize)]
pub(super) struct WrapReq {
    url: String,
    by: Option<String>,
}

/// `jelly wrap`: makes the jelly the running app at `url`, or points it at another one.
pub(super) async fn wrap(State(app): State<Shared>, Path(name): Path<String>, Json(r): Json<WrapReq>) -> Result<Json<Value>, ApiError> {
    let by = by(r.by)?;
    let (origin, local) = crate::trust::origin(&r.url)?;
    let url = url::Url::parse(&origin).map_err(|e| Error::Invalid(format!("{origin}: {e}")))?;
    // A wrap is at `localhost`, where the browser sends the logins of every app
    // on this machine. None of them may leave it.
    if !local {
        return Err(Error::Invalid(format!("{origin} is not on this machine; jelly wraps an app at localhost or 127.0.0.1")).into());
    }
    if url.scheme() != "http" {
        return Err(Error::Invalid(format!("{origin}: jelly wraps an app over http, as dev servers run")).into());
    }
    let port = url.port_or_known_default().unwrap_or(80);
    let own = PORT.get() == Some(&port) || app.wraps.lock().expect("wraps lock").contains_key(&port);
    if own {
        return Err(Error::Invalid(format!("{origin} is jelly itself; give the address of the app")).into());
    }
    let had = app.store.lock().expect("store lock").get(&name).ok().and_then(|j| j.wrap.clone());
    let answer = title(&origin).await;
    // The port it has, unless something else took that one while jelly was away.
    let kept = match &had {
        // Another app gets an address of its own (`given`).
        Some(w) if w.url != origin => None,
        Some(w) if app.wraps.lock().expect("wraps lock").get(&w.port).is_some_and(Result::is_ok) => Some(w.port),
        Some(w) => open(&app, w.port).await.ok().map(|()| w.port),
        None => None,
    };
    let port = match kept { Some(port) => port, None => new_port(&app, &name, &url).await? };
    let to = Wrap { url: origin, port };
    let about = answer.as_deref().unwrap_or_default();
    let Json(ev) = app.change(|s| s.wrap(&name, to.clone(), about, &by))?;
    if kept.is_none() { open(&app, port).await.map_err(ApiError::Internal)?; }
    let mut out = json!(ev);
    out["address"] = json!(to.address());
    out["title"] = json!(answer.as_ref().ok());
    out["down"] = json!(answer.err());
    Ok(Json(out))
}

/// Whether the wrap is served, for `jelly look`.
pub(super) fn closed(app: &App, wrap: &Wrap) -> Option<String> {
    app.wraps.lock().expect("wraps lock").get(&wrap.port).cloned().unwrap_or_else(|| Err("it is not open".into())).err()
}

/// The title of the app's first page, or why the app does not answer.
pub(super) async fn title(origin: &str) -> Result<String, String> {
    let ask = async {
        let req = axum::http::Request::get(format!("{origin}/")).header(PASSED_ON, "1").header(header::ACCEPT, "text/html").body(Body::empty()).map_err(|e| e.to_string())?;
        let resp = APPS.request(req).await.map_err(|e| why(&e))?;
        // A page may stream for long; its title comes first.
        let mut body = Body::new(resp.into_body()).into_data_stream();
        let mut page = Vec::new();
        while let Some(Ok(part)) = body.next().await {
            page.extend_from_slice(&part);
            let text = String::from_utf8_lossy(&page);
            if let Some((title, _)) = text.split_once("<title").and_then(|(_, t)| t.split_once('>')).and_then(|(_, t)| t.split_once("</title>")) {
                return Ok(clip(&tame(&title.split_whitespace().collect::<Vec<_>>().join(" ")), 80));
            }
            if page.len() > 1 << 20 { break; }
        }
        Ok(String::new())
    };
    tokio::time::timeout(Duration::from_secs(10), ask).await.unwrap_or_else(|_| Err("it did not answer in 10 s".into()))
}

fn why(e: &hyper_util::client::legacy::Error) -> String {
    let mut e: &dyn std::error::Error = e;
    while let Some(inner) = e.source() { e = inner; }
    e.to_string()
}

// ---- who may ask ------------------------------------------------------------------

fn router(at: At) -> Router {
    Router::new()
        .nest(BASE, inside())
        .route(&format!("{BASE}/"), axum::routing::any(|| async { StatusCode::NOT_FOUND }))
        .fallback(pass)
        .layer(axum::middleware::from_fn_with_state(at.clone(), guard))
        .with_state(at)
}

/// The origin a request came by, which passed `guard`.
#[derive(Clone)]
struct Own(String);

/// Lets in what `allowed` allows, and marks jelly's own answers as for this origin only.
async fn guard(State(at): State<At>, mut req: axum::extract::Request, next: axum::middleware::Next) -> Response {
    let (own, jellys) = match allowed(&at, req.uri().path(), req.headers()) {
        Ok(allowed) => allowed,
        Err(why) => return (StatusCode::FORBIDDEN, why).into_response(),
    };
    req.extensions_mut().insert(Own(own));
    let mut resp = next.run(req).await;
    if jellys {
        // `/blank` in a frame would otherwise be a page of the app's without its policy.
        for (name, value) in [(header::CONTENT_SECURITY_POLICY, "default-src 'none'; frame-ancestors 'none'"), (header::CACHE_CONTROL, "no-store"), (header::X_CONTENT_TYPE_OPTIONS, "nosniff"), (HeaderName::from_static("cross-origin-resource-policy"), "same-origin")] {
            resp.headers_mut().insert(name, HeaderValue::from_static(value));
        }
    }
    resp
}

/// The origin a request came by and whether it is for `/__jelly`, or why it is
/// refused. The `Host` must name this machine, or the one `jelly trust` names,
/// with this port: the app gets its own `Host` from the proxy, so its own guard
/// against DNS rebinding no longer works and this one stands in its place.
/// `/__jelly` answers only the wrap's own pages, not other sites and not other
/// ports of this machine, where other apps and other wraps are.
fn allowed(at: &At, path: &str, headers: &HeaderMap) -> Result<(String, bool), &'static str> {
    let text = |name: &str| headers.get(name).and_then(|v| v.to_str().ok());
    let host = text("host").filter(|_| headers.get_all(header::HOST).iter().count() == 1).ok_or("jelly: name one Host")?;
    let own = if local_authority(host) && host.rsplit_once(':').is_some_and(|(_, p)| p.parse() == Ok(at.port)) {
        format!("http://{host}")
    } else {
        let home = at.app.store.lock().expect("store lock").home().to_path_buf();
        crate::trust::read(&home).ok().flatten().and_then(|t| url::Url::parse(&t).ok())
            .map(|t| format!("{}://{}:{}", t.scheme(), t.host_str().unwrap_or(""), at.port))
            .filter(|t| t.split_once("://").is_some_and(|(_, a)| a.eq_ignore_ascii_case(host)))
            .ok_or("jelly serves this app to this machine only, or at the host `jelly trust` names")?
    };
    if headers.contains_key(PASSED_ON) { return Err("jelly: this address is a wrap; give the address of the app"); }
    let jellys = path.strip_prefix(BASE).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'));
    let from_here = text("origin").is_none_or(|o| o.eq_ignore_ascii_case(&own)) && matches!(text("sec-fetch-site"), None | Some("same-origin" | "none"));
    if jellys && !from_here { return Err("jelly: only this app's own pages may use this"); }
    Ok((own, jellys))
}

/// All there is under `/__jelly`: what a person does on a page of theirs. Not
/// here, on purpose: shape, set, do, make, undo, assets, notes, other jellies,
/// asks an agent makes, renders, projects, shares, feeds, update, restart, wake.
fn inside() -> Router<At> {
    Router::new()
        .route("/runtime.js", get(|| async { ([(header::CONTENT_TYPE, "text/javascript")], RUNTIME_JS.as_str()) }))
        // An empty page of this origin, where a render puts its login before the app runs.
        .route("/blank", get(|| async { Html("<!doctype html>") }))
        .route("/jelly", get(async |State(at): State<At>| -> Result<Json<Value>, ApiError> {
            let store = at.app.store.lock().expect("store lock");
            let j = store.wrapped_at(at.port).ok_or_else(|| Error::NotFound("on this port any more".into()))?;
            Ok(Json(about(j)))
        }))
        .route("/ws", get(async |State(at): State<At>, up: WebSocketUpgrade| -> Result<Response, ApiError> {
            let (name, rx) = (at.name()?, at.app.events.subscribe());
            Ok(up.max_message_size(SAID).on_upgrade(move |socket| pump(at.app, socket, rx, Some(name))))
        }))
        .route("/comment", post(async |State(at): State<At>, Json(r): Json<CommentReq>| {
            said(&at, r.by, Op::Comment { anchor: one_line(r.anchor), text: r.text }).await
        }))
        .route("/reply", post(async |State(at): State<At>, Json(r): Json<ReplyReq>| {
            said(&at, r.by, Op::Reply { id: r.id, text: r.text, resolve: false, edit: false }).await
        }))
        .route("/resolve", post(async |State(at): State<At>, Json(r): Json<ThreadReq>| said(&at, r.by, Op::Resolve { id: r.id }).await))
        .route("/asks/{id}/answer", post(async |State(at): State<At>, Path(id): Path<String>, Json(r): Json<AnswerReq>| {
            said(&at, r.by, Op::Answer { id, option: r.option, text: r.text }).await
        }))
        .route("/send", post(async |State(at): State<At>, Json(r): Json<ByReq>| said(&at, r.by, Op::Send).await))
        .layer(DefaultBodyLimit::max(SAID))
        // A render's snapshot of a page is longer than anything a person says.
        .route("/screen/{token}", post(async |State(at): State<At>, Path(token): Path<String>, Json(sc): Json<Screen>| -> Result<StatusCode, ApiError> {
            let name = at.name()?;
            if at.app.probes.lock().expect("probes lock").get(&token).is_none_or(|p| p.name != name) {
                return Err(Error::Invalid("this render is over".into()).into());
            }
            put_probe_screen(State(at.app), Path(token), Json(sc)).await
        }))
        .fallback(|| async { StatusCode::NOT_FOUND })
}

/// Makes a change on this wrap's jelly, as a person or not at all.
async fn said(at: &At, by: Option<String>, op: Op) -> Result<Json<Event>, ApiError> {
    let by = self::by(by)?;
    // No name either: the app could give any, such as the agent's.
    if by != "person" {
        return Err(Error::Invalid(format!("{by:?}: only `person` acts on a wrapped app's page")).into());
    }
    let name = at.name()?;
    if matches!(op, Op::Comment { .. } | Op::Reply { .. }) {
        let store = at.app.store.lock().expect("store lock");
        if serde_json::to_vec(&store.get(&name)?.comments).map_or(0, |c| c.len()) >= HELD {
            return Err(Error::Invalid(format!("{name} holds as many comments as a wrap can; `jelly rm {name}` and wrap the app again")).into());
        }
    }
    let Json(mut ev) = apply(&at.app, &name, Change { by, op }).await?;
    ev.state = None;
    Ok(Json(ev))
}

/// An anchor whose words cannot break the one line an agent reads it on. Only
/// the text of a rewrite keeps its lines, and that is never printed raw.
fn one_line(v: Value) -> Value {
    match v {
        Value::String(s) => Value::String(s.replace(char::is_control, " ")),
        Value::Array(a) => a.into_iter().map(one_line).collect(),
        Value::Object(o) => o.into_iter().map(|(k, v)| if k == "from" || k == "to" { (k, v) } else { (k, one_line(v)) }).collect(),
        other => other,
    }
}

/// What a page of a wrap says it shows: `/pricing · 1440 wide`.
pub(super) fn place(m: &serde_json::Map<String, Value>) -> Option<String> {
    let path = m.get("path")?.as_str().filter(|p| valid_path(p).is_ok())?;
    Some(format!("{path} · {} wide", m.get("width")?.as_u64()?))
}

/// What the runtime needs of the jelly, at the start and after a change.
fn about(j: &crate::store::Jelly) -> Value {
    json!({"name": j.name, "about": j.about, "version": j.version, "viewRev": j.view_rev, "state": {}, "comments": j.comments, "asks": j.asks, "working": j.working, "unsent": j.unsent})
}

// ---- the app -----------------------------------------------------------------------

/// The connections to the wrapped apps. Node closes an idle one after 5 s, so
/// they are dropped sooner than a request could meet that.
static APPS: LazyLock<Client<HttpConnector, Body>> = LazyLock::new(|| Client::builder(TokioExecutor::new()).pool_idle_timeout(Duration::from_secs(2)).build_http());

/// Headers about one connection, which end at the proxy.
const HOPS: [&str; 8] = ["connection", "keep-alive", "proxy-authenticate", "proxy-authorization", "te", "trailer", "transfer-encoding", "upgrade"];

/// Passes a request to the app as if the browser had asked the app itself, and
/// its answer back as if it came from here.
async fn pass(State(at): State<At>, axum::Extension(Own(own)): axum::Extension<Own>, mut req: axum::extract::Request) -> Response {
    let Ok((name, wrap)) = at.jelly() else { return (StatusCode::GONE, "jelly: this wrap was removed").into_response() };
    let render = req.headers_mut().remove(RENDER);
    // A page of its own, not one in a frame or one a script fetched to take apart.
    let page = if req.headers().contains_key("sec-fetch-dest") { has(req.headers(), "sec-fetch-dest", "document") } else { has(req.headers(), "accept", "text/html") };
    let upgrade = has(req.headers(), "connection", "upgrade").then(|| req.headers().get(header::UPGRADE).cloned()).flatten();
    let theirs = upgrade.is_some().then(|| hyper::upgrade::on(&mut req));

    let (parts, body) = req.into_parts();
    let path = parts.uri.path_and_query().map_or("/", |p| p.as_str());
    let Ok(uri) = format!("{}{path}", wrap.url).parse::<Uri>() else { return StatusCode::BAD_REQUEST.into_response() };
    let mut out = axum::http::Request::new(body);
    *out.method_mut() = parts.method;
    *out.headers_mut() = to_app(parts.headers, &uri, &wrap.url, &own);
    *out.uri_mut() = uri;
    if let Some(kind) = upgrade {
        out.headers_mut().insert(header::CONNECTION, HeaderValue::from_static("upgrade"));
        out.headers_mut().insert(header::UPGRADE, kind);
    }
    let mut answer = match APPS.request(out).await {
        Ok(answer) => answer,
        Err(e) if page => return down(&wrap.url, &why(&e)),
        Err(e) => return (StatusCode::BAD_GATEWAY, format!("jelly: {} does not answer: {}", wrap.url, why(&e))).into_response(),
    };
    if answer.status() == StatusCode::SWITCHING_PROTOCOLS {
        // From here on it is the browser's and the app's own talk (hot reload).
        let (Some(theirs), app) = (theirs, hyper::upgrade::on(&mut answer)) else { return StatusCode::BAD_GATEWAY.into_response() };
        tokio::spawn(async move {
            if let (Ok(browser), Ok(app)) = tokio::join!(theirs, app) {
                let _ = tokio::io::copy_bidirectional(&mut TokioIo::new(browser), &mut TokioIo::new(app)).await;
            }
        });
        return answer.map(|_| Body::empty());
    }
    let (mut parts, body) = answer.into_parts();
    from_app(&mut parts.headers, &wrap.url, &own);
    let html = parts.headers.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).is_some_and(|t| t.trim_start().to_ascii_lowercase().starts_with("text/html"));
    // jelly's script is ASCII, and a range of a page has no room for it.
    let other = parts.status == StatusCode::PARTIAL_CONTENT || parts.headers.get(header::CONTENT_TYPE).is_some_and(|v| String::from_utf8_lossy(v.as_bytes()).to_ascii_lowercase().contains("utf-16"));
    let encoded = parts.headers.get(header::CONTENT_ENCODING).is_some_and(|v| v != "identity");
    let boot = (page && html && !encoded && !other).then(|| boot(&at, &name, render.as_ref())).flatten();
    let Some(boot) = boot else { return Response::from_parts(parts, Body::new(body)) };
    let nonce = random_token().unwrap_or_default();
    let policies: Vec<_> = parts.headers.get_all(header::CONTENT_SECURITY_POLICY).iter().map(|v| String::from_utf8_lossy(v.as_bytes()).into_owned()).collect();
    parts.headers.remove(header::CONTENT_SECURITY_POLICY);
    // One header may hold several policies, and each has to let jelly in.
    for policy in policies.iter().flat_map(|p| p.split(',')) {
        if let Ok(v) = HeaderValue::from_bytes(let_in(policy, &nonce, &own).as_bytes()) { parts.headers.append(header::CONTENT_SECURITY_POLICY, v); }
    }
    parts.headers.remove(header::CONTENT_LENGTH);
    // Nothing in it can end the script, and it reads the same in any encoding the page has.
    let mut data = String::new();
    for c in boot.to_string().chars() {
        if c != '<' && c.is_ascii() { data.push(c); continue; }
        for unit in c.encode_utf16(&mut [0; 2]) { data += &format!("\\u{unit:04x}"); }
    }
    let inject = format!("<script type=\"application/json\">{data}</script><script nonce=\"{nonce}\" src=\"{BASE}/runtime.js\"></script>");
    Response::from_parts(parts, with_jelly(Body::new(body), inject))
}

/// The page's boot data: the jelly for a person, a render's own for its token,
/// nothing for a render that wants the app alone.
fn boot(at: &At, name: &str, render: Option<&HeaderValue>) -> Option<Value> {
    let mut boot = about(at.app.store.lock().expect("store lock").get(name).ok()?);
    boot["wrap"] = json!(true);
    if let Some(token) = render {
        let probes = at.app.probes.lock().expect("probes lock");
        let probe = probes.get(token.to_str().ok()?).filter(|p| p.name == name)?;
        boot["render"] = json!({"screenUrl": format!("{BASE}/screen/{}", token.to_str().ok()?), "dark": probe.dark});
    }
    Some(boot)
}

fn has(headers: &HeaderMap, name: &str, value: &str) -> bool {
    headers.get(name).and_then(|v| v.to_str().ok()).is_some_and(|v| v.to_ascii_lowercase().contains(value))
}

/// Takes out what is about one connection: `HOPS`, and what `Connection` names.
fn unhop(headers: &mut HeaderMap) {
    let named: Vec<HeaderName> = headers.get_all(header::CONNECTION).iter().filter_map(|v| v.to_str().ok()).flat_map(|v| v.split(',')).filter_map(|n| n.trim().parse().ok()).collect();
    for name in named { headers.remove(name); }
    for hop in HOPS { headers.remove(hop); }
}

fn to_app(mut headers: HeaderMap, uri: &Uri, app: &str, own: &str) -> HeaderMap {
    unhop(&mut headers);
    // Not compressed, so a page can be given jelly on its way through.
    headers.remove(header::ACCEPT_ENCODING);
    if let Some(host) = uri.authority().and_then(|a| a.as_str().parse().ok()) { headers.insert(header::HOST, host); }
    // Only the wrap's own origin becomes the app's: another site stays another
    // site, for the app to refuse as it would without jelly.
    for name in [header::ORIGIN, header::REFERER] {
        if let Some(v) = headers.get(&name).and_then(|v| moved(v.to_str().ok()?, own, app)) { headers.insert(name, v); }
    }
    headers.insert(PASSED_ON, HeaderValue::from_static("1"));
    headers
}

fn from_app(headers: &mut HeaderMap, app: &str, own: &str) {
    unhop(headers);
    if let Some(v) = headers.get(header::LOCATION).and_then(|v| moved(v.to_str().ok()?, app, own)) { headers.insert(header::LOCATION, v); }
    let cookies: Vec<_> = headers.get_all(header::SET_COOKIE).iter().filter_map(|v| {
        // A cookie for the app's own domain would be refused here; without one it is this host's.
        let kept: Vec<&[u8]> = v.as_bytes().split(|b| *b == b';').filter(|part| !part.trim_ascii().to_ascii_lowercase().starts_with(b"domain=")).collect();
        HeaderValue::from_bytes(&kept.join(&b';')).ok()
    }).collect();
    if !cookies.is_empty() {
        headers.remove(header::SET_COOKIE);
        for c in cookies { headers.append(header::SET_COOKIE, c); }
    }
}

/// `address` at the origin `to` when it is at the origin `from`.
fn moved(address: &str, from: &str, to: &str) -> Option<HeaderValue> {
    let (at, from) = (url::Url::parse(address).ok()?, url::Url::parse(from).ok()?);
    let host = at.host_str()? == from.host_str()? || local_authority(at.host_str()?) && local_authority(from.host_str()?);
    if !host || at.scheme() != from.scheme() || at.port_or_known_default() != from.port_or_known_default() { return None; }
    // An origin has no path, and gets none.
    let rest = if address.matches('/').count() == 2 { "" } else { &at[url::Position::BeforePath..] };
    format!("{to}{rest}").parse().ok()
}

/// The app's Content-Security-Policy with room for jelly's one script and its
/// connection, and nothing else. What the app may not do, it still may not do
/// here, so the person sees the errors they would see without jelly.
fn let_in(policy: &str, nonce: &str, own: &str) -> String {
    let mut parts: Vec<(String, Vec<String>)> = policy.split(';').filter_map(|d| {
        let mut words = d.split_whitespace().map(String::from);
        Some((words.next()?.to_ascii_lowercase(), words.collect()))
    }).collect();
    // jelly's own page parts are made with innerHTML.
    parts.retain(|(name, _)| !matches!(name.as_str(), "require-trusted-types-for" | "trusted-types"));
    let mut allow = |names: &[&str], add: &dyn Fn(&[String]) -> Vec<String>| {
        let Some((_, list)) = names.iter().chain(&["default-src"]).find_map(|n| parts.iter().find(|(name, _)| name == n)) else { return };
        let mut list = list.clone();
        list.retain(|s| s != "'none'");
        let more = add(&list);
        list.extend(more);
        parts.retain(|(name, _)| name != names[0]);
        parts.push((names[0].into(), list));
    };
    allow(&["script-src-elem", "script-src"], &|list| {
        // Beside a nonce or a hash, `'unsafe-inline'` no longer counts: adding one would stop the app's own inline scripts.
        let strict = list.iter().any(|s| ["'nonce-", "'sha", "'strict-dynamic'"].iter().any(|k| s.starts_with(k)));
        vec![if list.iter().any(|s| s == "'unsafe-inline'") && !strict { "'self'".into() } else { format!("'nonce-{nonce}'") }]
    });
    allow(&["connect-src"], &|_| vec!["'self'".into(), own.replacen("http", "ws", 1)]);
    parts.into_iter().map(|(name, list)| std::iter::once(name).chain(list).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("; ")
}

/// The page with jelly's script first in it, passed on as it comes. The script
/// takes itself out again before the parser goes on, so a framework that takes
/// over the server's page finds it as the server made it.
fn with_jelly(body: Body, inject: String) -> Body {
    use lol_html::{element, end, send};
    type Out = Arc<Mutex<Vec<u8>>>;
    let (out, done) = (Out::default(), Arc::new(std::sync::atomic::AtomicBool::new(false)));
    let first = move || !done.swap(true, std::sync::atomic::Ordering::Relaxed);
    let (in_page, at_end) = ((first.clone(), inject.clone()), (first, inject));
    let sink = out.clone();
    let rewriter = send::HtmlRewriter::new(send::Settings {
        element_content_handlers: vec![element!("head, body", move |el| {
            if in_page.0() { el.prepend(&in_page.1, lol_html::html_content::ContentType::Html); }
            Ok(())
        })],
        // A page may leave out both tags.
        document_content_handlers: vec![end!(move |end| {
            if at_end.0() { end.append(&at_end.1, lol_html::html_content::ContentType::Html); }
            Ok(())
        })],
        // An app's page goes through whatever is odd about it.
        strict: false,
        // A tag without end is a broken page, which stops here.
        memory_settings: lol_html::MemorySettings { max_allowed_memory_usage: 16 << 20, ..Default::default() },
        ..send::Settings::new_send()
    }, move |part: &[u8]| sink.lock().expect("out lock").extend_from_slice(part));
    let stream = futures_util::stream::unfold((body.into_data_stream(), Some(rewriter)), move |(mut parts, mut rewriter)| {
        let out = out.clone();
        async move {
            loop {
                let mut page = rewriter.take()?;
                let result = match parts.next().await {
                    Some(Ok(part)) => page.write(&part).map(|()| rewriter = Some(page)).map_err(std::io::Error::other),
                    Some(Err(e)) => Err(std::io::Error::other(e)),
                    None => page.end().map_err(std::io::Error::other),
                };
                if let Err(e) = result { return Some((Err(e), (parts, None))); }
                let made = std::mem::take(&mut *out.lock().expect("out lock"));
                if !made.is_empty() { return Some((Ok(Bytes::from(made)), (parts, rewriter))); }
            }
        }
    });
    Body::from_stream(stream)
}

/// The wrap on the jelly page, which has no page of the app to show: the way to it.
pub(super) fn door(about: &str, wrap: &Wrap) -> String {
    let title = if about.is_empty() { "Your app" } else { about };
    format!(r#"<!doctype html><html class="jy"><head><meta charset="utf-8"><title>{0}</title><style>
body{{font:16px/1.5 var(--jy-font);background:var(--jy-page);color:var(--jy-ink);display:grid;place-content:center;justify-items:center;text-align:center;min-height:100vh;margin:0;padding:24px;box-sizing:border-box}}h1{{font-size:24px;margin:0 0 4px}}p{{margin:0 0 20px;color:var(--jy-muted)}}
a{{background:var(--jy-action);color:var(--jy-action-ink);border-radius:999px;padding:12px 22px;font-weight:600;text-decoration:none}}</style></head>
<body><h1>{0}</h1><p>Your running app, with jelly on it: comment on any part, or change it by hand.</p><a href="{1}/" target="_blank" rel="noopener">Open it at {2}</a></body></html>"#,
        esc(title), wrap.address(), wrap.address().trim_start_matches("http://"))
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;")
}

/// What a person sees while their app is not running. It opens the app by itself when that answers.
fn down(app: &str, why: &str) -> Response {
    let page = format!(r#"<!doctype html><html class="jy"><meta charset="utf-8"><meta name="viewport" content="width=device-width"><title>The app is not running</title><style>{JELLY_CSS}
body{{font:16px/1.5 var(--jy-font);background:var(--jy-page);color:var(--jy-ink);display:grid;place-content:center;min-height:100vh;margin:0;padding:24px;box-sizing:border-box}}main{{max-width:460px}}h1{{font-size:24px;margin:0 0 8px}}p{{margin:0 0 8px}}small{{color:var(--jy-muted)}}</style>
<main><h1>The app is not running</h1><p>jelly shows <b>{}</b> here, and nothing answers there now. Start it, and this page opens it.</p><small>{}</small></main>
<script>setInterval(async () => {{ try {{ if ((await fetch(location.href, {{ headers: {{ accept: "text/html" }} }})).status !== 502) location.reload(); }} catch {{}} }}, 1500)</script>"#, esc(app), esc(why));
    (StatusCode::BAD_GATEWAY, [(header::CACHE_CONTROL, "no-store")], Html(page)).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_policy_lets_jelly_in_and_nothing_else() {
        let policy = |p: &str| let_in(p, "N", "http://localhost:15173");
        assert_eq!(policy("img-src 'self'"), "img-src 'self'", "nothing here stops jelly");
        assert_eq!(policy("default-src 'none'"), "default-src 'none'; script-src-elem 'nonce-N'; connect-src 'self' ws://localhost:15173");
        // A nonce would switch 'unsafe-inline' off, and with it the app's own inline scripts.
        assert_eq!(policy("script-src https://cdn.example 'unsafe-inline'"), "script-src https://cdn.example 'unsafe-inline'; script-src-elem https://cdn.example 'unsafe-inline' 'self'");
        assert_eq!(policy("script-src 'nonce-a' 'strict-dynamic' 'unsafe-inline'; connect-src https://api.example"),
            "script-src 'nonce-a' 'strict-dynamic' 'unsafe-inline'; script-src-elem 'nonce-a' 'strict-dynamic' 'unsafe-inline' 'nonce-N'; connect-src https://api.example 'self' ws://localhost:15173");
    }

    #[test]
    fn only_the_apps_own_address_is_moved() {
        let to = |a: &str| moved(a, "http://localhost:5173", "http://localhost:15173").map(|v| v.to_str().unwrap().to_string());
        assert_eq!(to("http://localhost:5173").as_deref(), Some("http://localhost:15173"));
        assert_eq!(to("http://127.0.0.1:5173/a?b=/c").as_deref(), Some("http://localhost:15173/a?b=/c"));
        for other in ["http://localhost:5174/", "https://localhost:5173/", "https://login.example/?back=http://localhost:5173/", "/a", "null"] { assert_eq!(to(other), None, "{other}"); }
    }
}
