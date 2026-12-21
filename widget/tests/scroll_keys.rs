//! A scrollable takes the scroll keys a web page takes: the one last pressed on blank space
//! first, then the one marked as the keyboard default, and never a key a focused input took.
use iced_core::keyboard::key::Named;
use iced_core::keyboard::{self, Key, Modifiers};
use iced_core::time::{Duration, Instant};
use iced_core::widget::{Id, Operation, operation};
use iced_core::{Element, Event, Point, Rectangle, Size, Vector, window};
use iced_test::simulator::{self, simulator};
use iced_widget::{Renderer, Space};
use icedcn_core::Theme;
use icedcn_widget::{View, button, column, input, row, scrollable};

type Simulator<'a> = iced_test::Simulator<'a, Message, Theme, Renderer>;

const OUTER: Id = Id::new("outer");
const INNER: Id = Id::new("inner");
const SIDE: Id = Id::new("side");

/// A 200px viewport pages by seven eighths of itself.
const PAGE: f32 = 175.0;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Text(String),
    Link,
}

fn block<'a>(width: f32, height: f32) -> View<'a, Message> {
    View::from(Space::new().width(width).height(height))
}

/// The 200px tall keyboard default.
fn page<'a>(
    content: impl Into<View<'a, Message>>,
) -> scrollable::Scrollable<'a, Message, View<'a, Message>> {
    scrollable::scrollable(content.into())
        .id(OUTER)
        .height(200)
        .keyboard_default(true)
}

fn press(ui: &mut Simulator<'_>, key: impl Into<Key>, modifiers: Modifiers) {
    let key = key.into();
    let text = (key == Key::Named(Named::Space)).then(|| " ".into());
    let mut event = simulator::press_key(key.clone(), text);
    if let Event::Keyboard(keyboard::Event::KeyPressed {
        modifiers: held, ..
    }) = &mut event
    {
        *held = modifiers;
    }
    let _ = ui.simulate([event, simulator::release_key(key)]);
}

/// Draw a frame well after every scroll animation has ended.
fn settle(ui: &mut Simulator<'_>) {
    let _ = ui.simulate([Event::Window(window::Event::RedrawRequested(
        Instant::now() + Duration::from_secs(2),
    ))]);
}

fn offset(ui: &mut Simulator<'_>, id: &Id) -> f32 {
    struct Offset<'a> {
        id: &'a Id,
        y: Option<f32>,
    }
    impl Operation for Offset<'_> {
        fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
            visit(self);
        }
        fn scrollable(
            &mut self,
            id: Option<&Id>,
            _: Rectangle,
            _: Size,
            translation: Vector,
            _: &mut dyn operation::Scrollable,
        ) {
            if id == Some(self.id) {
                self.y = Some(translation.y);
            }
        }
    }
    let mut offset = Offset { id, y: None };
    ui.operate(&mut offset);
    offset.y.expect("the scrollable is in the view")
}

#[test]
fn page_keys_scroll_a_page_less_an_eighth_and_animate() {
    let view: Element<'_, Message, Theme, Renderer> = page(block(100.0, 1000.0)).into();
    let mut ui = simulator(view);
    ui.point_at(Point::new(10.0, 10.0));

    let pressed = Instant::now();
    press(&mut ui, Named::PageDown, Modifiers::empty());
    let _ = ui.simulate([Event::Window(window::Event::RedrawRequested(
        pressed + Duration::from_millis(50),
    ))]);
    let midway = offset(&mut ui, &OUTER);
    assert!(midway < PAGE, "a key scroll eases in: {midway}");
    settle(&mut ui);
    assert_eq!(offset(&mut ui, &OUTER), PAGE);

    for (key, modifiers, expected) in [
        (Named::Space, Modifiers::empty(), 2.0 * PAGE),
        (Named::Space, Modifiers::SHIFT, PAGE),
        (Named::PageUp, Modifiers::empty(), 0.0),
        (Named::ArrowDown, Modifiers::empty(), 40.0),
        (Named::ArrowUp, Modifiers::empty(), 0.0),
    ] {
        press(&mut ui, key, modifiers);
        settle(&mut ui);
        assert_eq!(offset(&mut ui, &OUTER), expected, "{key:?} {modifiers:?}");
    }
}

#[test]
fn end_reaches_the_bottom_and_home_the_top() {
    let view: Element<'_, Message, Theme, Renderer> = page(block(100.0, 1000.0)).into();
    let mut ui = simulator(view);

    press(&mut ui, Named::End, Modifiers::empty());
    settle(&mut ui);
    assert_eq!(offset(&mut ui, &OUTER), 800.0);

    press(&mut ui, Named::Home, Modifiers::empty());
    settle(&mut ui);
    assert_eq!(offset(&mut ui, &OUTER), 0.0);
}

#[test]
fn a_focused_input_keeps_space() {
    let view: Element<'_, Message, Theme, Renderer> = column![
        input("").on_input(Message::Text),
        page(block(100.0, 1000.0)),
    ]
    .into();
    let mut ui = simulator(view);
    ui.point_at(Point::new(10.0, 10.0));

    press(&mut ui, Named::Space, Modifiers::empty());
    settle(&mut ui);
    assert_eq!(offset(&mut ui, &OUTER), PAGE, "with nothing focused");

    let _ = ui.simulate(simulator::click());
    press(&mut ui, Named::Space, Modifiers::empty());
    settle(&mut ui);
    assert_eq!(offset(&mut ui, &OUTER), PAGE);
    assert_eq!(
        ui.into_messages().collect::<Vec<_>>(),
        [Message::Text(" ".into())]
    );
}

#[test]
fn the_pressed_inner_scrollable_wins_until_it_reaches_its_end() {
    let inner = scrollable::scrollable(block(100.0, 500.0))
        .id(INNER)
        .height(100);
    let view: Element<'_, Message, Theme, Renderer> =
        page(column![inner, block(100.0, 1000.0)]).into();
    let mut ui = simulator(view);
    ui.point_at(Point::new(10.0, 10.0));

    press(&mut ui, Named::PageDown, Modifiers::empty());
    settle(&mut ui);
    assert_eq!(offset(&mut ui, &INNER), 0.0, "hovering alone takes no keys");
    assert_eq!(offset(&mut ui, &OUTER), PAGE);

    press(&mut ui, Named::Home, Modifiers::empty());
    settle(&mut ui);
    let _ = ui.simulate(simulator::click());
    press(&mut ui, Named::PageDown, Modifiers::empty());
    settle(&mut ui);
    assert_eq!(offset(&mut ui, &INNER), 87.5);
    assert_eq!(offset(&mut ui, &OUTER), 0.0);

    press(&mut ui, Named::End, Modifiers::empty());
    press(&mut ui, Named::PageDown, Modifiers::empty());
    settle(&mut ui);
    assert_eq!(offset(&mut ui, &INNER), 400.0);
    assert_eq!(offset(&mut ui, &OUTER), PAGE);
}

#[test]
fn a_press_on_blank_sidebar_space_takes_the_keys_and_a_link_does_not() {
    let side = || {
        scrollable::scrollable(column![
            button(block(100.0, 20.0)).on_press(Message::Link),
            block(100.0, 1000.0),
        ])
        .id(SIDE)
        .width(100)
        .height(200)
    };
    let view = |side| -> Element<'_, Message, Theme, Renderer> {
        row![side, page(block(100.0, 1000.0)).width(100)].into()
    };

    let mut ui = simulator(view(side()));
    ui.point_at(Point::new(10.0, 10.0));
    let _ = ui.simulate(simulator::click());
    press(&mut ui, Named::PageDown, Modifiers::empty());
    settle(&mut ui);
    assert_eq!(offset(&mut ui, &SIDE), 0.0, "after the link");
    assert_eq!(offset(&mut ui, &OUTER), PAGE);

    let mut ui = simulator(view(side()));
    ui.point_at(Point::new(10.0, 100.0));
    let _ = ui.simulate(simulator::click());
    press(&mut ui, Named::PageDown, Modifiers::empty());
    settle(&mut ui);
    assert_eq!(offset(&mut ui, &SIDE), PAGE, "after blank space");
    assert_eq!(offset(&mut ui, &OUTER), 0.0);

    ui.point_at(Point::new(150.0, 100.0));
    let _ = ui.simulate(simulator::click());
    press(&mut ui, Named::PageDown, Modifiers::empty());
    settle(&mut ui);
    assert_eq!(offset(&mut ui, &SIDE), PAGE, "after a press on the page");
    assert_eq!(offset(&mut ui, &OUTER), PAGE);
}

#[test]
fn an_inner_scrollable_that_cannot_scroll_down_passes_the_key_on() {
    let fits = scrollable::scrollable(block(100.0, 50.0))
        .id(INNER)
        .height(100);
    let sideways = scrollable::scrollable(block(1000.0, 100.0))
        .id(INNER)
        .width(100)
        .horizontal();
    for inner in [fits, sideways] {
        let view: Element<'_, Message, Theme, Renderer> =
            page(column![inner, block(100.0, 1000.0)]).into();
        let mut ui = simulator(view);
        ui.point_at(Point::new(10.0, 10.0));

        press(&mut ui, Named::PageDown, Modifiers::empty());
        settle(&mut ui);
        assert_eq!(offset(&mut ui, &INNER), 0.0);
        assert_eq!(offset(&mut ui, &OUTER), PAGE);
    }
}
