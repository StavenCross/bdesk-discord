//! The caller supplies one desktop per request. Never fall back across desktops.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Desktop {
    Agent,
    Human,
}
impl Desktop {
    pub fn parse(name: &str) -> Result<Self> {
        match name {
            "agent" => Ok(Self::Agent),
            "human" => Ok(Self::Human),
            _ => Err("desktop_required"),
        }
    }
}
pub fn human_window(data: &Value) -> Result<&str> {
    if data["truncated"] == true {
        return Err("narrow_window_list");
    }
    let mut windows = data["windows"]
        .as_array()
        .ok_or("focus_discord")?
        .iter()
        .filter(|r| {
            r["minimized"] == false
                && r["window_class"].as_str().is_some_and(|c| {
                    c.eq_ignore_ascii_case("discord")
                        || c.eq_ignore_ascii_case("com.discordapp.Discord")
                })
        });
    let hit = windows.next().ok_or("focus_discord")?;
    if windows.next().is_some() {
        return Err("multiple_discord_windows");
    }
    string(hit, "ref")
}

impl App {
    // Human Desktop chords use the existing foreground window API.
    pub fn chord(&self, key: &str) -> Result<()> {
        self.1
            .call(&["pointer", &self.0, &format!("shortcut:{key}")], None)?;
        Ok(())
    }
}

// Chromium moves accessibility focus to a result while the search box
// still receives typing. Require the switcher to remain visible in that case.
pub fn key_target(page: &Value, field: &str, switcher: bool) -> bool {
    matches!(rows(page),Ok([r]) if r["focused"]==true && if field=="Quick Switcher" {
        switcher && (r["role"]=="list item" || (r["role"]=="combo box" && r["name"]==field))
    }else{r["role"]=="entry" && r["name"]==field})
}
