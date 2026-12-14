use std::any::Any;

use iced_core::keyboard::key::Named;
use iced_core::widget::operation::{Outcome, focusable};
use iced_core::widget::{Id, Operation};
use iced_core::{Element, Point, Rectangle, Size};
use iced_test::simulator;
use iced_widget::{Renderer, Space};
use icedcn_core::Theme;

use super::{State, copy, to};
use crate::button::widget::Button;

type Simulator = iced_test::Simulator<'static, (), Theme, Renderer>;

const A: Point = Point::new(10., 8.);

fn view() -> Element<'static, (), Theme, Renderer> {
    let block = |id: &'static str| {
        Button::new(Space::new().width(80).height(16))
            .padding(0)
            .id(id)
    };
    crate::row![Element::from(block("a")), Element::from(block("b"))].into()
}

fn ui() -> Simulator {
    let mut ui = Simulator::with_size(Default::default(), Size::new(400., 100.), view());
    ui.draw(&Theme::light());
    ui
}

/// Run an operation and the ones it chains to, as iced's runtime does.
fn run(ui: &mut Simulator, operation: impl Operation + 'static) {
    let mut operation: Box<dyn Operation> = Box::new(operation);
    loop {
        ui.operate(operation.as_mut());
        match operation.finish() {
            Outcome::Chain(next) => operation = next,
            _ => break,
        }
    }
}

#[derive(Default)]
struct Rings(Vec<State>);

impl Operation for Rings {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }
    fn custom(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Any) {
        if let Some(focus) = state.downcast_ref::<State>() {
            self.0.push(*focus);
        }
    }
}

/// `(focused, ring)` for each button, in order.
fn rings(ui: &mut Simulator) -> Vec<(bool, bool)> {
    let mut rings = Rings::default();
    ui.operate(&mut rings);
    rings.0.iter().map(|s| (s.focused, s.ring())).collect()
}

fn click(ui: &mut Simulator, at: Point) {
    ui.point_at(at);
    let _ = ui.simulate(simulator::click());
}

#[test]
fn a_click_focuses_without_a_ring() {
    let mut ui = ui();
    click(&mut ui, A);
    assert_eq!(rings(&mut ui), [(true, false), (false, false)]);
}

#[test]
fn tab_focuses_with_a_ring() {
    let mut ui = ui();
    run(&mut ui, focusable::focus_next());
    assert_eq!(rings(&mut ui), [(true, true), (false, false)]);
}

#[test]
fn a_key_after_a_click_shows_the_ring_but_a_lone_modifier_does_not() {
    let mut ui = ui();
    click(&mut ui, A);
    ui.tap_key(Named::Shift);
    assert_eq!(rings(&mut ui), [(true, false), (false, false)]);
    ui.tap_key(Named::ArrowDown);
    assert_eq!(rings(&mut ui), [(true, true), (false, false)]);
}

#[test]
fn focus_copies_a_pointer_focus() {
    let mut ui = ui();
    click(&mut ui, A);
    run(&mut ui, copy(Id::new("b")));
    assert_eq!(rings(&mut ui), [(false, false), (true, false)]);
}

#[test]
fn focus_copies_a_keyboard_focus() {
    let mut ui = ui();
    click(&mut ui, A);
    ui.tap_key(Named::ArrowDown);
    run(&mut ui, copy(Id::new("b")));
    assert_eq!(rings(&mut ui), [(false, false), (true, true)]);
}

#[test]
fn focus_with_nothing_focused_shows_no_ring() {
    let mut ui = ui();
    run(&mut ui, copy(Id::new("b")));
    assert_eq!(rings(&mut ui), [(false, false), (true, false)]);
}

#[test]
fn focus_with_a_source_overrides_the_copy() {
    let mut ui = ui();
    click(&mut ui, A);
    run(&mut ui, to(Id::new("b"), true));
    assert_eq!(rings(&mut ui), [(false, false), (true, true)]);
}
