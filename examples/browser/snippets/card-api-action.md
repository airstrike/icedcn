### Action

```api
/// Converts content into a `View`. Use it to give actions of different types
/// one type. A single action can be passed to `.action(..)` directly.
card::action(content: impl Into<View>) -> View
```

The action is placed at the top right of the header.
