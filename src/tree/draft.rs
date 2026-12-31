//! Accept plain text only, including the empty editor sentinel.
use super::*;
impl Tree {
    pub(super) fn draft(&self, n: &Node) -> Result<String> {
        let mut text = self.text(n)?;
        let mut showing = true;
        if text == "\u{fffc}" {
            let block = one(self.children(n)?)?;
            if !matches!(self.role(&block)?.as_str(), "section" | "paragraph")
                || self.flags(&block)? & 0x42000000 != 0x42000000
            {
                return Err("complex_draft");
            }
            let kids = self.children(&block)?;
            if kids.is_empty() {
                return Err("no_leaves");
            }
            for leaf in kids {
                if self.role(&leaf)? != "static" {
                    return Err("rich_draft");
                }
                let flags = self.flags(&leaf)?;
                if flags & 0x40000000 == 0 {
                    return Err("hidden");
                }
                showing &= flags & 0x02000000 != 0;
            }
            text = self.text(&block)?;
        }
        if text.chars().count() > 4096 {
            return Err("long_draft");
        }
        Ok(plain(&text, showing)?.to_owned())
    }
}
