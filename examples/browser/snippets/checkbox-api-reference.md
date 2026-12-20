## API Reference

### `checkbox()`

Creates an unchecked, uncontrolled `Checkbox`. The state is kept in the widget tree unless the app controls it.

**`.default_checked(state)`** accepts `impl Into<State>`. Default: `Unchecked`.
Sets the state of an uncontrolled checkbox when it is mounted.

**`.checked(state)`** accepts `impl Into<State>`. Default: uncontrolled.
Sets the state of a controlled checkbox. The displayed state is always `state`.

**`.on_checked_change(f)`** accepts `impl Fn(bool) -> Message`. Default: `None`.
Sets the message published with the new checked state on each toggle in either mode.

**`.disabled(disabled)`** accepts `bool`. Default: `false`.
Disables the checkbox. A disabled ancestor, such as a disabled field, disables it too.

**`.label(label)`** accepts `impl IntoFragment`. Default: `None`.
Sets an inline label next to the box.

**`.text_size(size)`** accepts `impl Into<Pixels>`. Default: the renderer's text size.
Sets the text size of the inline label.

**`.line_height(height)`** accepts `impl Into<LineHeight>`.
Sets the line height of the inline label.

**`.width(width)`** accepts `impl Into<Length>`. Default: `Shrink`.
Sets the outer width.

**`.style(style)`** accepts `impl Into<theme::checkbox::StyleFn>`. Default: `checkbox::Default`.
Sets the style: `checkbox::Default`, `checkbox::Invalid`, `checkbox::Disabled` or a `theme::checkbox::Spec`.

### `checkbox::State`

- `State::Checked` is drawn with a check mark.
- `State::Unchecked` is drawn as an empty box.
- `State::Indeterminate` is drawn with a horizontal stroke. A click makes it checked.

`From<bool> for State` maps `true` to `Checked` and `false` to `Unchecked`.

### Labels

In `field(checkbox()).label("...")`, pressing the label toggles the checkbox through the field's `activate` operation. With `.card()` the whole card acts as the label, and its tint reflects the checked state.

### Validation

With `.style(checkbox::Invalid)` the destructive border and a persistent invalid ring are drawn.

### Keyboard interaction

Tab and Shift-Tab move between enabled controls. Space toggles on release, and a repeated key-down produces one change. Enter does not toggle. Pointer, keyboard and linked-label input have no effect on a disabled checkbox, including one disabled by an ancestor. Pointer focus does not draw the keyboard focus ring.

The pointer target extends beyond the 16px box without a change in layout size. A press inside followed by a release outside cancels the change. `checkbox::Disabled` is a style variant only. `.disabled(true)` prevents interaction.
