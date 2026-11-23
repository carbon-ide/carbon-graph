# CarbonGraph

CarbonGraph draws a pannable node canvas: cards, flow blocks, ports, breadcrumbs, and the edges between them. It is a sister project to [CarbonUI](../carbonui), which is a sister project to [Carbonide](../carbonide). It does not depend on either of them.

Colors match CarbonUI's graphite and docs themes, including the flow-role palette used for `if`, `loop`, and `return` blocks. The theme lives in this crate so the canvas can be styled on its own.

## Draw a canvas

```rust
carbongraph::Theme::graphite().install(&ctx);

let mut view = carbongraph::CanvasView::default();
view.place_flow(&[
    carbongraph::FlowSlot { id: "gate", lane: 0, depth: 0 },
    carbongraph::FlowSlot { id: "reply", lane: 1, depth: 1 },
]);

let nodes = [
    carbongraph::Node::new("gate", "flow", "if user").role(carbongraph::FlowRole::If),
    carbongraph::Node::new("reply", "flow", "return json").role(carbongraph::FlowRole::Return),
];
let edges = [carbongraph::Edge::new("gate", "reply").label("then")];
let output = carbongraph::Canvas::new("demo").show(ui, &mut view, &nodes, &edges);
```

`place_flow` spaces nodes at 260px per lane and 110px per depth. A position that is already stored is left alone, so a drag sticks.

`then` and `else` are drawn on the edge. `next` and an empty label are not.

## Run the example

```bash
cargo run -p carbongraph --example canvas
```

## Layout

- `crates/carbongraph` — the library. Depends on `egui` and `egui_graph`.
# carbon-graph
