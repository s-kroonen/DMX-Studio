//! Every panel in `Panel::ALL`, drawn alone in a sweep of panel widths and display scales, with
//! no venue and with a crowded venue, against the rules every panel keeps. A panel's content
//! sees only the rect it gets, so the sizes stand for docked, floating and own windows.
//! A new panel joins the sweep through `Panel::ALL`; a new rule is one function in `check`.

#![cfg(test)]

mod common;

use egui::Rect;
use egui::accesskit::Role;
use egui_dock::DockState;
use egui_kittest::Harness;
use egui_kittest::kittest::{By, NodeT, Queryable};
use ui::{Panel, Stored, StudioUi};

type Studio = Harness<'static, StudioUi>;

/// Window widths in points, from 20 over the smallest panel to a wide screen.
const WIDTHS: [f32; 6] = [260.0, 340.0, 480.0, 720.0, 1100.0, 1600.0];
const HEIGHT: f32 = 480.0;
/// Pixels per point: a plain display and two scaled ones.
const SCALES: [f32; 3] = [1.0, 1.5, 2.0];

/// The tallest a control may be: one row of text with its margins.
const ROW_HEIGHT_MAX: f32 = 32.0;
/// A field ends at least this far inside the right edge of its panel (the panel's margin) and
/// at most this far (margin and scroll bar).
const FIELD_GAP_MIN: f32 = 4.0;
const FIELD_GAP_MAX: f32 = 32.0;
/// Rounding of positions on a scaled display.
const ROUNDING: f32 = 0.5;

/// What the panels show.
#[derive(Debug, Clone, Copy)]
enum Content {
    NoVenue,
    /// `common::crowded_venue`, every fixture selected.
    Crowded,
}

/// Text that the operator reads.
const TEXT: [Role; 4] = [
    Role::Label,
    Role::TextRun,
    Role::Button,
    Role::ListBoxOption,
];
/// Controls that keep the height of one row.
const CONTROLS: [Role; 5] = [
    Role::Button,
    Role::CheckBox,
    Role::ComboBox,
    Role::TextInput,
    Role::ListBoxOption,
];
/// Controls that fill the width of the panel.
const FIELDS: [Role; 2] = [Role::TextInput, Role::ComboBox];

#[test]
fn every_panel_keeps_the_rules_at_every_size() {
    for scale in SCALES {
        for content in [Content::NoVenue, Content::Crowded] {
            let (_temp, mut harness) = workspace(content, scale);
            for width in WIDTHS {
                harness.set_size(egui::vec2(width, HEIGHT));
                for panel in Panel::ALL {
                    *harness.state_mut().dock_mut() = DockState::new(vec![panel]);
                    // A new size and dock take a few frames to lay out.
                    harness.run_steps(8);
                    common::settle(&mut harness);
                    let at = format!("{panel:?}, {content:?}, {width} × {HEIGHT} at × {scale}");
                    check(&mut harness, content, &at);
                }
            }
        }
    }
}

/// The rules every panel keeps.
fn check(harness: &mut Studio, content: Content, at: &str) {
    let panel = panel_rect(harness);
    text_stays_inside(harness, panel, at);
    controls_keep_one_row(harness, panel, at);
    fields_fill_the_width(harness, panel, at);
    if let Content::Crowded = content {
        content_fills_the_panel_and_scrolls(harness, panel, at);
        scrolling_reaches_the_end(harness, panel, at);
        text_stays_inside(harness, panel, &format!("{at}, scrolled to the end"));
    }
}

fn workspace(content: Content, scale: f32) -> (Option<tempfile::TempDir>, Studio) {
    let (mut harness, dialogs) =
        common::scaled_harness(Stored::default(), [WIDTHS[0], HEIGHT], scale);
    common::settle(&mut harness);
    let Content::Crowded = content else {
        return (None, harness);
    };
    let (temp, folder) = common::crowded_venue();
    dialogs.answer(Some(&folder));
    harness.get_by_label("File").click();
    harness.run();
    harness.get_by_label("Open venue").click();
    common::settle(&mut harness);
    harness.state_mut().select_every_fixture();
    common::settle(&mut harness);
    (Some(temp), harness)
}

/// The rect of the one docked panel, tab bar included.
fn panel_rect(harness: &mut Studio) -> Rect {
    harness
        .state_mut()
        .dock_mut()
        .main_surface()
        .iter()
        .find_map(|node| node.get_leaf().map(|leaf| leaf.rect))
        .expect("the panel")
}

/// The nodes of `roles` that belong to the panel: right of its left edge, also past its right
/// edge (a column there is a spill), and at or below its top (content scrolled out of view
/// still counts).
fn nodes_in<'h>(
    harness: &'h Studio,
    panel: Rect,
    roles: &'h [Role],
) -> impl Iterator<Item = (Role, Option<String>, Rect)> + 'h {
    roles.iter().flat_map(move |role| {
        harness
            .query_all(By::new().role(*role).include_labels())
            .map(move |node| {
                let accesskit = node.accesskit_node();
                let text = accesskit.label().or_else(|| accesskit.value());
                (*role, text, node.rect())
            })
            .filter(move |(_, _, rect)| {
                let start = rect.left_top() + egui::vec2(1.0, 1.0);
                start.x >= panel.left() && start.y >= panel.top()
            })
    })
}

/// No text runs past the right edge of its panel: it ends in "…" or wraps. The text inside a
/// field is left out: the field scrolls its own text and clips it at its edge.
fn text_stays_inside(harness: &Studio, panel: Rect, at: &str) {
    let fields: Vec<Rect> = nodes_in(harness, panel, &[Role::TextInput])
        .map(|(_, _, rect)| rect)
        .collect();
    let in_a_field = |rect: Rect| {
        let start = rect.left_top() + egui::vec2(1.0, 1.0);
        fields.iter().any(|field| field.contains(start))
    };
    for (role, text, rect) in nodes_in(harness, panel, &TEXT) {
        if role == Role::TextRun && in_a_field(rect) {
            continue;
        }
        assert!(
            rect.right() <= panel.right() + ROUNDING,
            "{at}: {role:?} {text:?} runs past the panel: {rect:?} in {panel:?}"
        );
    }
}

/// Every control keeps the height of one row.
fn controls_keep_one_row(harness: &Studio, panel: Rect, at: &str) {
    for (role, text, rect) in nodes_in(harness, panel, &CONTROLS) {
        assert!(
            rect.height() <= ROW_HEIGHT_MAX,
            "{at}: {role:?} {text:?} is {} high",
            rect.height()
        );
    }
}

/// Fields and lists to pick from end at the panel's edge, inside its margin.
fn fields_fill_the_width(harness: &Studio, panel: Rect, at: &str) {
    for (role, text, rect) in nodes_in(harness, panel, &FIELDS) {
        let gap = panel.right() - rect.right();
        assert!(
            (FIELD_GAP_MIN - ROUNDING..=FIELD_GAP_MAX).contains(&gap),
            "{at}: {role:?} {text:?} ends {gap} inside the panel's edge"
        );
    }
}

/// Content taller than the panel has a scroll bar along the panel's right edge, over its
/// height: the panel's scroll area fills the panel and nothing is cut off at the bottom.
fn content_fills_the_panel_and_scrolls(harness: &Studio, panel: Rect, at: &str) {
    let bars: Vec<Rect> = harness
        .query_all(By::new().role(Role::ScrollBar))
        .map(|node| node.rect())
        .filter(|rect| panel.contains(rect.center()))
        .collect();
    assert!(
        bars.iter()
            .any(|bar| panel.right() - bar.right() <= FIELD_GAP_MAX
                && bar.height() >= panel.height() / 2.0),
        "{at}: no scroll bar along the panel's right edge: {bars:?} in {panel:?}"
    );
    assert!(
        bars.iter().all(|bar| bar.height() >= bar.width()),
        "{at}: a sideways scroll bar: {bars:?}"
    );
}

/// The mouse wheel over the panel scrolls to its end: then nothing is left below the panel.
fn scrolling_reaches_the_end(harness: &mut Studio, panel: Rect, at: &str) {
    harness.hover_at(panel.center());
    for _ in 0..40 {
        harness.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -400.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        harness.step();
    }
    // Scrolling eases out over a few frames.
    harness.run_steps(20);
    common::settle(harness);
    let lowest = nodes_in(harness, panel, &TEXT)
        .max_by(|a, b| a.2.bottom().total_cmp(&b.2.bottom()))
        .expect("text in the panel");
    assert!(
        lowest.2.bottom() <= panel.bottom() + ROUNDING,
        "{at}: {:?} {:?} stays below the panel after scrolling: {:?} in {panel:?}",
        lowest.0,
        lowest.1,
        lowest.2
    );
}
