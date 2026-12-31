//! Scope each read to one Discord frame on the selected accessibility bus.
mod draft;
use super::*;
use std::time::Duration;
use zbus::{
    blocking::{Connection, connection::Builder},
    zvariant::{OwnedObjectPath, OwnedValue},
};

type Node = (String, OwnedObjectPath);
const API: &str = "org.a11y.atspi.Accessible";
const TEXT: &str = "org.a11y.atspi.Text";
fn one<T>(mut values: Vec<T>) -> Result<T> {
    if values.len() != 1 {
        return Err("need_one");
    }
    Ok(values.pop().unwrap())
}
pub(super) fn plain(text: &str, show: bool) -> Result<&str> {
    if text == "\u{feff}\n" {
        return Ok("");
    }
    if !show || text.contains('\u{fffc}') {
        return Err("unsupported_draft");
    }
    Ok(text)
}
fn connect(address: &str) -> Result<Connection> {
    Builder::address(address)
        .map_err(|_| "address")?
        .method_timeout(Duration::from_secs(1))
        .build()
        .map_err(|_| "bus")
}
struct Tree(Connection);
impl Tree {
    fn open() -> Result<Self> {
        let addr = env::var("DBUS_SESSION_BUS_ADDRESS").map_err(|_| "no_session")?;
        let bus = connect(&addr)?;
        let a: String = bus
            .call_method(
                Some("org.a11y.Bus"),
                "/org/a11y/bus",
                Some("org.a11y.Bus"),
                "GetAddress",
                &(),
            )
            .map_err(|_| "no_accessibility")?
            .body()
            .deserialize()
            .map_err(|_| "no_address")?;
        Ok(Self(connect(&a)?))
    }
    fn call<T: serde::de::DeserializeOwned + zbus::zvariant::Type>(
        &self,
        n: &Node,
        method: &str,
    ) -> Result<T> {
        self.0
            .call_method(Some(n.0.as_str()), n.1.as_str(), Some(API), method, &())
            .map_err(|_| "object")?
            .body()
            .deserialize()
            .map_err(|_| "reply")
    }
    fn children(&self, n: &Node) -> Result<Vec<Node>> {
        let kids: Vec<Node> = self.call(n, "GetChildren")?;
        if kids.len() > 512 || kids.iter().any(|k| k.0 != n.0) {
            return Err("scope");
        }
        Ok(kids)
    }
    fn name(&self, n: &Node) -> Result<String> {
        let v: OwnedValue = self
            .0
            .call_method(
                Some(n.0.as_str()),
                n.1.as_str(),
                Some("org.freedesktop.DBus.Properties"),
                "Get",
                &(API, "Name"),
            )
            .map_err(|_| "property")?
            .body()
            .deserialize()
            .map_err(|_| "value")?;
        v.try_into().map_err(|_| "name")
    }
    fn text(&self, n: &Node) -> Result<String> {
        self.0
            .call_method(
                Some(n.0.as_str()),
                n.1.as_str(),
                Some(TEXT),
                "GetText",
                &(0i32, 4097i32),
            )
            .map_err(|_| "text")?
            .body()
            .deserialize()
            .map_err(|_| "text_value")
    }
    fn role(&self, n: &Node) -> Result<String> {
        self.call(n, "GetRoleName")
    }
    fn flags(&self, n: &Node) -> Result<u32> {
        self.call::<Vec<u32>>(n, "GetState")?
            .first()
            .copied()
            .ok_or("state")
    }
    fn app(&self) -> Result<Node> {
        let root = (
            "org.a11y.atspi.Registry".into(),
            OwnedObjectPath::try_from("/org/a11y/atspi/accessible/root").unwrap(),
        );
        let apps: Vec<Node> = self.call(&root, "GetChildren")?;
        one(apps
            .into_iter()
            .filter(|n| {
                self.name(n)
                    .is_ok_and(|s| s.eq_ignore_ascii_case("discord"))
            })
            .collect())
        .map_err(|_| "ambiguous_or_missing_app")
    }
    fn scan(&self) -> Result<Page> {
        let app = self.app()?;
        let mut roots = vec![];
        for node in self.children(&app)? {
            if self.role(&node)? == "frame" && self.flags(&node)? & 0x42000000 == 0x42000000 {
                roots.push(node);
            }
        }
        let frame = one(roots).map_err(|_| "frame")?;
        let mut todo = vec![frame];
        let mut docs = vec![];
        let mut lists = vec![];
        let mut entries = vec![];
        let mut switcher = false;
        let mut visited = 0;
        while let Some(node) = todo.pop() {
            visited += 1;
            if visited > 1400 {
                return Err("limit");
            }
            match self.role(&node)?.as_str() {
                "document web" => {
                    docs.push((node.clone(), self.name(&node)?));
                }
                "list" => {
                    if self.name(&node)?.starts_with("Messages in ") {
                        lists.push(node);
                    }
                    continue;
                }
                "entry" | "text" => {
                    if self.name(&node)?.starts_with("Message ") {
                        entries.push(node);
                    }
                    continue;
                }
                "combo box" => {
                    switcher |= self.name(&node)? == "Quick Switcher";
                    continue;
                }
                "frame" | "section" | "panel" | "landmark" | "grouping" | "scroll pane"
                | "form" | "footer" => {}
                _ => continue,
            }
            todo.extend(self.children(&node)?);
        }
        let (doc, title) = one(docs).map_err(|_| "document")?;

        if title.trim().is_empty() || self.name(&doc)? != title {
            return Err("conversation_changed");
        }
        Ok(Page {
            doc,
            title,
            lists,
            entries,
            switcher,
        })
    }
    fn summaries(&self, list: &Node, limit: usize) -> Result<Vec<Value>> {
        let mut summaries = vec![];
        let mut total = 0;
        for node in self.children(list)?.into_iter().rev().take(48) {
            if self.role(&node)? != "list item" || self.flags(&node)? & 0x42000000 != 0x42000000 {
                continue;
            }
            for article in self.children(&node)? {
                if self.role(&article)? != "article"
                    || self.flags(&article)? & 0x42000000 != 0x42000000
                {
                    continue;
                }
                let label = self.name(&article)?;
                total += label.len();
                if total > 64000 {
                    return Err("oversize");
                }
                summaries.push(json!({"summary":label,"truncated":false}));
                break;
            }
            if summaries.len() == limit {
                break;
            }
        }
        summaries.reverse();

        Ok(summaries)
    }
}
struct Page {
    doc: Node,
    title: String,
    lists: Vec<Node>,
    entries: Vec<Node>,
    switcher: bool,
}
pub(super) fn choose(names: &[&str], wanted: Option<&str>) -> Result<usize> {
    let mut hits = names.iter().enumerate().filter(|(_, s)| {
        s.strip_prefix("Messages in ")
            .is_some_and(|n| wanted.is_none_or(|w| n == w))
    });
    let (i, _) = hits.next().ok_or("open_conversation")?;
    if hits.next().is_some() {
        return Err("multiple_conversations");
    }
    Ok(i)
}
impl App {
    pub fn document(&self) -> Result<String> {
        let page = Tree::open()?.scan()?;
        if page.switcher {
            return Err("close_switcher");
        }
        Ok(page.title)
    }
    pub fn read_draft(&self) -> Result<Value> {
        let tree = Tree::open()?;
        let page = tree.scan()?;
        let editor = one(page.entries).map_err(|_| "open_composer")?;
        let text = tree.draft(&editor)?;
        let flags = tree.flags(&editor)?;
        if page.switcher || flags & 0x42000000 != 0x42000000 || tree.name(&page.doc)? != page.title
        {
            return Err("check_destination");
        }
        Ok(
            json!({"destination":page.title,"composer":tree.name(&editor)?,"text":text,"focused":flags&0x1000!=0}),
        )
    }
    pub fn messages(&self, name: Option<&str>, limit: usize) -> Result<Value> {
        let tree = Tree::open()?;
        let page = tree.scan()?;
        let labels = page
            .lists
            .iter()
            .map(|n| tree.name(n))
            .collect::<Result<Vec<_>>>()?;
        let i = choose(&labels.iter().map(String::as_str).collect::<Vec<_>>(), name)?;
        let messages = tree.summaries(&page.lists[i], limit)?;
        if tree.name(&page.doc)? != page.title || tree.name(&page.lists[i])? != labels[i] {
            return Err("conversation_changed");
        }
        Ok(
            json!({"destination":page.title,"list":labels[i],"visible_only":true,"messages":messages}),
        )
    }
}
