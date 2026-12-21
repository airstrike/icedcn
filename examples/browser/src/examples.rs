//! Runnable applications assembled from icedcn components.
pub(crate) mod gallery;
pub mod glyphs;
pub mod playground;
pub mod receipts;
mod window;

use iced::Task;
use iced::keyboard::Modifiers;
use iced::widget::operation;
use icedcn::widget::{Widget, button, column, container};
use icedcn::{Element, Fill, Theme};

use crate::Message;

#[derive(Default)]
pub struct State {
    glyphs: glyphs::State,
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
                self.glyphs.hovering = false;
                self.open = Some(Open::Glyphs);
            }
            Event::Glyphs(message) => {
                return self
                    .glyphs
                    .update(message)
                    .map(|m| Message::Example(Event::Glyphs(m)));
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

    pub fn view<'a>(
        &'a self,
        width: f32,
        header: Element<'a, Message, Theme>,
    ) -> Element<'a, Message, Theme> {
        if let Some(open) = self.open {
            let (title, max_width, example) = match open {
                Open::Glyphs => (
                    "Glyphs".to_owned(),
                    1480.,
                    self.glyphs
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
                header,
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
        gallery::view(&self.glyphs.sample, width, self.platform, header)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::widget::Space;
    use iced_test::core::Settings;
    use iced_test::core::widget::Operation;
    use iced_test::core::widget::operation::{Scrollable, TextInput};
    use iced_test::simulator;
    use iced_test::simulator::Simulator;
    use icedcn::widget::Id;
    use icedcn::{Rectangle, Vector};

    /// The gallery alone, without the app's header.
    fn no_header<'a>() -> Element<'a, Message, Theme> {
        Space::new().boxed()
    }

    #[test]
    fn gallery_centers_the_previews_and_stacks_them_on_narrow_screens() {
        let state = State::default();
        for width in [320., 390., 760., 1024., 1440.] {
            let mut ui = Simulator::with_size(
                Settings::default(),
                iced::Size::new(width, 1500.),
                state.view(width, no_header()),
            );
            let heading = ui.find("Examples").unwrap().bounds();
            let first = ui.find("Glyphs").unwrap().bounds();
            let second = ui.find("Receipts").unwrap().bounds();
            let third = ui.find("Playground").unwrap().bounds();
            let margin = ((width - 1100.) / 2.).max(if width < 680. { 16. } else { 32. });
            assert!((heading.x - margin).abs() < 1.);
            assert!((first.x - heading.x).abs() <= 2.);
            assert!(third.x + third.width <= width - margin);
            if width < 680. {
                assert!(first.y < second.y && second.y < third.y);
                assert_eq!(first.x, third.x);
            } else {
                assert!(second.x < third.x);
                assert_eq!(second.y, third.y);
                assert_eq!(first.y == second.y, width >= 1000.);
            }
        }
    }

    #[test]
    fn clicking_preview_content_opens_the_example() {
        for (label, expected) in [
            ("Glyphs", Open::Glyphs),
            ("Receipts", Open::Receipts),
            ("Playground", Open::Playground),
        ] {
            let mut state = State::default();
            let mut ui = Simulator::with_size(
                Settings::default(),
                iced::Size::new(1200., 800.),
                state.view(1200., no_header()),
            );
            let title = ui.find(label).unwrap().bounds();
            ui.point_at([title.x + 145., title.y - 130.]);
            ui.simulate(simulator::click());
            let Some(Message::Example(event)) = ui.into_messages().next() else {
                panic!("clicking the preview should open {label}");
            };
            let _ = state.update(event);
            assert_eq!(state.open(), Some(expected));
        }
    }

    #[test]
    fn topics_are_part_of_the_example_link() {
        let state = State::default();
        let mut ui = Simulator::with_size(
            Settings::default(),
            iced::Size::new(1200., 800.),
            state.view(1200., no_header()),
        );
        ui.click("Shaders").unwrap();
        ui.click("Navigation").unwrap();
        ui.click("Code editor").unwrap();
        let events = ui.into_messages().collect::<Vec<_>>();
        assert!(matches!(
            events.as_slice(),
            [
                Message::Example(Event::OpenGlyphs),
                Message::Example(Event::OpenReceipts),
                Message::Example(Event::OpenPlayground),
            ]
        ));
    }

    #[test]
    fn the_source_link_does_not_open_the_example() {
        let state = State::default();
        let mut ui = Simulator::with_size(
            Settings::default(),
            iced::Size::new(1200., 800.),
            state.view(1200., no_header()),
        );
        ui.click("View source").unwrap();
        let mut messages = ui.into_messages();
        assert!(
            matches!(messages.next(), Some(Message::OpenUrl(url)) if url.ends_with("/examples/glyphs.rs"))
        );
        assert!(messages.next().is_none());
    }

    #[test]
    fn keyboard_navigation_pairs_each_example_with_its_source() {
        use iced::keyboard::key::Named;
        use iced_test::core::widget::operation::{Outcome, focusable};

        let state = State::default();
        let mut ui = Simulator::with_size(
            Settings::default(),
            iced::Size::new(1200., 800.),
            state.view(1200., no_header()),
        );
        for _ in 0..6 {
            let mut next = focusable::focus_next::<()>();
            ui.operate(&mut next);
            if let Outcome::Chain(mut select) = next.finish() {
                ui.operate(select.as_mut());
            }
            ui.tap_key(Named::Enter);
        }
        let messages = ui.into_messages().collect::<Vec<_>>();
        assert!(matches!(
            messages.as_slice(),
            [
                Message::Example(Event::OpenGlyphs), Message::OpenUrl(glyphs),
                Message::Example(Event::OpenReceipts), Message::OpenUrl(receipts),
                Message::Example(Event::OpenPlayground), Message::OpenUrl(playground),
            ] if glyphs.ends_with("/glyphs.rs") && receipts.ends_with("/receipts.rs")
                && playground.ends_with("/playground.rs")
        ));
    }

    #[test]
    fn glyphs_opens_from_the_gallery_on_desktop_and_mobile() {
        for width in [390., 1440.] {
            let mut state = State::default();
            let size = iced::Size::new(width, 900.);
            let mut ui =
                Simulator::with_size(Settings::default(), size, state.view(width, no_header()));
            ui.click("Glyphs").unwrap();
            let Some(Message::Example(event)) = ui.into_messages().next() else {
                panic!("the card should open Glyphs");
            };
            let _ = state.update(event);
            assert_eq!(state.open(), Some(Open::Glyphs));
            let mut ui =
                Simulator::with_size(Settings::default(), size, state.view(width, no_header()));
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
            state.view(1440., no_header()),
        );
        ui.click("Playground").unwrap();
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
                state.view(width, no_header()),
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
    struct Editors(Vec<(Rectangle, String)>, Vec<Rectangle>);
    impl Operation for Editors {
        fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
            visit(self);
        }
        fn text_input(&mut self, _: Option<&Id>, bounds: Rectangle, input: &mut dyn TextInput) {
            self.0.push((bounds, input.text().into_owned()));
        }
        fn scrollable(
            &mut self,
            _: Option<&Id>,
            bounds: Rectangle,
            _: iced::Size,
            _: Vector,
            _: &mut dyn Scrollable,
        ) {
            self.1.push(bounds);
        }
    }

    #[test]
    fn framed_receipts_updates_title_and_keeps_gallery_navigation_outside() {
        use icedcn::widget::Id;

        let mut state = State {
            open: Some(Open::Receipts),
            platform: window::Platform::Mac,
            ..State::default()
        };
        let mut ui = Simulator::with_size(
            Settings::default(),
            iced::Size::new(1440., 900.),
            state.view(1440., no_header()),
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
            state.view(1440., no_header()),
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
