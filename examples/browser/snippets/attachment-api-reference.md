### Attachment

```api
/// Creates a file card with the given file name.
attachment(title: impl Into<String>) -> Attachment

/// Sets the upload state. The styling and title shimmer depend on this state.
/// The default is `attachment::State::Done`.
.state(state: attachment::State)

/// Sets the density: `Size::Default`, `Size::Sm` or `Size::Xs`. The default is
/// `Size::Default`.
.size(size: impl Into<Size>)

/// Places the media above the content when `true`. The default is `false`.
.vertical(vertical: bool)

/// Sets the width. The default is `Fill` for a horizontal card and 120px for a
/// vertical card.
.width(width: impl Into<Length>)

/// Sets the style of the card surface: the background, border, radius and text
/// color. The default is the card surface.
.style(style: impl Fn(&Theme) -> container::Style)
```

`attachment::State` is `Idle`, `Uploading`, `Processing`, `Error` or `Done`.
