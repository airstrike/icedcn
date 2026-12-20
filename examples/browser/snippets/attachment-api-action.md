### Action

```api
/// Creates a square ghost button of size `Size::Xs` for a card action.
attachment::action(icon: impl Into<View>) -> Button
```

Set `.on_press(message)` to publish a message when the button is pressed. The other button builders also apply.
