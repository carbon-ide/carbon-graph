//! Node cards, their frames, and the socket dot drawn beside a canvas.

use egui::{Color32, CornerRadius, Frame, Margin, Response, RichText, Sense, Stroke, Ui, Widget};

use crate::flow::FlowRole;
use crate::paint;
use crate::theme::{with_alpha, Theme, Tone};

/// Frame for a graph node. Pass this to a canvas node via `framed_with`.
pub fn node_frame(
    theme: &Theme,
    role: Option<FlowRole>,
    tint: Option<Color32>,
    selected: bool,
) -> Frame {
    let (mut fill, mut stroke, margin, radius) = if let Some(role) = role {
        let (fill, stroke) = role.colors();
        let margin: i8 = if role == FlowRole::Merge { 4 } else { 8 };
        let radius = if role == FlowRole::Merge { 10 } else { 6 };
        (fill, stroke, margin, radius)
    } else {
        (theme.raised, theme.stroke_strong, 8, theme.radius)
    };
    let mut width: f32 = if role.is_some() { 1.5 } else { 1.0 };
    if let Some(tint) = tint {
        if role.is_none() {
            fill = with_alpha(tint, 90);
        }
        stroke = tint;
        width = 2.0;
    }
    if selected && tint.is_none() {
        stroke = theme.accent;
        width = width.max(1.5);
    }
    Frame::new()
        .inner_margin(Margin::same(margin))
        .corner_radius(CornerRadius::same(radius))
        .fill(fill)
        .stroke(Stroke::new(width, stroke))
}

/// Body of a graph node: kind, title, badges, and a one-line snippet.
pub struct NodeCard<'a> {
    kind: &'a str,
    title: &'a str,
    badges: &'a [&'a str],
    snippet: &'a str,
    role: Option<FlowRole>,
    tint: Option<Color32>,
    selected: bool,
}

impl<'a> NodeCard<'a> {
    pub fn new(kind: &'a str, title: &'a str) -> Self {
        Self {
            kind,
            title,
            badges: &[],
            snippet: "",
            role: None,
            tint: None,
            selected: false,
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

    /// Presence color. Draws as the border, and tints plain nodes.
    pub fn tint(mut self, tint: Color32) -> Self {
        self.tint = Some(tint);
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Frame that matches this card.
    pub fn frame(&self, theme: &Theme) -> Frame {
        node_frame(theme, self.role, self.tint, self.selected)
    }

    /// Card contents without the frame, so sockets can sit on the border.
    pub fn show_contents(self, ui: &mut Ui) {
        let theme = Theme::of(ui);
        ui.set_min_width(168.0);
        ui.set_max_width(240.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            if self.role.is_none() && !self.kind.is_empty() {
                ui.add(Badge::accent(self.kind));
            }
            // Flow fills stay dark in every theme, so the type on them stays light.
            let title_color = if self.role == Some(FlowRole::Merge) {
                Color32::from_rgb(170, 176, 188)
            } else if self.role.is_some() {
                Color32::from_rgb(236, 238, 244)
            } else {
                theme.text
            };
            ui.label(RichText::new(self.title).color(title_color).strong());
        });
        if !self.badges.is_empty() {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for badge in self.badges {
                    ui.add(Badge::neutral(badge));
                }
            });
        }
        if !self.snippet.is_empty() {
            ui.add_space(4.0);
            ui.label(RichText::new(self.snippet).small().monospace().color(
                if self.role.is_some() {
                    Color32::from_rgb(186, 194, 208)
                } else {
                    theme.text_weak
                },
            ));
        }
    }
}

impl Widget for NodeCard<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::of(ui);
        let frame = self.frame(&theme);
        frame.show(ui, |ui| self.show_contents(ui)).response
    }
}

/// Socket dot drawn outside a graph widget, for catalogs and custom canvases.
pub struct Port {
    connected: bool,
    color: Option<Color32>,
}

impl Port {
    pub fn new() -> Self {
        Self {
            connected: false,
            color: None,
        }
    }

    pub fn connected(mut self, connected: bool) -> Self {
        self.connected = connected;
        self
    }

    pub fn color(mut self, color: Color32) -> Self {
        self.color = Some(color);
        self
    }
}

impl Default for Port {
    fn default() -> Self {
        Self::new()
    }
}

impl Widget for Port {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::of(ui);
        let color = self.color.unwrap_or(theme.accent);
        let (rect, response) = ui.allocate_exact_size(egui::Vec2::splat(14.0), Sense::hover());
        let center = rect.center();
        ui.painter()
            .circle_stroke(center, 5.0, Stroke::new(1.5_f32, color));
        if self.connected {
            ui.painter().circle_filled(center, 3.0, color);
        }
        response
    }
}

/// Stable color for an agent id. Six colors, hashed from the id.
pub fn tint_for_agent(id: &str) -> Color32 {
    const PALETTE: [Color32; 6] = [
        Color32::from_rgb(86, 156, 214),
        Color32::from_rgb(206, 145, 120),
        Color32::from_rgb(181, 206, 168),
        Color32::from_rgb(197, 134, 192),
        Color32::from_rgb(220, 180, 103),
        Color32::from_rgb(86, 182, 194),
    ];
    let mut hash = 0u64;
    for byte in id.bytes() {
        hash = hash.wrapping_mul(31).wrapping_add(u64::from(byte));
    }
    PALETTE[(hash as usize) % PALETTE.len()]
}

struct Badge<'a> {
    text: &'a str,
    tone: Tone,
}

impl<'a> Badge<'a> {
    fn accent(text: &'a str) -> Self {
        Self {
            text,
            tone: Tone::Accent,
        }
    }

    fn neutral(text: &'a str) -> Self {
        Self {
            text,
            tone: Tone::Neutral,
        }
    }
}

impl Widget for Badge<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::of(ui);
        let (fg, bg) = self.tone.colors(&theme);
        let galley = paint::galley(ui, self.text, fg, 11.0);
        let pad = egui::Vec2::new(7.0, 2.0);
        let (rect, response) = ui.allocate_exact_size(galley.size() + pad * 2.0, Sense::hover());
        ui.painter().rect(
            rect,
            CornerRadius::same(theme.radius),
            bg,
            Stroke::new(1.0_f32, with_alpha(fg, 90)),
            egui::StrokeKind::Inside,
        );
        ui.painter()
            .galley(rect.center() - galley.size() * 0.5, galley, fg);
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_frame_is_rounder_and_tighter() {
        let theme = Theme::graphite();
        let frame = node_frame(&theme, Some(FlowRole::Merge), None, false);
        assert_eq!(frame.corner_radius, CornerRadius::same(10));
        assert_eq!(frame.inner_margin, Margin::same(4));
        assert_eq!(frame.fill, FlowRole::Merge.colors().0);
    }

    #[test]
    fn plain_selection_uses_accent() {
        let theme = Theme::graphite();
        let frame = node_frame(&theme, None, None, true);
        assert_eq!(frame.stroke.color, theme.accent);
        assert_eq!(frame.fill, theme.raised);
    }

    #[test]
    fn tint_is_stable() {
        assert_eq!(tint_for_agent("alpha"), tint_for_agent("alpha"));
        assert_ne!(tint_for_agent("alpha"), tint_for_agent("beta"));
    }
}
