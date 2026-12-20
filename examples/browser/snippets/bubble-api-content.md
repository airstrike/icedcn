### Content

```api
/// Creates a bubble around the content. Text is 14px with a 1.625 line height
/// (22.75px) unless set on the content.
bubble(content: impl Into<View>) -> Bubble

/// Sets the space inside the 1px border. The default is `[10, 12]`, or zero for
/// `bubble::Ghost`.
.padding(padding: impl Into<Padding>)

/// Sets the corner radius. The default is 22px, or zero for `bubble::Ghost`.
.radius(radius: impl Into<Radius>)
```

Strings, rich text, columns and components can be used as content directly. The bubble width fits its content up to 80% of the row. A `bubble::Ghost` may occupy the full row. Sizes set on the content take priority over inherited ones.
