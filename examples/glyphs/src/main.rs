mod art;
mod media;

use std::collections::HashMap;

use iced::theme::palette;
use iced::widget::{
    button, checkbox, column, container, pick_list, row, slider, space, stack, text, text_input,
};
use iced::{Backend, Theme, Widget};
use icedcn::widget::glyphs;
use icedcn::widget::glyphs::{Filter, Palette, Ramp, Source, ramp};
use icedcn::{Alignment, Center, ContentFit, Fill, FillPortion, border, color};

static GEIST_MONO: &[u8] = include_bytes!("../../browser/fonts/GeistMono-Regular.ttf");
// JuliaMono 0.056, subset to U+2800–U+28FF for the ramp editor.
static BRAILLE: &[u8] = include_bytes!("../assets/BraillePatterns.ttf");
const MONO: &str = "Geist Mono";

fn main() -> iced::Result {
    #[cfg(target_arch = "wasm32")]
    std::panic::set_hook(Box::new(|panic| {
        use web_sys::console;

        console::error_1(&panic.to_string().into());
    }));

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
        .fonts([GEIST_MONO, BRAILLE]);
    #[cfg(debug_assertions)]
    let application = application.title(|_: &State| {
        let counts = glyphs::counts();
        format!(
            "Glyphs · {} decodes · {} bakes · {} rasterizations · {} atlas uploads · {} source uploads · {} redraws",
            media::decodes(), counts.bakes, counts.rasterizations, counts.atlas_uploads,
            counts.source_uploads, counts.redraws,
        )
    });
    #[cfg(target_arch = "wasm32")]
    let application = application
        .fonts([include_bytes!("../../browser/fonts/Geist.ttf")])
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

#[derive(Debug, Clone, PartialEq, Eq)]
enum Preset {
    Ramp(&'static str, Ramp<'static>),
    Braille,
}

const PRESETS: [Preset; 6] = [
    Preset::Ramp("Classic", Ramp::CLASSIC),
    Preset::Ramp("Minimal", Ramp::MINIMAL),
    Preset::Ramp("Stars", Ramp::STARS),
    Preset::Ramp("Blocks", Ramp::BLOCKS),
    Preset::Ramp("Binary", Ramp::BINARY),
    Preset::Braille,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Image {
    Horizon,
    Logo,
    Moon,
}

struct State {
    images: HashMap<Image, Source>,
    image: Image,
    load_error: Option<media::Error>,
    gradient: Source,
    playback: bool,
    expanded: bool,
    preset: Option<Preset>,
    characters: String,
    draft: String,
    error: Option<ramp::Error>,
    mono: bool,
    tinted: bool,
    solid: bool,
    exposure: f32,
    lens: bool,
    drift: bool,
    reduced: bool,
    foreground: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Image(Image),
    Playback(bool),
    Controls,
    Preset(Preset),
    Edit(String),
    Mono(bool),
    Tint(bool),
    Solid(bool),
    Exposure(f32),
    Lens(bool),
    Drift(bool),
    Reduced(bool),
    Foreground(bool),
}

impl State {
    fn new() -> Self {
        let characters = Ramp::CLASSIC.as_str().to_owned();
        Self {
            images: HashMap::from([(Image::Horizon, art::horizon())]),
            image: Image::Horizon,
            load_error: None,
            gradient: art::gradient(),
            playback: false,
            expanded: true,
            preset: Some(PRESETS[0].clone()),
            draft: characters.clone(),
            characters,
            error: None,
            mono: false,
            tinted: false,
            solid: false,
            exposure: 0.0,
            lens: true,
            drift: false,
            reduced: false,
            foreground: false,
        }
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Image(image) => {
                use std::collections::hash_map::Entry;

                if let Entry::Vacant(slot) = self.images.entry(image) {
                    let result = match image {
                        Image::Horizon => Ok(art::horizon()),
                        Image::Logo => art::logo(),
                        Image::Moon => media::moon(),
                    };
                    match result {
                        Ok(source) => {
                            slot.insert(source);
                        }
                        Err(error) => {
                            self.load_error = Some(error);
                            return;
                        }
                    }
                }
                self.load_error = None;
                self.image = image;
            }
            Message::Playback(value) => self.playback = value,
            Message::Controls => self.expanded = !self.expanded,
            Message::Preset(preset) => {
                match &preset {
                    Preset::Ramp(_, ramp) => {
                        self.characters = ramp.as_str().to_owned();
                        self.draft.clone_from(&self.characters);
                    }
                    Preset::Braille => self.draft.clear(),
                }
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
            Message::Lens(value) => self.lens = value,
            Message::Drift(value) => self.drift = value,
            Message::Reduced(value) => self.reduced = value,
            Message::Foreground(value) => self.foreground = value,
        }
    }

    fn view(&self) -> impl Widget<Message> + '_ {
        let image = glyphs(&self.images[&self.image]);
        let image = match self.image {
            Image::Horizon => image.content_fit(ContentFit::Cover).anchor(Alignment::End),
            Image::Logo | Image::Moon => image,
        };
        let palette = if self.tinted {
            let mut colors = [color!(0x79b8ff), color!(0xffab70), color!(0xece4d8)];
            if self.solid {
                // Match opacity to brightness when there's no glyph mask.
                colors[0].a = 0.0;
                colors[1].a = 0.5;
            }
            Palette::Gradient(colors)
        } else {
            Palette::Source
        };
        let image = if self.mono { image.font(MONO) } else { image };
        let image = image
            .ramp(&self.characters)
            .braille(self.preset == Some(Preset::Braille))
            .palette(palette)
            .filter(Filter {
                exposure: self.exposure,
                contrast: if self.image == Image::Horizon {
                    0.72
                } else {
                    1.0
                },
                ..Filter::default()
            })
            .solid(self.solid)
            .lens(self.lens)
            .drift(self.drift)
            .playback(self.playback)
            .reduced_motion(self.reduced);

        let foreground = (self.expanded && self.foreground).then(|| {
            column![
                space::vertical().height(FillPortion(3)),
                row![
                    space::horizontal(),
                    button(text("Reset").size(13))
                        .padding([8, 12])
                        .on_press(Message::Exposure(0.0)),
                    container(self.exposure())
                        .padding([8, 12])
                        .width(248)
                        .style(
                            |_| container::background(color!(0x0e1724)).border(border::rounded(8))
                        ),
                ]
                .padding([0, 20])
                .spacing(8)
                .align_y(Center),
                space::vertical(),
            ]
        });
        stack![
            image,
            container(self.controls())
                .width(Fill)
                .height(Fill)
                .padding(20),
            foreground,
        ]
    }

    fn exposure(&self) -> impl Widget<Message> + '_ {
        row![
            text("Exposure").size(12),
            slider(-1.5..=1.5, self.exposure, Message::Exposure).step(0.05),
            text(format!("{:+.2}", self.exposure)).size(12).width(38),
        ]
        .align_y(Center)
        .spacing(10)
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
        let switch = pick_list(
            Some(self.image),
            [Image::Horizon, Image::Logo, Image::Moon],
            |image| format!("{image:?}"),
        )
        .text_size(13)
        .padding([5, 8])
        .width(100)
        .on_select(Message::Image);
        let load_error = self
            .load_error
            .as_ref()
            .map(|error| text(error.to_string()).color(color!(0xffab70)).size(12));
        let panel = self.expanded.then(|| {
            let option = |checked, label: &'static str, message: fn(bool) -> Message| {
                checkbox(checked)
                    .label(label)
                    .text_size(12)
                    .size(14)
                    .on_toggle(message)
            };
            let strip = glyphs(&self.gradient)
                .ramp(&self.characters)
                .braille(self.preset == Some(Preset::Braille))
                .content_fit(ContentFit::Fill)
                .width(240)
                .height(10);
            let strip = if self.mono { strip.font(MONO) } else { strip };
            let error = self
                .error
                .map(|error| text(error.to_string()).color(color!(0xffab70)).size(12));
            column![
                row![
                    pick_list(self.preset.clone(), PRESETS, |preset| match preset {
                        Preset::Ramp(name, _) => name.to_string(),
                        Preset::Braille => "Braille".to_owned(),
                    })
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
                row![
                    option(self.mono, MONO, Message::Mono),
                    (self.image != Image::Horizon).then(|| option(
                        self.playback,
                        "Play",
                        Message::Playback
                    )),
                ]
                .align_y(Center)
                .spacing(24),
                row![
                    option(self.tinted, "Palette", Message::Tint),
                    option(self.solid, "Solid cells", Message::Solid),
                ]
                .align_y(Center)
                .spacing(24),
                row![
                    option(self.lens, "Lens", Message::Lens),
                    option(self.drift, "Drift", Message::Drift),
                    option(self.reduced, "Reduce motion", Message::Reduced),
                ]
                .spacing(12),
                option(
                    self.foreground,
                    "Exposure in foreground",
                    Message::Foreground
                ),
                (!self.foreground).then(|| self.exposure()),
            ]
            .spacing(12)
        });
        let header = row![switch, space::horizontal(), toggle]
            .align_y(Center)
            .width(Fill);
        container(column![header, load_error, panel].spacing(12).width(240))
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
    fn braille_preset_and_literal_patterns_are_distinct() {
        let mut state = State::new();
        state.update(Message::Preset(Preset::Braille));
        assert!(state.draft.is_empty());
        state.update(Message::Edit("☀".to_owned()));
        assert_eq!(state.preset, Some(Preset::Braille));
        state.update(Message::Edit(" ⠁⠟⣿".to_owned()));
        assert!(state.error.is_none());
        assert_eq!(state.preset, None);
        assert_eq!(state.characters, " ⠁⠟⣿");
    }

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
