## API Reference

### `empty()`

```api
/// Creates a centered empty state with 24px of padding and 16px between its
/// parts.
empty() -> Empty

/// Sets the media above the title, usually an `empty::media(..)`.
.media(media: impl Into<View>)

/// Sets the title. A `&str` or a `String` is set in the title typography.
/// A `Text` or a `View` is used as given.
.title(title: impl empty::IntoTitle)

/// Sets the description. A `&str` or a `String` is set in the description
/// typography. A `Text` or a `View` is used as given.
.description(description: impl empty::IntoDescription)

/// Sets the content below the header, usually actions. It is at most 384px
/// wide.
.content(content: impl Into<View>)

/// Sets the padding. The default is 24px.
.padding(padding: impl Into<Padding>)

/// Returns a title in the empty-state typography: small, medium weight.
empty::title(content: impl IntoFragment) -> Text

/// Returns a description in the muted empty-state typography with a relaxed
/// line height.
empty::description(content: impl IntoFragment) -> Text
```

### `empty::media(content)`

```api
/// Creates the media slot with no frame.
empty::media(content: impl Into<View>) -> empty::Media

/// Sets the frame. With `empty::Icon`, the content is drawn on a 32px muted
/// tile and icons are sized at 16px.
.style(frame: impl Into<theme::media::Frame>)
```
