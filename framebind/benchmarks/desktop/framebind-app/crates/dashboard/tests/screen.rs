//! The whole app, driven without a window.

use std::cell::RefCell;
use std::rc::Rc;

use dashboard::{Mark, Options, Scenario, Table, dashboard};
use framebind_core::{Density, Key, KeyEvent, Modifiers};
use framebind_test::accesskit::Role;
use framebind_test::{Finder, TestApp, TestAppConfig};

type Heard = Rc<RefCell<Vec<&'static str>>>;

fn open(rows: usize, table: Table, run: Option<Scenario>) -> (TestApp, Heard) {
    let heard = Heard::default();
    let (marks, quits) = (Rc::clone(&heard), Rc::clone(&heard));
    let window = TestAppConfig {
        width_px: 1_200,
        height_px: 800,
        scale: 1.0,
        ..TestAppConfig::default()
    };
    let mut screen = TestApp::from_config(window, move || {
        dashboard(
            Options { rows, table, run },
            move |mark: Mark| marks.borrow_mut().push(mark.name()),
            move || quits.borrow_mut().push("quit"),
        )
    });
    // As on a Mac or a PC.
    screen.app_mut().set_density(Density::Compact);
    screen.frames(3);
    (screen, heard)
}

/// Draws 60 frames for each second.
fn run_for(screen: &mut TestApp, ms: u32) {
    screen.frames(ms * 60 / 1_000);
}

fn shows(screen: &mut TestApp, words: &str) -> bool {
    let mut nodes = screen.tree().nodes.iter();
    nodes.any(|(_, node)| node.value() == Some(words))
}

#[test]
fn the_button_sorts_and_the_field_searches() {
    for table in [Table::Virtual, Table::All] {
        let (mut screen, _) = open(1_000, table, None);
        assert!(shows(&mut screen, "Ben Lopez") && shows(&mut screen, "$410.03"));

        let sort = Finder::label("Sort by amount").and_role(Role::Button);
        screen.tap(&sort);
        screen.settle();
        assert!(shows(&mut screen, "#100984"), "the lowest amount is first");
        screen.tap(&sort);
        screen.settle();

        screen.tap(&Finder::role(Role::TextInput));
        for letter in "ada".chars() {
            let press = KeyEvent::new(Key::Char(letter), Modifiers::default());
            screen.app_mut().key_event(press);
        }
        screen.settle();
        assert!(shows(&mut screen, "#100015") && !shows(&mut screen, "#100000"));
    }
}

#[test]
fn every_scenario_reports_its_marks_and_quits() {
    for table in [Table::Virtual, Table::All] {
        for (scenario, ms) in [
            (Scenario::Rest, 10_000),
            (Scenario::Scroll, 10_000),
            (Scenario::Sort, 5_000),
            (Scenario::Search, 5_000),
            (Scenario::Live, 10_000),
        ] {
            let (mut screen, heard) = open(200, table, Some(scenario));
            assert_eq!(*heard.borrow(), ["first-frame"]);
            run_for(&mut screen, 1_050);
            assert_eq!(*heard.borrow(), ["first-frame", "begin"]);
            run_for(&mut screen, ms - 100);
            assert_eq!(heard.borrow().len(), 2, "{scenario:?} ended early");
            run_for(&mut screen, 200);
            assert_eq!(*heard.borrow(), ["first-frame", "begin", "end"]);
            run_for(&mut screen, 1_000);
            assert_eq!(heard.borrow().last(), Some(&"quit"));
        }
    }
}

#[test]
fn live_changes_the_cards() {
    let (mut screen, _) = open(1_000, Table::Virtual, Some(Scenario::Live));
    let orders = Finder::label("Orders").and_role(Role::Label);
    assert_eq!(screen.value_of(&orders).as_deref(), Some("1000"));
    run_for(&mut screen, 12_000);
    assert_eq!(screen.value_of(&orders).as_deref(), Some("1100"));
}

#[test]
fn the_table_scrolls_down_and_up() {
    let (mut screen, _) = open(1_000, Table::Virtual, Some(Scenario::Scroll));
    run_for(&mut screen, 6_000);
    assert!(!shows(&mut screen, "#100000"));
    assert!(shows(&mut screen, "#100240"));
    run_for(&mut screen, 5_200);
    assert!(shows(&mut screen, "#100000"));
}
