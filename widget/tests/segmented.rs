//! Public input contract for a controlled single-choice picker.
use iced_core::keyboard::key::Named;
use iced_core::widget::operation::{Outcome, focusable};
use iced_core::widget::{Id, Operation};
use iced_core::{Element, Size};
use iced_test::Simulator;
use iced_widget::Renderer;
use icedcn_core::Theme;
use icedcn_widget::{button, column, segmented};

fn view(active: &'static str) -> Element<'static, &'static str, Theme, Renderer> {
    let picker = segmented(
        Id::new(active),
        [
            segmented::item("a", "All", "a"),
            segmented::item("b", "Unavailable", "b").disabled(true),
            segmented::item("c", "Overdue", "c"),
        ],
    );
    column![picker, button("Next").on_press("next")].into()
}

#[test]
fn one_tab_stop_skips_disabled_choices_and_reselects_without_clearing() {
    let mut ui = Simulator::with_size(Default::default(), Size::new(450., 120.), view("a"));
    let next = |ui: &mut Simulator<'static, &'static str, Theme, Renderer>| {
        let mut op = focusable::focus_next::<()>();
        ui.operate(&mut op);
        if let Outcome::Chain(mut op) = op.finish() {
            ui.operate(op.as_mut());
        }
    };
    ui.draw(&Theme::light());
    let item = ui.find(Id::new("a")).unwrap().bounds();
    assert_eq!(
        item.height + 2. * segmented::INSET,
        icedcn_widget::Size::Default.height()
    );
    ui.click("Unavailable").unwrap();
    assert!(ui.drain().next().is_none());
    next(&mut ui);
    ui.tap_key(Named::ArrowRight);
    assert_eq!(ui.drain().collect::<Vec<_>>(), ["c"]);
    ui = ui.rebuild(view("c"));
    ui.tap_key(Named::Enter);
    assert_eq!(ui.drain().collect::<Vec<_>>(), ["c"]);
    next(&mut ui);
    ui.tap_key(Named::Space);
    assert_eq!(ui.drain().collect::<Vec<_>>(), ["next"]);
    ui.click(Id::new("a")).unwrap();
    assert_eq!(ui.drain().collect::<Vec<_>>(), ["a"]);
}
