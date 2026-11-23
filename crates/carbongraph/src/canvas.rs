//! Pannable canvas. Nodes, flow blocks, and labeled edges share one camera.

use std::collections::{HashMap, HashSet};

use egui::Color32;
use egui_graph::node::NodeId;

use crate::flow::{place_flow, FlowRole, FlowSlot};
use crate::node::NodeCard;
use crate::theme::Theme;

/// One node to draw on a [`Canvas`].
pub struct Node<'a> {
    pub id: &'a str,
    pub kind: &'a str,
    pub title: &'a str,
    pub badges: &'a [&'a str],
    pub snippet: &'a str,
    pub role: Option<FlowRole>,
    pub tint: Option<Color32>,
}

impl<'a> Node<'a> {
    pub fn new(id: &'a str, kind: &'a str, title: &'a str) -> Self {
        Self {
            id,
            kind,
            title,
            badges: &[],
            snippet: "",
            role: None,
            tint: None,
        }
    }

    pub fn badges(mut self, badges: &'a [&'a str]) -> Self {
        self.badges = badges;
        self
    }

    pub fn snippet(mut self, snippet: &'a str) -> Self {
        self.snippet = snippet;
        self
    }

    pub fn role(mut self, role: FlowRole) -> Self {
        self.role = Some(role);
        self
    }

    pub fn tint(mut self, tint: Color32) -> Self {
        self.tint = Some(tint);
        self
    }
}

/// A directed edge. `then` and `else` are drawn on the line. `next` is not.
pub struct Edge<'a> {
    pub from: &'a str,
    pub to: &'a str,
    pub label: &'a str,
}

impl<'a> Edge<'a> {
    pub fn new(from: &'a str, to: &'a str) -> Self {
        Self {
            from,
            to,
            label: "",
        }
    }

    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }
}

/// Camera and node positions owned by the caller.
pub struct CanvasView {
    /// Top-left of each node, in graph units. Keyed by [`Node::id`].
    pub positions: HashMap<String, [f32; 2]>,
    /// Visible region of the canvas. Pan and zoom write this back each frame.
    pub scene_rect: egui::Rect,
    edge_selected: HashMap<(String, String, String), bool>,
}

impl Default for CanvasView {
    fn default() -> Self {
        Self {
            positions: HashMap::new(),
            scene_rect: egui::Rect::from_min_size(
                egui::pos2(-240.0, -80.0),
                egui::vec2(1600.0, 1000.0),
            ),
            edge_selected: HashMap::new(),
        }
    }
}

impl CanvasView {
    /// Place flow nodes that do not already have a position.
    pub fn place_flow(&mut self, slots: &[FlowSlot<'_>]) {
        place_flow(slots, &mut self.positions);
    }
}

/// What the user did to the canvas this frame.
pub struct CanvasOutput {
    /// Node that was clicked or newly selected.
    pub clicked: Option<String>,
}

/// Pannable graph. Drag writes positions back when a node moves more than 1px.
pub struct Canvas<'a> {
    id: egui::Id,
    fit: bool,
    selected: Option<&'a str>,
}

impl<'a> Canvas<'a> {
    pub fn new(id_src: impl std::hash::Hash) -> Self {
        Self {
            id: egui::Id::new(id_src),
            fit: false,
            selected: None,
        }
    }

    /// Fit every node into the viewport once. Pass `true` for a single frame.
    pub fn fit(mut self, fit: bool) -> Self {
        self.fit = fit;
        self
    }

    /// Node whose stroke uses the theme accent, unless that node has a tint.
    pub fn selected(mut self, id: Option<&'a str>) -> Self {
        self.selected = id;
        self
    }

    pub fn show(
        self,
        ui: &mut egui::Ui,
        view: &mut CanvasView,
        nodes: &[Node<'_>],
        edges: &[Edge<'_>],
    ) -> CanvasOutput {
        let theme = Theme::of(ui);
        for (index, node) in nodes.iter().enumerate() {
            view.positions
                .entry(node.id.to_string())
                .or_insert([0.0, index as f32 * 140.0]);
        }

        let mut layout = HashMap::new();
        for node in nodes {
            let pos = view.positions[node.id];
            layout.insert(NodeId::new(node.id), egui::pos2(pos[0], pos[1]));
        }
        let mut graph_view = egui_graph::View {
            scene_rect: view.scene_rect,
            layout,
        };
        let mut flags = std::mem::take(&mut view.edge_selected);
        let selected = self.selected;
        let mut clicked = None;

        let mut graph = egui_graph::Graph::from_id(self.id)
            .snap(None)
            .zoom_range(0.12..=2.8)
            .center_view(self.fit);
        if let Some(id) = selected {
            graph = graph.selected_nodes(HashSet::from([NodeId::new(id)]));
        }

        graph.show(&mut graph_view, ui, |ui, show| {
            show.nodes(ui, |nctx, ui| {
                for node in nodes {
                    let response = egui_graph::node::Node::new(node.id)
                        .inputs(1)
                        .outputs(1)
                        .flow(egui::Direction::TopDown)
                        .socket_color(theme.accent)
                        .show(nctx, ui, |node_ctx| {
                            let mut card = NodeCard::new(node.kind, node.title)
                                .badges(node.badges)
                                .snippet(node.snippet)
                                .selected(selected == Some(node.id));
                            if let Some(role) = node.role {
                                card = card.role(role);
                            }
                            if let Some(tint) = node.tint {
                                card = card.tint(tint);
                            }
                            let frame = card.frame(&theme);
                            node_ctx.framed_with(frame, |ui, _| {
                                card.show_contents(ui);
                            })
                        });
                    if response.clicked() || response.selection() == Some(true) {
                        clicked = Some(node.id.to_string());
                    }
                }
            })
            .edges(ui, |ectx, ui| {
                for edge in edges {
                    let key = (
                        edge.from.to_string(),
                        edge.label.to_string(),
                        edge.to.to_string(),
                    );
                    let selected = flags.entry(key).or_insert(false);
                    let label = edge.label;
                    let show_label = show_branch_label(label);
                    egui_graph::edge::Edge::new(
                        (NodeId::new(edge.from), 0),
                        (NodeId::new(edge.to), 0),
                        selected,
                    )
                    .show_with(ectx, ui, |ui, cx| {
                        ui.painter()
                            .add(egui::Shape::line(cx.points.to_vec(), cx.stroke));
                        if show_label {
                            if let Some(mid) = cx.points.get(cx.points.len() / 2) {
                                ui.painter().text(
                                    *mid,
                                    egui::Align2::CENTER_CENTER,
                                    label,
                                    egui::FontId::proportional(11.0),
                                    theme.text_weak,
                                );
                            }
                        }
                    });
                }
            });
        });

        view.scene_rect = graph_view.scene_rect;
        for node in nodes {
            if let Some(pos) = graph_view.layout.get(&NodeId::new(node.id)) {
                let next = [pos.x, pos.y];
                let shown = view.positions[node.id];
                if (next[0] - shown[0]).abs() > 1.0 || (next[1] - shown[1]).abs() > 1.0 {
                    view.positions.insert(node.id.to_string(), next);
                }
            }
        }
        view.edge_selected = flags;
        CanvasOutput { clicked }
    }
}

fn show_branch_label(label: &str) -> bool {
    !label.is_empty() && label != "next"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn branch_labels() {
        assert!(show_branch_label("then"));
        assert!(show_branch_label("else"));
        assert!(!show_branch_label("next"));
        assert!(!show_branch_label(""));
    }
}
