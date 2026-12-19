### Labeling Reactions

When a reaction row contains only emoji or a count such as `+8`, add text that explains which reactions the count represents.

```rust
use icedcn::widget::bubble;
use icedcn::{Bottom, Right};

bubble("Thanks for checking.").reactions(
    "Reactions: thumbs up, fire, and 8 more",
    Right,
    Bottom,
)
```

When reactions are interactive, render buttons with descriptive text. Set reaction padding to zero because the button provides its own padding:

```rust
use icedcn::widget::{bubble, button};
use icedcn::{Bottom, Right};

bubble("Thanks for checking.")
    .reactions(
        button("Thumbs up").style(button::Secondary),
        Right,
        Bottom,
    )
    .reaction_padding(0)
```
