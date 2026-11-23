//! Flow-block roles and the lane/depth placement Carbonide uses for them.

use std::collections::HashMap;

use egui::Color32;

/// Horizontal distance between flow lanes, in graph units.
const LANE_GAP: f32 = 260.0;
/// Vertical distance between flow depths, in graph units.
const DEPTH_GAP: f32 = 110.0;

/// Scratch-like block role. Colors match the blocks Carbonide draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlowRole {
    If,
    Loop,
    Try,
    Catch,
    Finally,
    Return,
    Throw,
    Merge,
    Statement,
    Other,
}

impl FlowRole {
    pub fn from_name(name: &str) -> Self {
        match name {
            "if" => Self::If,
            "loop" => Self::Loop,
            "try" => Self::Try,
            "catch" => Self::Catch,
            "finally" => Self::Finally,
            "return" => Self::Return,
            "throw" => Self::Throw,
            "merge" => Self::Merge,
            "statement" => Self::Statement,
            _ => Self::Other,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::If => "if",
            Self::Loop => "loop",
            Self::Try => "try",
            Self::Catch => "catch",
            Self::Finally => "finally",
            Self::Return => "return",
            Self::Throw => "throw",
            Self::Merge => "merge",
            Self::Statement => "statement",
            Self::Other => "flow",
        }
    }

    /// Fill and stroke for this role. These stay dark in both themes.
    pub fn colors(self) -> (Color32, Color32) {
        match self {
            Self::If => (
                Color32::from_rgb(72, 48, 28),
                Color32::from_rgb(232, 148, 72),
            ),
            Self::Loop => (
                Color32::from_rgb(52, 36, 72),
                Color32::from_rgb(176, 132, 220),
            ),
            Self::Try | Self::Catch | Self::Finally => (
                Color32::from_rgb(64, 52, 28),
                Color32::from_rgb(220, 180, 88),
            ),
            Self::Return | Self::Throw => (
                Color32::from_rgb(68, 32, 36),
                Color32::from_rgb(220, 110, 110),
            ),
            Self::Merge => (
                Color32::from_rgb(28, 30, 34),
                Color32::from_rgb(90, 96, 108),
            ),
            Self::Statement => (
                Color32::from_rgb(32, 48, 72),
                Color32::from_rgb(96, 156, 214),
            ),
            Self::Other => (
                Color32::from_rgb(36, 40, 48),
                Color32::from_rgb(120, 128, 144),
            ),
        }
    }
}

/// One flow node to place by lane and depth.
pub struct FlowSlot<'a> {
    pub id: &'a str,
    pub lane: i32,
    pub depth: i32,
}

/// Write positions for slots that do not already have one.
///
/// A lane is 260px and a depth is 110px, the same spacing Carbonide uses inside
/// a function. Stored positions are left in place so a drag is not overwritten.
pub fn place_flow(slots: &[FlowSlot<'_>], positions: &mut HashMap<String, [f32; 2]>) {
    for slot in slots {
        positions
            .entry(slot.id.to_string())
            .or_insert([slot.lane as f32 * LANE_GAP, slot.depth as f32 * DEPTH_GAP]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flow_role_names() {
        assert_eq!(FlowRole::from_name("if"), FlowRole::If);
        assert_eq!(FlowRole::from_name("nope"), FlowRole::Other);
        assert_eq!(FlowRole::Return.label(), "return");
    }

    #[test]
    fn place_flow_skips_existing_positions() {
        let mut positions = HashMap::from([("gate".to_string(), [12.0, 34.0])]);
        place_flow(
            &[
                FlowSlot {
                    id: "gate",
                    lane: 3,
                    depth: 4,
                },
                FlowSlot {
                    id: "reply",
                    lane: 1,
                    depth: 2,
                },
            ],
            &mut positions,
        );
        assert_eq!(positions["gate"], [12.0, 34.0]);
        assert_eq!(positions["reply"], [260.0, 220.0]);
    }
}
