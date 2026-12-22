//! The control above the end of a transcript, frame by frame.
#![cfg(feature = "wgpu")]

use iced_core::renderer::{Headless, Settings, Style};
use iced_core::shell::{Bus, Waker};
use iced_core::time::{Duration, Instant};
use iced_core::{Color, Element, Event, Point, Size, mouse, window};
use iced_runtime::user_interface::{Cache, UserInterface};
use iced_test::futures::futures::executor::block_on;
use iced_widget::{Renderer, Space, Widget};
use icedcn_core::{Design, Theme, oklch_alpha};
use icedcn_widget::scroller;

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
