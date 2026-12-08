//! Panels in separate system windows (FR-003, research R-3).

use crate::dock::{PANEL_MIN_SIZE, Panel, panel_ui};

/// A panel shown in its own system window.
#[derive(Debug, Clone, PartialEq)]
pub struct OwnWindow {
    /// The panel it shows.
    pub panel: Panel,
    /// Inner size in points.
    pub size: egui::Vec2,
    /// Outer position in points; `None` where the system places windows (Wayland).
    pub position: Option<egui::Pos2>,
}

impl OwnWindow {
    /// A new own window for `panel` at the default size.
    pub fn new(panel: Panel) -> Self {
        Self {
            panel,
            size: egui::vec2(480.0, 360.0),
            position: None,
        }
    }
}

/// Shows every own window for one frame. Returns the panels whose window the operator closed;
/// they go back into the dock.
pub fn show(ctx: &egui::Context, windows: &mut [OwnWindow]) -> Vec<Panel> {
    let mut closed = Vec::new();
    for window in windows.iter_mut() {
        let mut builder = egui::ViewportBuilder::default()
            .with_title(window.panel.title())
            .with_inner_size(window.size)
            .with_min_inner_size(PANEL_MIN_SIZE);
        if let Some(position) = window.position {
            builder = builder.with_position(position);
        }
        let id = egui::ViewportId::from_hash_of(("own window", window.panel));
        let panel = window.panel;
        let (close, inner, outer) = ctx.show_viewport_immediate(id, builder, |ui, _class| {
            egui::CentralPanel::default().show(ui, |ui| panel_ui(ui, panel));
            ui.input(|input| {
                let info = input.viewport();
                (info.close_requested(), info.inner_rect, info.outer_rect)
            })
        });
        if let Some(inner) = inner {
            window.size = inner.size();
        }
        if let Some(outer) = outer {
            window.position = Some(outer.min);
        }
        if close {
            closed.push(window.panel);
        }
    }
    closed
}
