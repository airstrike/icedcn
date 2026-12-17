## Usage

A switch keeps its checked state across view rebuilds. Set an initial value with `.default_checked(true)`. To share the value with another part of the application, pass the current state and its change handler.

```rust
use icedcn::View;
use icedcn::widget::switch;

fn notifications<'a, Message: 'a>(
    enabled: bool,
    changed: impl Fn(bool) -> Message + 'a,
) -> View<'a, Message> {
    switch().checked(enabled).on_checked_change(changed).into()
}
```
