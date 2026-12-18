//! Compact, panic-free builder for Mandara UI view arenas.

use crate::wasm_plugin::mandara::plugin::types::Tone;
use crate::wasm_plugin::mandara::plugin::ui;

/// A view tree stored as a flat arena (`nodes[root]` is the root).
#[derive(Default)]
pub struct Tree {
    nodes: Vec<ui::Node>,
}

fn default_style() -> ui::Style {
    ui::Style {
        width: 0.0,
        height: 0.0,
        min_width: 0.0,
        min_height: 0.0,
        padding: 0.0,
        gap: 0.0,
        radius: 0.0,
        size: 0.0,
        grow: false,
        bold: false,
        align: ui::Align::Auto,
        tone: Tone::Normal,
    }
}

impl Tree {
    pub fn add(&mut self, kind: ui::Kind, text: &str) -> u32 {
        self.nodes.push(ui::Node {
            id: String::new(),
            kind,
            text: text.into(),
            hint: String::new(),
            action: String::new(),
            value: 0.0,
            min: 0.0,
            max: 0.0,
            step: 0.0,
            index: 0,
            children: Vec::new(),
            style: default_style(),
            options: Vec::new(),
            image: 0,
            marks: Vec::new(),
            disabled: false,
        });
        (self.nodes.len().saturating_sub(1)) as u32
    }

    pub fn set(&mut self, idx: u32, f: impl FnOnce(&mut ui::Node)) {
        if let Some(node) = self.nodes.get_mut(idx as usize) {
            f(node);
        }
    }

    pub fn text(&mut self, text: &str, size: f32) -> u32 {
        let i = self.add(ui::Kind::Text, text);
        self.set(i, |n| n.style.size = size);
        i
    }

    pub fn icon(&mut self, name: &str, size: f32, tone: Tone) -> u32 {
        let i = self.add(ui::Kind::Icon, name);
        self.set(i, |n| {
            n.style.size = size;
            n.style.tone = tone;
        });
        i
    }

    pub fn tone(&mut self, i: u32, tone: Tone) {
        self.set(i, |n| n.style.tone = tone);
    }

    pub fn bold(&mut self, i: u32) {
        self.set(i, |n| n.style.bold = true);
    }

    pub fn grow(&mut self, i: u32) {
        self.set(i, |n| n.style.grow = true);
    }

    pub fn align(&mut self, i: u32, align: ui::Align) {
        self.set(i, |n| n.style.align = align);
    }

    pub fn children(&mut self, parent: u32, kids: &[u32]) -> u32 {
        self.set(parent, |n| n.children = kids.to_vec());
        parent
    }

    pub fn row(&mut self, gap: f32, kids: &[u32]) -> u32 {
        let i = self.add(ui::Kind::Row, "");
        self.set(i, |n| n.style.gap = gap);
        self.children(i, kids)
    }

    pub fn column(&mut self, gap: f32, kids: &[u32]) -> u32 {
        let i = self.add(ui::Kind::Column, "");
        self.set(i, |n| n.style.gap = gap);
        self.children(i, kids)
    }

    pub fn group(&mut self, rows: &[u32]) -> u32 {
        let i = self.add(ui::Kind::Group, "");
        self.children(i, rows)
    }

    pub fn card(&mut self, padding: f32, radius: f32, kids: &[u32]) -> u32 {
        let i = self.add(ui::Kind::Card, "");
        self.set(i, |n| {
            n.style.padding = padding;
            n.style.radius = radius;
        });
        self.children(i, kids)
    }

    pub fn scroll(&mut self, height: f32, kid: u32) -> u32 {
        let i = self.add(ui::Kind::Scroll, "");
        self.set(i, |n| n.style.height = height);
        self.children(i, &[kid])
    }

    pub fn view(self, root: u32, focus: &str) -> ui::View {
        ui::View {
            nodes: self.nodes,
            root,
            focus: focus.into(),
        }
    }
}
