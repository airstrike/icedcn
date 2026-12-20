### Bubble

```api
/// Creates a bubble with the primary style. Passive content can be selected.
bubble(content: impl Into<View>) -> Bubble

/// Sets the style: `bubble::Secondary`, `bubble::Muted`, `bubble::Tinted`,
/// `bubble::Outline`, `bubble::Ghost`, `bubble::Destructive` or
/// `bubble::Variant::Primary`. The default is `bubble::Variant::Primary`.
.style(style: bubble::Variant)

/// Sets the alignment in the conversation row. Without it the alignment is
/// inherited. The default is `Left`.
.align(align: Horizontal)

/// Makes the whole surface focusable and pressable even when no message is
/// set. The default is `false`.
.interactive(interactive: bool)

/// Makes the surface interactive and sets the message published when it is
/// pressed.
.on_press(message: Message)

/// Disables input on the bubble and its descendants. The bubble is also
/// disabled when an ancestor is disabled. The default is `false`.
.disabled(disabled: bool)

/// Adjusts the resolved paint. The geometry and focus ring of the variant are
/// kept.
.map_style(
    paint: impl Fn(&Theme, bubble::Status, bubble::Style) -> bubble::Style,
)
```

A bubble requires `Message: Clone`. `bubble::Status` is `Active`, `Hovered`, `Pressed`, `Focused { is_hovered }` or `Disabled`. Passive content has no hover animation. The button hover transition applies to interactive surfaces, and their geometry does not change when pressed.
