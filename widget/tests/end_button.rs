//! The control above the end of a transcript, frame by frame.
#![cfg(feature = "wgpu")]

use iced_core::keyboard::{self, key::Named};
use iced_core::renderer::{Headless, Settings, Style};
use iced_core::shell::{Bus, Waker};
use iced_core::time::{Duration, Instant};
use iced_core::{Color, Element, Event, Point, Size, mouse, window};
use iced_runtime::user_interface::{Cache, UserInterface};
use iced_test::futures::futures::executor::block_on;
use iced_widget::{Renderer, Space, Widget};
use icedcn_core::{Design, Theme, oklch, oklch_alpha};
use icedcn_widget::{button, container, row, scroller, text};

const SIZE: Size<u32> = Size::new(240, 120);
/// The middle of the round button at rest.
const ON_BUTTON: Point = Point::new(120.0, 90.0);

/// How far a fade may stray from its two ends. Without iced's `web-colors`, WGPU
/// blends in linear light, where a mix made in sRGB is slightly off.
const SLACK: i32 = 6;

const BACKENDS: &[&str] = &[
    "wgpu",
    #[cfg(feature = "vello-cpu")]
    "vello-cpu",
];

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Row,
    End,
}

type View = Element<'static, Message, Theme, Renderer>;

struct Stage {
    renderer: Renderer,
    theme: Theme,
    cache: Option<Cache>,
    cursor: mouse::Cursor,
    now: Instant,
}

impl Stage {
    fn new(backend: &str, theme: Theme) -> Self {
        let renderer = <Renderer as Headless>::new(Settings::default(), Some(backend));
        Self {
            renderer: block_on(renderer).unwrap(),
            theme,
            cache: Some(Cache::default()),
            cursor: mouse::Cursor::Unavailable,
            now: Instant::now(),
        }
    }

    fn send(&mut self, view: View, events: &[Event]) -> (Vec<Message>, Vec<u8>) {
        let size = Size::new(SIZE.width as f32, SIZE.height as f32);
        let cache = self.cache.take().unwrap();
        let mut ui = UserInterface::build(view, size, cache, &mut self.renderer);
        let mut bus = Bus::new();
        let _ = ui.update(
            &window::Headless,
            &Waker::noop(),
            events,
            self.cursor,
            &mut self.renderer,
            &mut bus,
        );
        let style = Style {
            text_color: self.theme.neutral.foreground.into(),
        };
        ui.draw(&mut self.renderer, &self.theme, &style, self.cursor);
        self.cache = Some(ui.into_cache());
        let page: Color = self.theme.neutral.base.into();
        let frame = Headless::screenshot(&mut self.renderer, SIZE, 1.0, page);
        (bus.drain().map(|(message, _)| message).collect(), frame)
    }

    /// The pictures of `count` frames, 16 ms apart.
    fn frames(&mut self, view: impl Fn() -> View, count: usize) -> Vec<Vec<u8>> {
        let mut frames = Vec::new();
        for _ in 0..count {
            self.now += Duration::from_millis(16);
            let redraw = Event::Window(window::Event::RedrawRequested(self.now));
            frames.push(self.send(view(), &[redraw]).1);
        }
        frames
    }

    fn click(&mut self, view: impl Fn() -> View) -> Vec<Message> {
        let events = [
            mouse::Event::ButtonPressed(mouse::Button::Left),
            mouse::Event::ButtonReleased(mouse::Button::Left),
        ];
        self.send(view(), &events.map(Event::Mouse)).0
    }
}

/// The green channel farthest from the page's, which starts in a corner.
fn peak(frame: &[u8]) -> i32 {
    let page = i32::from(frame[1]);
    let greens = frame.chunks(4).map(|pixel| i32::from(pixel[1]) - page);
    greens.max_by_key(|green| green.abs()).unwrap()
}

/// A theme whose muted surface is ink at a low alpha, or opaque.
fn theme(is_dark: bool, is_translucent: bool) -> Theme {
    let mut design = if is_dark {
        Design::dark()
    } else {
        Design::light()
    };
    if is_translucent {
        design.muted.base = if is_dark {
            oklch_alpha(0.97, 0.01, 280.0, 0.12)
        } else {
            oklch_alpha(0.2, 0.02, 280.0, 0.09)
        };
    }
    Theme::new(design)
}

fn arrow(visible: bool) -> View {
    let row = scroller::item(0, Space::new().width(10).height(10));
    scroller([row])
        .end_button(visible, |_| Space::new().boxed(), Message::End)
        .into()
}

#[test]
fn the_button_never_outshines_the_color_it_settles_on() {
    for backend in BACKENDS {
        for (is_dark, is_translucent) in
            [(true, true), (true, false), (false, true), (false, false)]
        {
            let mut theme = theme(is_dark, is_translucent).design().clone();
            // Only the fill is measured.
            theme.neutral.border = theme.neutral.base.alpha(0.0);
            let mut stage = Stage::new(backend, Theme::new(theme));
            stage.cursor = mouse::Cursor::Available(ON_BUTTON);
            stage.frames(|| arrow(false), 2);
            for appearance in ["first", "again"] {
                let frames = stage.frames(|| arrow(true), 24);
                let peaks: Vec<i32> = frames.iter().map(|frame| peak(frame)).collect();
                let settled = peaks[23];
                assert!(settled.abs() > 5, "the hovered fill shows: {peaks:?}");
                assert!(
                    peaks.iter().all(|peak| peak.abs() <= settled.abs() + SLACK),
                    "{backend}, dark={is_dark}, translucent={is_translucent}, {appearance}: {peaks:?}"
                );
                stage.frames(|| arrow(false), 30);
            }
        }
    }
}

#[test]
fn the_button_hides_the_rows_below_it() {
    let over = |row: Color, visible| -> View {
        let row = container(Space::new())
            .width(240)
            .height(400)
            .style(move |_: &Theme| icedcn_core::theme::container::Style {
                background: Some(icedcn_core::Color::from(row).into()),
                ..Default::default()
            });
        scroller([scroller::item(0, row)])
            .padding(0.0)
            .end_button(visible, |_| Space::new().boxed(), Message::End)
            .into()
    };
    for backend in BACKENDS {
        for is_dark in [true, false] {
            let away = mouse::Cursor::Unavailable;
            let on = mouse::Cursor::Available(ON_BUTTON);
            for (cursor, is_pressed) in [(away, false), (on, false), (on, true)] {
                let [black, white] = [Color::BLACK, Color::WHITE].map(|row| {
                    let mut stage = Stage::new(backend, theme(is_dark, true));
                    stage.cursor = cursor;
                    stage.frames(|| over(row, true), 24);
                    if is_pressed {
                        let press = mouse::Event::ButtonPressed(mouse::Button::Left);
                        stage.send(over(row, true), &[Event::Mouse(press)]);
                    }
                    stage.frames(|| over(row, true), 24).pop().unwrap()
                });
                // Down the middle, from the upper border to the lower one, whose
                // antialiased curves let a little through.
                for y in 76..104 {
                    let leak = if (77..103).contains(&y) { 0 } else { 16 };
                    let pixel = (y * SIZE.width as usize + 120) * 4;
                    assert!(
                        black[pixel].abs_diff(white[pixel]) <= leak,
                        "{backend}, dark={is_dark}, {cursor:?}, pressed={is_pressed}, y={y}"
                    );
                }
            }
        }
    }
}

/// A wide control with words, a button of its own and a color no theme knows.
fn pill(visible: bool) -> View {
    let below = button("").width(240).height(400).on_press(Message::Row);
    let style = |_: &Theme| icedcn_core::theme::container::Style {
        background: Some(oklch(0.3, 0.0, 0.0).into()),
        ..Default::default()
    };
    let white: iced_widget::text::StyleFn<'_, Theme> = Box::new(|_| iced_widget::text::Style {
        color: Some(Color::WHITE),
        ..Default::default()
    });
    let words = text("Older Messages").size(12).style(white);
    let jump = button("Jump").width(60).height(28).on_press(Message::End);
    let content = row![words, jump].width(200).padding(8).spacing(8);
    scroller([scroller::item(
        0,
        below.style(icedcn_core::theme::button::Ghost),
    )])
    .padding(0.0)
    .end_control(visible, container(content).style(style))
    .into()
}

#[test]
fn a_callers_control_sits_above_the_end_and_fades_whole() {
    for backend in BACKENDS {
        let mut stage = Stage::new(backend, Theme::dark());
        let hidden = stage.frames(|| pill(false), 2).pop().unwrap();
        assert_eq!(peak(&hidden), 0);

        let shown = stage.frames(|| pill(true), 24).pop().unwrap();
        let page = &shown[..3];
        let filled = |x: usize, y: usize| {
            let pixel = (y * SIZE.width as usize + x) * 4;
            &shown[pixel..pixel + 3] != page
        };
        // 200 by 44 pixels, centered, 16 pixels above the end.
        for (x, y) in [(21, 61), (218, 61), (21, 102), (218, 102)] {
            assert!(filled(x, y), "{backend}: {x}, {y}");
        }
        for (x, y) in [(18, 80), (221, 80), (120, 58), (120, 105)] {
            assert!(!filled(x, y), "{backend}: {x}, {y}");
        }

        // The software renderer fades only what takes its color from the theme.
        if *backend == "wgpu" {
            let frames = stage.frames(|| pill(false), 30);
            let peaks: Vec<i32> = frames.iter().map(|frame| peak(frame)).collect();
            assert!(peaks.is_sorted_by(|a, b| *a >= b - 1), "{peaks:?}");
            assert!(peaks[0] > 200, "the words are white: {peaks:?}");
            assert!(peaks.iter().any(|p| (40..160).contains(p)), "{peaks:?}");
            assert_eq!(peaks[29], 0, "{peaks:?}");
        }
    }
}

#[test]
fn a_callers_control_takes_presses_only_while_it_is_visible() {
    let on_button = mouse::Cursor::Available(Point::new(180.0, 82.0));
    let on_words = mouse::Cursor::Available(Point::new(40.0, 98.0));

    let mut stage = Stage::new(BACKENDS[0], Theme::dark());
    stage.cursor = on_button;
    stage.frames(|| pill(false), 2);
    assert_eq!(stage.click(|| pill(false)), [Message::Row]);

    stage.frames(|| pill(true), 24);
    assert_eq!(stage.click(|| pill(true)), [Message::End]);
    stage.cursor = on_words;
    assert_eq!(stage.click(|| pill(true)), []);

    // Fading out, it is still in the picture.
    stage.cursor = on_button;
    let fading = stage.frames(|| pill(false), 4).pop().unwrap();
    assert!(peak(&fading) > 0);
    assert_eq!(stage.click(|| pill(false)), [Message::Row]);
}

#[test]
fn a_callers_control_loses_the_keyboard_when_it_hides() {
    let enter = || {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: Named::Enter.into(),
            modified_key: Named::Enter.into(),
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Enter),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::empty(),
            text: None,
            repeat: false,
        })
    };
    let mut stage = Stage::new(BACKENDS[0], Theme::dark());
    stage.frames(|| pill(true), 24);
    stage.cursor = mouse::Cursor::Available(Point::new(180.0, 82.0));
    assert_eq!(stage.click(|| pill(true)), [Message::End]);
    assert_eq!(stage.send(pill(true), &[enter()]).0, [Message::End]);

    stage.frames(|| pill(false), 1);
    assert_eq!(stage.send(pill(false), &[enter()]).0, []);
    stage.frames(|| pill(true), 24);
    assert_eq!(stage.send(pill(true), &[enter()]).0, []);
}
