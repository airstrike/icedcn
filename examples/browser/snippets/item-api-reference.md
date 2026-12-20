## API Reference

### `item(children)`

```api
/// Creates an item with its children in a row inside a rounded box. The gap is
/// 10px and the padding is 10px vertically and 12px horizontally.
item(children: impl IntoIterator<Item = impl Into<View>>) -> Item

/// Creates an item from children of different types.
item![child: impl Into<View>, ..] -> Item

/// Sets the style: `item::Default`, `item::Outline`, `item::Muted` or a tweaked
/// `Spec`. The default is `item::Default`.
.style(style: impl Into<container::Spec>)

/// Sets the size: `item::Size::Default`, `Sm` or `Xs`. The default is
/// `item::Size::Default`.
.size(size: item::Size)

/// Lays the children out in a row or a column. The default is
/// `Orientation::Horizontal`.
.orientation(orientation: impl Into<Orientation>)

/// Makes the whole item a link with a hover and keyboard focus surface, and
/// sets the message published when it is pressed.
.on_press(message: Message) -> View
```

### Slots

```api
/// Creates the media slot with no frame.
item::media(content: impl Into<View>) -> item::Media

/// Sets the frame: `item::Icon` or `item::Image` for a clipped 40px tile.
.style(frame: impl Into<theme::media::Frame>)

/// Creates a column that fills the available width. The gap is 4px.
item::content(children: impl IntoIterator<Item = impl Into<View>>) -> Content

/// Creates a content column from children of different types.
item::content![child: impl Into<View>, ..] -> Content

/// Sets the gap between the children of a content column.
.spacing(spacing: impl Into<Pixels>)

/// Sets the width of a content column. `Shrink` sets the width to fit the
/// children.
.width(width: impl Into<Length>)

/// Returns a title in the item typography.
item::title(content: impl IntoFragment) -> Text

/// Returns a description in the item typography.
item::description(content: impl IntoFragment) -> Text

/// Creates a row of trailing actions with an 8px gap.
item::actions(children: impl IntoIterator<Item = impl Into<View>>) -> Row

/// Creates a full-width row above the item content.
item::header(children: impl IntoIterator<Item = impl Into<View>>) -> Row

/// Creates a full-width row below the item content.
item::footer(children: impl IntoIterator<Item = impl Into<View>>) -> Row
```
