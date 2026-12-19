//! Find in page: Cmd+F marks matches in the article, steps through them and
//! leaves the active one selected when it closes.
use browser::app::find;
use browser::app::{App, Message};
use iced::{Color, Event, Size, mouse, window};
use iced_test::core::renderer::{Headless, Style};
use iced_test::core::shell::{Bus, Waker};
use iced_test::core::time::Instant;
use iced_test::core::widget::Operation as _;
use iced_test::core::widget::operation::{self, Outcome, text};
use iced_test::futures::futures::{StreamExt, executor::block_on};
use iced_test::runtime::user_interface::Cache;
use iced_test::runtime::{Action, Task, UserInterface, task};
use icedcn::widget::markdown::highlighter::Map;
use icedcn::widget::operation::find::Found;
use icedcn::{Renderer, Theme};
use std::fs::File;
use std::path::PathBuf;

type Ui<'a> = UserInterface<'a, Message, Theme, Renderer>;

const SIZE: Size = Size::new(1440., 900.);

fn renderer() -> Renderer {
    let backend = std::env::var("ICED_TEST_BACKEND").ok();
    block_on(Renderer::new(Default::default(), backend.as_deref())).expect("headless renderer")
}

fn redraw(ui: &mut Ui<'_>, renderer: &mut Renderer) {
    let mut bus = Bus::new();
    ui.update(
        &window::Headless,
        &Waker::noop(),
        &[Event::Window(
            window::Event::RedrawRequested(Instant::now()),
        )],
        mouse::Cursor::Unavailable,
        renderer,
        &mut bus,
    );
}

/// Runs the widget operations of `task` on `ui`, as the runtime does, and
/// returns the messages they produce.
fn run(ui: &mut Ui<'_>, renderer: &Renderer, task: Task<Message>) -> Vec<Message> {
    let Some(mut actions) = task::into_stream(task) else {
        return Vec::new();
    };
    let mut messages = Vec::new();

    while let Some(action) = block_on(actions.next()) {
        match action {
            Action::Widget(operation) => {
                let mut current = Some(operation);
                while let Some(mut operation) = current.take() {
                    ui.operate(renderer, operation.as_mut());
                    if let Outcome::Chain(next) = operation.finish() {
                        current = Some(next);
                    }
                }
            }
            Action::Output(message) => messages.push(message),
            _ => {}
        }
    }

    messages
}

/// Updates the app with `message` and runs its task on the view, then feeds
/// what that finds back to the app, as the runtime would.
fn send(app: &mut App, cache: Cache, renderer: &mut Renderer, message: Message) -> Cache {
    let task = app.update(message);
    let (cache, messages) = with(app, cache, renderer, |ui, renderer| run(ui, renderer, task));
    messages.into_iter().fold(cache, |cache, message| {
        let task = app.update(message);
        with(app, cache, renderer, |ui, renderer| run(ui, renderer, task)).0
    })
}

/// Builds the app's view over the widget state in `cache` and hands it to `f`.
fn with<T>(
    app: &App,
    cache: Cache,
    renderer: &mut Renderer,
    f: impl FnOnce(&mut Ui<'_>, &mut Renderer) -> T,
) -> (Cache, T) {
    let mut ui = Ui::build(app.view(), SIZE, cache, renderer);
    redraw(&mut ui, renderer);
    let output = f(&mut ui, renderer);
    (ui.into_cache(), output)
}

fn copy(ui: &mut Ui<'_>, renderer: &Renderer) -> String {
    let mut copy = text::copy();
    ui.operate(renderer, &mut operation::black_box(&mut copy));
    match copy.finish() {
        Outcome::Some(text) => text,
        _ => String::new(),
    }
}

fn snapshot(ui: &mut Ui<'_>, renderer: &mut Renderer, theme: &Theme, name: &str) {
    let Some(dir) = std::env::var_os("ICEDCN_FIND_SNAPSHOTS") else {
        return;
    };
    ui.draw(
        renderer,
        theme,
        &Style::default(),
        mouse::Cursor::Unavailable,
    );
    let rgba = renderer.screenshot(
        Size::new(SIZE.width as u32, SIZE.height as u32),
        1.,
        Color::from(theme.neutral.base),
    );
    let file = File::create(PathBuf::from(dir).join(format!("{name}.png"))).unwrap();
    let mut encoder = png::Encoder::new(file, SIZE.width as u32, SIZE.height as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .unwrap()
        .write_image_data(&rgba)
        .unwrap();
}

#[test]
fn find_marks_steps_and_selects_the_active_match() {
    for dark in [false, true] {
        let mode = if dark { "dark" } else { "light" };
        let theme = if dark { Theme::dark() } else { Theme::light() };
        let mut renderer = renderer();
        let mut app = App::new(Map::from(&Theme::light()), Map::from(&Theme::dark())).0;
        let _ = app.update(Message::Width(SIZE.width));
        let _ = app.update(Message::OpenComponent("button".into()));
        if dark {
            let _ = app.update(Message::ToggleTheme);
        }
        let find = Message::Find;
        let cache = Cache::default();

        let cache = send(&mut app, cache, &mut renderer, find(find::Event::Open));
        assert_eq!(app.found(), Found::default(), "nothing to find yet");

        let cache = send(
            &mut app,
            cache,
            &mut renderer,
            find(find::Event::Input("button".into())),
        );
        let first = app.found();
        assert!(first.count > 1, "{first:?}");
        let start = first.active.expect("an active match");
        let (cache, ()) = with(&app, cache, &mut renderer, |ui, renderer| {
            snapshot(ui, renderer, &theme, &format!("find-{mode}-matches"));
        });

        let cache = send(&mut app, cache, &mut renderer, find(find::Event::Submit));
        assert_eq!(app.found().active, Some((start + 1) % first.count));

        let cache = send(&mut app, cache, &mut renderer, Message::Shift(true));
        let cache = send(&mut app, cache, &mut renderer, find(find::Event::Submit));
        let cache = send(&mut app, cache, &mut renderer, Message::Shift(false));
        assert_eq!(app.found().active, Some(start), "Shift+Enter steps back");

        let cache = send(&mut app, cache, &mut renderer, find(find::Event::Previous));
        let cache = send(&mut app, cache, &mut renderer, find(find::Event::Next));
        assert_eq!(app.found().active, Some(start));

        let cache = send(
            &mut app,
            cache,
            &mut renderer,
            find(find::Event::Input("buttonz".into())),
        );
        assert_eq!(app.found().count, 0);
        let (cache, ()) = with(&app, cache, &mut renderer, |ui, renderer| {
            snapshot(ui, renderer, &theme, &format!("find-{mode}-none"));
        });

        // Only the article says this, so the active match is selectable text.
        let cache = send(
            &mut app,
            cache,
            &mut renderer,
            find(find::Event::Input("looks like a button".into())),
        );
        assert_eq!(app.found().count, 1);
        let cache = send(&mut app, cache, &mut renderer, Message::Escape);
        assert!(!app.finding(), "Esc closes the bar");
        let (_, copied) = with(&app, cache, &mut renderer, |ui, renderer| {
            snapshot(ui, renderer, &theme, &format!("find-{mode}-closed"));
            copy(ui, renderer)
        });
        assert_eq!(copied, "looks like a button");
    }
}
