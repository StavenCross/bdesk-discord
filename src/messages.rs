//! Follow semantic containers so sidebar reordering does not change the target.
use super::*;
use std::collections::VecDeque;

fn role(row: &Value) -> &str {
    row["native_role"]
        .as_str()
        .or(row["role"].as_str())
        .unwrap_or("")
}
pub fn choose<'a>(lists: &'a [Value], name: Option<&str>) -> Result<&'a Value> {
    if lists.iter().any(|r| {
        r["name_truncated"] == true
            && r["name"]
                .as_str()
                .is_some_and(|s| s.starts_with("Messages in "))
    }) {
        return Err("long_conversation_name");
    }
    let mut hits = lists.iter().filter(|r| {
        r["name"]
            .as_str()
            .and_then(|s| s.strip_prefix("Messages in "))
            .is_some_and(|n| name.is_none_or(|wanted| wanted == n))
    });
    let first = hits.next().ok_or("open_conversation")?;
    if hits.next().is_some() {
        return Err("multiple_conversations");
    }
    Ok(first)
}
impl App {
    fn children(&self, path: &str) -> Result<Vec<Value>> {
        let mut page = call(&["app", "web-tree", &self.0, "--path", path], None)?;
        if page["truncated"] == true || !page["next_offset"].is_null() {
            return Err("partial_tree");
        }
        page["controls"]
            .as_array_mut()
            .map(std::mem::take)
            .ok_or("missing_controls")
    }
    fn walk(&self, start: &str, wanted: &str) -> Result<Vec<Value>> {
        let mut pending = VecDeque::from([start.to_owned()]);
        let mut found = vec![];
        for _ in 0..96 {
            let Some(path) = pending.pop_front() else {
                return Ok(found);
            };
            for row in self.children(&path)? {
                match role(&row) {
                    r if r == wanted => found.push(row),
                    "section" | "panel" | "landmark" | "grouping" | "scroll pane" => {
                        pending.push_back(string(&row, "path")?.into())
                    }
                    _ => {}
                }
            }
        }
        Err("tree_limit")
    }
    pub fn document(&self) -> Result<(String, String)> {
        let docs = self.walk("0", "document web")?;
        let [doc] = docs.as_slice() else {
            return Err("check_document");
        };
        if doc["name_truncated"] == true {
            return Err("long_title");
        }
        Ok((string(doc, "path")?.into(), string(doc, "name")?.into()))
    }
    fn article(&self, row: &Value) -> Result<Option<Value>> {
        let items = self.children(string(row, "path")?)?;
        let Some(article) = items.iter().find(|r| role(r) == "article") else {
            return Ok(None);
        };
        let mut summary = article["name"].clone();
        let mut clipped = article["name_truncated"] == true;
        if clipped && let Some(reference) = article["ref"].as_str() {
            let detail = call(&["app", "inspect", reference], None)?;
            if let Some(s) = detail["native"]["name"].as_str() {
                summary = json!(s);
                clipped = detail["native"]["name_truncated"] == true;
            }
        }
        Ok(Some(json!({"summary":summary,"truncated":clipped})))
    }
    pub fn messages(&self, name: Option<&str>, limit: usize) -> Result<Value> {
        let (path, title) = self.document()?;
        let lists = self.walk(&path, "list")?;
        let list = choose(&lists, name)?;
        let mut messages = vec![];
        for row in self
            .children(string(list, "path")?)?
            .iter()
            .rev()
            .filter(|v| role(v) == "list item")
            .take(24)
        {
            if let Some(msg) = self.article(row)? {
                messages.push(msg);
            }
            if messages.len() == limit {
                break;
            }
        }
        messages.reverse();
        if self.document()?.1 != title {
            return Err("conversation_changed");
        }
        Ok(json!({"destination":title,"list":list["name"],"visible_only":true,"messages":messages}))
    }
}
