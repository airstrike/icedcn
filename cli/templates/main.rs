mod theme;

use iced::theme::Mode;
use iced::{Element, Subscription, Task, system};
use icedcn::Theme;
use icedcn::widget::{button, center, column, text};

struct Counter {
    value: i64,
    theme: Theme,
}

#[derive(Debug, Clone)]
enum Message {
    Increment,
    Decrement,
    Mode(Mode),
}

impl Counter {
    fn new() -> (Self, Task<Message>) {
        (
            Self {
                value: 0,
                theme: theme::create(Mode::None),
            },
            system::theme().map(Message::Mode),
        )
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Increment => self.value += 1,
            Message::Decrement => self.value -= 1,
            Message::Mode(mode) => self.theme = theme::create(mode),
        }
    }

    fn view(&self) -> Element<'_, Message, Theme> {
        center(
            column![
                button("Increment").on_press(Message::Increment),
                text::h1(self.value.to_string()),
                button("Decrement").on_press(Message::Decrement),
            ]
            .spacing(16)
            .align_x(iced::Center),
        )
        .into()
    }

    fn theme(&self) -> Theme {
        self.theme.clone()
    }

    fn subscription(&self) -> Subscription<Message> {
        system::theme_changes().map(Message::Mode)
    }
}

fn main() -> iced::Result {
    iced::application(Counter::new, Counter::update, Counter::view)
        .title("__NAME__")
        .theme(Counter::theme)
        .subscription(Counter::subscription)
        .window_size([640.0, 480.0])
        .fonts([include_bytes!("../fonts/Geist.ttf")])
        .font("Geist".into())
        .run()
}
