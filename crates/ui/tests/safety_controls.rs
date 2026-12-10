//! Safety controls: blackout and zone protection in sight in every arrangement, the blackout key,
//! the live controls panel (FR-013 to FR-015, FR-020, SC-004).

#![cfg(test)]

mod common;

use egui::{Key, Modifiers};
use egui_dock::DockState;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use ui::{Panel, Stored, StudioUi};

type Studio = Harness<'static, StudioUi>;

const SIZE: [f32; 2] = [1280.0, 800.0];
const SMALLEST: [f32; 2] = [640.0, 400.0];
const WARNING: &str = "Zone protection is off";

/// Changes a workspace into one arrangement of panels.
type Arrange = Box<dyn Fn(&mut Studio)>;

fn studio(size: [f32; 2]) -> Studio {
    let (mut harness, _dialogs) = common::harness(Stored::default(), size);
    common::settle(&mut harness);
    harness
}

/// True when a node with `label` lies inside the window of `size`.
fn visible(harness: &Studio, label: &str, size: [f32; 2]) -> bool {
    let window = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(size[0], size[1]));
    harness
        .query_all_by_label_contains(label)
        .any(|node| window.contains_rect(node.rect()))
}

/// The arrangements of T026: every panel closed, each panel alone, a floating panel, a panel in
/// an own window. `prepare` runs on a new workspace before each arrangement; `check` after it.
fn every_arrangement(
    size: [f32; 2],
    prepare: impl Fn(&mut Studio),
    mut check: impl FnMut(&mut Studio, &str),
) {
    let mut arrangements: Vec<(String, Arrange)> = vec![(
        "every panel closed".into(),
        Box::new(|h: &mut Studio| *h.state_mut().dock_mut() = DockState::new(Vec::new())),
    )];
    for panel in Panel::ALL {
        arrangements.push((
            format!("{} alone", panel.title()),
            Box::new(move |h: &mut Studio| *h.state_mut().dock_mut() = DockState::new(vec![panel])),
        ));
    }
    arrangements.push((
        "a floating panel".into(),
        Box::new(|h: &mut Studio| {
            let dock = h.state_mut().dock_mut();
            let tab = dock.find_tab(&Panel::PatchList).unwrap();
            dock.remove_tab(tab);
            dock.add_window(vec![Panel::PatchList]);
        }),
    ));
    arrangements.push((
        "a panel in an own window".into(),
        Box::new(|h: &mut Studio| h.state_mut().move_to_own_window(Panel::FixtureProperties)),
    ));
    for (name, arrange) in arrangements {
        let mut harness = studio(size);
        prepare(&mut harness);
        arrange(&mut harness);
        common::settle(&mut harness);
        check(&mut harness, &name);
    }
}

fn switch_protection_off(harness: &mut Studio) {
    harness.get_by_label("Zone protection").click();
    common::settle(harness);
    harness.get_by_label("Switch protection off").click();
    common::settle(harness);
}

fn press(harness: &mut Studio, modifiers: Modifiers, key: Key) {
    harness.key_press_modifiers(modifiers, key);
    common::settle(harness);
}

/// Clicks a fixture in the patch list; the live controls show the same name as a plain label.
fn select(harness: &mut Studio, fixture: &str, modifiers: Modifiers) {
    use egui::accesskit::Role;
    use egui_kittest::kittest::By;
    harness
        .query_all(
            By::new()
                .label(fixture)
                .predicate(|node| node.role() != Role::Label),
        )
        .next()
        .unwrap_or_else(|| panic!("{fixture} is not in the patch list"))
        .click_modifiers(modifiers);
    common::settle(harness);
}

fn blackout(harness: &Studio) -> bool {
    harness.state().controls().blackout
}

fn blackout_off(harness: &mut Studio) {
    harness.get_by_label("Blackout").click();
    common::settle(harness);
    assert!(!blackout(harness));
}

#[test]
fn safety_blackout_button_visible_in_every_arrangement() {
    for size in [SIZE, SMALLEST] {
        every_arrangement(
            size,
            |_| {},
            |harness, name| {
                assert!(visible(harness, "Blackout", size), "{name} at {size:?}");
                assert!(
                    visible(harness, "Zone protection", size),
                    "{name} at {size:?}"
                );
                if name.contains("own window") {
                    // The harness has one viewport and draws an own window as a window inside the
                    // main one, over the top bar; the app gives it a system window of its own. The
                    // key reaches blackout either way.
                    press(harness, Modifiers::NONE, Key::Escape);
                    assert!(blackout(harness), "{name} at {size:?}: the key");
                } else {
                    // Not covered: a click reaches the button.
                    harness.get_by_label("Blackout").click();
                    common::settle(harness);
                    assert!(
                        blackout(harness),
                        "{name} at {size:?}: the button takes a click"
                    );
                }
            },
        );
    }
}

#[test]
fn safety_blackout_key_from_every_panel_and_a_text_field() {
    let (_temp, folder) = common::test_venue();
    let (mut harness, dialogs) = common::harness(Stored::default(), SIZE);
    common::settle(&mut harness);
    dialogs.answer(Some(&folder));
    harness.get_by_label("File").click();
    harness.run();
    harness.get_by_label("Open venue").click();
    common::settle(&mut harness);
    for panel in Panel::ALL {
        harness.state_mut().open_panel(panel);
    }
    common::settle(&mut harness);

    // No focus.
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(blackout(&harness), "no focus");
    blackout_off(&mut harness);

    // A fixture selected in the patch list.
    harness.get_by_label("Beamz").click();
    common::settle(&mut harness);
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(blackout(&harness), "patch list");
    blackout_off(&mut harness);

    // A problem selected in the problems list.
    harness
        .query_all_by_label_contains("cheap-par")
        .next()
        .unwrap()
        .click();
    common::settle(&mut harness);
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(blackout(&harness), "problems list");
    blackout_off(&mut harness);

    // Focus in a text field: the key is taken before the field sees it.
    select(&mut harness, "Beamz", Modifiers::NONE);
    harness.get_by_label("Name").focus();
    common::settle(&mut harness);
    assert!(harness.get_by_label("Name").is_focused());
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(blackout(&harness), "text field");
    assert_eq!(
        harness.get_by_label("Name").value().as_deref(),
        Some("Beamz")
    );
    blackout_off(&mut harness);

    // A dialog open: the new venue name.
    harness.get_by_label("File").click();
    harness.run();
    harness.get_by_label("New venue").click();
    common::settle(&mut harness);
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(blackout(&harness), "new venue dialog");
}

#[test]
fn safety_blackout_key_only_switches_on() {
    let mut harness = studio(SIZE);
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(blackout(&harness));
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(blackout(&harness), "a second press keeps blackout on");
    blackout_off(&mut harness);
    harness.get_by_label("Blackout").click();
    common::settle(&mut harness);
    assert!(blackout(&harness), "the button switches it on as well");
}

#[test]
fn safety_zone_protection_on_at_every_start() {
    let mut harness = studio(SIZE);
    assert!(harness.state().controls().zone_protection);
    switch_protection_off(&mut harness);
    assert!(!harness.state().controls().zone_protection);

    let layout = harness.state().layout_bytes();
    let (mut restarted, _dialogs) = common::harness(
        Stored {
            layout: Some(&layout),
            settings: None,
        },
        SIZE,
    );
    common::settle(&mut restarted);
    assert!(restarted.state().controls().zone_protection);
    assert!(restarted.query_by_label_contains(WARNING).is_none());
}

#[test]
fn safety_zone_protection_off_asks_confirmation() {
    let mut harness = studio(SIZE);
    harness.get_by_label("Zone protection").click();
    common::settle(&mut harness);
    assert!(
        harness.state().controls().zone_protection,
        "the question alone changes nothing"
    );
    harness.get_by_label("Keep protection on").click();
    common::settle(&mut harness);
    assert!(harness.state().controls().zone_protection);

    switch_protection_off(&mut harness);
    assert!(!harness.state().controls().zone_protection);

    // On again: no question.
    harness.get_by_label("Zone protection").click();
    common::settle(&mut harness);
    assert!(harness.state().controls().zone_protection);
    assert!(harness.query_by_label("Switch protection off").is_none());
}

#[test]
fn safety_zone_protection_warning_visible_while_off() {
    let harness = studio(SIZE);
    assert!(
        harness.query_by_label_contains(WARNING).is_none(),
        "no warning while on"
    );
    for size in [SIZE, SMALLEST] {
        every_arrangement(size, switch_protection_off, |harness, name| {
            assert!(!harness.state().controls().zone_protection);
            assert!(visible(harness, WARNING, size), "{name} at {size:?}");
        });
    }
}

#[test]
fn safety_chosen_blackout_key_works() {
    let mut harness = studio(SIZE);
    harness.get_by_label("View").click();
    harness.run();
    harness.get_by_label("Blackout key…").click();
    common::settle(&mut harness);
    press(&mut harness, Modifiers::NONE, Key::F2);
    assert!(!blackout(&harness), "choosing the key is no blackout");
    let settings = harness
        .state_mut()
        .take_settings_bytes()
        .expect("the choice is stored");

    press(&mut harness, Modifiers::NONE, Key::F2);
    assert!(blackout(&harness));
    blackout_off(&mut harness);
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(!blackout(&harness), "Escape is no longer the key");

    let (mut restarted, _dialogs) = common::harness(
        Stored {
            layout: None,
            settings: Some(&settings),
        },
        SIZE,
    );
    common::settle(&mut restarted);
    press(&mut restarted, Modifiers::NONE, Key::F2);
    assert!(blackout(&restarted), "the key comes back at the next start");
}

#[test]
fn safety_typing_key_is_refused_as_blackout_key() {
    let mut harness = studio(SIZE);
    harness.get_by_label("View").click();
    harness.run();
    harness.get_by_label("Blackout key…").click();
    common::settle(&mut harness);
    for key in [Key::A, Key::Num1, Key::Space, Key::Enter, Key::ArrowLeft] {
        press(&mut harness, Modifiers::NONE, key);
        assert!(
            harness.query_by_label_contains("typing").is_some(),
            "{key:?} is refused"
        );
        assert!(harness.state_mut().take_settings_bytes().is_none());
    }
    press(&mut harness, Modifiers::CTRL, Key::B);
    assert!(harness.state_mut().take_settings_bytes().is_some());
    press(&mut harness, Modifiers::CTRL, Key::B);
    assert!(blackout(&harness), "Ctrl+B is the key");
}

#[test]
fn live_controls_show_the_selection() {
    let (_temp, folder) = common::test_venue();
    let (mut harness, dialogs) = common::harness(Stored::default(), SIZE);
    common::settle(&mut harness);
    dialogs.answer(Some(&folder));
    harness.get_by_label("File").click();
    harness.run();
    harness.get_by_label("Open venue").click();
    common::settle(&mut harness);
    *harness.state_mut().dock_mut() = DockState::new(vec![Panel::PatchList]);
    harness.state_mut().move_to_own_window(Panel::PatchList);
    harness.state_mut().open_panel(Panel::LiveControls);
    common::settle(&mut harness);
    let before = controls_in(&mut harness);

    select(&mut harness, "Beamz", Modifiers::NONE);
    select(&mut harness, "Moving Head 2", Modifiers::COMMAND);
    assert!(harness.query_by_label("Beamz at 1/29").is_some());
    assert!(harness.query_by_label("Moving Head 2 at 1/15").is_some());
    assert!(
        harness.query_by_label("Moving Head 1 at 1/1").is_none(),
        "a fixture that is not selected is not listed"
    );
    assert_eq!(
        controls_in(&mut harness),
        before,
        "no control that changes a value"
    );
    assert_eq!(before, 0);
}

/// The controls below the tab bar of the live controls panel, the only docked panel.
fn controls_in(harness: &mut Studio) -> usize {
    use egui::accesskit::Role;
    use egui_kittest::kittest::By;
    let leaf = harness
        .state_mut()
        .dock_mut()
        .main_surface()
        .iter()
        .find_map(|node| node.get_leaf().map(|leaf| leaf.rect))
        .unwrap();
    let body = leaf.with_min_y(leaf.top() + 32.0);
    [
        Role::Button,
        Role::CheckBox,
        Role::ComboBox,
        Role::TextInput,
        Role::Slider,
        Role::SpinButton,
    ]
    .into_iter()
    .map(|role| {
        harness
            .query_all(By::new().role(role))
            .filter(|node| body.contains(node.rect().center()))
            .count()
    })
    .sum()
}
