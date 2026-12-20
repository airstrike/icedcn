## API Reference

### `kbd(content)`

```api
/// Creates a keyboard key: 12px medium-weight text on a 20px muted keycap.
kbd(content: impl Into<View>) -> Kbd

/// Sets the style: `kbd::Tooltip` for a key inside tooltip content or a
/// tweaked `Spec`. The default is `kbd::Default`.
.style(style: impl Into<container::Spec>)
```

### `kbd::group(keys)`

```api
/// Lays the keys out in a row with a 4px gap.
kbd::group(keys: impl IntoIterator<Item = impl Into<View>>) -> Row

/// Lays keys and other children of different types out in a row with a 4px
/// gap.
kbd::group![child: impl Into<View>, ..] -> Row
```
