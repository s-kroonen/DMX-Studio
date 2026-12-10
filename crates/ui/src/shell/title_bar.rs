//! The app's own title bar and window edges (FR-001).

use egui::{CursorIcon, ResizeDirection, Sense, ViewportCommand};

/// Height of the title bar in points.
const HEIGHT: f32 = 32.0;
/// Width of the band along the window edge that resizes the window, in points.
const EDGE: f32 = 6.0;

/// What the title bar asks of the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TitleAction {
    /// Nothing.
    None,
    /// The close button: for the main window the app decides whether it may close (FR-012); an
    /// own window docks its panel again.
    Close,
}

/// Draws the title bar at the top of the window `ui` belongs to: the main window or an own
/// window. The window commands go to that window.
pub fn show(ui: &mut egui::Ui, title: &str) -> TitleAction {
    let mut action = TitleAction::None;
    let maximized = ui.input(|input| input.viewport().maximized.unwrap_or(false));
    egui::Panel::top(egui::Id::unique("title_bar").with(ui.ctx().viewport_id()))
        .exact_size(HEIGHT)
        .show(ui, |ui| {
            let bar = ui.max_rect();
            let drag = ui.interact(bar, ui.scope_id().with("drag"), Sense::click_and_drag());
            if drag.drag_started_by(egui::PointerButton::Primary) {
                ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
            }
            if drag.double_clicked() {
                ui.ctx()
                    .send_viewport_cmd(ViewportCommand::Maximized(!maximized));
            }
            ui.horizontal_centered(|ui| {
                ui.label(egui::RichText::new(title).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if icon_button(ui, Icon::Close, "Close").clicked() {
                        action = TitleAction::Close;
                    }
                    let (icon, text) = if maximized {
                        (Icon::Restore, "Restore")
                    } else {
                        (Icon::Maximise, "Maximise")
                    };
                    if icon_button(ui, icon, text).clicked() {
                        ui.ctx()
                            .send_viewport_cmd(ViewportCommand::Maximized(!maximized));
                    }
                    if icon_button(ui, Icon::Minimise, "Minimise").clicked() {
                        ui.ctx().send_viewport_cmd(ViewportCommand::Minimized(true));
                    }
                });
            });
        });
    if !maximized {
        resize_edges(ui);
    }
    action
}

/// The symbols of the window buttons, drawn with lines: the bundled fonts have no window
/// symbols.
#[derive(Debug, Clone, Copy)]
enum Icon {
    Minimise,
    Maximise,
    Restore,
    Close,
}

/// A window button with a drawn icon; `name` is its accessible name and hover text.
fn icon_button(ui: &mut egui::Ui, icon: Icon, name: &str) -> egui::Response {
    let size = egui::vec2(HEIGHT + 8.0, HEIGHT - 4.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), name));
    let visuals = ui.style().interact(&response);
    let painter = ui.painter();
    if response.hovered() {
        let fill = match icon {
            Icon::Close => egui::Color32::from_rgb(196, 43, 28),
            _ => visuals.weak_bg_fill,
        };
        painter.rect_filled(rect, 0.0, fill);
    }
    let stroke = egui::Stroke::new(1.0, visuals.fg_stroke.color);
    let box_ = egui::Rect::from_center_size(rect.center(), egui::vec2(10.0, 10.0));
    match icon {
        Icon::Minimise => {
            painter.line_segment([box_.left_center(), box_.right_center()], stroke);
        }
        Icon::Maximise => {
            painter.rect_stroke(box_, 0.0, stroke, egui::StrokeKind::Inside);
        }
        Icon::Restore => {
            let back = box_.translate(egui::vec2(2.0, -2.0)).shrink(1.0);
            let front = box_.translate(egui::vec2(-1.0, 1.0)).shrink(1.0);
            painter.rect_stroke(back, 0.0, stroke, egui::StrokeKind::Inside);
            painter.rect_filled(front, 0.0, ui.visuals().panel_fill);
            painter.rect_stroke(front, 0.0, stroke, egui::StrokeKind::Inside);
        }
        Icon::Close => {
            painter.line_segment([box_.left_top(), box_.right_bottom()], stroke);
            painter.line_segment([box_.right_top(), box_.left_bottom()], stroke);
        }
    }
    response.on_hover_text(name)
}

/// Starts a system resize when the pointer is pressed on a window edge or corner.
fn resize_edges(ui: &egui::Ui) {
    let screen = ui.ctx().content_rect();
    let Some(pointer) = ui.input(|input| input.pointer.hover_pos()) else {
        return;
    };
    let Some(direction) = edge_at(screen, pointer) else {
        return;
    };
    ui.ctx().set_cursor_icon(cursor_for(direction));
    if ui.input(|input| input.pointer.primary_pressed()) {
        ui.ctx()
            .send_viewport_cmd(ViewportCommand::BeginResize(direction));
    }
}

/// The edge or corner of `screen` under `pointer`, if any.
fn edge_at(screen: egui::Rect, pointer: egui::Pos2) -> Option<ResizeDirection> {
    let left = pointer.x - screen.left() < EDGE;
    let right = screen.right() - pointer.x < EDGE;
    let top = pointer.y - screen.top() < EDGE;
    let bottom = screen.bottom() - pointer.y < EDGE;
    match (left, right, top, bottom) {
        (true, _, true, _) => Some(ResizeDirection::NorthWest),
        (_, true, true, _) => Some(ResizeDirection::NorthEast),
        (true, _, _, true) => Some(ResizeDirection::SouthWest),
        (_, true, _, true) => Some(ResizeDirection::SouthEast),
        (true, ..) => Some(ResizeDirection::West),
        (_, true, ..) => Some(ResizeDirection::East),
        (_, _, true, _) => Some(ResizeDirection::North),
        (_, _, _, true) => Some(ResizeDirection::South),
        _ => None,
    }
}

fn cursor_for(direction: ResizeDirection) -> CursorIcon {
    match direction {
        ResizeDirection::North => CursorIcon::ResizeNorth,
        ResizeDirection::South => CursorIcon::ResizeSouth,
        ResizeDirection::East => CursorIcon::ResizeEast,
        ResizeDirection::West => CursorIcon::ResizeWest,
        ResizeDirection::NorthEast => CursorIcon::ResizeNorthEast,
        ResizeDirection::SouthEast => CursorIcon::ResizeSouthEast,
        ResizeDirection::NorthWest => CursorIcon::ResizeNorthWest,
        ResizeDirection::SouthWest => CursorIcon::ResizeSouthWest,
    }
}

#[cfg(test)]
mod tests {
    use super::edge_at;
    use egui::{ResizeDirection, pos2};

    #[test]
    fn edges_and_corners_resize() {
        let screen = egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(800.0, 600.0));
        assert_eq!(
            edge_at(screen, pos2(2.0, 2.0)),
            Some(ResizeDirection::NorthWest)
        );
        assert_eq!(
            edge_at(screen, pos2(798.0, 598.0)),
            Some(ResizeDirection::SouthEast)
        );
        assert_eq!(
            edge_at(screen, pos2(400.0, 2.0)),
            Some(ResizeDirection::North)
        );
        assert_eq!(
            edge_at(screen, pos2(2.0, 300.0)),
            Some(ResizeDirection::West)
        );
        assert_eq!(edge_at(screen, pos2(400.0, 300.0)), None);
    }
}
