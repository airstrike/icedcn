```rust
use std::time::Duration;

use iced::widget::{mouse_area, sensor};
use icedcn::Element;
use icedcn::widget::glyphs::Source;
use icedcn::widget::glyphs::source::{Error, Frames, Repeat};
use icedcn::widget::{Widget, glyphs};

fn cycle(size: [u32; 2], rgba: Vec<Vec<u8>>) -> Result<Source, Error> {
    let mut frames = Frames::new(size, rgba.len())?;
    for pixels in rgba {
        frames.push(pixels, Duration::from_millis(100))?;
    }
    frames.finish(Repeat::Infinite)
}

#[derive(Clone, Debug)]
enum Message {
    Visible(bool),
    Toggle,
}

#[derive(Default)]
struct Playback {
    visible: bool,
    paused: bool,
}

impl Playback {
    fn update(&mut self, message: Message) {
        match message {
            Message::Visible(visible) => self.visible = visible,
            Message::Toggle => self.paused = !self.paused,
        }
    }

    fn view<'a>(&self, cycle: &'a Source) -> Element<'a, Message> {
        let moon = glyphs(cycle)
            .height(360)
            .braille(true)
            .playback(self.visible && !self.paused);

        sensor(mouse_area(moon).on_release(Message::Toggle))
            .on_show(|_| Message::Visible(true))
            .on_hide(Message::Visible(false))
            .boxed()
    }
}
```
