//! Glyph previews using the same artwork as the standalone example.
mod samples;

use std::time::Duration;

use iced::mouse;
use iced::widget::component::{Component, component};
use iced::widget::{Id, mouse_area, sensor, space};
use iced::{Element, Task, Widget};
use icedcn::core::border;
use icedcn::theme::container::Style;
use icedcn::widget::glyphs::{Filter, Ramp, Source, ramp, source};
use icedcn::widget::{Glyphs, button, column, glyphs, input, row, text, toggle_group};
use icedcn::{Center, ContentFit, Fill, Size, Theme, color, radius};

use crate::page::Block;
use crate::{Message, page};

pub static META: page::Meta = page::Meta {
    title: "Glyphs",
    description: "Render images as a grid of characters. Move your pointer over the Carina Nebula to try the lens.",
};

pub static BLOCKS: &[Block] = &[
    Block::Example {
        id: "demo",
        title: "",
        description: None,
        snippet: "examples/browser/snippets/glyphs-demo.md",
    },
    Block::Md("examples/browser/snippets/glyphs-example.md"),
    Block::Md("examples/browser/snippets/glyphs-usage.md"),
    Block::Group {
        title: "Examples",
        children: &[
            Block::Example {
                id: "characters",
                title: "Character Sets",
                description: Some(
                    "Choose a preset or edit the characters under Custom. Order them from darkest to brightest. A leading space leaves the darkest cells empty.",
                ),
                snippet: "examples/browser/snippets/glyphs-characters.md",
            },
            Block::Example {
                id: "braille",
                title: "Braille",
                description: Some(
                    "Compare one character per cell with eight independently sampled dots along the edge of the Moon.",
                ),
                snippet: "examples/browser/snippets/glyphs-braille.md",
            },
            Block::Example {
                id: "palette",
                title: "Color Palette",
                description: Some(
                    "Set the ink colors for shadows, midtones, and highlights without changing the characters.",
                ),
                snippet: "examples/browser/snippets/glyphs-palette.md",
            },
            Block::Example {
                id: "animation",
                title: "Animation",
                description: Some(
                    "Click the Moon to pause or resume. Playback pauses automatically when you scroll past it.",
                ),
                snippet: "examples/browser/snippets/glyphs-animation.md",
            },
        ],
    },
    Block::Md("examples/browser/snippets/glyphs-api-reference.md"),
];

pub struct GlyphsPage {
    state: page::State,
    images: Option<Images>,
}

impl GlyphsPage {
    pub fn new(index: usize) -> Box<dyn page::Page> {
        Box::new(Self {
            state: page::State::new(index, BLOCKS),
            images: None,
        })
    }
}

struct Images {
    carina: Source,
    moon: Source,
}

pub(crate) fn carina() -> Source {
    let pixels = include_bytes!(concat!(env!("OUT_DIR"), "/carina.rgba"));
    Source::from_rgba(samples::CARINA, pixels).expect("the bundled nebula fits the grid")
}

impl Images {
    fn load() -> Self {
        let moon = include_bytes!(concat!(env!("OUT_DIR"), "/moon.luma"));
        let (width, height) = samples::MOON;
        let frames = moon.chunks_exact((width * height) as usize);
        let mut clip = source::Frames::new(samples::MOON, frames.len())
            .expect("the bundled lunar cycle fits the grid");
        let delay = Duration::from_millis(samples::DELAY_MS.into());
        for frame in frames {
            let pixels: Vec<_> = frame.iter().flat_map(|&v| [v, v, v, 255]).collect();
            clip.push(pixels, delay).expect("valid lunar frame");
        }
        Self {
            carina: carina(),
            moon: clip
                .finish(source::Repeat::Infinite)
                .expect("complete lunar cycle"),
        }
    }
}

fn nebula(image: &Source) -> Glyphs<'_> {
    glyphs(image)
        .height(406)
        .content_fit(ContentFit::Cover)
        .filter(Filter {
            exposure: 0.5,
            ..Filter::default()
        })
}

fn moon(image: &Source) -> Glyphs<'_> {
    glyphs(image).filter(Filter {
        exposure: 0.75,
        ..Filter::default()
    })
}

impl page::Page for GlyphsPage {
    fn page_index(&self) -> usize {
        self.state.page_index
    }
    fn meta(&self) -> &'static page::Meta {
        &META
    }
    fn blocks(&self) -> &'static [Block] {
        BLOCKS
    }
    fn state(&self) -> &page::State {
        &self.state
    }
    fn scrollable_id(&self) -> Id {
        self.state.scrollable_id.clone()
    }
    fn on_visible(&mut self) -> Task<Message> {
        self.images.get_or_insert_with(Images::load);
        Task::none()
    }
    fn init(&self) -> Task<Message> {
        self.state.init()
    }
    fn update(&mut self, event: page::Message) -> Task<Message> {
        self.state.update(&event)
    }
    fn reset_volatile(&mut self) {
        self.state.reset_volatile();
    }
    fn preview_width(&self) -> f32 {
        page::WIDE
    }
    fn backdrop(&self) -> page::Backdrop {
        page::Backdrop {
            padding: 0.into(),
            surface: |_| Style {
                background: Some(Theme::dark().neutral.base.into()),
                border: border::rounded(border::top(radius::XL2 - 1.0)),
                ..Style::default()
            },
            ..page::Backdrop::default()
        }
    }
    fn preview_theme(&self, _outer: &Theme) -> Option<Theme> {
        Some(Theme::dark())
    }
    fn preview(&self, id: &str) -> Element<'_, Message, Theme> {
        let Some(images) = &self.images else {
            return space().boxed();
        };
        match id {
            "demo" => nebula(&images.carina).lens(true).into(),
            "characters" => component(Characters(&images.carina)).boxed(),
            "braille" => {
                let sample = |label: &'static str, braille| {
                    column![
                        moon(&images.moon).braille(braille).height(290),
                        text::muted(label).size(13),
                    ]
                    .width(Fill)
                    .align_x(Center)
                    .spacing(12)
                };
                row![sample("Classic", false), sample("Braille", true)]
                    .width(Fill)
                    .padding(16)
                    .into()
            }
            "palette" => nebula(&images.carina)
                .palette([color!(0x312e81), color!(0x22d3ee), color!(0xfef9c3)])
                .into(),
            "animation" => component(Animation(&images.moon)).boxed(),
            _ => unreachable!("unknown glyphs preview {id}"),
        }
    }
}

struct Characters<'a>(&'a Source);

#[derive(Default)]
struct Selection {
    preset: Option<String>,
    custom: Option<String>,
    error: Option<ramp::Error>,
}

#[derive(Debug, Clone)]
enum Event {
    Select(Vec<String>),
    Edit(String),
}

impl<'a> Component<'a, Message, Theme> for Characters<'a> {
    type State = Selection;
    type Event = Event;

    fn update(&self, state: &mut Self::State, event: Event, _: &iced::Renderer) -> Option<Message> {
        match event {
            Event::Select(values) => {
                if let Some(value) = values.into_iter().next() {
                    state.preset = Some(value);
                }
            }
            Event::Edit(value) => {
                state.error = Ramp::from(&value).prepare().err();
                state.custom = Some(value);
            }
        }
        None
    }

    fn view(&self, state: &Self::State) -> impl Widget<Self::Event, Theme> + 'a {
        let selected = state.preset.as_deref().unwrap_or("Blocks");
        let custom = state.custom.as_deref().unwrap_or("  .:-=+*#@");
        let ramp = match selected {
            "Stars" => Ramp::STARS,
            "Binary" => Ramp::BINARY,
            "Custom" => Ramp::from(custom.to_owned()),
            _ => Ramp::BLOCKS,
        };
        let controls = toggle_group(|| {
            ["Blocks", "Stars", "Binary", "Custom"].map(|name| toggle_group::item(name, name))
        })
        .style(toggle_group::Outline)
        .size(Size::Sm)
        .value([selected])
        .on_value_change(Event::Select);
        let editor = (selected == "Custom").then(|| {
            let error = state.error.map(|e| text::muted(e.to_string()).size(12));
            column![
                input("Characters")
                    .value(custom.to_owned())
                    .width(Fill)
                    .on_input(Event::Edit),
            ]
            .extend(error.map(Into::into))
            .width(Fill)
            .max_width(234.)
            .spacing(6)
        });
        Element::from(
            column![nebula(self.0).height(344).ramp(ramp), controls]
                .extend(editor.map(Into::into))
                .width(Fill)
                .align_x(Center)
                .spacing(12)
                .padding(icedcn::Padding::ZERO.bottom(20)),
        )
    }
}

struct Animation<'a>(&'a Source);

#[derive(Default)]
struct Playback {
    visible: bool,
    paused: bool,
}

#[derive(Clone, Debug)]
enum PlaybackEvent {
    Visible(bool),
    Toggle,
}

impl<'a> Component<'a, Message, Theme> for Animation<'a> {
    type State = Playback;
    type Event = PlaybackEvent;

    fn update(
        &self,
        state: &mut Playback,
        event: PlaybackEvent,
        _: &iced::Renderer,
    ) -> Option<Message> {
        match event {
            PlaybackEvent::Visible(visible) => state.visible = visible,
            PlaybackEvent::Toggle => state.paused = !state.paused,
        }
        None
    }

    fn view(&self, state: &Playback) -> impl Widget<PlaybackEvent, Theme> + 'a {
        let image = moon(self.0).height(360).braille(true);
        let content = if crate::cpu_renderer() {
            column![
                image,
                text::muted("Playback requires GPU rendering.").size(13)
            ]
        } else {
            let moon = mouse_area(image.playback(state.visible && !state.paused))
                .interaction(mouse::Interaction::Pointer)
                .on_release(PlaybackEvent::Toggle);
            let visible = sensor(moon)
                .on_show(|_| PlaybackEvent::Visible(true))
                .on_hide(PlaybackEvent::Visible(false));
            let control = button(if state.paused { "Play" } else { "Pause" })
                .style(button::Outline)
                .width(80)
                .on_press(PlaybackEvent::Toggle);
            column![visible.boxed(), control]
        };
        Element::from(
            content
                .width(Fill)
                .align_x(Center)
                .spacing(12)
                .padding([20, 0]),
        )
    }
}
