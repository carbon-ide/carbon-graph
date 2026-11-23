//! Breadcrumb trail for a zoomed canvas.

use egui::{
    Color32, CornerRadius, Response, RichText, Sense, Stroke, StrokeKind, Ui, Vec2, Widget,
};

use crate::paint::{self, fill_for, hand, text_color};
use crate::theme::{mix, Theme};

/// Breadcrumb trail. Returns the index of a clicked ancestor.
///
/// The last crumb is the current page and is not a button.
pub fn crumbs(ui: &mut Ui, labels: &[&str]) -> Option<usize> {
    let theme = Theme::of(ui);
    let mut clicked = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (index, label) in labels.iter().enumerate() {
            if index > 0 {
                ui.label(RichText::new("/").color(theme.text_weak));
            }
            let last = index + 1 == labels.len();
            if last {
                ui.label(RichText::new(*label).strong().color(theme.text));
            } else if ui.add(CrumbButton { label }).clicked() {
                clicked = Some(index);
            }
        }
    });
    clicked
}

struct CrumbButton<'a> {
    label: &'a str,
}

impl Widget for CrumbButton<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::of(ui);
        let fg = text_color(ui, theme.text);
        let galley = paint::galley(ui, self.label, fg, 12.0);
        let pad = Vec2::new(8.0, 3.0);
        let mut desired = galley.size() + pad * 2.0;
        desired.y = desired.y.max(22.0);
        let (rect, response) = ui.allocate_exact_size(desired, Sense::click());
        let fill = fill_for(
            ui,
            &response,
            Color32::TRANSPARENT,
            mix(theme.bg, theme.text, 0.06),
            mix(theme.bg, theme.text, 0.12),
        );
        let stroke = if response.has_focus() && ui.is_enabled() {
            Stroke::new(1.0_f32, theme.accent)
        } else {
            Stroke::NONE
        };
        if fill.a() > 0 || stroke.width > 0.0 {
            ui.painter().rect(
                rect,
                CornerRadius::same(2),
                fill,
                stroke,
                StrokeKind::Inside,
            );
        }
        ui.painter()
            .galley(rect.center() - galley.size() * 0.5, galley, fg);
        hand(ui, &response);
        response
    }
}
