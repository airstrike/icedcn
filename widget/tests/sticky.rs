//! A sticky child stays in view as its scrollable moves, is drawn over what
//! follows it, and takes the pointer where it is drawn.
use iced_core::time::Instant;
use iced_core::{Element, Event, Point, mouse, window};
use iced_test::simulator::{self, simulator};
use iced_widget::{Renderer, Space};
use icedcn_core::Theme;
use icedcn_widget::{View, button, column, scrollable, sticky};

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Header,
    Body,
}

fn block<'a>(height: f32) -> View<'a, Message> {
    View::from(Space::new().width(100).height(height))
}

/// A 200px page: a 20px header button, sticky `top` below the visible top,
/// then a tall body button.
fn page<'a>(top: f32) -> Element<'a, Message, Theme, Renderer> {
    let header: Element<'_, Message, Theme, Renderer> = button(block(20.0))
        .height(20)
        .on_press(Message::Header)
        .into();
    let body = button(block(1000.0)).height(1000).on_press(Message::Body);
    scrollable::scrollable(column![sticky(header, top), body])
        .height(200)
        .into()
}

/// Scroll the page down by `y`, then click at `at`.
fn click_after_scrolling(top: f32, y: f32, at: Point) -> Vec<Message> {
    let mut ui = simulator(page(top));
    ui.point_at(Point::new(50.0, 100.0));
    let _ = ui.simulate([Event::Mouse(mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Pixels { x: 0.0, y: -y },
    })]);
    let _ = ui.simulate([Event::Window(
        window::Event::RedrawRequested(Instant::now()),
    )]);
    ui.point_at(at);
    let _ = ui.simulate(simulator::click());
    ui.into_messages().collect()
}

#[test]
fn in_place_before_the_page_moves() {
    assert_eq!(
        click_after_scrolling(0.0, 0.0, Point::new(50.0, 10.0)),
        [Message::Header]
    );
    assert_eq!(
        click_after_scrolling(0.0, 0.0, Point::new(50.0, 30.0)),
        [Message::Body]
    );
}

#[test]
fn stays_at_the_top_and_takes_the_click_over_the_body() {
    assert_eq!(
        click_after_scrolling(0.0, 300.0, Point::new(50.0, 10.0)),
        [Message::Header]
    );
    assert_eq!(
        click_after_scrolling(0.0, 300.0, Point::new(50.0, 30.0)),
        [Message::Body]
    );
}

#[test]
fn keeps_its_offset_from_the_top() {
    assert_eq!(
        click_after_scrolling(40.0, 300.0, Point::new(50.0, 50.0)),
        [Message::Header]
    );
    assert_eq!(
        click_after_scrolling(40.0, 300.0, Point::new(50.0, 10.0)),
        [Message::Body]
    );
}
