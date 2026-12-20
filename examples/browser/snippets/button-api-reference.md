### Button

```api
/// Creates a button with the default style and size.
button(content: impl Into<View>) -> Button

/// Creates a button with several inline children. The gap is set by the size.
button![child: impl Into<View>, ..] -> Button

/// Adds inline content of the same type after the existing children.
.push(content: W)

/// Sets the style: `button::Default`, `button::Outline`, `button::Secondary`,
/// `button::Ghost`, `button::Destructive`, `button::Link`, a tweaked `Spec` or
/// a style function. The default is `button::Default`.
.style(style: impl button::IntoStyle)

/// Sets the size: `Size::Xs` (24px), `Size::Sm` (28px), `Size::Default` (32px)
/// or `Size::Lg` (36px). Text size and gaps depend on the selected size.
.size(size: impl Into<Size>)

/// Sets the text size of the label. The height, padding and gap are kept.
.text_size(size: impl Into<Size>)

/// Sets the font weight of the content. The default is `Weight::Medium`.
.weight(weight: impl Into<Weight>)

/// Sets the message published when the button is pressed. Without a message
/// the button remains enabled and no message is published.
.on_press(message: Message)

/// Sets the message published when the button is pressed, if `Some`.
.on_press_maybe(message: Option<Message>)

/// Disables the button. It is drawn at half opacity, input is ignored and it is
/// skipped by focus traversal. A disabled ancestor also disables it.
.disabled(disabled: bool)

/// Makes the button square. The sides are 24, 28, 32 or 36px at `Size::Xs`,
/// `Sm`, `Default` or `Lg`. Set an embedded SVG to 12px at `Xs` and to 16px at
/// the other sizes.
.square()

/// Makes the button fully rounded: a pill, or a circle when it is square.
.rounded()

/// Reduces the padding at the start for an icon or a spinner.
.icon_start()

/// Reduces the padding at the end for an icon or a spinner.
.icon_end()

/// Styles the button as a link and sets a pointer cursor. Set the destination
/// with `.on_press(Message::OpenUrl(..))` and open it in `update`.
.anchor()

/// Draws the destructive border and ring. The dark theme uses its own shades.
/// The button remains enabled.
.invalid(invalid: bool)

/// Applies the expanded look of a popup trigger to `button::Outline`,
/// `button::Ghost` and `button::Secondary`.
.expanded(expanded: bool)

/// Marks a popup trigger. The button does not move down 1px when pressed.
.has_popup(has_popup: bool)

/// Marks a toggle button as pressed. In a code block header a pressed ghost
/// button is drawn in the foreground color.
.pressed(pressed: bool)

/// Sets whether the button moves down 1px when pressed. The default is `true`.
.translate(translate: bool)

/// Sets whether hover colors change over 150ms. The default is `true`.
.animate_hover(animate: bool)

/// Sets the cursor on hover. The default is the arrow cursor.
.interaction(interaction: button::Interaction)

/// Sets the height. The text size of the size variant is kept. `Shrink` fits
/// the content and the padding. The side length of a square button is
/// unchanged unless the height is fixed.
.height(height: impl Into<Length>)

/// Sets the width. The default fits the content. The content is centered when
/// the button is stretched. A square button has equal sides.
.width(width: impl Into<Length>)

/// Sets the padding around the content. The 1px border is added outside the
/// horizontal padding.
.padding(padding: impl Into<Padding>)

/// Sets a transparent inset between the hit area and the painted surface. The
/// default is zero.
.inset(inset: impl Into<Padding>)

/// Sets the ring drawn when the button has keyboard focus. The default is the
/// ring of the variant.
.focus_ring(width: impl Into<Pixels>, color: fn(&Theme) -> Color)

/// Replaces the outer focus ring with a border inside the button.
.focus_border(width: impl Into<Pixels>, color: fn(&Theme) -> Color)

/// Transforms the resolved style after the button's own style is applied.
/// `Style` is `iced::widget::button::Style`. The underline and ring are kept.
/// Button groups apply it to join corners.
.map_style(transform: impl Fn(Style) -> Style)

/// Returns the fixed height, or the nominal height of the size.
.size_height() -> f32
```

Stock `iced::widget::button::StyleFn` functions and typed closures are also accepted by `.style(..)`. Their paint is kept as given. No variant is inferred from their colors, and no underline or focus ring is added. Variant and `Spec` information is preserved through the conversion. The geometry of stock functions is unchanged.

A variant declared with `variant! { pub struct Confirm: button; }` is accepted bare by `.style(..)`; see [Theming](icedcn://guide/theming). `Spec::new(function)` preserves the paint, geometry and disabled look of the function and adds the focus and invalid rings and any tweaks.
