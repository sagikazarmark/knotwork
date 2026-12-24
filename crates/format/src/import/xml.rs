//! The XML reader of the Knotter and SVG-outline importers: `roxmltree` (a
//! non-validating DOM reader with entity handling, duplicate-attribute checks
//! and billion-laughs limits), its tree copied into the small [`Element`] DOM
//! the importers walk. Names are local names (prefixes dropped); namespace
//! declarations are not attributes. Nesting is capped at [`MAX_DEPTH`] and
//! the copy is iterative, so hostile input cannot overflow the stack.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// Deepest element nesting accepted.
const MAX_DEPTH: usize = 64;

/// An element: name, attributes in document order, and children.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Element {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Node>,
}

/// A child of an element.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Node {
    Element(Element),
    Text(String),
}

/// A parse error at a 1-based line and column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct XmlError {
    pub line: usize,
    pub col: usize,
    pub message: String,
}

impl Element {
    /// The value of attribute `name`.
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }

    /// Child elements named `name`, in order.
    pub fn children<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Element> + 'a {
        self.elements().filter(move |e| e.name == name)
    }

    /// All child elements.
    pub fn elements(&self) -> impl Iterator<Item = &Element> {
        self.children.iter().filter_map(|n| match n {
            Node::Element(e) => Some(e),
            Node::Text(_) => None,
        })
    }

    /// The first child element named `name`.
    pub fn child(&self, name: &str) -> Option<&Element> {
        self.elements().find(|e| e.name == name)
    }

    /// The concatenated text of the direct text children, trimmed.
    pub fn text(&self) -> String {
        let mut s = String::new();
        for n in &self.children {
            if let Node::Text(t) = n {
                s.push_str(t);
            }
        }
        s.trim().to_string()
    }
}

/// Parses a document and returns its root element.
pub(crate) fn parse(src: &str) -> Result<Element, XmlError> {
    let opts = roxmltree::ParsingOptions { allow_dtd: true, ..roxmltree::ParsingOptions::default() };
    let doc = roxmltree::Document::parse_with_options(src, opts).map_err(|e| {
        let p = e.pos();
        XmlError { line: p.row as usize, col: p.col as usize, message: e.to_string() }
    })?;
    // Depth-first over roxmltree's flat arena: a stack of elements being
    // built, each with the children of its source node still to copy.
    let root = doc.root_element();
    let mut stack: Vec<(Element, roxmltree::Children<'_, '_>)> = alloc::vec![(element(root), root.children())];
    loop {
        let Some((_, kids)) = stack.last_mut() else { unreachable!("the root is popped last") };
        let Some(kid) = kids.next() else {
            let (done, _) = stack.pop().expect("an open element");
            match stack.last_mut() {
                Some((parent, _)) => parent.children.push(Node::Element(done)),
                None => return Ok(done),
            }
            continue;
        };
        if kid.is_element() {
            if stack.len() >= MAX_DEPTH {
                let p = doc.text_pos_at(kid.range().start);
                return Err(XmlError {
                    line: p.row as usize,
                    col: p.col as usize,
                    message: "elements nested too deeply".to_string(),
                });
            }
            stack.push((element(kid), kid.children()));
        } else if let Some(t) = kid.text() {
            // Text and CDATA (comments and processing instructions have no text).
            if kid.is_text() {
                stack.last_mut().expect("an open element").0.children.push(Node::Text(t.to_string()));
            }
        }
    }
}

fn element(n: roxmltree::Node<'_, '_>) -> Element {
    Element {
        name: n.tag_name().name().to_string(),
        attrs: n.attributes().map(|a| (a.name().to_string(), a.value().to_string())).collect(),
        children: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_elements_attributes_and_text() {
        let doc = parse(
            "<?xml version=\"1.0\"?>\n<!DOCTYPE knot>\n<!-- c -->\n<knot version='4'>\
             <a x=\"1 &amp; 2\"/><b>  t&lt;&#x41;&#66; </b><c><![CDATA[<raw>]]></c></knot>",
        )
        .unwrap();
        assert_eq!(doc.name, "knot");
        assert_eq!(doc.attr("version"), Some("4"));
        assert_eq!(doc.child("a").unwrap().attr("x"), Some("1 & 2"));
        assert_eq!(doc.child("b").unwrap().text(), "t<AB");
        assert_eq!(doc.child("c").unwrap().text(), "<raw>");
        // Prefixed names come back local; namespace declarations are not attributes.
        let svg =
            parse("<svg:svg xmlns:svg=\"http://www.w3.org/2000/svg\" width=\"1\"><svg:path d=\"M0 0\"/></svg:svg>")
                .unwrap();
        assert_eq!((svg.name.as_str(), svg.attrs.len()), ("svg", 1));
        assert_eq!(svg.child("path").unwrap().attr("d"), Some("M0 0"));
        // A DOCTYPE with an internal subset, and an entity it declares.
        let dtd = parse("<!DOCTYPE k [<!ENTITY e \"ok\">]><k a=\"&e;\"/>").unwrap();
        assert_eq!(dtd.attr("a"), Some("ok"));
    }

    #[test]
    fn rejects_malformed_input() {
        for bad in ["", "<a>", "<a></b>", "<a/><b/>", "<a x=1/>", "<a x=\"1\" x=\"2\"/>", "x<a/>", "<a>&nope;</a>"] {
            assert!(parse(bad).is_err(), "{bad:?}");
        }
        let deep = "<a>".repeat(100) + &"</a>".repeat(100);
        let e = parse(&deep).unwrap_err();
        assert_eq!(e.message, "elements nested too deeply");
        assert!(parse(&("<a>".repeat(MAX_DEPTH) + &"</a>".repeat(MAX_DEPTH))).is_ok());
        let e = parse("<a>\n  <b></c>\n</a>").unwrap_err();
        assert_eq!(e.line, 2, "{e:?}");
        assert!(e.col >= 3, "{e:?}");
    }
}
