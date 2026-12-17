//! Runnable applications assembled from icedcn components.
pub mod glyphs;
pub mod playground;
pub mod receipts;
mod window;

use iced::keyboard::Modifiers;
use iced::widget::operation;
use iced::{Element, Fill, Task, Widget};
use icedcn::widget::{button, column, container, row, scrollable, text};
use icedcn::{Theme, card};

use crate::Message;

#[derive(Default)]
pub struct State {
    glyphs: Option<glyphs::State>,
    receipts: receipts::State,
    playground: playground::State,
    open: Option<Open>,
    platform: window::Platform,
}

/// The example on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Open {
    Receipts,
    Playground,
    Glyphs,
}

#[derive(Debug, Clone)]
pub enum Event {
    Gallery,
    OpenReceipts,
    Receipts(receipts::Message),
    OpenPlayground,
    Playground(playground::Message),
    OpenGlyphs,
    Glyphs(glyphs::Message),
}

impl State {
    pub(crate) fn is_open(&self) -> bool {
        self.open.is_some()
    }

    pub(crate) fn open(&self) -> Option<Open> {
        self.open
    }

    pub fn update(&mut self, event: Event) -> Task<Message> {
        match event {
            Event::Gallery => self.open = None,
            Event::OpenGlyphs => {
                self.glyphs.get_or_insert_default().hovering = false;
                self.open = Some(Open::Glyphs);
            }
            Event::Glyphs(message) => {
                if let Some(glyphs) = &mut self.glyphs {
                    return glyphs
                        .update(message)
                        .map(|m| Message::Example(Event::Glyphs(m)));
                }
            }
            Event::OpenReceipts => self.open = Some(Open::Receipts),
            Event::Receipts(message) => {
                return self
                    .receipts
                    .update(message)
                    .map(|m| Message::Example(Event::Receipts(m)));
            }
            Event::OpenPlayground => self.open = Some(Open::Playground),
            Event::Playground(message) => {
                return self
                    .playground
                    .update(message)
                    .map(|m| Message::Example(Event::Playground(m)));
            }
        }
        Task::none()
    }

    pub fn escape(&mut self) -> Task<Message> {
        if self.open == Some(Open::Receipts) {
            self.update(Event::Receipts(receipts::Message::Hotkey(
                receipts::Hotkey::Escape,
            )))
        } else {
            Task::none()
        }
    }

    pub fn focus(&mut self, previous: bool) -> Task<Message> {
        if self.open == Some(Open::Receipts) {
            let modifiers = if previous {
                Modifiers::SHIFT
            } else {
                Modifiers::empty()
            };
            self.update(Event::Receipts(receipts::Message::Hotkey(
                receipts::Hotkey::Tab(modifiers),
            )))
        } else if previous {
            operation::focus_previous()
        } else {
            operation::focus_next()
        }
    }

    pub fn view(&self, width: f32) -> Element<'_, Message, Theme> {
        if let Some(open) = self.open {
            let (title, max_width, example) = match open {
                Open::Glyphs => (
                    "Glyphs".to_owned(),
                    1480.,
                    self.glyphs
                        .as_ref()
                        .expect("opened Glyphs")
                        .view(width)
                        .map(|message| Message::Example(Event::Glyphs(message)))
                        .boxed(),
                ),
                Open::Receipts => (
                    self.receipts.title(),
                    window::WIDTH,
                    self.receipts
                        .view()
                        .map(|message| Message::Example(Event::Receipts(message)))
                        .boxed(),
                ),
                Open::Playground => (
                    self.playground.title(),
                    playground::WIDTH,
                    self.playground
                        .view(width)
                        .map(|message| Message::Example(Event::Playground(message)))
                        .boxed(),
                ),
            };
            return column![
                container(
                    button("← All examples")
                        .anchor()
                        .style(button::Ghost)
                        .on_press(Message::Example(Event::Gallery))
                )
                .padding([8, 20]),
                self.platform.view(width, max_width, title, example),
            ]
            .width(Fill)
            .height(Fill)
            .into();
        }
        let content = column![
            text::h1("Examples"),
            card(column![
                card::header("Glyphs").description("Turn a photo into a grid of characters."),
                card::footer(row![
                    button("Open Glyphs").anchor().on_press(Message::Example(Event::OpenGlyphs)),
                    button("View source").anchor().style(button::Outline)
                        .on_press(Message::OpenUrl("https://github.com/airstrike/icedcn/blob/master/examples/browser/src/examples/glyphs.rs")),
                ].spacing(8).width(Fill)),
            ].width(Fill)).width(Fill),
            card(column![
                card::header("Receipts").description("A sales notebook."),
                card::footer(row![
                    button("Open Receipts").anchor().on_press(Message::Example(Event::OpenReceipts)),
                    button("View source").anchor().style(button::Outline)
                        .on_press(Message::OpenUrl("https://github.com/airstrike/icedcn/tree/HEAD/examples/browser/src/examples")),
                ].spacing(8).width(Fill)),
            ].width(Fill)).width(Fill),
            card(column![
                card::header("Playground").description("A Rust scratchpad."),
                card::footer(row![
                    button("Open Playground").anchor().on_press(Message::Example(Event::OpenPlayground)),
                    button("View source").anchor().style(button::Outline)
                        .on_press(Message::OpenUrl("https://github.com/airstrike/icedcn/tree/HEAD/examples/browser/src/examples")),
                ].spacing(8).width(Fill)),
            ].width(Fill)).width(Fill),
        ].spacing(24).width(Fill).max_width(1100.);
        scrollable::scrollable(
            container(content)
                .padding(if width < 600. { 16 } else { 32 })
                .center_x(Fill),
        )
        .height(Fill)
        .width(Fill)
        .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::widget::Id;
    use iced_test::core::Settings;
    use iced_test::core::widget::Operation;
    use iced_test::core::widget::operation::{Scrollable, TextInput};
    use iced_test::selector::Candidate;
    use iced_test::simulator::Simulator;

    #[test]
    fn gallery_centers_its_capped_content_and_fills_the_card_footer() {
        let state = State::default();
        for width in [375., 1440.] {
            let mut ui = Simulator::with_size(
                Settings::default(),
                iced::Size::new(width, 1200.),
                state.view(width),
            );
            let expected = (width - if width < 600. { 32. } else { 64. }).min(1100.);
            let heading = ui.find("Examples").unwrap().bounds();
            assert!(
                (heading.x - (width - expected) / 2.).abs() < 1.,
                "heading at {heading:?}"
            );
            let open = ui.find("Open Receipts").unwrap().bounds();
            let mut footer = false;
            let _ = ui.find(|candidate: Candidate<'_>| {
                if let Candidate::Container { bounds, .. } = candidate {
                    footer |= bounds.contains(open.center())
                        && bounds.height < 100.
                        && (bounds.width - expected).abs() < 1.;
                }
                None::<()>
            });
            assert!(footer, "the footer surface must span the {expected}px card");
        }
    }

    #[test]
    fn glyphs_opens_from_the_gallery_on_desktop_and_mobile() {
        for width in [390., 1440.] {
            let mut state = State::default();
            let size = iced::Size::new(width, 900.);
            let mut ui = Simulator::with_size(Settings::default(), size, state.view(width));
            ui.click("Open Glyphs").unwrap();
            let Some(Message::Example(event)) = ui.into_messages().next() else {
                panic!("the card should open Glyphs");
            };
            let _ = state.update(event);
            assert_eq!(state.open(), Some(Open::Glyphs));
            let mut ui = Simulator::with_size(Settings::default(), size, state.view(width));
            ui.click("Choose image").unwrap();
            assert!(matches!(
                ui.into_messages().next(),
                Some(Message::Example(Event::Glyphs(glyphs::Message::Choose)))
            ));
        }
    }

    #[test]
    fn playground_card_opens_and_prints_the_starter_program() {
        let mut state = State::default();
        let mut ui = Simulator::with_size(
            Settings::default(),
            iced::Size::new(1440., 1200.),
            state.view(1440.),
        );
        ui.click("Open Playground").unwrap();
        let Some(Message::Example(event)) = ui.into_messages().next() else {
            panic!("the playground card must publish its open event");
        };
        assert!(matches!(event, Event::OpenPlayground));
        let _ = state.update(event);
        assert_eq!(state.open(), Some(Open::Playground));
        let printed = state
            .playground
            .printed()
            .expect("the starter program must run")
            .to_owned();
        let first = printed.lines().next().unwrap();
        assert_eq!(first, "planet   moons  day (h)  per wk");
        assert_eq!(
            printed.lines().nth(2),
            Some("Earth        1     24.0    7.00")
        );
        for (width, side_by_side) in [(2400., true), (1440., true), (390., false)] {
            let mut ui = Simulator::with_size(
                Settings::default(),
                iced::Size::new(width, 1200.),
                state.view(width),
            );
            let mut editors = Editors::default();
            ui.operate(&mut editors);
            let panes = editors.1.clone();
            let [(editor, source)] = editors.0.as_slice() else {
                panic!("the playground has one editor");
            };
            assert!(source.starts_with("use std::fmt;"));
            ui.find("main.rs").unwrap();
            let output = ui.find("Output").unwrap().bounds();
            ui.find(printed.as_str()).unwrap();
            if side_by_side {
                // The editor and the output are equal code blocks that reach
                // the bottom of the window together.
                let [.., code, printed] = panes.as_slice() else {
                    panic!("the panes scroll: {panes:?}");
                };
                assert!(output.x > code.x + code.width, "{output:?} beside {code:?}");
                assert!(output.y < code.y + code.height);
                assert_eq!(code.size(), printed.size(), "equal halves");
                assert_eq!(code.y, printed.y);
                if width >= playground::WIDTH + 64. {
                    // 120 columns of 14px mono, plus line numbers and padding.
                    assert!(code.width >= 120. * 8.4 + 60., "{code:?} fits 120 columns");
                }
                let frame = ui.find(Id::from("example-window")).unwrap().bounds();
                for pane in [code, printed] {
                    let gap = frame.y + frame.height - (pane.y + pane.height);
                    assert!((0. ..48.).contains(&gap), "{pane:?} reaches {frame:?}");
                }
            } else {
                assert!(
                    output.y > editor.y + editor.height,
                    "{output:?} below {editor:?}"
                );
            }
        }
    }

    #[derive(Default)]
    struct Editors(Vec<(iced::Rectangle, String)>, Vec<iced::Rectangle>);
    impl Operation for Editors {
        fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
            visit(self);
        }
        fn text_input(
            &mut self,
            _: Option<&iced::widget::Id>,
            bounds: iced::Rectangle,
            input: &mut dyn TextInput,
        ) {
            self.0.push((bounds, input.text().into_owned()));
        }
        fn scrollable(
            &mut self,
            _: Option<&iced::widget::Id>,
            bounds: iced::Rectangle,
            _: iced::Size,
            _: iced::Vector,
            _: &mut dyn Scrollable,
        ) {
            self.1.push(bounds);
        }
    }

    #[test]
    fn framed_receipts_updates_title_and_keeps_gallery_navigation_outside() {
        use iced::widget::Id;

        let mut state = State {
            open: Some(Open::Receipts),
            platform: window::Platform::Mac,
            ..State::default()
        };
        let mut ui = Simulator::with_size(
            Settings::default(),
            iced::Size::new(1440., 900.),
            state.view(1440.),
        );
        let frame = ui.find(Id::from("example-window")).unwrap().bounds();
        let back = ui.find("← All examples").unwrap().bounds();
        assert!(back.y + back.height <= frame.y);
        ui.find("iced Receipts").unwrap();
        ui.click("Create your first sale →").unwrap();
        let Message::Example(event) = ui.into_messages().next().unwrap() else {
            panic!("the receipt action must retain its message mapping");
        };
        let _ = state.update(event);
        let mut ui = Simulator::with_size(
            Settings::default(),
            iced::Size::new(1440., 900.),
            state.view(1440.),
        );
        ui.find(state.receipts.title()).unwrap();
        ui.find("Save").unwrap();
        ui.find(Id::from("receipts-sale-name")).unwrap();
        ui.click("← All examples").unwrap();
        assert!(matches!(
            ui.into_messages().next(),
            Some(Message::Example(Event::Gallery))
        ));
    }
}
