//! The caller decides what to send. A keypress cannot prove remote delivery.
use super::*;
pub fn draft(data: &Value) -> Result<&str> {
    let text = data["text"].as_str().ok_or("inspect_draft")?;
    if data["truncated"] == true || text.contains('\u{fffc}') {
        return Err("inspect_draft");
    }
    Ok(if text == "\u{feff}\n" { "" } else { text })
}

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
    pub fn read_draft(&self) -> Result<Value> {
        let doc = self.document()?;
        let page = self.web("entry")?;
        let field = composer(&page)?;
        let data = call(&["app", "read", string(field, "ref")?], None)?;
        if self.document()? != doc {
            return Err("conversation_changed");
        }
        Ok(
            json!({"destination":doc.1,"composer":field["name"],"focused":field["focused"],"text":draft(&data)?}),
        )
    }
    // A window can contain several conversations. Recheck the focused editor
    // and title immediately before input. UI state can still change between calls.
    fn target(&self, title: &str, field: &str) -> Result<()> {
        let page = self.web("entry")?;
        let editor = composer(&page)?;
        if editor["name"] != field || editor["focused"] != true || self.document()?.1 != title {
            return Err("check_destination");
        }
        Ok(())
    }
    pub fn dispatch(&self, title: &str, field: &str) -> Result<Value> {
        self.target(title, field)?;
        self.plan(json!([{"action":"web","role":"focused","name":field},{"action":"read","target":"previous"},{"action":"shortcut","keys":"Enter"}]))
            .map_err(|_|"check_discord_before_retry")?;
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
        let after = self.read_draft()?;
        if after["destination"] != title
            || after["text"] != text
            || after["composer"] != field
            || after["focused"] != true
        {
            return Err("inspect_draft");
        }
        self.dispatch(title, field)
    }
}
