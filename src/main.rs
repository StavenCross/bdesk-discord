//! One API v1 call on the caller's selected desktop checkout.
use serde_json::{Value, json};
use std::{
    env,
    io::{self, Read, Write},
    process::{Command, Stdio},
};
mod desktop;
use desktop::{Desktop, human_window};
mod navigate;
mod send;
mod tree;
use navigate::Target;
#[cfg(test)]
mod tests;
type Result<T> = std::result::Result<T, &'static str>;

impl Desktop {
    fn call(self, args: &[&str], body: Option<&Value>) -> Result<Value> {
        let mut child = Command::new(env::var_os("BDESK_BIN").ok_or("host_required")?)
            .arg(match self {
                Self::Agent => "private",
                Self::Human => "personal",
            })
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| "host_unavailable")?;
        if let Some(v) = body {
            let bytes = match v {
                Value::String(t) => t.as_bytes().to_vec(),
                _ => v.to_string().into_bytes(),
            };
            child
                .stdin
                .take()
                .unwrap()
                .write_all(&bytes)
                .map_err(|_| "host_write")?;
        }
        let out = child.wait_with_output().map_err(|_| "host_unavailable")?;
        let mut reply: Value = serde_json::from_slice(&out.stdout).map_err(|_| "invalid_reply")?;
        if !out.status.success() || reply["status"] != "verified" {
            return Err(match reply["code"].as_str() {
                Some("stale_checkout" | "not_owner" | "session_required") => "checkout_required",
                Some("human_control" | "stopped" | "handoff") => "operator_changed",
                Some("application_not_focused" | "window_changed") => "focus_changed",
                _ => "inspect_desktop",
            });
        }
        Ok(reply["data"].take())
    }
}
struct App(String, Desktop);
impl App {
    fn current(desktop: Desktop) -> Result<Self> {
        if desktop == Desktop::Human {
            let data = desktop.call(&["app", "find", "Discord"], None)?;
            return Ok(Self(human_window(&data)?.into(), desktop));
        }
        let data = desktop.call(&["app", "list", "owned"], None)?;
        let row = data["apps"]
            .as_array()
            .ok_or("checkout_required")?
            .iter()
            .find(|r| r["name"] == "com.discordapp.Discord" && r["focused"] == true)
            .ok_or("focus_discord")?;
        Ok(Self(string(row, "app")?.into(), desktop))
    }
    fn plan(&self, steps: Value) -> Result<Value> {
        let mut data = self.1.call(&["app", "plan", &self.0], Some(&steps))?;
        Ok(data["last"].take())
    }
    fn web(&self, role: &str) -> Result<Value> {
        self.plan(json!([{"action":"web","role":role}]))
    }
}
fn string<'a>(v: &'a Value, k: &str) -> Result<&'a str> {
    v[k].as_str()
        .filter(|s| !s.trim().is_empty() && s.len() <= 256 && !s.chars().any(char::is_control))
        .ok_or("invalid_argument")
}
fn rows(page: &Value) -> Result<&[Value]> {
    page["controls"]
        .as_array()
        .map(Vec::as_slice)
        .ok_or("missing_controls")
}
fn run(req: Value) -> Result<Value> {
    if req["api"] != 1 {
        return Err("unsupported_api");
    }
    let a = &req["arguments"];
    let app = App::current(Desktop::parse(
        &env::var("BDESK_DESKTOP").map_err(|_| "desktop_required")?,
    )?)?;
    let name = || string(a, "name");
    let limit = || {
        a["limit"]
            .as_u64()
            .filter(|n| (1..=10).contains(n))
            .ok_or("limit_1_to_10")
    };
    match req["command"].as_str() {
        Some("find-server") => app.open(Target::Server(name()?)),
        Some("find-channel") => app.open(Target::Channel(string(a, "server")?, name()?)),
        Some("find-dm") => app.open(Target::Dm(name()?)),
        Some("read-messages") => app.messages(None, limit()? as usize),
        Some("read-thread") => app.messages(Some(name()?), limit()? as usize),
        Some("read-draft") => app.read_draft(),
        Some("send-draft") => app.dispatch(string(a, "destination")?, string(a, "composer")?),
        Some("send-message") => app.send(
            string(a, "destination")?,
            string(a, "composer")?,
            message(a["text"].as_str().ok_or("invalid_argument")?)?,
        ),
        _ => Err("unknown_command"),
    }
}
fn main() {
    let result = serde_json::from_reader(io::stdin().lock().take(65536))
        .map_err(|_| "invalid_request")
        .and_then(run);
    println!(
        "{}",
        match result {
            Ok(data) => json!({"status":"ok","data":data}),
            Err(code) => json!({"status":"error","code":code}),
        }
    );
}

fn message(text: &str) -> Result<&str> {
    if text.trim().is_empty()
        || text.chars().count() > 2000
        || text.chars().any(|c| c.is_control() && c != '\n')
    {
        return Err("plain_message_required");
    }
    Ok(text)
}
