// The native wgpu bind group has a deeply nested Sync bound.
#![recursion_limit = "256"]

mod art;
mod glyphs;

use iced::theme::palette;
use iced::widget::{
    button, checkbox, column, container, pick_list, row, slider, space, stack, text, text_input,
};
use iced::{Alignment, Backend, Center, ContentFit, Fill, Theme, Widget, border, color};

use glyphs::{Filter, Palette, Ramp, Source, glyphs, ramp};

static GEIST_MONO: &[u8] = include_bytes!("../../browser/fonts/GeistMono-Regular.ttf");
const MONO: &str = "Geist Mono";

fn main() -> iced::Result {
    let theme = Theme::custom(
        "Ink",
        palette::Seed {
            background: color!(0x090f18),
            text: color!(0xece4d8),
            primary: color!(0x79b8ff),
            ..palette::Seed::DARK
        },
    );

    let application = iced::application(State::new, State::update, State::view)
        .title("Glyphs")
        .backend(backend())
        .window_size([1224.0, 720.0])
        .theme(theme)
        .fonts([GEIST_MONO]);
    #[cfg(debug_assertions)]
    let application = application.title(|_: &State| {
        let (glyphs, uploads) = glyphs::counts();
        format!("Glyphs · {glyphs} rasterizations · {uploads} atlas uploads")
    });
    #[cfg(target_arch = "wasm32")]
    let application = application
        .fonts([include_bytes!("../../browser/fonts/Geist.ttf").as_slice()])
        .font("Geist".into());
    application.run()
}

#[cfg(not(target_arch = "wasm32"))]
fn backend() -> Backend {
    use std::env;

    if env::args_os().any(|arg| arg == "--software") {
        Backend::Software
    } else {
        Backend::default()
    }
}

#[cfg(target_arch = "wasm32")]
fn backend() -> Backend {
    use iced::backend::Api;
    use web_sys::UrlSearchParams;

    let renderer = web_sys::window()
        .and_then(|window| window.location().search().ok())
        .and_then(|query| UrlSearchParams::new_with_str(&query).ok())
        .and_then(|params| params.get("renderer"));
    match renderer.as_deref() {
        Some("cpu") => Backend::Software,
        Some("webgl") => Backend::Hardware(Api::OpenGL),
        Some("webgpu") => Backend::Hardware(Api::WebGPU),
        Some(_) | None => Backend::Best,
    }
}

type Preset = (&'static str, Ramp<'static>);
const PRESETS: [Preset; 5] = [
    ("Classic", Ramp::CLASSIC),
    ("Minimal", Ramp::MINIMAL),
    ("Stars", Ramp::STARS),
    ("Blocks", Ramp::BLOCKS),
    ("Binary", Ramp::BINARY),
];

struct State {
    horizon: Source,
    logo: Source,
    gradient: Source,
    show_logo: bool,
    expanded: bool,
    preset: Option<Preset>,
    characters: String,
    draft: String,
    error: Option<ramp::Error>,
    mono: bool,
    tinted: bool,
    solid: bool,
    exposure: f32,
}

#[derive(Debug, Clone)]
enum Message {
    Image,
    Controls,
    Preset(Preset),
    Edit(String),
    Mono(bool),
    Tint(bool),
    Solid(bool),
    Exposure(f32),
}

impl State {
    fn new() -> Self {
        let characters = Ramp::CLASSIC.as_str().to_owned();
        Self {
            horizon: art::horizon(),
            logo: art::logo(),
            gradient: art::gradient(),
            show_logo: false,
            expanded: true,
            preset: Some(PRESETS[0].clone()),
            draft: characters.clone(),
            characters,
            error: None,
            mono: false,
            tinted: false,
            solid: false,
            exposure: 0.0,
        }
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Image => self.show_logo = !self.show_logo,
            Message::Controls => self.expanded = !self.expanded,
            Message::Preset(preset) => {
                self.characters = preset.1.as_str().to_owned();
                self.draft.clone_from(&self.characters);
                self.preset = Some(preset);
                self.error = None;
            }
            Message::Edit(text) => {
                self.draft = text;
                self.error = Ramp::from(&self.draft).prepare().err();
                if self.error.is_none() {
                    self.characters.clone_from(&self.draft);
                    self.preset = None;
                }
            }
            Message::Mono(value) => self.mono = value,
            Message::Tint(value) => self.tinted = value,
            Message::Solid(value) => self.solid = value,
            Message::Exposure(value) => self.exposure = value,
        }
    }

    fn view(&self) -> impl Widget<Message> + '_ {
        let image = if self.show_logo {
            glyphs(&self.logo)
        } else {
            glyphs(&self.horizon)
                .content_fit(ContentFit::Cover)
                .anchor(Alignment::End)
        };
        let palette = if self.tinted {
            Palette::Gradient([color!(0x79b8ff), color!(0xffab70), color!(0xece4d8)])
        } else {
            Palette::Source
        };
        let image = if self.mono { image.font(MONO) } else { image };
        let image = image
            .ramp(&self.characters)
            .palette(palette)
            .filter(Filter {
                exposure: self.exposure,
                ..Filter::default()
            })
            .solid(self.solid);

        stack![image, container(self.controls()).padding(20)]
    }

    fn controls(&self) -> impl Widget<Message> + '_ {
        let toggle = button(
            text(if self.expanded {
                "Hide controls"
            } else {
                "Show controls"
            })
            .size(12),
        )
        .style(button::subtle)
        .padding([5, 8])
        .on_press(Message::Controls);
        let switch = button(
            text(if self.show_logo {
                "Show horizon"
            } else {
                "Show logo"
            })
            .size(12),
        )
        .style(button::secondary)
        .padding([5, 8])
        .on_press(Message::Image);
        let panel = self.expanded.then(|| {
            let strip = glyphs(&self.gradient)
                .ramp(&self.characters)
                .content_fit(ContentFit::Fill)
                .width(240)
                .height(10);
            let strip = if self.mono { strip.font(MONO) } else { strip };
            let error = self
                .error
                .map(|error| text(error.to_string()).color(color!(0xffab70)).size(12));
            column![
                row![
                    pick_list(self.preset.clone(), PRESETS, |(name, _)| name.to_string())
                        .placeholder("Custom")
                        .on_select(Message::Preset)
                        .text_size(13)
                        .padding([5, 8])
                        .width(100),
                    text_input("Characters", self.draft.as_str())
                        .font(MONO.into())
                        .size(13)
                        .padding([5, 8])
                        .on_input(Message::Edit),
                ]
                .spacing(8)
                .align_y(Center),
                error,
                strip,
                checkbox(self.mono)
                    .label(MONO)
                    .text_size(12)
                    .size(14)
                    .on_toggle(Message::Mono),
                row![
                    text("Exposure").size(12),
                    slider(-1.5..=1.5, self.exposure, Message::Exposure).step(0.05),
                    text(format!("{:+.2}", self.exposure)).size(12).width(38),
                ]
                .align_y(Center)
                .spacing(10),
                row![
                    checkbox(self.tinted)
                        .label("Palette")
                        .text_size(12)
                        .size(14)
                        .on_toggle(Message::Tint),
                    checkbox(self.solid)
                        .label("Solid cells")
                        .text_size(12)
                        .size(14)
                        .on_toggle(Message::Solid),
                ]
                .align_y(Center)
                .spacing(24),
            ]
            .spacing(12)
        });
        let header = row![switch, space::horizontal(), toggle]
            .align_y(Center)
            .width(Fill);
        container(column![header, panel].spacing(12).width(240))
            .padding(14)
            .style(|_| {
                container::background(color!(0x0e1724, 0.97))
                    .border(border::rounded(12).color(color!(0x263346)).width(1))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_edit_preserves_last_valid_selection() {
        let mut state = State::new();
        state.update(Message::Edit("  +*".to_owned()));
        state.update(Message::Edit("☀".to_owned()));
        assert_eq!(state.characters, "  +*");
        assert_eq!(state.error, Some(ramp::Error::Unsupported('☀')));
        state.update(Message::Preset(PRESETS[3].clone()));
        assert_eq!(state.characters, Ramp::BLOCKS.as_str());
        assert_eq!(state.draft, state.characters);
        assert!(state.error.is_none());
    }
}
