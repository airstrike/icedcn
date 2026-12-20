## API Reference

### `message(content)`

```api
/// Creates a turn of a conversation.
message(content: impl Into<View>) -> Message

/// Places the avatar and the content on the side of the sender. The alignment
/// is passed on to child bubbles. The default is `Horizontal::Left`.
.align(align: Horizontal)

/// Adds an avatar in a 32px lane beside the content.
.avatar(avatar: impl Into<View>)

/// Adds a line above the content, such as the sender and the time.
.header(header: impl Into<View>)

/// Adds a line below the content, such as the delivery status or actions.
.footer(footer: impl Into<View>)

/// Sets the padding of the header and footer to line up with the content. The
/// default is 12px horizontally. A ghost bubble has no horizontal padding, so
/// its metadata padding is zero.
.metadata_padding(padding: impl Into<Padding>)
```

### `message::group(items)`

```api
/// Stacks turns in a column with an 8px gap.
message::group(items: impl IntoIterator<Item = impl Into<View>>) -> Column

/// Stacks turns of different types in a column with an 8px gap.
message::group![item: impl Into<View>, ..] -> Column
```
