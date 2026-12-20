## API Reference

### `separator()`

```api
/// Creates a horizontal 1px line in the border color. A horizontal line is as
/// wide as its parent. A vertical line is as tall as its row.
separator() -> Separator

/// Sets the direction: `Orientation::Horizontal` or `Orientation::Vertical`.
/// The default is `Orientation::Horizontal`.
.orientation(orientation: impl Into<Orientation>)
```

The separator cannot receive focus and publishes no messages. Place it in a `column!` or `row!` directly. Its size and spacing are set by the surrounding layout.

[Read the separator implementation](https://github.com/airstrike/icedcn/blob/HEAD/widget/src/separator.rs).
