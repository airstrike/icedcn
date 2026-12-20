## API Reference

### `input_group(control)`

```api
/// Creates one bordered field from an `input(..)` or a `textarea(..)` and its
/// addons. The border, background and focus ring of the input are drawn on the
/// group and removed from the control. The ring is drawn while the control has
/// focus.
input_group(control: impl Into<input_group::Control>) -> InputGroup

/// Adds an addon. Addons with the same alignment remain in order.
.addon(addon: input_group::Addon<impl Into<View>>)

/// Disables the control and dims the group.
.disabled(disabled: bool)

/// Sets the style of the group surface. `theme::text_input::Invalid` draws the
/// invalid surface. The default is `theme::text_input::Default`.
.style(style: impl Into<theme::text_input::StyleFn>)
```

### `input_group::addon(content)`

```api
/// Creates an addon in muted, medium-weight 14px text with 16px icons.
input_group::addon(content: impl Into<View>) -> input_group::Addon

/// Sets the position: `Align::InlineStart` before the control,
/// `Align::InlineEnd` after it, `Align::BlockStart` above it or
/// `Align::BlockEnd` below it. The default is `Align::InlineStart`.
.align(align: input_group::Align)

/// Draws a full-width divider between a block addon and the control, as for an
/// editor toolbar.
.divider()
```

### Addon content

```api
/// Returns muted 14px text for an addon.
input_group::text(content: impl IntoFragment) -> Text

/// Returns a ghost button of size `Xs` for an addon. `.square()` makes it a
/// square icon button.
input_group::button(content: impl Into<View>) -> Button
```

### Controls

Use `input_group(input(placeholder))` for one line of text and `input_group(textarea(placeholder))` for several. Both accept an uncontrolled default or a value owned by the app with an input message. `.text_size(..)` on the control sets its text size. A textarea grows as text is entered and accepts `.min_height(..)`.
