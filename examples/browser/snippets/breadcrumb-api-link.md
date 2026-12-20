### Link

```api
/// Creates a link that publishes `on_press` when it is pressed.
breadcrumb::link(text: impl Into<View>, on_press: Message) -> breadcrumb::Item
```

The message is published when the pointer is released inside the link or when Enter or Space is pressed while the link has focus. Moving the pointer out before release cancels the press. Links are in the keyboard focus order and have a focus ring. On hover, links change from the muted color to the foreground color. Links are disabled when an ancestor is disabled. Handle navigation in the application's update function.
