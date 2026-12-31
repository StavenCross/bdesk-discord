//! Discord's English Quick Switcher. Match whole fields, never pick the first hit.
use super::*;
use std::{thread::sleep, time::Duration};

pub enum Target<'a> {
    Server(&'a str),
    Channel(&'a str, &'a str),
    Dm(&'a str),
}
impl Target<'_> {
    fn name(&self) -> &str {
        match self {
            Self::Server(n) | Self::Channel(_, n) | Self::Dm(n) => n,
        }
    }
    pub fn matches(&self, label: &str) -> bool {
        let fields = label.split(", ").collect::<Vec<_>>();
        match (self, fields.as_slice()) {
            (Self::Server(name), [v, "Server"]) => v.eq_ignore_ascii_case(name),
            (Self::Channel(server, name), [v, "Text Channel" | "Thread", s, ..]) => {
                v.eq_ignore_ascii_case(name) && s.eq_ignore_ascii_case(server)
            }
            (Self::Dm(name), [v, "User", ..]) => v.eq_ignore_ascii_case(name),
            _ => false,
        }
    }
    fn arrived(&self, title: &str) -> bool {
        match self {
            Self::Server(n) => title
                .rsplit(" | ")
                .next()
                .is_some_and(|s| s.eq_ignore_ascii_case(n)),
            Self::Channel(s, n) => {
                title.eq_ignore_ascii_case(&format!("#{n} | {s}"))
                    || (title.ends_with(&format!(" | {s}")) && title.split(" | ").any(|v| v == *n))
            }
            Self::Dm(n) => title.trim_start_matches('@').eq_ignore_ascii_case(n),
        }
    }
}
pub fn unique<'a>(items: &'a [Value], target: &Target) -> Result<&'a str> {
    let mut matches = items.iter().filter(|r| {
        r["role"] == "list item"
            && r["name_truncated"] != true
            && r["enabled"] != false
            && r["name"].as_str().is_some_and(|s| target.matches(s))
    });
    let row = matches.next().ok_or("no_match")?;
    if matches.next().is_some() {
        return Err("ambiguous_destination");
    }
    string(row, "ref")
}

impl App {
    fn search(&self, word: &str) -> Result<()> {
        let field = "Quick Switcher";
        let visible = rows(&self.web("combo box")?)?
            .iter()
            .any(|r| r["name"] == field);
        if !desktop::key_target(&self.web("focused")?, field, visible) {
            return Err("focus_changed");
        }
        self.1.call(&["app", "keys", &self.0], Some(&json!(word)))?;
        Ok(())
    }
    pub fn open(&self, target: Target) -> Result<Value> {
        let word = target
            .name()
            .split(|c: char| !c.is_ascii_alphanumeric())
            .max_by_key(|s| s.len())
            .filter(|s| !s.is_empty())
            .ok_or("search_word_required")?;
        let query = word[..word.len().min(32)].to_ascii_lowercase();
        let active = self.web("focused")?;
        if rows(&active)?.iter().any(|r| r["name"] == "Quick Switcher") {
            return Err("close_switcher");
        }
        if self.1 == Desktop::Human {
            self.chord("Ctrl+K")?;
            self.plan(json!([{"action":"web"},{"action":"wait","role":"focused","name":"Quick Switcher"}]))?;
        } else {
            self.plan(
                json!([{"action":"web"},{"action":"shortcut","keys":"Ctrl+K"},
            {"action":"wait","role":"focused","name":"Quick Switcher"}]),
            )?;
        }
        self.search(&query)?;
        sleep(Duration::from_millis(250));
        let page = self.web("list item")?;
        if page["truncated"] == true || page.get("next_offset").is_some() {
            return Err("partial_results");
        }
        let item = unique(rows(&page)?, &target)?;
        self.1.call(
            &[
                "app",
                if self.1 == Desktop::Human {
                    "choose"
                } else {
                    "click"
                },
                item,
            ],
            None,
        )?;
        if self.1 == Desktop::Human {
            sleep(Duration::from_millis(160));
            let boxes = self.web("combo box")?;
            if rows(&boxes)?.iter().any(|r| r["name"] == "Quick Switcher") {
                let current = self.web("focused")?;
                if !matches!(rows(&current)?, [row] if confirm(row,&target)) {
                    return Err("verify_open_window");
                }
                self.chord("Enter")?;
            }
        }
        for _ in 0..5 {
            sleep(Duration::from_millis(180));
            let title = self.document()?;
            if target.arrived(&title)
                && rows(&self.web("focused")?)?
                    .iter()
                    .all(|r| r["name"] != "Quick Switcher")
            {
                return Ok(json!({"destination":title}));
            }
        }
        Err("verify_open_window")
    }
}

pub fn confirm(row: &Value, target: &Target) -> bool {
    row["role"] == "list item"
        && row["focused"] == true
        && row["name_truncated"] != true
        && row["enabled"] != false
        && row["name"].as_str().is_some_and(|s| target.matches(s))
}
