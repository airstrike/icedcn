### Ellipsis

```api
/// Creates an ellipsis item. With `Some(message)` it can be pressed and
/// focused. With `None` it is a static indicator.
breadcrumb::ellipsis(on_press: Option<Message>) -> breadcrumb::Item
```

With the `svg` feature, a 16px Lucide ellipsis is centered in a 20px square. Without it, a text glyph is drawn. The application decides which items to collapse.

The static item can be the child of a button or a trigger. It is then drawn in the control's resolved foreground color, including the hover, focus and disabled colors. In a trail, it is drawn in the muted color.
