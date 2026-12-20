## API Reference

### `table(children)`

```api
/// Stacks the grid and the caption in a horizontal scroll area.
table(children: impl IntoIterator<Item = impl Into<View>>) -> Table

/// Stacks children of different types.
table![child: impl Into<View>, ..] -> Table

/// Sets the width. The default is `Fill`.
.width(width: impl Into<Length>)

/// Creates muted text below the table.
table::caption(content: impl Into<View>) -> table::Caption
```

When the table overflows, focus its scroll area and use Left, Right, Home or End to reach the clipped columns.

### `table::grid(tracks)`

```api
/// Creates a grid with shared column tracks for every row group.
/// `Track::Fixed(px)` is a known width. `Track::Auto` is the width of the
/// widest cell in the column. `Track::Flex(weight)` receives a share of the
/// remaining width.
table::grid(tracks: impl IntoIterator<Item = Track>) -> table::Grid

/// Adds a header group.
.header(group: table::Header)

/// Adds a body group.
.body(group: table::Body)

/// Adds a footer group.
.footer(group: table::Footer)

/// Creates header rows with a bottom border.
table::header(rows: impl IntoIterator<Item = table::Row>) -> table::Header

/// Creates body rows separated by borders.
table::body(rows: impl IntoIterator<Item = table::Row>) -> table::Body

/// Creates medium-weight footer rows on a muted surface below a border.
table::footer(rows: impl IntoIterator<Item = table::Row>) -> table::Footer
```

### `table::row(cells)`

```api
/// Creates a row with a bottom border.
table::row(cells: impl IntoIterator<Item = table::Cell>) -> table::Row

/// Creates a row from cells with content of different types.
table::row![cell: table::Cell, ..] -> table::Row

/// Tints the row with the selected background. The default is `false`.
.selected(selected: bool)

/// Draws the bottom border. The default is `true`.
.border(border: bool)
```

### `table::cell(content)`

```api
/// Creates a body cell in 14px text with 8px of padding.
table::cell(content: impl Into<View>) -> table::Cell

/// Creates a 40px header cell in medium-weight text with 8px of horizontal
/// padding.
table::head(content: impl Into<View>) -> table::Cell

/// Spans the cell across `columns` adjacent tracks. The default is 1.
.span(columns: usize)

/// Sets the width. In an automatic column the width is used when space
/// permits. The minimum width is set by the content.
.width(width: impl Into<Length>)

/// Sets the height. The default is `Shrink`.
.height(height: impl Into<Length>)

/// Sets the padding.
.padding(padding: impl Into<Padding>)

/// Sets the horizontal alignment of the content. The default is
/// `Horizontal::Left`.
.align_x(alignment: impl Into<Horizontal>)

/// Sets the vertical alignment of the content. The default is
/// `Vertical::Center`.
.align_y(alignment: impl Into<Vertical>)
```
