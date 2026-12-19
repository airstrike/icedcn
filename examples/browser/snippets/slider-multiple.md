```rust
use icedcn::Fill;
use icedcn::widget::{container, slider};

container(slider::multiple(0.0..=100.0, [10.0, 20.0, 70.0]).step(10))
    .width(Fill)
    .max_width(320)
```
