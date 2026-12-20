### Badge

```api
/// Creates a badge with the default style.
badge(content: impl Into<View>) -> Badge

/// Creates a badge from several children laid out in a row with a 4px gap.
badge![child: impl Into<View>, ..] -> Badge

/// Sets the style: a variant, a tweaked `Spec` or a style function. The default
/// is `badge::Default`.
.style(style: impl badge::IntoStyle)

/// Sets a style function based on the badge's status. All other styling is
/// replaced.
.state_style(style: impl Fn(&Theme, badge::Status) -> badge::Style)

/// Reduces the padding on the start side to 6px for an icon. The 1px border is
/// added to it.
.icon_start()

/// Reduces the padding on the end side to 6px for an icon. The 1px border is
/// added to it.
.icon_end()

/// Draws the destructive border. When the badge has keyboard focus, the
/// destructive ring is also drawn. The default is `false`.
.invalid(invalid: bool)

/// Disables input, focus and hover. The badge is also disabled when an
/// ancestor is disabled. The default is `false`.
.disabled(disabled: bool)

/// Makes the badge pressable and sets the message published when it is
/// pressed. A pressable badge has a pointer cursor and can receive keyboard
/// focus.
.on_press(message: Message)
```

**Variants**

| Style | Description |
| --- | --- |
| `badge::Default` | Primary-foreground pill. |
| `badge::Secondary` | Muted background. |
| `badge::Destructive` | Destructive foreground on a tinted background. |
| `badge::Outline` | Border only, transparent background. |
| `badge::Ghost` | Transparent pill with a muted surface on hover, including passive badges. |
| `badge::Link` | Primary-colored text on a transparent surface, underlined on hover. |

Each variant has hover and focus rules. The tweaks of a `Spec` are applied after those rules in the order given; `hover`, `focus`, `active` and `disabled` conditions are supported. A focus ring is drawn only on a pressable badge with keyboard focus. A pointer press sets focus without the ring.

A one-argument `container::StyleFn` is also accepted by `.style(..)`. Its paint is used in every state with no hover, underline or focus effects. Use `.state_style(..)` for a function of the theme and the status. The last `.style(..)` or `.state_style(..)` call takes priority over earlier styling. A style function can extend a variant by resolving a `Spec` for the given `Status`. A variant declared with `variant! { pub struct Confirm: badge; }` is accepted bare by `.style(..)`; see [Theming](icedcn://guide/theming).

```rust
use icedcn::View;
use icedcn::theme::Fg;
use icedcn::widget::{badge, row};

fn example() -> View<'static> {
    row![
        badge("Static").style(badge::Outline + Fg::Foreground),
        badge("Open Link").style(badge::Link).on_press(()),
    ]
    .spacing(8)
    .into()
}
```
