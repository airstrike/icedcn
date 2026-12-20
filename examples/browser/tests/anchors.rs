//! Anchors: a page opened at a fragment scrolls to its heading, and a hovered
//! heading shows a `#` link that replaces the address with the heading's own.
use browser::app::{App, Message};
use browser::page::permalink;
use iced::{Color, Event, Point, Rectangle, Size, mouse, window};
use iced_test::core::renderer::{Headless, Style};
use iced_test::core::shell::{Bus, Waker};
use iced_test::core::time::Instant;
use iced_test::core::widget::operation::{self, Outcome};
use iced_test::core::widget::{Id, Operation as _};
use iced_test::futures::futures::{StreamExt, executor::block_on};
use iced_test::runtime::user_interface::{Cache, State};
use iced_test::runtime::{Action, Task, UserInterface, task};
use iced_test::selector::{Selector, Target};
use icedcn::widget::markdown::highlighter::Map;
use icedcn::{Renderer, Theme};
use tokio::runtime::Builder;

type Ui<'a> = UserInterface<'a, Message, Theme, Renderer>;

const SIZE: Size = Size::new(1440., 900.);

/// The bottom of the 64px header, where the page's scroll region starts.
const TOP: f32 = 64.;

fn renderer() -> Renderer {
    let backend = std::env::var("ICED_TEST_BACKEND").ok();
    block_on(Renderer::new(Default::default(), backend.as_deref())).expect("headless renderer")
}

/// Sends `events` to `ui` with the pointer at `cursor` and returns the
/// pointer's interaction and the messages published.
fn update(
    ui: &mut Ui<'_>,
    renderer: &mut Renderer,
    events: &[Event],
    cursor: mouse::Cursor,
) -> (mouse::Interaction, Vec<Message>) {
    let mut bus = Bus::new();
    let (state, _) = ui.update(
        &window::Headless,
        &Waker::noop(),
        events,
        cursor,
        renderer,
        &mut bus,
    );
    let interaction = match state {
        State::Updated {
            mouse_interaction, ..
        } => mouse_interaction,
        State::Outdated => mouse::Interaction::None,
    };
    (
        interaction,
        bus.drain().map(|(message, _)| message).collect(),
    )
}

fn redraw(ui: &mut Ui<'_>, renderer: &mut Renderer) {
    let event = Event::Window(window::Event::RedrawRequested(Instant::now()));
    let _ = update(ui, renderer, &[event], mouse::Cursor::Unavailable);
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

/// Updates the app with `message`, runs the widget operations of its task on
/// the view and sends what the task publishes back, as the runtime does.
fn send(app: &mut App, mut cache: Cache, renderer: &mut Renderer, message: Message) -> Cache {
    let mut queue = vec![message];
    while !queue.is_empty() {
        let message = queue.remove(0);
        let Some(mut actions) = task::into_stream(app.update(message)) else {
            continue;
        };
        while let Some(action) = block_on(actions.next()) {
            match action {
                Action::Widget(operation) => {
                    cache = with(app, cache, renderer, |ui, renderer| {
                        let mut current = Some(operation);
                        while let Some(mut operation) = current.take() {
                            ui.operate(renderer, operation.as_mut());
                            if let Outcome::Chain(next) = operation.finish() {
                                current = Some(next);
                            }
                        }
                    })
                    .0;
                }
                Action::Output(message) => queue.push(message),
                _ => {}
            }
        }
    }
    cache
}

fn find(ui: &mut Ui<'_>, renderer: &Renderer, id: Id) -> Target {
    let mut find = Selector::find(id.clone());
    ui.operate(renderer, &mut operation::black_box(&mut find));
    match find.finish() {
        Outcome::Some(Some(target)) => target,
        _ => panic!("no widget with {id:?}"),
    }
}

/// Whether any pixel in `area` of the frame differs from the page background.
fn inked(ui: &mut Ui<'_>, renderer: &mut Renderer, cursor: mouse::Cursor, area: Rectangle) -> bool {
    let theme = Theme::light();
    let background = Color::from(theme.neutral.base);
    ui.draw(renderer, &theme, &Style::default(), cursor);
    let rgba = renderer.screenshot(
        Size::new(SIZE.width as u32, SIZE.height as u32),
        1.,
        background,
    );
    let [r, g, b, _] = background.into_rgba8();
    let width = SIZE.width as usize;
    (area.y as usize..(area.y + area.height) as usize).any(|y| {
        (area.x as usize..(area.x + area.width) as usize).any(|x| {
            let pixel = &rgba[(y * width + x) * 4..][..3];
            pixel
                .iter()
                .zip([r, g, b])
                .any(|(&a, b)| a.abs_diff(b) > 24)
        })
    })
}

#[test]
fn a_fragment_scrolls_to_its_heading_and_its_link_replaces_the_address() {
    let runtime = Builder::new_multi_thread().enable_all().build().unwrap();
    let _runtime = runtime.enter();
    let mut renderer = renderer();
    let mut app = App::new(Map::from(&Theme::light()), Map::from(&Theme::dark())).0;
    let _ = app.update(Message::Width(SIZE.width));

    let location = "/components/avatar#api-badge";
    let cache = send(
        &mut app,
        Cache::default(),
        &mut renderer,
        Message::History(location.into()),
    );
    assert_eq!(app.location().as_deref(), Some(location));

    let id = permalink::id("api-badge");
    let (cache, heading) = with(&app, cache, &mut renderer, |ui, renderer| {
        find(ui, renderer, id.clone())
    });
    assert!(heading.bounds().y > SIZE.height, "{heading:?}");
    let shown = heading.visible_bounds().expect("the heading is in view");
    assert!((shown.y - TOP).abs() < 0.5, "{shown:?} tops the column");

    // An h3 at the 15px body size: 16.875px on 1.45 line height. The mark's
    // box sits a third of an em left of the heading, an em wide.
    let size = 15. * 1.125;
    let line = size * 1.45;
    let mark = Rectangle {
        x: shown.x - size / 3. - size,
        y: shown.y,
        width: size,
        height: line,
    };
    let away = mouse::Cursor::Available(Point::new(shown.x + 40., shown.y - 120.));
    let text = mouse::Cursor::Available(Point::new(shown.x + 10., shown.y + line / 2.));
    let on_mark = mouse::Cursor::Available(mark.center());

    let (_, page) = with(&app, cache, &mut renderer, |ui, renderer| {
        let moved = |cursor: mouse::Cursor| {
            [Event::Mouse(mouse::Event::CursorMoved {
                position: cursor.position().unwrap(),
            })]
        };
        let _ = update(ui, renderer, &moved(away), away);
        assert!(!inked(ui, renderer, away, mark), "no mark at rest");

        let (interaction, _) = update(ui, renderer, &moved(text), text);
        assert_ne!(interaction, mouse::Interaction::Pointer);
        assert!(inked(ui, renderer, text, mark), "the mark shows on hover");
        let hovered = find(ui, renderer, id.clone());
        assert_eq!(hovered.visible_bounds(), Some(shown), "no layout shift");

        let (interaction, _) = update(ui, renderer, &moved(on_mark), on_mark);
        assert_eq!(interaction, mouse::Interaction::Pointer);
        let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        let (_, messages) = update(ui, renderer, &[press], on_mark);
        messages
            .into_iter()
            .find_map(|message| match message {
                Message::Anchor(page, id) if id == "api-badge" => Some(page),
                _ => None,
            })
            .expect("the mark publishes its anchor")
    });

    let _ = app.update(Message::Anchor(page, "api-badge".into()));
    assert_eq!(app.location().as_deref(), Some(location));
    let task: Task<Message> = app.update(Message::Anchor(page, "api-group".into()));
    assert!(task.units() > 0, "the page scrolls");
    assert_eq!(
        app.location().as_deref(),
        Some("/components/avatar#api-group")
    );
    let _ = app.update(Message::Anchor(page + 1, "api-badge".into()));
    assert_eq!(
        app.location().as_deref(),
        Some("/components/avatar#api-group"),
        "an anchor on a page that is not shown is ignored"
    );
    let _ = app.update(Message::OpenUrl("icedcn://examples"));
    assert_eq!(app.location().as_deref(), Some("/examples"));
    let _ = app.update(Message::Navigate(0, None));
    assert_eq!(app.location().as_deref(), Some("/components/accordion"));
}
