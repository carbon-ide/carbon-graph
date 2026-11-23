//! CarbonGraph draws a pannable canvas of nodes, flow blocks, and edges.
//!
//! It does not parse a project, run a dev server, or decide which nodes belong
//! on screen. Pass the nodes for this frame and keep their positions in a
//! [`CanvasView`].
//!
//! Colors follow CarbonUI's graphite and docs themes. The palette is copied
//! into [`Theme`] so this crate does not depend on CarbonUI.
//!
//! ```
//! # fn demo(ui: &mut carbongraph::egui::Ui, view: &mut carbongraph::CanvasView) {
//! let nodes = [
//!     carbongraph::Node::new("gate", "flow", "if user").role(carbongraph::FlowRole::If),
//! ];
//! let edges = [carbongraph::Edge::new("gate", "reply").label("then")];
//! carbongraph::Canvas::new("demo").show(ui, view, &nodes, &edges);
//! # }
//! ```

mod canvas;
mod crumbs;
mod flow;
mod node;
mod paint;
mod theme;

pub use canvas::{Canvas, CanvasOutput, CanvasView, Edge, Node};
pub use crumbs::crumbs;
pub use flow::{place_flow, FlowRole, FlowSlot};
pub use node::{node_frame, tint_for_agent, NodeCard, Port};
pub use theme::{Theme, Tone};

pub use egui;
