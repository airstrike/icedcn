### Description

```api
/// Sets the description. The default is no description.
.description(description: impl IntoFragment)

/// Sets the description's text size and line height. The default is 14px text
/// with a 20px line height.
.description_size(size: impl Into<Size>)

/// Sets how the description wraps. The default is `Wrapping::Word`.
.description_wrapping(wrapping: text::Wrapping)

/// Sets the description font, such as `Font::MONOSPACE` for compiler output.
.description_font(font: impl Into<Font>)
```

The description is drawn in the muted color. With `alert::Destructive`, it is drawn in the destructive color at 90% opacity. It wraps within the available width. Set `Wrapping::Balanced` for lines of even length.
