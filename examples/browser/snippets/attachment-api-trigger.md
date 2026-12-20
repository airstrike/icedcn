### Trigger

```api
/// Sets a target that covers the whole card. The function receives the card
/// and returns it wrapped, usually in `attachment::trigger`. The default is no
/// target.
.trigger(wrap: impl FnOnce(View) -> impl Into<View>)

/// Wraps the card in a transparent target that can receive keyboard focus.
attachment::trigger(content: impl Into<View>) -> attachment::Trigger

/// Sets the message published when the target is pressed.
.on_press(message: Message)

/// Disables the target. The target is also disabled when an ancestor is
/// disabled. The default is `false`.
.disabled(disabled: bool)
```

To open a dialog, place `attachment::trigger(target)` inside `d.trigger(..)`. The padding and the border are part of the target. Action buttons have separate focus and hit areas.

```rust
use icedcn::View;
use icedcn::widget::attachment;

#[derive(Clone)]
enum Message {
    Open,
}

fn view() -> View<'static, Message> {
    attachment("report.pdf")
        .trigger(|target| attachment::trigger(target).on_press(Message::Open))
        .into()
}
```
