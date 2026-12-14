## Your first window

The CLI creates a starter application for you. If you followed the manual setup, put this in `src/main.rs`:

```rust
use iced::Element;
use icedcn::Theme;
use icedcn::widget::{button, column, text};

#[derive(Default)]
struct Counter {
    value: i64,
}

#[derive(Debug, Clone)]
enum Message {
    Increment,
    Decrement,
}

impl Counter {
    fn update(&mut self, message: Message) {
        match message {
            Message::Increment => self.value += 1,
            Message::Decrement => self.value -= 1,
        }
    }

    fn view(&self) -> Element<'_, Message, Theme> {
        column![
            button("Increment").on_press(Message::Increment),
            text(self.value.to_string()).size(50),
            button("Decrement").on_press(Message::Decrement),
        ]
        .spacing(12)
        .padding(24)
        .into()
    }
}

fn main() -> iced::Result {
    iced::application(Counter::default, Counter::update, Counter::view)
        .title("My icedcn application")
        .fonts([include_bytes!("../fonts/Geist.ttf")])
        .font("Geist".into())
        .run()
}
```

Check the application, then open the window:

```sh
cargo check
cargo run
```

Commit the generated `Cargo.lock` with your application. This example follows the system appearance and embeds Geist from `fonts/Geist.ttf`. Download it from the [Geist releases](https://github.com/vercel/geist-font/releases), or use any TTF and pass its family name to `.font`. A web build has no system fonts, so its text needs an embedded font. `icedcn new` includes Geist. See [Typography](icedcn://component/typography) for text helpers and [Icons](icedcn://guide/installation#icons) for the generated icon module used by other examples.
