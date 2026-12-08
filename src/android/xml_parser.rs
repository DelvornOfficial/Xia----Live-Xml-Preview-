//! Lightweight, zero-dependency Android XML layout parser for Xia.

use std::collections::HashMap;

/// Represents a single parsed XML tag node in an Android layout tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XmlNode {
    pub tag: String,
    pub attrs: HashMap<String, String>,
    pub children: Vec<XmlNode>,
}

impl XmlNode {
    /// Looks up an Android attribute by short name (e.g., `"text"` matches `"android:text"` or `"text"`).
    pub fn attr(&self, name: &str) -> Option<&str> {
        let prefixed = format!("android:{name}");
        self.attrs
            .get(&prefixed)
            .or_else(|| self.attrs.get(name))
            .map(String::as_str)
    }

    /// Counts total nodes in this subtree.
    pub fn count_nodes(&self) -> usize {
        1 + self.children.iter().map(XmlNode::count_nodes).sum::<usize>()
    }
}

/// Parses an XML layout document into a root [`XmlNode`].
pub fn parse_xml(input: &str) -> Result<XmlNode, String> {
    let mut parser = Parser::new(input);
    parser.skip_ws_and_comments();
    if parser.starts_with("<?") {
        parser.skip_until("?>")?;
        parser.skip_ws_and_comments();
    }
    parser.parse_element()
}

struct Parser<'a> {
    src: &'a str,
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(src: &'a str) -> Self {
        Self { src, pos: 0 }
    }

    fn rest(&self) -> &'a str {
        &self.src[self.pos..]
    }

    fn starts_with(&self, pat: &str) -> bool {
        self.rest().starts_with(pat)
    }

    fn is_eof(&self) -> bool {
        self.pos >= self.src.len()
    }

    fn skip_ws(&mut self) {
        while let Some(ch) = self.rest().chars().next() {
            if ch.is_whitespace() {
                self.pos += ch.len_utf8();
            } else {
                break;
            }
        }
    }

    fn skip_until(&mut self, marker: &str) -> Result<(), String> {
        let idx = self
            .rest()
            .find(marker)
            .ok_or_else(|| format!("Expected closing '{marker}'"))?;
        self.pos += idx + marker.len();
        Ok(())
    }

    fn skip_ws_and_comments(&mut self) {
        loop {
            self.skip_ws();
            if self.starts_with("<!--") {
                if self.skip_until("-->").is_err() {
                    break;
                }
            } else {
                break;
            }
        }
    }

    fn read_ident(&mut self) -> Result<String, String> {
        let start = self.pos;
        while let Some(ch) = self.rest().chars().next() {
            if ch.is_alphanumeric() || matches!(ch, '_' | '-' | ':' | '.') {
                self.pos += ch.len_utf8();
            } else {
                break;
            }
        }
        if self.pos == start {
            return Err(format!("Expected identifier at byte {}", self.pos));
        }
        Ok(self.src[start..self.pos].to_string())
    }

    fn read_quoted(&mut self) -> Result<String, String> {
        let quote = self
            .rest()
            .chars()
            .next()
            .filter(|c| *c == '"' || *c == '\'')
            .ok_or_else(|| format!("Expected quoted attribute value at byte {}", self.pos))?;
        self.pos += quote.len_utf8();

        let start = self.pos;
        let end_rel = self
            .rest()
            .find(quote)
            .ok_or_else(|| "Unterminated string attribute".to_string())?;
        let val = self.src[start..start + end_rel].to_string();
        self.pos += end_rel + quote.len_utf8();
        Ok(val)
    }

    fn parse_attributes(&mut self) -> Result<HashMap<String, String>, String> {
        let mut attrs = HashMap::new();
        loop {
            self.skip_ws();
            if self.starts_with("/>") || self.starts_with(">") || self.is_eof() {
                break;
            }
            let key = self.read_ident()?;
            self.skip_ws();
            if !self.starts_with("=") {
                return Err(format!("Expected '=' after attribute '{key}'"));
            }
            self.pos += 1;
            self.skip_ws();
            let val = self.read_quoted()?;
            attrs.insert(key, val);
        }
        Ok(attrs)
    }

    fn parse_element(&mut self) -> Result<XmlNode, String> {
        self.skip_ws_and_comments();
        if !self.starts_with("<") || self.starts_with("</") {
            return Err(format!("Expected opening '<tag>' at byte {}", self.pos));
        }
        self.pos += 1;

        let tag = self.read_ident()?;
        let attrs = self.parse_attributes()?;

        if self.starts_with("/>") {
            self.pos += 2;
            return Ok(XmlNode {
                tag,
                attrs,
                children: Vec::new(),
            });
        }
        if !self.starts_with(">") {
            return Err(format!("Unclosed tag '<{tag}>'"));
        }
        self.pos += 1;

        let mut children = Vec::new();
        loop {
            self.skip_ws_and_comments();
            if self.is_eof() {
                return Err(format!("Missing closing tag '</{tag}>'"));
            }
            if self.starts_with("</") {
                self.pos += 2;
                let close_tag = self.read_ident()?;
                self.skip_ws();
                if !self.starts_with(">") {
                    return Err(format!("Expected '>' after '</{close_tag}'"));
                }
                self.pos += 1;
                if close_tag != tag {
                    return Err(format!("Mismatched tag: expected '</{tag}>', found '</{close_tag}>'"));
                }
                break;
            }
            if self.starts_with("<") {
                children.push(self.parse_element()?);
            } else {
                // Skip inline text content between tags.
                self.pos += 1;
            }
        }

        Ok(XmlNode {
            tag,
            attrs,
            children,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nested_android_layout() {
        let xml = r##"
            <LinearLayout android:orientation="vertical" android:padding="16dp">
                <TextView android:text="Hello Xia" />
                <Button android:text="Build" android:background="#6366F1" />
            </LinearLayout>
        "##;
        let root = parse_xml(xml).expect("valid XML should parse");
        assert_eq!(root.tag, "LinearLayout");
        assert_eq!(root.attr("orientation"), Some("vertical"));
        assert_eq!(root.children.len(), 2);
        assert_eq!(root.children[0].attr("text"), Some("Hello Xia"));
        assert_eq!(root.children[1].tag, "Button");
        assert_eq!(root.count_nodes(), 3);
    }

    #[test]
    fn rejects_mismatched_closing_tag() {
        let xml = r#"<LinearLayout><TextView android:text="Hi" /></FrameLayout>"#;
        assert!(parse_xml(xml).is_err());
    }
}
