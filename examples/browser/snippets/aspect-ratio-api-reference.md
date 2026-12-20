### AspectRatio

```api
/// Creates a box that sizes `content` to the given ratio of width to height.
/// For example, use `16.0 / 9.0`.
aspect_ratio(content: W, ratio: f32) -> AspectRatio<W>

/// Sets the width. The default is `Length::Fill`.
.width(width: impl Into<Length>)

/// Sets the maximum width in logical pixels. By default the width is not
/// limited.
.max_width(max_width: impl Into<Pixels>)
```

`content` is any iced widget or any icedcn widget. A helper can return an `AspectRatio<Image>` for use with any message type. When the available height is smaller, the width and height shrink together. A ratio that is not positive or not finite produces a square. Apply backgrounds, rounded corners and image fitting to the child.

[Read the aspect_ratio implementation](https://github.com/airstrike/icedcn/blob/HEAD/widget/src/aspect_ratio.rs).
