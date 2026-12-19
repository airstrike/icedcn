```rust
use icedcn::widget::{progress, row, space};
use icedcn::{Fill, FillPortion};

row![
    space::horizontal().width(FillPortion(1)),
    progress(self.hero_value()).width(FillPortion(3)),
    space::horizontal().width(FillPortion(1))
]
.width(Fill)
.into()
```
