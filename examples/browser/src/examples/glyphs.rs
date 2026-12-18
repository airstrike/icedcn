//! Try the Glyphs widget on a local image.
mod file;
#[cfg(target_arch = "wasm32")]
mod web;

use std::ops::RangeInclusive;

use iced::{Element, Subscription, Task};
use icedcn::core::border;
use icedcn::theme::container::Style;
use icedcn::widget::glyphs::{Filter, Palette, Ramp, Source, ramp};
use icedcn::widget::{
    button, column, container, glyphs, input, row, rule, scrollable, select, slider, space, switch,
    text,
};
use icedcn::{Center, ContentFit, Fill, FillPortion, Size, Theme, View, color, theme};

use crate::component::glyphs::carina;
use crate::{font, icon};

pub struct State {
    pub(super) sample: Source,
    image: Option<file::Image>,
    settings: Settings,
    error: Option<&'static str>,
    pub(super) hovering: bool,
    loading: bool,
    request: u64,
}

#[derive(Clone, Debug)]
pub enum Message {
    Choose,
    Drop(file::File),
    Hover(bool),
    Loaded(u64, Option<Result<file::Image, &'static str>>),
    Sample,
    Characters(String),
    Edit(String),
    Palette(String),
    Exposure(f32),
    Contrast(f32),
    Mono(bool),
    Fill(bool),
    Lens(bool),
    Drift(bool),
    Reset,
}

pub fn subscription() -> Subscription<Message> {
    #[cfg(target_arch = "wasm32")]
    return web::drops();

    #[cfg(not(target_arch = "wasm32"))]
    {
        use iced::window::Event;
        use iced::{Event::Window, event};
        event::listen_with(|event, _, _| match event {
            Window(Event::FileHovered(_)) => Some(Message::Hover(true)),
            Window(Event::FilesHoveredLeft) => Some(Message::Hover(false)),
            Window(Event::FileDropped(path)) => Some(Message::Drop(path)),
            _ => None,
        })
    }
}

impl Default for State {
    fn default() -> Self {
        Self {
            sample: carina(),
            image: None,
            settings: Settings::default(),
            error: None,
            hovering: false,
            loading: false,
            request: 0,
        }
    }
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        let settings = &mut self.settings;
        match message {
            Message::Choose | Message::Drop(_) => {
                self.hovering = false;
                self.error = None;
                self.loading = true;
                self.request += 1;
                let request = self.request;
                let file = match message {
                    Message::Drop(file) => Some(file),
                    _ => None,
                };
                return Task::perform(file::open(file), move |result| {
                    Message::Loaded(request, result)
                });
            }
            Message::Hover(hovering) => self.hovering = hovering,
            Message::Loaded(request, result) => {
                if request != self.request {
                    return Task::none();
                }
                self.loading = false;
                match result {
                    Some(Ok(image)) => {
                        self.image = Some(image);
                        self.error = None;
                    }
                    Some(Err(error)) => self.error = Some(error),
                    None => {}
                }
            }
            Message::Sample => {
                self.request += 1;
                self.image = None;
                self.loading = false;
                self.error = None;
            }
            Message::Characters(name) => settings.characters = name,
            Message::Edit(value) => {
                settings.invalid = Ramp::from(&value).prepare().err();
                settings.custom = value;
            }
            Message::Palette(name) => settings.palette = name,
            Message::Exposure(value) => settings.filter.exposure = value,
            Message::Contrast(value) => settings.filter.contrast = value,
            Message::Mono(enabled) => settings.mono = enabled,
            Message::Fill(enabled) => settings.cover = enabled,
            Message::Lens(enabled) => settings.lens = enabled,
            Message::Drift(enabled) => settings.drift = enabled,
            Message::Reset => *settings = Settings::default(),
        }
        Task::none()
    }

    pub fn view(&self, width: f32) -> Element<'_, Message, Theme> {
        let narrow = width < 760.;
        let settings = &self.settings;
        let source = self
            .image
            .as_ref()
            .map_or(&self.sample, |image| &image.source);
        let mut grid = glyphs(source)
            .ramp(settings.ramp())
            .braille(settings.characters == "Braille")
            .filter(settings.filter)
            .palette(settings.palette())
            .lens(settings.lens)
            .drift(settings.drift);
        if settings.mono {
            grid = grid.font(font::GEIST_MONO_NAME);
        }
        if settings.cover {
            grid = grid.content_fit(ContentFit::Cover);
        }
        let hovering = self.hovering;
        let preview = container(grid)
            .width(Fill)
            .height(Fill)
            .style(move |_: &Theme| Style {
                background: Some(Theme::dark().neutral.base.into()),
                border: if hovering {
                    border::rounded(8)
                        .width(2)
                        .color(Theme::dark().neutral.foreground)
                } else {
                    Default::default()
                },
                ..Style::default()
            });
        let name = self
            .image
            .as_ref()
            .map_or("Cosmic Cliffs", |image| image.name.as_str());
        let prompt = if self.hovering {
            "Release to open your image"
        } else if self.loading {
            "Opening image…"
        } else {
            "Drop a PNG, JPEG, or WebP anywhere."
        };
        let image = column![
            text::small(name)
                .width(Fill)
                .ellipsis(text::Ellipsis::Middle),
            text::muted(prompt).size(13),
            button![icon::image(), "Choose image"]
                .width(Fill)
                .on_press(Message::Choose),
        ]
        .extend(self.image.as_ref().map(|_| {
            button("Use sample image")
                .style(button::Outline)
                .width(Fill)
                .on_press(Message::Sample)
                .into()
        }))
        .extend(
            self.error
                .map(|error| text::small(error).style(theme::text::Destructive).into()),
        )
        .spacing(10)
        .width(Fill);
        let panel = scrollable(
            column![
                image,
                Element::from(rule::horizontal(1)),
                settings.controls()
            ]
            .spacing(20)
            .width(Fill)
            .padding(20),
        )
        .height(Fill);
        if narrow {
            column![
                preview.height(FillPortion(2)),
                panel.height(FillPortion(3)).width(Fill)
            ]
            .width(Fill)
            .height(Fill)
            .into()
        } else {
            row![preview, panel.width(312)]
                .width(Fill)
                .height(Fill)
                .into()
        }
    }
}

struct Settings {
    characters: String,
    custom: String,
    invalid: Option<ramp::Error>,
    palette: String,
    filter: Filter,
    mono: bool,
    cover: bool,
    lens: bool,
    drift: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            characters: "Classic".into(),
            custom: Ramp::CLASSIC.as_str().into(),
            invalid: None,
            palette: "Original".into(),
            filter: Filter {
                exposure: 0.5,
                ..Filter::default()
            },
            mono: false,
            cover: false,
            lens: true,
            drift: false,
        }
    }
}

impl Settings {
    fn ramp(&self) -> Ramp<'_> {
        match self.characters.as_str() {
            "Minimal" => Ramp::MINIMAL,
            "Stars" => Ramp::STARS,
            "Blocks" => Ramp::BLOCKS,
            "Binary" => Ramp::BINARY,
            "Custom" => Ramp::from(&self.custom),
            _ => Ramp::CLASSIC,
        }
    }

    fn palette(&self) -> Palette {
        match self.palette.as_str() {
            "Ice" => [color!(0x312e81), color!(0x22d3ee), color!(0xfef9c3)].into(),
            "Ember" => [color!(0x3b0c33), color!(0xfa6338), color!(0xffefa8)].into(),
            "Grayscale" => [color!(0x000000), color!(0x808080), color!(0xffffff)].into(),
            _ => Palette::Source,
        }
    }

    fn controls(&self) -> View<'_, Message> {
        let custom = (self.characters == "Custom").then(|| {
            column![
                input("Dark to bright")
                    .value(self.custom.clone())
                    .width(Fill)
                    .on_input(Message::Edit)
            ]
            .extend(
                self.invalid
                    .map(|e| text::muted(e.to_string()).size(12).into()),
            )
            .spacing(6)
            .width(Fill)
            .into()
        });
        let header = row![
            text::small("Settings").medium(),
            space::horizontal(),
            button![icon::rotate_ccw(), "Reset"]
                .style(button::Ghost)
                .size(Size::Sm)
                .on_press(Message::Reset),
        ]
        .align_y(Center)
        .width(Fill);
        let controls = column![
            header,
            choice(
                "Characters",
                &self.characters,
                &[
                    "Classic", "Minimal", "Stars", "Blocks", "Binary", "Braille", "Custom"
                ],
                Message::Characters
            ),
        ]
        .extend(custom)
        .push(choice(
            "Palette",
            &self.palette,
            &["Original", "Ice", "Ember", "Grayscale"],
            Message::Palette,
        ))
        .push(adjust(
            "Exposure",
            -2.0..=2.0,
            self.filter.exposure,
            Message::Exposure,
        ))
        .push(adjust(
            "Contrast",
            0.25..=2.5,
            self.filter.contrast,
            Message::Contrast,
        ))
        .push(option("Fill preview", self.cover, Message::Fill))
        .extend(
            (self.characters != "Braille").then(|| option("Geist Mono", self.mono, Message::Mono)),
        );
        let controls = if crate::cpu_renderer() {
            controls
        } else {
            controls
                .push(option("Pointer lens", self.lens, Message::Lens))
                .push(option("Drift", self.drift, Message::Drift))
        };
        controls.spacing(18).width(Fill).into()
    }
}

fn choice(
    label: &'static str,
    value: &str,
    items: &'static [&'static str],
    change: fn(String) -> Message,
) -> View<'static, Message> {
    column![
        text::label(label),
        select(items.iter().map(|&name| select::item(name, name)))
            .width(Fill)
            .value(value)
            .on_value_change(change),
    ]
    .spacing(8)
    .width(Fill)
    .into()
}

fn adjust(
    label: &'static str,
    range: RangeInclusive<f32>,
    value: f32,
    change: fn(f32) -> Message,
) -> View<'static, Message> {
    column![
        row![
            text::label(label),
            space::horizontal(),
            text::muted(format!("{value:.2}")).size(13)
        ]
        .width(Fill),
        slider(range)
            .value(value)
            .step(0.05)
            .on_value_change(change),
    ]
    .spacing(10)
    .width(Fill)
    .into()
}

fn option(
    label: &'static str,
    checked: bool,
    change: fn(bool) -> Message,
) -> View<'static, Message> {
    row![
        text::label(label),
        space::horizontal(),
        switch().checked(checked).on_checked_change(change)
    ]
    .width(Fill)
    .align_y(Center)
    .into()
}
