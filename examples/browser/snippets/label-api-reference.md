## API Reference

### `text::label(content)`

```api
/// Returns a 14px medium-weight label with a 14px line height.
text::label(content: impl IntoFragment) -> Text
```

### `field(..).label(..)`

A press on the label of a field activates its control. A checkbox, switch, radio or toggle is toggled, and an input receives focus.
