//! Panels in separate system windows (FR-003, research R-3, R-4).

use crate::dock::{PANEL_MIN_SIZE, Panel};
use crate::shell::title_bar::{self, TitleAction};

/// How far from the main window's corner an own window lands when its monitor is gone.
const ONTO_MAIN_OFFSET: egui::Vec2 = egui::vec2(40.0, 40.0);

/// A panel shown in its own system window.
#[derive(Debug, Clone, PartialEq)]
pub struct OwnWindow {
    /// The panel it shows.
    pub panel: Panel,
    /// Inner size in points.
    pub size: egui::Vec2,
    /// Outer position in points; `None` where the system places windows (Wayland).
    pub position: Option<egui::Pos2>,
    /// The monitor check of research R-4 ran for this window.
    pub(crate) placed: bool,
}

impl OwnWindow {
    /// A new own window for `panel` at the default size.
    pub fn new(panel: Panel) -> Self {
        Self {
            panel,
            size: egui::vec2(480.0, 360.0),
            position: None,
            placed: false,
        }
    }

    fn viewport_id(&self) -> egui::ViewportId {
        egui::ViewportId::from_hash_of(("own window", self.panel))
    }
}

/// Where an open own window goes when the system knows no monitor under it (research R-4):
/// onto the main window. `None` while the window's place is not known yet, where the system
/// does not report it (Wayland), or when a monitor shows it.
fn onto_main_window(info: &egui::ViewportInfo, main: Option<egui::Rect>) -> Option<egui::Pos2> {
    if info.outer_rect.is_some() && info.monitor_size.is_none() {
        main.map(|main| main.min + ONTO_MAIN_OFFSET)
    } else {
        None
    }
}

/// Shows every own window for one frame, with `content` drawing each panel. Returns the panels
/// whose window the operator closed; they go back into the dock.
pub fn show(
    ctx: &egui::Context,
    windows: &mut [OwnWindow],
    content: &mut dyn FnMut(&mut egui::Ui, Panel),
) -> Vec<Panel> {
    let main = ctx.input(|input| input.viewport().outer_rect);
    let mut closed = Vec::new();
    for window in windows.iter_mut() {
        let mut builder = egui::ViewportBuilder::default()
            .with_title(window.panel.title())
            .with_decorations(false)
            .with_inner_size(window.size)
            .with_min_inner_size(PANEL_MIN_SIZE);
        if let Some(position) = window.position {
            builder = builder.with_position(position);
        }
        let id = window.viewport_id();
        let panel = window.panel;
        let (close, size, info) = ctx.show_viewport_immediate(id, builder, |ui, _class| {
            let title_close = title_bar::show(ui, panel.title()) == TitleAction::Close;
            egui::CentralPanel::default().show(ui, |ui| content(ui, panel));
            ui.input(|input| {
                (
                    title_close || input.viewport().close_requested(),
                    input.viewport_rect().size(),
                    input.viewport().clone(),
                )
            })
        });
        if size.x.is_finite() && size.y.is_finite() && size.x > 0.0 && size.y > 0.0 {
            window.size = size.max(PANEL_MIN_SIZE);
        }
        if let Some(outer) = info.outer_rect {
            window.position = Some(outer.min);
        }
        if !window.placed && info.outer_rect.is_some() {
            window.placed = true;
            if let Some(position) = onto_main_window(&info, main) {
                window.position = Some(position);
                ctx.send_viewport_cmd_to(id, egui::ViewportCommand::OuterPosition(position));
            }
        }
        if close {
            closed.push(window.panel);
        }
    }
    closed
}

/// Brings the own window of `window` to the front.
pub fn focus(ctx: &egui::Context, window: &OwnWindow) {
    ctx.send_viewport_cmd_to(window.viewport_id(), egui::ViewportCommand::Focus);
}

#[cfg(test)]
mod tests {
    use super::{ONTO_MAIN_OFFSET, onto_main_window};

    fn info(outer: Option<egui::Rect>, monitor: Option<egui::Vec2>) -> egui::ViewportInfo {
        egui::ViewportInfo {
            outer_rect: outer,
            monitor_size: monitor,
            ..Default::default()
        }
    }

    #[test]
    fn window_without_a_monitor_moves_onto_the_main_window() {
        let main = egui::Rect::from_min_size(egui::pos2(100.0, 50.0), egui::vec2(1280.0, 800.0));
        let far = egui::Rect::from_min_size(egui::pos2(5000.0, 140.0), egui::vec2(480.0, 360.0));
        assert_eq!(
            onto_main_window(&info(Some(far), None), Some(main)),
            Some(main.min + ONTO_MAIN_OFFSET)
        );
    }

    #[test]
    fn window_on_a_monitor_stays() {
        let main = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 800.0));
        let second = egui::Rect::from_min_size(egui::pos2(2100.0, 140.0), egui::vec2(480.0, 360.0));
        let monitor = Some(egui::vec2(1920.0, 1080.0));
        assert_eq!(
            onto_main_window(&info(Some(second), monitor), Some(main)),
            None
        );
    }

    #[test]
    fn window_without_a_known_place_stays() {
        // Wayland reports no position; the system places the window there.
        let main = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 800.0));
        assert_eq!(onto_main_window(&info(None, None), Some(main)), None);
    }
}
