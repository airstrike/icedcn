### Group

```api
/// Groups fields of one type in a column. Fields are placed 20px apart.
field::group(
    children: impl IntoIterator<Item = impl Into<View>>,
) -> field::Group

/// Groups fields of different types.
field::group![child: impl Into<View>, ..] -> field::Group

/// Sets the gap between fields. The default is 20px.
.spacing(spacing: impl Into<Pixels>)

/// Sets the width. The default is `Fill`.
.width(width: impl Into<Length>)
```
