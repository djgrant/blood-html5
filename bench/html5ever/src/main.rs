//! How long html5ever takes to parse each file to a tree and free it: the median, in microseconds.
//!
//! The tree is a flat list, as in blood-html5. It keeps html5ever's own strings, which share text instead
//! of copying it.

use html5ever::interface::{ElemName, ElementFlags, NodeOrText, QuirksMode, TreeSink};
use html5ever::tendril::{StrTendril, TendrilSink};
use html5ever::{Attribute, QualName, expanded_name, local_name, ns, parse_document};
use std::borrow::Cow;
use std::cell::{Cell, Ref, RefCell};
use std::hint::black_box;
use std::time::Instant;

const NONE: u32 = u32::MAX;

#[allow(dead_code)] // the tree is only made, not read
enum Data {
    Root,
    Doctype(StrTendril, StrTendril, StrTendril),
    Text(StrTendril),
    Comment(StrTendril),
    Instruction(StrTendril, StrTendril),
    Element {
        name: QualName,
        attrs: Vec<Attribute>,
        contents: u32,
    },
}

struct Node {
    data: Data,
    parent: u32,
    first: u32,
    last: u32,
    previous: u32,
    next: u32,
}

#[derive(Default)]
struct Tree {
    nodes: RefCell<Vec<Node>>,
    quirks: Cell<Option<QuirksMode>>,
}

impl Tree {
    fn add(&self, data: Data) -> u32 {
        let mut nodes = self.nodes.borrow_mut();
        nodes.push(Node {
            data,
            parent: NONE,
            first: NONE,
            last: NONE,
            previous: NONE,
            next: NONE,
        });
        nodes.len() as u32 - 1
    }

    fn detach(&self, node: u32) {
        let mut nodes = self.nodes.borrow_mut();
        let Node {
            parent,
            previous,
            next,
            ..
        } = nodes[node as usize];
        if parent == NONE {
            return;
        }
        match previous {
            NONE => nodes[parent as usize].first = next,
            p => nodes[p as usize].next = next,
        }
        match next {
            NONE => nodes[parent as usize].last = previous,
            n => nodes[n as usize].previous = previous,
        }
        let n = &mut nodes[node as usize];
        (n.parent, n.previous, n.next) = (NONE, NONE, NONE);
    }

    /// Inserts before a child of `parent`, or after all of them if `before` is `NONE`.
    fn insert(&self, parent: u32, before: u32, child: NodeOrText<u32>) {
        let previous = match before {
            NONE => self.nodes.borrow()[parent as usize].last,
            b => self.nodes.borrow()[b as usize].previous,
        };
        let node = match child {
            NodeOrText::AppendNode(n) => {
                self.detach(n);
                n
            }
            NodeOrText::AppendText(text) => {
                if previous != NONE
                    && let Data::Text(old) = &mut self.nodes.borrow_mut()[previous as usize].data
                {
                    old.push_tendril(&text);
                    return;
                }
                self.add(Data::Text(text))
            }
        };
        let mut nodes = self.nodes.borrow_mut();
        let n = &mut nodes[node as usize];
        (n.parent, n.previous, n.next) = (parent, previous, before);
        match previous {
            NONE => nodes[parent as usize].first = node,
            p => nodes[p as usize].next = node,
        }
        match before {
            NONE => nodes[parent as usize].last = node,
            b => nodes[b as usize].previous = node,
        }
    }
}

#[derive(Debug)]
struct Name<'a>(Ref<'a, QualName>);

impl ElemName for Name<'_> {
    fn ns(&self) -> &html5ever::Namespace {
        &self.0.ns
    }
    fn local_name(&self) -> &html5ever::LocalName {
        &self.0.local
    }
}

impl TreeSink for Tree {
    type Handle = u32;
    type Output = Tree;
    type ElemName<'a> = Name<'a>;

    fn finish(self) -> Tree {
        self
    }
    fn parse_error(&self, _: Cow<'static, str>) {}
    fn get_document(&self) -> u32 {
        0
    }
    fn elem_name<'a>(&'a self, node: &'a u32) -> Name<'a> {
        Name(Ref::map(self.nodes.borrow(), |nodes| {
            match &nodes[*node as usize].data {
                Data::Element { name, .. } => name,
                _ => panic!("not an element"),
            }
        }))
    }
    fn create_element(&self, name: QualName, attrs: Vec<Attribute>, _: ElementFlags) -> u32 {
        let contents = if name.expanded() == expanded_name!(html "template") {
            self.add(Data::Root)
        } else {
            NONE
        };
        self.add(Data::Element {
            name,
            attrs,
            contents,
        })
    }
    fn create_comment(&self, text: StrTendril) -> u32 {
        self.add(Data::Comment(text))
    }
    fn create_pi(&self, target: StrTendril, data: StrTendril) -> u32 {
        self.add(Data::Instruction(target, data))
    }
    fn append(&self, parent: &u32, child: NodeOrText<u32>) {
        self.insert(*parent, NONE, child);
    }
    fn append_based_on_parent_node(&self, node: &u32, previous: &u32, child: NodeOrText<u32>) {
        if self.nodes.borrow()[*node as usize].parent == NONE {
            self.append(previous, child);
        } else {
            self.append_before_sibling(node, child);
        }
    }
    fn append_doctype_to_document(
        &self,
        name: StrTendril,
        public_id: StrTendril,
        system_id: StrTendril,
    ) {
        let node = self.add(Data::Doctype(name, public_id, system_id));
        self.insert(0, NONE, NodeOrText::AppendNode(node));
    }
    fn get_template_contents(&self, node: &u32) -> u32 {
        match self.nodes.borrow()[*node as usize].data {
            Data::Element { contents, .. } => contents,
            _ => NONE,
        }
    }
    fn same_node(&self, a: &u32, b: &u32) -> bool {
        a == b
    }
    fn set_quirks_mode(&self, mode: QuirksMode) {
        self.quirks.set(Some(mode));
    }
    fn append_before_sibling(&self, sibling: &u32, child: NodeOrText<u32>) {
        let parent = self.nodes.borrow()[*sibling as usize].parent;
        self.insert(parent, *sibling, child);
    }
    fn add_attrs_if_missing(&self, node: &u32, new: Vec<Attribute>) {
        if let Data::Element { attrs, .. } = &mut self.nodes.borrow_mut()[*node as usize].data {
            for a in new {
                if !attrs.iter().any(|b| b.name == a.name) {
                    attrs.push(a);
                }
            }
        }
    }
    fn remove_from_parent(&self, node: &u32) {
        self.detach(*node);
    }
    fn reparent_children(&self, node: &u32, parent: &u32) {
        loop {
            let child = self.nodes.borrow()[*node as usize].first;
            if child == NONE {
                return;
            }
            self.insert(*parent, NONE, NodeOrText::AppendNode(child));
        }
    }
}

fn parse(source: &str) -> Tree {
    let tree = Tree::default();
    tree.add(Data::Root);
    parse_document(tree, Default::default()).one(source)
}

fn main() {
    for path in std::env::args().skip(1) {
        let source = std::fs::read_to_string(&path).expect("a file to read");
        let mut times: Vec<f64> = (0..201)
            .map(|_| {
                let start = Instant::now();
                drop(black_box(parse(black_box(&source))));
                start.elapsed().as_secs_f64() * 1e6
            })
            .collect();
        times.sort_by(f64::total_cmp);
        let nodes = parse(&source).nodes.borrow().len();
        println!(
            "html5ever\t{path}\t{} bytes\t{nodes} nodes\t{:.0} us",
            source.len(),
            times[times.len() / 2]
        );
    }
}
