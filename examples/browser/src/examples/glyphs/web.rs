//! Listen for file drops only while the Glyphs example is open.
use iced::Subscription;
use iced::futures::channel::mpsc;
use iced::futures::{StreamExt, stream};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{DragEvent, Window};

use super::Message;

const EVENTS: [&str; 3] = ["dragover", "dragleave", "drop"];

struct Listener {
    window: Window,
    callback: Closure<dyn FnMut(DragEvent)>,
}

impl Drop for Listener {
    fn drop(&mut self) {
        for event in EVENTS {
            let _ = self
                .window
                .remove_event_listener_with_callback(event, self.callback.as_ref().unchecked_ref());
        }
    }
}

pub(super) fn drops() -> Subscription<Message> {
    Subscription::run(|| {
        let (sender, receiver) = mpsc::unbounded();
        let listener = web_sys::window().and_then(|window| {
            let mut hovering = false;
            let callback = Closure::new(move |event: DragEvent| {
                let Some(data) = event.data_transfer() else {
                    return;
                };
                if !data.types().includes(&"Files".into(), 0) {
                    return;
                }
                event.prevent_default();
                let message = match event.type_().as_str() {
                    "dragover" => {
                        data.set_drop_effect("copy");
                        if hovering {
                            return;
                        }
                        hovering = true;
                        Message::Hover(true)
                    }
                    "dragleave" if event.related_target().is_none() => {
                        hovering = false;
                        Message::Hover(false)
                    }
                    "drop" => {
                        hovering = false;
                        data.files()
                            .and_then(|files| files.item(0))
                            .map_or(Message::Hover(false), Message::Drop)
                    }
                    _ => return,
                };
                let _ = sender.unbounded_send(message);
            });
            let listener = Listener { window, callback };
            for event in EVENTS {
                listener
                    .window
                    .add_event_listener_with_callback(
                        event,
                        listener.callback.as_ref().unchecked_ref(),
                    )
                    .ok()?;
            }
            Some(listener)
        });
        stream::unfold(
            (listener, receiver),
            |(listener, mut receiver)| async move {
                receiver
                    .next()
                    .await
                    .map(|message| (message, (listener, receiver)))
            },
        )
    })
}
