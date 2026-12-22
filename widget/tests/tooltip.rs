//! A hint's arrow continues the ground and the border of its panel.
#![cfg(all(feature = "wgpu", feature = "vello-cpu"))]

use iced_core::renderer::{Headless, Renderer as _, Scale, Settings, Style};
use iced_core::time::{Duration, Instant};
use iced_core::{Color, Element, Event, Point, Size, gradient, mouse, window};
use iced_test::core::shell::{Bus, Waker};
use iced_test::futures::futures::executor::block_on;
use iced_test::runtime::UserInterface;
use iced_widget::{Renderer, Space, Widget, container};
use icedcn_core::Theme;
use icedcn_core::theme::container::Style as Panel;
use icedcn_core::{Background, Border};
use icedcn_widget::animation;
use icedcn_widget::tooltip::{Side, tooltip};

const BACKENDS: [&str; 2] = ["wgpu", "vello-cpu"];
const SCALES: [f32; 2] = [1., 2.];
const SIDES: [Side; 4] = [Side::Top, Side::Right, Side::Bottom, Side::Left];

/// A 20px trigger in the middle of a 120px window, and a 40x30 panel 10px
/// from it. The arrow is 10px wide and 5px high.
const WINDOW: f32 = 120.;
const TRIGGER: f32 = 20.;
const GAP: f32 = 10.;

type View<'a> = Element<'a, (), Theme, Renderer>;

struct Picture {
    pixels: Vec<u8>,
    scale: f32,
}

impl Picture {
    /// The color this far from the trigger's edge on a side of it, and this
    /// far to the side of its middle.
    fn at(&self, side: Side, distance: f32, along: f32) -> [u8; 3] {
        let middle = WINDOW / 2.;
        let away = TRIGGER / 2. + distance;
        let (x, y) = match side {
            Side::Top => (middle + along, middle - away),
            Side::Bottom => (middle + along, middle + away),
            Side::Left => (middle - away, middle + along),
            Side::Right => (middle + away, middle + along),
        };
        self.pixel(x, y)
    }

    fn pixel(&self, x: f32, y: f32) -> [u8; 3] {
        let (x, y) = ((x * self.scale) as usize, (y * self.scale) as usize);
        let start = (y * (WINDOW * self.scale) as usize + x) * 4;
        [0, 1, 2].map(|channel| self.pixels[start + channel])
    }
}

fn near(a: [u8; 3], b: [u8; 3]) -> bool {
    a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 2)
}

/// Draw a hint in the middle of the window this long after the pointer came.
fn draw(
    backend: &str,
    scale: f32,
    side: Side,
    style: Option<fn(&Theme) -> Panel>,
    after: Duration,
) -> Picture {
    let trigger = Space::new().width(TRIGGER).height(TRIGGER);
    let words = Space::new().width(40).height(30);
    let mut hint = tooltip(trigger, words).side(side).padding(0);
    if let Some(style) = style {
        hint = hint.style(style);
    }
    let hint: View<'_> = hint.into();
    picture(
        backend,
        scale,
        container(hint).center(WINDOW).boxed(),
        after,
    )
}

fn picture(backend: &str, scale: f32, view: View<'_>, after: Duration) -> Picture {
    let mut renderer = block_on(<Renderer as Headless>::new(
        Settings::default(),
        Some(backend),
    ))
    .unwrap();
    renderer.hint(Scale {
        window: scale,
        application: 1.,
    });
    let size = Size::new(WINDOW, WINDOW);
    let mut ui = UserInterface::build(view, size, Default::default(), &mut renderer);
    let position = Point::new(WINDOW / 2., WINDOW / 2.);
    let cursor = mouse::Cursor::Available(position);
    let start = Instant::now();
    for event in [
        Event::Mouse(mouse::Event::CursorMoved { position }),
        Event::Window(window::Event::RedrawRequested(start)),
        Event::Window(window::Event::RedrawRequested(start + after)),
    ] {
        let _ = ui.update(
            &window::Headless,
            &Waker::noop(),
            &[event],
            cursor,
            &mut renderer,
            &mut Bus::new(),
        );
    }
    ui.draw(&mut renderer, &Theme::light(), &Style::default(), cursor);
    let pixels = (WINDOW * scale) as u32;
    let frame = Headless::screenshot(
        &mut renderer,
        Size::new(pixels, pixels),
        scale,
        Color::WHITE,
    );
    Picture {
        pixels: frame,
        scale,
    }
}

fn settled() -> Duration {
    animation::TOOLTIP * 4
}

fn bordered(theme: &Theme) -> Panel {
    Panel {
        background: Some(theme.primary.base.into()),
        border: Border {
            color: theme.destructive.base,
            width: 1.,
            radius: 6.0.into(),
        },
        ..Panel::default()
    }
}

/// The page shows through the ground and through the border.
fn translucent(theme: &Theme) -> Panel {
    let mut panel = bordered(theme);
    panel.background = Some(theme.primary.base.scale_alpha(0.5).into());
    panel.border.color = panel.border.color.scale_alpha(0.5);
    panel
}

#[test]
fn the_border_runs_around_the_arrow_and_not_across_its_base() {
    for (backend, scale, side, style) in BACKENDS.into_iter().flat_map(|backend| {
        SCALES.into_iter().flat_map(move |scale| {
            SIDES.into_iter().flat_map(move |side| {
                [bordered as fn(&Theme) -> Panel, translucent]
                    .map(|style| (backend, scale, side, style))
            })
        })
    }) {
        // Halfway through the fade, too: its colors are translucent.
        for after in [settled(), animation::TOOLTIP / 2] {
            let picture = draw(backend, scale, side, Some(style), after);
            let context = format!("{backend} at {scale}x, {side:?}, after {after:?}");
            let ground = picture.at(side, GAP + 15.5, 0.);
            let line = picture.at(side, GAP + 0.25, 12.);
            let page = picture.at(side, GAP - 6., 0.);
            assert!(!near(ground, line) && !near(ground, page), "{context}");
            // From inside the panel, over its edge, and up in the arrow.
            for distance in [
                GAP + 2.5,
                GAP + 1.5,
                GAP + 0.75,
                GAP + 0.25,
                GAP - 0.75,
                GAP - 1.75,
            ] {
                let found = picture.at(side, distance, 0.);
                assert!(near(found, ground), "{context}: {found:?} at {distance}");
            }
            // Across a slope, from the middle to the page: the line is there.
            let across: Vec<_> = (0..12)
                .map(|step| picture.at(side, GAP - 1.75, step as f32 * 0.5 + 0.25))
                .collect();
            let away = |color: [u8; 3], other: [u8; 3]| -> u32 {
                color
                    .iter()
                    .zip(other)
                    .map(|(a, b)| u32::from(a.abs_diff(b)))
                    .sum()
            };
            let closest = across.iter().map(|color| away(*color, line)).min().unwrap();
            assert!(
                closest * 2 <= away(ground, line),
                "{context}: no line in {across:?}"
            );
            assert!(near(across[11], page), "{context}: {across:?}");
        }
    }
}

#[test]
fn a_flipped_hint_has_its_arrow_on_the_other_side() {
    for backend in BACKENDS {
        // The trigger is 4px below the window's top, with no room above it.
        let trigger = Space::new().width(WINDOW).height(TRIGGER);
        let words = Space::new().width(40).height(30);
        let hint: View<'_> = tooltip(trigger, words)
            .padding(0)
            .style(bordered)
            .default_open(true)
            .into();
        let view = container(hint).padding([4, 0]).boxed();
        let picture = picture(backend, 2., view, Duration::ZERO);
        let edge = 4. + TRIGGER + GAP;
        let ground = picture.pixel(WINDOW / 2., edge + 15.);
        for y in [edge + 0.25, edge + 0.75, edge - 1.] {
            assert_eq!(picture.pixel(WINDOW / 2., y), ground, "{backend} at {y}");
        }
        assert_ne!(picture.pixel(WINDOW / 2. + 12., edge + 0.25), ground);
    }
}

#[test]
fn the_arrow_goes_on_with_a_gradient() {
    fn sweep(_: &Theme) -> Panel {
        let red = Color::from_rgb8(255, 0, 0);
        let blue = Color::from_rgb8(0, 0, 255);
        Panel {
            background: Some(Background::Gradient(
                gradient::Linear::new(std::f32::consts::FRAC_PI_2)
                    .add_stop(0., red)
                    .add_stop(1., blue)
                    .into(),
            )),
            ..Panel::default()
        }
    }
    for backend in BACKENDS {
        for scale in SCALES {
            let picture = draw(backend, scale, Side::Bottom, Some(sweep), settled());
            for along in [-2.5, 0.5, 2.5] {
                let panel = picture.at(Side::Bottom, GAP + 10.5, along);
                let arrow = picture.at(Side::Bottom, GAP - 1.5, along);
                let near = panel.iter().zip(arrow).all(|(a, b)| a.abs_diff(b) <= 3);
                assert!(near, "{backend} at {scale}x: {panel:?} and {arrow:?}");
            }
        }
    }
}

#[test]
fn a_borderless_arrow_has_the_color_of_its_panel() {
    fn plain(theme: &Theme) -> Panel {
        Panel {
            border: Border::default(),
            ..bordered(theme)
        }
    }
    for backend in BACKENDS {
        for side in SIDES {
            for style in [None, Some(plain as fn(&Theme) -> Panel)] {
                let picture = draw(backend, 2., side, style, settled());
                let ground = picture.at(side, GAP + 15., 0.);
                assert_eq!(
                    picture.at(side, GAP - 1.75, 0.),
                    ground,
                    "{backend}, {side:?}"
                );
            }
        }
    }
}
