//! Exercise native paragraph selection through the same input and clipboard path as the window.
use browser::app::{App, Message};
use browser::component::scroller;
use browser::page::{self, SnippetViewer};
use iced::keyboard::{self, Key, Modifiers};
use iced::{Event, Size, clipboard, event, mouse, window};
use iced_test::core::renderer::{Headless, Style};
use iced_test::core::shell::{Bus, Waker};
use iced_test::core::widget::{Operation, operation};
use iced_test::futures::futures::{StreamExt, executor::block_on};
use iced_test::runtime::{Action, UserInterface, task, user_interface};
use iced_test::{Selector, simulator};
use icedcn::theme::Token;
use icedcn::widget::markdown::highlighter::Map;
use icedcn::widget::{
    bubble, button, column, input, markdown, message, rich_text, row, span, text,
};
use icedcn::{Element, Point, Rectangle, Renderer, Theme, color};

type Ui<'a> = UserInterface<'a, Message, Theme, Renderer>;

fn renderer() -> Renderer {
    let backend = std::env::var("ICED_TEST_BACKEND").ok();
    block_on(Renderer::new(Default::default(), backend.as_deref())).expect("headless text renderer")
}

fn bounds(ui: &mut Ui<'_>, renderer: &Renderer, value: &str) -> Rectangle {
    let mut find = Selector::find(value);
    ui.operate(renderer, &mut operation::black_box(&mut find));
    match find.finish() {
        operation::Outcome::Some(Some(target)) => target.visible_bounds().expect("visible text"),
        _ => panic!("missing text {value:?}"),
    }
}

fn send(
    ui: &mut Ui<'_>,
    renderer: &mut Renderer,
    position: Point,
    event: Event,
) -> (event::Status, Option<clipboard::Content>, Vec<Message>) {
    let mut bus = Bus::new();
    let (state, statuses) = ui.update(
        &window::Headless,
        &Waker::noop(),
        &[event],
        mouse::Cursor::Available(position),
        renderer,
        &mut bus,
    );
    let write = match state {
        user_interface::State::Updated { clipboard, .. } => clipboard.write,
        user_interface::State::Outdated => None,
    };
    (statuses[0], write, bus.into_iter().collect())
}

fn colored_pixels(
    ui: &mut Ui<'_>,
    renderer: &mut Renderer,
    bounds: Rectangle,
    theme: &Theme,
) -> Vec<u8> {
    ui.draw(
        renderer,
        theme,
        &Style::default(),
        mouse::Cursor::Unavailable,
    );
    let size = Size::new(440, 680);
    let image = renderer.screenshot(size, 1., color!(0xffffff));
    let mut pixels = Vec::new();
    for y in bounds.y.ceil() as usize..(bounds.y + bounds.height).floor() as usize {
        let row = y * size.width as usize;
        pixels.extend_from_slice(
            &image[(row + bounds.x.ceil() as usize) * 4
                ..(row + (bounds.x + bounds.width).floor() as usize) * 4],
        );
    }
    pixels
}

fn command(letter: &str) -> Event {
    let mut event = simulator::press_key(Key::Character(letter.into()), None);
    if let Event::Keyboard(keyboard::Event::KeyPressed { modifiers, .. }) = &mut event {
        *modifiers = Modifiers::COMMAND;
    }
    event
}

fn drag(ui: &mut Ui<'_>, renderer: &mut Renderer, start: Point, end: Point) {
    send(
        ui,
        renderer,
        start,
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
    );
    send(
        ui,
        renderer,
        end,
        Event::Mouse(mouse::Event::CursorMoved { position: end }),
    );
    send(
        ui,
        renderer,
        end,
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
    );
}

#[test]
fn drag_copies_prose_transcript_and_highlighted_code_in_reading_order() {
    let mut renderer = renderer();
    let theme = Theme::light();
    let viewer = SnippetViewer::new(Map::from(&theme), &theme);
    let items =
        markdown::parse("Read **this** [first](#a).\n\n```rust\nfn answer() {\n\n    42\n}\n```")
            .collect();
    let code = "fn answer() {\n\n    42\n}";
    let article: Element<'_, Message, Theme> = column![
        text::h1("Heading"),
        message(bubble("Transcript paragraph")),
        rich_text([span("Colored ").color(Token::Warning), span("runs")]),
        button(row!["An action"]).on_press(Message::ToggleTheme),
        page::snippet(0, &items, &viewer),
        text("After the listing")
    ]
    .spacing(12)
    .width(440)
    .into();
    let mut ui = Ui::build(
        article,
        Size::new(440., 680.),
        Default::default(),
        &mut renderer,
    );
    let title = bounds(&mut ui, &renderer, "Heading");
    let listing = bounds(&mut ui, &renderer, code);
    let colored = bounds(&mut ui, &renderer, "Colored runs");
    let before = colored_pixels(&mut ui, &mut renderer, colored, &theme);
    assert!(
        before
            .as_chunks::<4>()
            .0
            .iter()
            .any(|rgba| rgba[0].abs_diff(rgba[2]) > 32),
        "the renderer retains the colored glyphs"
    );
    let start = Point::new(title.x, title.center_y());
    let end = Point::new(listing.x + listing.width, listing.y + listing.height - 1.);
    drag(&mut ui, &mut renderer, start, end);
    let (_, clipboard, _) = send(&mut ui, &mut renderer, end, command("c"));
    assert_eq!(
        clipboard,
        Some(
            format!("Heading\nTranscript paragraph\nColored runs\nRead this first.\n{code}").into()
        )
    );

    let selected = colored_pixels(&mut ui, &mut renderer, colored, &theme);
    assert_ne!(
        before, selected,
        "the selected rich paragraph paints its highlight"
    );

    let action = bounds(&mut ui, &renderer, "An action").center();
    send(
        &mut ui,
        &mut renderer,
        action,
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
    );
    let (_, _, messages) = send(
        &mut ui,
        &mut renderer,
        action,
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
    );
    assert!(
        messages
            .iter()
            .any(|message| matches!(message, Message::ToggleTheme))
    );
}

#[test]
fn select_all_targets_the_article_and_focused_inputs_keep_their_shortcuts() {
    let mut renderer = renderer();
    let theme = Theme::light();
    let mut app = App::new(Map::from(&theme), Map::from(&theme)).0;
    let _ = app.update(Message::OpenComponent("accordion".into()));
    let task = app.update(Message::SelectArticle);
    let mut actions = task::into_stream(task).expect("article operation");
    let Some(Action::Widget(mut select)) = block_on(actions.next()) else {
        panic!("expected a scoped text operation");
    };
    let size = Size::new(1440., 900.);
    let mut ui = Ui::build(app.view(), size, Default::default(), &mut renderer);
    ui.operate(&renderer, &mut select);
    let (_, clipboard, _) = send(&mut ui, &mut renderer, Point::ORIGIN, command("c"));
    let Some(clipboard::Content::Text(article)) = clipboard else {
        panic!("empty article selection")
    };
    assert!(article.starts_with("Accordion\nA vertically stacked set"));
    assert!(article.contains("\nBasic\n"));
    for chrome in [
        "On This Page",
        "Sections",
        "Components",
        "Home",
        "View Code",
    ] {
        assert!(!article.lines().any(|line| line == chrome), "{chrome}");
    }

    let field: Element<'_, Message, Theme> =
        column![text("Other text"), input("").default_value("field only")].into();
    let mut ui = Ui::build(field, size, Default::default(), &mut renderer);
    let point = bounds(&mut ui, &renderer, "field only").center();
    for event in simulator::click() {
        send(&mut ui, &mut renderer, point, event);
    }
    send(
        &mut ui,
        &mut renderer,
        point,
        Event::Keyboard(keyboard::Event::ModifiersChanged(Modifiers::COMMAND)),
    );
    assert_eq!(
        send(&mut ui, &mut renderer, point, command("a")).0,
        event::Status::Captured
    );
    let (status, content, _) = send(&mut ui, &mut renderer, point, command("c"));
    assert_eq!(status, event::Status::Captured);
    assert_eq!(content, Some("field only".to_owned().into()));
}

#[test]
fn drag_backwards_across_turns_in_a_scrolled_transcript() {
    let page = scroller::Page::new(0);
    let mut renderer = renderer();
    let mut ui = Ui::build(
        page.preview("opening-position"),
        Size::new(384., 680.),
        Default::default(),
        &mut renderer,
    );
    let user = "This is the last message the user sent in the conversation.";
    let reply = "Start with the invite step. Teams are creating workspaces but waiting to add collaborators.";
    let prompt = bounds(&mut ui, &renderer, user);
    let answer = bounds(&mut ui, &renderer, reply);
    let start = Point::new(answer.x + answer.width, answer.y + answer.height - 1.);
    let end = Point::new(prompt.x, prompt.y + 1.);
    drag(&mut ui, &mut renderer, start, end);
    let (_, clipboard, _) = send(&mut ui, &mut renderer, end, command("c"));
    assert_eq!(clipboard, Some(format!("{user}\n{reply}").into()));
}

#[test]
fn markdown_link_style_runs_only_during_layout_and_survives_a_rebuild() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    static CALLS: AtomicUsize = AtomicUsize::new(0);
    let mut renderer = renderer();
    let Some(markdown::Item::Paragraph(text)) = markdown::parse("A [link](#a)").next() else {
        panic!("expected a paragraph");
    };
    let theme = Theme::light();
    let view = || {
        rich_text::markdown(
            markdown::Settings::with_style(theme.seed),
            &text,
            Message::OpenComponent,
            |span| {
                CALLS.fetch_add(1, Ordering::Relaxed);
                span.underline(true)
            },
        )
    };
    let paragraph = view();
    assert_eq!(CALLS.load(Ordering::Relaxed), 0);
    let mut ui = Ui::build(
        paragraph,
        Size::new(128., 80.),
        Default::default(),
        &mut renderer,
    );
    assert_eq!(CALLS.load(Ordering::Relaxed), 1);
    ui.draw(
        &mut renderer,
        &theme,
        &Style::default(),
        mouse::Cursor::Unavailable,
    );
    let _resized = Ui::build(view(), Size::new(64., 80.), ui.into_cache(), &mut renderer);
    assert_eq!(CALLS.load(Ordering::Relaxed), 1);
}

#[test]
fn wrapped_link_skips_ink_but_keeps_the_gap_clickable() {
    use iced::advanced::graphics::text::font_system;

    const WIDTH: usize = 62;
    let mut renderer = renderer();
    font_system()
        .write()
        .expect("font system")
        .load_font(include_bytes!("../fonts/Geist.ttf").as_slice().into());
    let theme = Theme::light();
    let viewer = SnippetViewer::new(Map::from(&theme), &theme);
    let items = markdown::parse("[image usage](icedcn://component/avatar#usage)").collect();
    let article: Element<'_, Message, Theme> = page::snippet(0, &items, &viewer).into();
    let mut ui = Ui::build(
        article,
        Size::new(WIDTH as f32, 56.),
        Default::default(),
        &mut renderer,
    );
    let mut draw = |cursor| {
        ui.draw(&mut renderer, &theme, &Style::default(), cursor);
        renderer.screenshot(Size::new(WIDTH as u32, 56), 1., iced::Color::WHITE)
    };
    let idle = draw(mouse::Cursor::Unavailable);
    let hover = draw(mouse::Cursor::Available(Point::new(5., 12.)));

    // Only the two underlines change. Each should break once, around its g.
    let changed = idle
        .as_chunks::<4>()
        .0
        .iter()
        .zip(hover.as_chunks::<4>().0)
        .enumerate()
        .filter(|(_, (before, after))| before != after)
        .map(|(i, (before, after))| {
            assert!(after[0] < before[0] && before[0] < 255);
            i
        })
        .collect::<Vec<_>>();
    let lines = changed
        .chunk_by(|a, b| a / WIDTH == b / WIDTH)
        .collect::<Vec<_>>();
    assert_eq!(lines.len(), 2);
    for line in lines {
        let strokes = line.chunk_by(|a, b| *a + 1 == *b).collect::<Vec<_>>();
        assert_eq!(strokes.len(), 2);
        let gap = (strokes[0].last().expect("left stroke") + strokes[1][0]) / 2;
        let point = Point::new((gap % WIDTH) as f32, (gap / WIDTH) as f32);
        let messages = simulator::click()
            .flat_map(|event| send(&mut ui, &mut renderer, point, event).2)
            .collect::<Vec<_>>();
        assert!(matches!(
            messages.as_slice(),
            [Message::Page(0, page::Message::LinkClicked(uri))] if uri == "icedcn://component/avatar#usage"
        ));
    }
}

#[test]
fn skip_ink_is_independent_of_links_and_can_be_disabled_per_span() {
    use iced::advanced::graphics::text::font_system;

    let mut renderer = renderer();
    font_system()
        .write()
        .expect("font system")
        .load_font(include_bytes!("../fonts/Geist.ttf").as_slice().into());
    let mut cache = user_interface::Cache::default();
    let mut render = |skip: bool| {
        let paragraph = rich_text([
            span("age").underline(true).skip_ink(skip),
            span(" age").underline(true),
        ])
        .font("Geist")
        .size(16);
        let mut ui = Ui::build(
            paragraph,
            Size::new(96., 40.),
            std::mem::take(&mut cache),
            &mut renderer,
        );
        ui.draw(
            &mut renderer,
            &Theme::light(),
            &Style::default(),
            mouse::Cursor::Unavailable,
        );
        cache = ui.into_cache();
        renderer.screenshot(Size::new(96, 40), 1., iced::Color::WHITE)
    };
    let skipped = render(true);
    let solid = render(false);
    let changed = skipped
        .as_chunks::<4>()
        .0
        .iter()
        .zip(solid.as_chunks::<4>().0)
        .enumerate()
        .filter(|(_, (a, b))| a != b)
        .map(|(i, (a, b))| {
            assert!(a[0] > b[0], "skipping removes underline ink");
            i
        })
        .collect::<Vec<_>>();
    assert!(!changed.is_empty());
    assert!(
        changed
            .iter()
            .all(|i| i / 96 == changed[0] / 96 && (6..22).contains(&(i % 96)))
    );
    assert_eq!(render(true), skipped);
}

#[test]
fn a_clicked_link_in_borrowed_spans_is_handed_to_on_link_click() {
    let mut renderer = renderer();
    let theme = Theme::light();
    let spans = vec![span("settings").link(3usize), span(" stay plain text")];
    let view: Element<'_, Message, Theme> = rich_text(&spans)
        .on_link_click(|page| Message::Page(page, page::Message::ScrollTo(0)))
        .size(14)
        .into();
    let mut ui = Ui::build(
        view,
        Size::new(320., 40.),
        Default::default(),
        &mut renderer,
    );
    ui.draw(
        &mut renderer,
        &theme,
        &Style::default(),
        mouse::Cursor::Unavailable,
    );
    let mut click = |x| {
        simulator::click()
            .flat_map(|event| send(&mut ui, &mut renderer, Point::new(x, 9.), event).2)
            .collect::<Vec<_>>()
    };

    assert!(matches!(
        click(10.).as_slice(),
        [Message::Page(3, page::Message::ScrollTo(0))]
    ));
    assert!(click(100.).is_empty());
}
