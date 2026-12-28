//! A wrapped app in a browser jelly drives. That browser starts empty, so the
//! person's login is never in it. What it is logged in as is kept per wrap: a
//! `jelly film` that logs in leaves its cookies and storage here, and the next
//! film or look starts with them.

use super::browser::Devtools;
use super::*;
use std::path::PathBuf;

/// The login of a wrap's renders, as it is kept in the home.
#[derive(Serialize, Deserialize, Default)]
struct Login {
    cookies: Value,
    /// The app's localStorage.
    local: Value,
}

pub(crate) struct Visit {
    /// The wrap's address, without a path.
    pub(crate) origin: String,
    /// Where the login is kept (`Store::login_path`).
    pub(crate) login: PathBuf,
    /// The token of the `jelly look` render this is, or none for the app without jelly on it.
    pub(crate) token: Option<String>,
}

impl Visit {
    /// Makes the browser this wrap's: its login, and the header that tells the
    /// wrap no person is there. Call before the first page.
    pub(super) async fn enter(&self, cdp: &mut Devtools) -> Result<(), String> {
        cdp.call("Page.enable", json!({})).await?;
        cdp.call("Network.enable", json!({})).await?;
        cdp.call("Network.setExtraHTTPHeaders", json!({"headers": {(wrap::RENDER): self.token.as_deref().unwrap_or("app")}})).await?;
        let Some(login) = std::fs::read(&self.login).ok().and_then(|b| serde_json::from_slice::<Login>(&b).ok()) else { return Ok(()) };
        cdp.call("Network.setCookies", json!({"cookies": login.cookies})).await?;
        cdp.call("Page.navigate", json!({"url": format!("{}/__jelly/blank", self.origin)})).await?;
        cdp.event("Page.loadEventFired").await?;
        cdp.eval(&format!("for (const [k, v] of Object.entries({})) localStorage.setItem(k, v)", login.local)).await?;
        cdp.forget();
        Ok(())
    }

    /// Keeps the login the browser has now, for the next one.
    pub(super) async fn leave(&self, cdp: &mut Devtools) -> Result<(), String> {
        let had: Login = std::fs::read(&self.login).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let mut cookies = cdp.call("Network.getAllCookies", json!({})).await?["cookies"].take();
        for c in cookies.as_array_mut().into_iter().flatten().filter_map(Value::as_object_mut) {
            // -1 is a cookie for as long as the browser runs, which is said by saying nothing.
            if c.get("expires").and_then(Value::as_f64).is_some_and(|e| e < 0.0) { c.remove("expires"); }
            for k in ["size", "session", "sourcePort"] { c.remove(k); }
        }
        let local = cdp.eval(&format!("location.origin === {} ? {{ ...localStorage }} : null", json!(self.origin))).await.unwrap_or(Value::Null);
        let login = Login { cookies, local: if local.is_null() { had.local } else { local } };
        let save = || {
            let dir = self.login.parent().expect("a login is in a folder");
            std::fs::create_dir_all(dir)?;
            #[cfg(unix)]
            std::fs::set_permissions(dir, std::os::unix::fs::PermissionsExt::from_mode(0o700))?;
            crate::store::write_atomic(&self.login, &serde_json::to_vec(&login)?)
        };
        save().map_err(|e: std::io::Error| format!("could not keep the login of this browser: {e}"))
    }
}
