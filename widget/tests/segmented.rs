//! Public input contract for a controlled single-choice picker.
use iced_core::keyboard::key::Named;
use iced_core::widget::operation::{Outcome, focusable};
use iced_core::widget::{Id, Operation};
use iced_core::{Element, Size};
use iced_test::Simulator;
use iced_widget::{Renderer, Space};
use icedcn_core::Theme;
use icedcn_widget::{button, column, segmented, text};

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
fn size_presets_match_the_public_label_padding_and_track_height() {
    use icedcn_widget::Size::{Lg, Sm, Xs};

    for (size, padding) in [
        (Xs, 6.),
        (Sm, 8.),
        (icedcn_widget::Size::Default, segmented::PADDING),
        (Lg, 10.),
    ] {
        let picker = segmented(
            Id::new("a"),
            [
                segmented::item("a", Space::new().width(34).height(16), "a"),
                segmented::item("b", text("Fibre").size(11), "b"),
            ],
        )
        .size(size);
        let mut ui: Simulator<'_, _, Theme, Renderer> = Simulator::with_size(
            Default::default(),
            Size::new(200., 50.),
            Element::from(picker),
        );
        let item = ui.find(Id::new("a")).expect("first segment").bounds();
        assert_eq!(segmented::padding(size), padding);
        assert_eq!(item.width, 34. + 2. * padding);
        assert_eq!(item.height + 2. * segmented::INSET, size.height());
        let label = ui.click(Id::new("b")).expect("second segment").bounds();
        assert_eq!(label.height, item.height);
        assert_eq!(ui.drain().collect::<Vec<_>>(), ["b"]);
    }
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
