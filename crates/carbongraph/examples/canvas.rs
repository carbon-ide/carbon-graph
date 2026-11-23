//! A small canvas of pages and flow blocks.

use carbongraph::{crumbs, Canvas, CanvasView, Edge, FlowRole, FlowSlot, Node, Port, Theme};
use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 720.0])
            .with_title("CarbonGraph"),
        ..Default::default()
    };
    eframe::run_native(
        "CarbonGraph",
        options,
        Box::new(|cc| {
            Theme::graphite().install(&cc.egui_ctx);
            Ok(Box::new(Demo::new()))
        }),
    )
}

struct Demo {
    view: CanvasView,
    selected: String,
    fit: bool,
}

impl Demo {
    fn new() -> Self {
        let mut view = CanvasView::default();
        view.positions.insert("about".into(), [0.0, 0.0]);
        view.positions.insert("button".into(), [300.0, 40.0]);
        view.place_flow(&[
            FlowSlot {
                id: "gate",
                lane: 0,
                depth: 2,
            },
            FlowSlot {
                id: "reply",
                lane: 1,
                depth: 3,
            },
        ]);
        Self {
            view,
            selected: "gate".into(),
            fit: true,
        }
    }
}

impl eframe::App for Demo {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let theme = Theme::of(ui);
        let mut jump = None;
        egui::Panel::top("carbongraph.bar").show_inside(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if let Some(index) = crumbs(ui, &["app", "flow", self.selected.as_str()]) {
                    jump = Some(index);
                }
                ui.separator();
                ui.add(Port::new().connected(true).color(theme.accent));
                ui.label(egui::RichText::new("then").color(theme.text_weak));
            });
        });
        if let Some(index) = jump {
            self.selected = ["about", "gate", self.selected.as_str()][index].to_string();
        }

        let tint = carbongraph::tint_for_agent("claude");
        let selected = self.selected.clone();
        let nodes = [
            Node::new("about", "page", "about")
                .badges(&["route"])
                .snippet("export default function Page"),
            Node::new("button", "component", "Button")
                .badges(&["client"])
                .snippet("export function Button")
                .tint(tint),
            Node::new("gate", "flow", "if user")
                .snippet("user != null")
                .role(FlowRole::If),
            Node::new("reply", "flow", "return json")
                .snippet("return NextResponse.json")
                .role(FlowRole::Return),
        ];
        let edges = [
            Edge::new("about", "button"),
            Edge::new("about", "gate").label("next"),
            Edge::new("gate", "reply").label("then"),
        ];

        let fit = self.fit;
        let output = Canvas::new("carbongraph.demo")
            .fit(fit)
            .selected(Some(selected.as_str()))
            .show(ui, &mut self.view, &nodes, &edges);
        self.fit = false;
        if let Some(id) = output.clicked {
            self.selected = id;
        }
    }
}
