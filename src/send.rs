//! The caller decides what to send. A keypress cannot prove remote delivery.
use super::*;
pub fn composer(page: &Value) -> Result<&Value> {
    if page["truncated"] == true || !page["next_offset"].is_null() {
        return Err("partial_results");
    }
    let mut fields = rows(page)?.iter().filter(|r| {
        r["role"] == "entry"
            && r["name"]
                .as_str()
                .is_some_and(|s| s.starts_with("Message "))
    });
    let field = fields.next().ok_or("open_composer")?;
    if fields.next().is_some() || field["name_truncated"] == true || field["enabled"] == false {
        return Err("check_composer");
    }
    Ok(field)
}
impl App {
    // A window can contain several conversations. Recheck the focused editor
    // and title immediately before input. UI state can still change between calls.
    fn target(&self, title: &str, field: &str) -> Result<()> {
        let page = self.web("entry")?;
        let editor = composer(&page)?;
        if editor["name"] != field || editor["focused"] != true || self.document()? != title {
            return Err("check_destination");
        }
        Ok(())
    }
    pub fn dispatch(&self, title: &str, field: &str) -> Result<Value> {
        self.target(title, field)?;
        let result = if self.1 == Desktop::Human {
            self.chord("Enter")
        } else {
            self.plan(enter_steps(field)).map(|_| ())
        };
        result.map_err(|_| "check_discord_before_retry")?;
        Ok(json!({"enter_pressed":true,"delivery":"unconfirmed"}))
    }
    pub fn send(&self, title: &str, field: &str, text: &str) -> Result<Value> {
        let input = keys(text)?;
        let before = self.read_draft()?;
        if before["destination"] != title || before["composer"] != field {
            return Err("check_destination");
        }
        if before["text"] != "" {
            return Err("draft_present");
        }
        self.plan(json!([{"action":"web","role":"entry","name":field},{"action":"focus","target":"previous"}]))?;
        for chunk in input.chunks(10) {
            self.target(title, field)?;
            self.type_keys(field, chunk)?;
        }
        // Electron can expose the previous text briefly after key dispatch.
        // Poll observations only. Never repeat a key or accept a changed target.
        for attempt in 0..=5 {
            let after = self.read_draft()?;
            if after["destination"] != title
                || after["composer"] != field
                || after["focused"] != true
            {
                return Err("check_destination");
            }
            if after["text"] == text {
                return self.dispatch(title, field);
            }
            if attempt < 5 {
                std::thread::sleep(std::time::Duration::from_millis(60));
            }
        }
        Err("inspect_draft")
    }
}

// A successful query can have zero rows. Require a unique previous match before Enter.
pub(super) fn enter_steps(field: &str) -> Value {
    json!([
        {"action":"web","role":"focused","name":field},
        {"action":"read","target":"previous"},
        {"action":"shortcut","keys":"Enter"}
    ])
}
