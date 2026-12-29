//! Passive card actions share the screen with interactive overlays.
use iced_core::keyboard::key::Named;
use iced_core::time::Instant;
use iced_core::{Element, Event, Size, mouse, window};
use iced_test::simulator;
use iced_widget::Renderer;
use icedcn_core::Theme;
use icedcn_widget::{animation, button, column, container, dropdown_menu, menu, popover, reveal};

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Open(bool),
    Pick,
}

type Simulator = iced_test::Simulator<'static, Message, Theme, Renderer>;

fn hover(ui: &mut Simulator, label: &str) {
    let position = ui.find(label).unwrap().visible_bounds().unwrap().center();
    ui.point_at(position);
    ui.simulate([Event::Mouse(mouse::Event::CursorMoved { position })]);
    ui.simulate([Event::Window(window::Event::RedrawRequested(
        Instant::now() + animation::POPOVER,
    ))]);
    assert!(ui.find("Actions").is_ok());
}

fn escape(ui: &mut Simulator, label: &str) {
    assert!(ui.find(label).is_ok());
    ui.tap_key(Named::Escape);
    assert!(ui.find(label).is_err(), "one Escape closes {label}");
}

#[test]
fn an_external_action_can_flip_at_the_window_edge_and_leave_its_neighbor_clickable() {
    use icedcn_widget::row;

    for top in [0, 64] {
        let card = container("Card").center_x(140).center_y(64);
        let toolbar = reveal(card, button("Actions").on_press(Message::Pick)).flip(true);
        let neighbor = button("Neighbor").on_press(Message::Open(true));
        let content: Element<'_, Message, Theme, Renderer> =
            container(row![toolbar, neighbor]).padding([top, 0]).into();
        let mut ui = Simulator::with_size(Default::default(), Size::new(260., 204.), content);
        hover(&mut ui, "Card");
        let actions = ui.find("Actions").unwrap().visible_bounds().unwrap();
        assert!(actions.height > 0. && actions.x + actions.width <= 140.);
        if top == 0 {
            assert!(actions.y >= 64.);
        } else {
            assert!(actions.y + actions.height <= 64.);
        }
        ui.click("Actions").unwrap();
        ui.click("Neighbor").unwrap();
        assert_eq!(
            ui.into_messages().collect::<Vec<_>>(),
            [Message::Pick, Message::Open(true)]
        );
    }
}

#[test]
fn escape_closes_a_popover_in_the_hovered_card() {
    let details = popover(|p| p.trigger(button("Compare")), |_| "Comparison details")
        .on_open_change(Message::Open);
    let card = container(details).center_x(320).center_y(120);
    let content: Element<'_, Message, Theme, Renderer> = reveal(card, "Actions").into();
    let mut ui = Simulator::with_size(Default::default(), Size::new(640., 480.), content);
    hover(&mut ui, "Compare");
    ui.simulate(simulator::click());
    escape(&mut ui, "Comparison details");
    assert_eq!(
        ui.into_messages().collect::<Vec<_>>(),
        [Message::Open(true), Message::Open(false)]
    );
}

#[test]
fn escape_closes_a_resized_dropdown_while_the_next_card_fades_out() {
    let filter = dropdown_menu(
        |m| m.trigger(button("Brand")),
        |_| menu::item("All brands").on_select(Message::Pick),
    )
    .on_open_change(Message::Open);
    let card = container("Revenue").center_x(320).center_y(120);
    let content: Element<'_, Message, Theme, Renderer> =
        column![filter, reveal(card, "Actions")].spacing(50).into();
    let mut ui = Simulator::with_size(Default::default(), Size::new(640., 480.), content);
    hover(&mut ui, "Revenue");
    let position = ui.find("Brand").unwrap().bounds().center();
    ui.point_at(position);
    ui.simulate(
        [Event::Mouse(mouse::Event::CursorMoved { position })]
            .into_iter()
            .chain(simulator::click()),
    );
    ui = ui.resize(Size::new(420., 350.));
    escape(&mut ui, "All brands");
    assert_eq!(
        ui.into_messages().collect::<Vec<_>>(),
        [Message::Open(true), Message::Open(false)]
    );
}
