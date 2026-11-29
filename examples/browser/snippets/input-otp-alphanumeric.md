```rust
use icedcn::widget::input_otp;
use icedcn::widget::input_otp::Pattern;

input_otp(6)
    .group_size(3)
    .pattern(Pattern::Alphanumeric)
```
