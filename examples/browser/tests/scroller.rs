//! Navigate the same transcript fixtures that the component browser installs.
use std::any::Any;
use std::borrow::Cow;
use std::time::Duration;

use browser::component::scroller;
use browser::page::Page;
use browser::{Message, icon};
use iced::time::Instant;
use iced::{Event, Size, window};
use iced_test::core::Settings;
use iced_test::simulator::Simulator;
use iced_widget::core::widget::{Id, Operation, operation};
use icedcn::widget::operation::control::Control;
use icedcn::{Rectangle, Theme, Vector};

type Preview<'a> = Simulator<'a, Message, Theme>;

fn preview<'a>(page: &'a dyn Page, id: &str) -> Preview<'a> {
    preview_at(page, id, 425.)
}

fn preview_at<'a>(page: &'a dyn Page, id: &str, width: f32) -> Preview<'a> {
    let mut settings = Settings::default();
    settings.fonts.push(Cow::Borrowed(icon::FONT));
    Simulator::with_size(settings, Size::new(width, 800.), page.preview(id))
}

#[derive(Default, Debug)]
struct Geometry {
    y: f32,
    content: f32,
    view: f32,
    viewport: Rectangle,
}
impl Operation for Geometry {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }
    fn scrollable(
        &mut self,
        _: Option<&Id>,
        bounds: Rectangle,
        content: Size,
        translation: Vector,
        _: &mut dyn operation::Scrollable,
    ) {
        if bounds.height >= self.view {
            self.viewport = bounds;
            self.y = translation.y;
            self.content = content.height;
            self.view = bounds.height;
        }
    }
}
fn geometry(ui: &mut Preview<'_>) -> Geometry {
    let mut result = Geometry::default();
    ui.operate(&mut result);
    assert!(result.view > 0., "expected transcript viewport");
    result
}
fn close(a: f32, b: f32) {
    assert!((a - b).abs() < 1., "{a} differs from {b}");
}

fn dispatch(page: &mut dyn Page, ui: &mut Preview<'_>) {
    use iced::futures::{StreamExt, executor::block_on};
    use iced_test::runtime::{Action, task};
    let messages: Vec<_> = ui.drain().collect();
    for message in messages {
        if let Message::Page(_, event) = message
            && let Some(mut actions) = task::into_stream(page.update(event))
        {
            while let Some(action) = block_on(actions.next()) {
                if let Action::Widget(mut operation) = action {
                    ui.operate(&mut operation);
                }
            }
        }
    }
}

#[test]
fn saved_thread_can_open_at_the_start_end_or_last_user_turn() {
    let page = scroller::Page::new(0);
    let mut ui = preview(&*page, "opening-position");
    let mut app_page = scroller::Page::new(0);
    let initial = geometry(&mut ui);
    assert!(initial.y > 0. && initial.y < initial.content - initial.view);
    ui.click("start").unwrap();
    dispatch(&mut *app_page, &mut ui);
    close(geometry(&mut ui).y, 0.);
    ui.click("end").unwrap();
    dispatch(&mut *app_page, &mut ui);
    let end = geometry(&mut ui);
    close(end.y, end.content - end.view);
    ui.click("last-anchor").unwrap();
    dispatch(&mut *app_page, &mut ui);
    let last = geometry(&mut ui);
    assert!(last.y > 0. && last.y < end.y);
    let mut clock = Instant::now();
    advance(&mut ui, &mut clock, 12);
    let arrow = bounds(&mut ui, glyph("arrow_down"));
    let mut nodes = Layout::default();
    ui.operate(&mut nodes);
    let button = nodes.button_at(arrow);
    close(button.height, 28.);
    close(last.viewport.y + last.view - button.y - button.height, 16.);
    for title in ["start", "end", "last-anchor"] {
        let label = bounds(&mut ui, title);
        let tab = nodes.tab_at(label);
        close(tab.height, 25.);
        close(label.height, 20.);
        close(label.center_y(), tab.center_y());
    }
    let label = bounds(
        &mut ui,
        "This is the last message the user sent in the conversation.",
    );
    // The text sits below its 1px bubble border and 10px vertical padding.
    close(label.y - last.viewport.y, 20. + 64. + 1. + 10.);
}

#[test]
fn load_history_keeps_visible_turn_in_place() {
    let page = scroller::Page::new(0);
    let mut ui = preview(&*page, "load-history");
    let before = geometry(&mut ui);
    ui.click(Id::from("transcript-load-history")).unwrap();
    ui.find("History Loaded").unwrap();
    let after = geometry(&mut ui);
    assert!(after.content > before.content);
    close(after.y - before.y, after.content - before.content);
}

#[test]
fn adding_turns_anchors_and_streaming_replies_follow_the_live_edge() {
    let page = scroller::Page::new(0);
    let send = glyph("arrow_up");
    let mut ui = preview(&*page, "anchoring");
    for _ in 0..3 {
        ui.click(send).unwrap();
    }
    let anchored = geometry(&mut ui);
    assert!(anchored.y > 0.);
    close(anchored.y, anchored.content - anchored.view);

    let mut ui = preview(&*page, "streaming");
    for _ in 0..2 {
        ui.click(send).unwrap();
        let mut now = Instant::now();
        advance(&mut ui, &mut now, 150);
    }
    let streamed = geometry(&mut ui);
    assert!(streamed.y > 0., "stream produced scrollable content");
    close(streamed.y, streamed.content - streamed.view);
}

#[test]
fn jump_menu_targets_a_named_turn_and_keyboard_status_tracks_scroll() {
    use iced::keyboard::key::Named;
    use iced_test::simulator;
    use icedcn::Point;
    let page = scroller::Page::new(0);
    let mut ui = preview(&*page, "commands");
    let bottom = geometry(&mut ui).y;
    assert!(bottom > 0.);
    ui.click("Jump to...").unwrap();
    let text: String = "We're seeing activation dip after workspace creation."
        .chars()
        .take(39)
        .collect();
    ui.click(format!("{text}...")).unwrap();
    // The enclosing application processes the overlay's invalidation, then
    // the native scroll animation advances on redraws.
    let mut ui = ui.rebuild(page.preview("commands"));
    dispatch(&mut *scroller::Page::new(0), &mut ui);
    let start = Instant::now();
    for step in 0..30 {
        let _ = ui.simulate([Event::Window(window::Event::RedrawRequested(
            start + Duration::from_millis(step * 32),
        ))]);
    }
    assert!(geometry(&mut ui).y < 10.);

    let mut ui = preview(&*page, "scrollable");
    ui.point_at(Point::new(60., 166.));
    let _ = ui.simulate(simulator::click());
    ui.find("You are at the top. You can only scroll down.")
        .unwrap();
    ui.tap_key(Named::PageDown);
    ui.find("You can scroll both ways.").unwrap();
    ui.tap_key(Named::End);
    ui.find("You are at the bottom. You can only scroll up.")
        .unwrap();
}

#[test]
fn hovering_the_outline_preserves_position_and_selecting_a_turn_scrolls_to_its_key() {
    use iced::mouse;
    use iced_test::simulator::click;
    let page = scroller::Page::new(0);
    let mut ui = preview_at(&*page, "visibility", 480.);
    let end = geometry(&mut ui);
    close(end.y, end.content - end.view);
    let mut nodes = Layout::default();
    ui.operate(&mut nodes);
    let trigger = nodes
        .buttons
        .iter()
        .find(|b| b.size() == Size::new(36., 36.))
        .unwrap()
        .center();
    ui.point_at(trigger);
    let _ = ui.simulate([Event::Mouse(mouse::Event::CursorMoved {
        position: trigger,
    })]);
    let mut clock = Instant::now();
    advance(&mut ui, &mut clock, 4);
    let mut nodes = Layout::default();
    ui.operate(&mut nodes);
    let entries: Vec<_> = nodes
        .buttons
        .into_iter()
        .filter(|b| b.size() == Size::new(248., 32.))
        .collect();
    assert_eq!(entries.len(), 4);
    close(entries[1].y - entries[0].y, 36.);
    let third = entries[2].center();
    ui.point_at(third);
    let _ = ui.simulate([Event::Mouse(mouse::Event::CursorMoved { position: third })]);
    advance(&mut ui, &mut clock, 8);
    close(geometry(&mut ui).y, end.y);
    let _ = ui.simulate(click());
    dispatch(&mut *scroller::Page::new(0), &mut ui);
    advance(&mut ui, &mut clock, 32);
    let position = geometry(&mut ui);
    assert!(position.y > 0. && position.y < end.y);
}

/// Buttons report their interactive bounds, independent of the width of the text or icon.
#[derive(Default)]
struct Layout {
    buttons: Vec<Rectangle>,
    controls: Vec<Rectangle>,
    containers: Vec<Rectangle>,
}
impl Operation for Layout {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn container(&mut self, _: Option<&Id>, bounds: Rectangle, _: &Rectangle) {
        self.containers.push(bounds);
    }

    fn focusable(&mut self, _: Option<&Id>, bounds: Rectangle, _: &mut dyn operation::Focusable) {
        self.buttons.push(bounds);
    }

    fn custom(&mut self, _: Option<&Id>, bounds: Rectangle, state: &mut dyn Any) {
        if state.is::<Control>() {
            self.controls.push(bounds);
        }
    }
}
impl Layout {
    // Every tab exposes its full trigger rectangle through its control marker.
    fn tab_at(&self, label: Rectangle) -> Rectangle {
        self.controls
            .iter()
            .copied()
            .find(|tab| tab.contains(label.center()))
            .expect("tab label is inside its control")
    }

    fn button_at(&self, label: Rectangle) -> Rectangle {
        self.buttons
            .iter()
            .copied()
            .filter(|button| button.contains(label.center()))
            .min_by(|a, b| a.area().total_cmp(&b.area()))
            .expect("label is inside an enabled button")
    }
}
fn bounds(ui: &mut Preview<'_>, label: &str) -> Rectangle {
    ui.find(label)
        .expect("control label exists")
        .visible_bounds()
        .expect("control is on screen")
}
fn glyph(name: &str) -> &'static str {
    icon::ALL_ICONS
        .iter()
        .find(|(n, _)| *n == name)
        .expect("icon is registered")
        .1
}

#[test]
fn preview_controls_use_the_available_card_width() {
    let page = scroller::Page::new(0);
    let ids = [
        "demo",
        "anchoring",
        "group-chat",
        "previous-context",
        "streaming",
        "opening-position",
        "load-history",
        "animation",
        "commands",
        "visibility",
        "scrollable",
    ];
    for width in [320.0_f32, 700.] {
        for id in ids {
            let mut ui = preview_at(&*page, id, width);
            let mut layout = Layout::default();
            ui.operate(&mut layout);
            let available = if id == "visibility" {
                (width - 48.).min(384.)
            } else {
                width.min(384.)
            };
            let card = layout
                .containers
                .iter()
                .find(|r| (r.height - 560.).abs() < 1. && (r.width - available).abs() < 1.)
                .unwrap_or_else(|| panic!("{id} in {width}: card width should be {available}"));
            if !matches!(id, "commands" | "visibility") {
                let footer = layout.containers.iter().find(|r| {
                    r.y > card.center_y()
                        && (r.y + r.height - card.y - card.height + 20.).abs() < 1.
                        && (r.x - card.x).abs() < 1.
                        && (r.width - card.width).abs() < 1.
                });
                assert!(
                    footer.is_some(),
                    "{id} in {width}: footer should span the card above its 20px bottom inset"
                );
            }
            for b in &layout.buttons {
                assert!(
                    b.x >= -1. && b.x + b.width <= width + 1.,
                    "{id} in {width}: horizontally clipped control {b:?}"
                );
            }
            match id {
                "demo" | "previous-context" | "streaming" | "anchoring" | "animation" => {
                    let send = layout.button_at(bounds(&mut ui, glyph("arrow_up")));
                    let inset = card.x + card.width - send.x - send.width;
                    let has_composer = matches!(id, "demo" | "previous-context" | "streaming");
                    close(inset, if has_composer { 31. } else { 20. });
                    close(send.width, 32.);
                    close(send.height, 32.);
                    if has_composer {
                        let group = ui.find(Id::from("transcript-composer")).unwrap().bounds();
                        close(group.x - card.x, 20.);
                        close(group.width, card.width - 40.);
                        close(group.height, 102.);
                        close(group.y + group.height - send.y - send.height, 9.);
                        let plus = layout.button_at(bounds(&mut ui, glyph("plus")));
                        close(send.center_y(), plus.center_y());
                        assert!(
                            (plus.x - card.x - inset).abs() <= 3.,
                            "{id} in {width}: asymmetric composer controls {plus:?} {send:?}"
                        );
                    }
                }
                "group-chat" | "load-history" => {
                    let b = if id == "group-chat" {
                        layout.button_at(bounds(&mut ui, "Add Rocky"))
                    } else {
                        let label = ui
                            .find(Id::from("transcript-load-history"))
                            .unwrap()
                            .bounds();
                        layout.button_at(label)
                    };
                    let inset = b.x - card.x;
                    close(inset, 20.);
                    close(b.height, 32.);
                    close(inset, card.x + card.width - b.x - b.width);
                }
                "opening-position" => {
                    let first = layout.tab_at(bounds(&mut ui, "start"));
                    let last = layout.tab_at(bounds(&mut ui, "last-anchor"));
                    close(first.x - card.x, 23.);
                    close(card.x + card.width - last.x - last.width, 23.);
                    close(first.width, last.width);
                    close((first.x + last.x + last.width) / 2., card.center_x());
                }
                _ => {}
            }
        }
    }
}
fn advance(ui: &mut Preview<'_>, clock: &mut Instant, frames: usize) {
    for _ in 0..frames {
        *clock += Duration::from_millis(32);
        ui.simulate([Event::Window(window::Event::RedrawRequested(*clock))]);
    }
}

#[test]
fn wheel_scrolling_up_keeps_the_current_position_while_the_reply_grows() {
    use iced::mouse::ScrollDelta;
    let page = scroller::Page::new(0);
    let mut ui = preview_at(&*page, "streaming", 320.);
    let send = glyph("arrow_up");
    let mut now = Instant::now();
    ui.click(send).unwrap();
    advance(&mut ui, &mut now, 150);
    ui.click(send).unwrap();
    now = Instant::now();
    advance(&mut ui, &mut now, 36);
    let live = geometry(&mut ui);
    ui.point_at(live.viewport.center());
    ui.scroll(ScrollDelta::Pixels { x: 0., y: 95. });
    advance(&mut ui, &mut now, 1);
    let reading = geometry(&mut ui);
    assert!(
        reading.y < live.y - 1.,
        "the wheel released the live edge ({live:?} -> {reading:?})"
    );
    advance(&mut ui, &mut now, 150);
    let done = geometry(&mut ui);
    assert!(
        done.content > reading.content,
        "further streamed lines lengthened the transcript"
    );
    close(reading.y, done.y);
}

#[test]
fn composer_menu_and_animation_picker_open_above_their_triggers() {
    let page = scroller::Page::new(0);
    let mut ui = preview(&*page, "demo");
    let plus = bounds(&mut ui, glyph("plus"));
    ui.click(glyph("plus")).unwrap();
    for label in [
        "Add Photos & Files",
        "Create Image",
        "Deep Research",
        "Web Search",
    ] {
        let item = bounds(&mut ui, label);
        assert!(item.y + item.height < plus.y);
    }
    ui.click("Deep Research").unwrap();
    let mut ui = ui.rebuild(page.preview("demo"));
    assert!(ui.find("Deep Research").is_err());

    let mut ui = preview(&*page, "animation");
    let trigger = bounds(&mut ui, "Fade");
    ui.click("Fade").unwrap();
    let pop = bounds(&mut ui, "Pop");
    assert!(pop.y < trigger.y);
    ui.click("Pop").unwrap();
    let mut ui = ui.rebuild(page.preview("animation"));
    close(bounds(&mut ui, "Pop").center_y(), trigger.center_y());
}

#[test]
fn send_paints_a_circle_inside_its_square_target() {
    use iced::{Color, mouse};
    use iced_test::core::renderer::{Headless, Style};
    use iced_test::core::shell::{Bus, Waker};
    use iced_test::futures::futures::executor::block_on;
    use iced_test::runtime::UserInterface;
    use icedcn::Renderer;

    let backend = std::env::var("ICED_TEST_BACKEND").ok();
    let mut renderer =
        block_on(Renderer::new(Default::default(), backend.as_deref())).expect("headless renderer");
    let page = scroller::Page::new(0);
    let theme = Theme::dark();
    let mut ui = UserInterface::build(
        page.themed_preview("animation", &theme),
        Size::new(384., 620.),
        Default::default(),
        &mut renderer,
    );
    ui.update(
        &window::Headless,
        &Waker::noop(),
        &[Event::Window(
            window::Event::RedrawRequested(Instant::now()),
        )],
        mouse::Cursor::Unavailable,
        &mut renderer,
        &mut Bus::new(),
    );
    let mut layout = Layout::default();
    ui.operate(&renderer, &mut layout);
    let send = layout.buttons.last().expect("the footer contains Send");
    assert_eq!(send.size(), Size::new(32., 32.));
    for scale in [1u32, 2] {
        ui.draw(
            &mut renderer,
            &theme,
            &Style::default(),
            mouse::Cursor::Unavailable,
        );
        let width = 384 * scale;
        let rgba = renderer.screenshot(Size::new(width, 620 * scale), scale as f32, Color::BLACK);
        let left = (send.x * scale as f32).round() as u32;
        let top = (send.y * scale as f32).round() as u32;
        let side = 32 * scale;
        let mut bounds = (side, side, 0, 0);
        for y in 0..side {
            for x in 0..side {
                let i = (4 * ((top + y) * width + left + x)) as usize;
                if rgba[i + 2].saturating_sub(rgba[i]) > 80 {
                    bounds = (
                        bounds.0.min(x),
                        bounds.1.min(y),
                        bounds.2.max(x),
                        bounds.3.max(y),
                    );
                }
            }
        }
        assert_eq!(
            bounds,
            (scale, scale, side - scale - 1, side - scale - 1),
            "the Rhea primary fill has a one-point transparent border on every side of {send:?} at {scale}×"
        );
    }
}

#[test]
fn ellipsis_uses_the_font_and_only_changes_the_last_overflowing_line() {
    use iced::Color;
    use iced::mouse;
    use iced_test::core::renderer::{Headless, Settings, Style};
    use iced_test::futures::futures::executor::block_on;
    use iced_test::runtime::UserInterface;
    use iced_widget::text::LineHeight;
    use icedcn::widget::text::{self, Ellipsis};
    use icedcn::{Element, Font, Renderer};

    fn pixels(renderer: &mut Renderer, value: &str, lines: u32, ellipsis: Ellipsis) -> Vec<u8> {
        let height = lines * 20;
        let size = Size::new(72., height as f32);
        let label: Element<'_, (), Theme> = text::small(value)
            .width(72)
            .height(height as f32)
            .line_height(LineHeight::Absolute(20.into()))
            .ellipsis(ellipsis)
            .into();
        let mut ui = UserInterface::build(label, size, Default::default(), renderer);
        ui.draw(
            renderer,
            &Theme::light(),
            &Style::default(),
            mouse::Cursor::Unavailable,
        );
        renderer.screenshot(Size::new(72, height), 1., Color::WHITE)
    }

    let backend = std::env::var("ICED_TEST_BACKEND").ok();
    let render = |font| {
        block_on(Renderer::new(
            Settings {
                font,
                ..Default::default()
            },
            backend.as_deref(),
        ))
        .expect("headless renderer")
    };
    let mut proportional = render(Font::DEFAULT);
    let mut monospace = render(Font::MONOSPACE);
    let letters = "iii iii iii iii";
    assert_eq!(
        pixels(&mut proportional, letters, 1, Ellipsis::End),
        pixels(&mut proportional, letters, 1, Ellipsis::None),
        "the proportional letters fit inside one line"
    );
    assert!(
        pixels(&mut monospace, letters, 1, Ellipsis::End)
            != pixels(&mut monospace, letters, 1, Ellipsis::None),
        "the same characters in a wider font require an ellipsis"
    );

    let copy = "These two lines wrap at the available width, leaving later text undisplayed.";
    let shown = pixels(&mut proportional, copy, 2, Ellipsis::End);
    let plain = pixels(&mut proportional, copy, 2, Ellipsis::None);
    let row = 72 * 20 * 4;
    assert_eq!(shown[..row], plain[..row], "the first line is intact");
    assert!(
        shown[row..] != plain[row..],
        "the second line ends with an ellipsis"
    );
}

#[test]
fn phone_previews_keep_the_full_transcript_and_an_operable_outline() {
    use iced::keyboard::key::Named;

    let mut page = scroller::Page::new(0);
    page.window_width(390.);
    let padding = page.backdrop().padding;
    close(padding.left, 16.);
    close(padding.top, 16.);
    let theme = Theme::light();
    let build = || page.docs_preview("visibility", &theme);
    let mut ui = Preview::with_size(Default::default(), Size::new(308., 608.), build());
    let initial = geometry(&mut ui);
    close(initial.viewport.width, 308.);
    ui.click("Outline").unwrap();
    ui.tap_key(Named::Home);
    ui.tap_key(Named::Enter);
    let mut ui = ui.rebuild(build());
    dispatch(&mut *scroller::Page::new(0), &mut ui);
    advance(&mut ui, &mut Instant::now(), 32);
    assert!(geometry(&mut ui).y < initial.y);
}
