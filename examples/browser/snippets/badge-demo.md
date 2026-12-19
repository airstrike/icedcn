```rust
use icedcn::Center;
use icedcn::widget::{badge, row};

row![
    badge("Badge"),
    badge("Secondary").style(badge::Secondary),
    badge("Destructive").style(badge::Destructive),
    badge("Outline").style(badge::Outline),
]
.spacing(8)
.wrap()
.align_x(Center)
```
