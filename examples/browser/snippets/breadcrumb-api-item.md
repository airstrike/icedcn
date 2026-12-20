### Item

```api
/// Creates an item from any content, such as a dropdown menu.
breadcrumb::item(content: impl Into<View>) -> breadcrumb::Item
```

Links, the current page and the ellipsis need no `item` wrapper. Each part constructor returns a `breadcrumb::Item`, which can be converted into a `View`. A part can also be used outside a trail. For example, use `button(breadcrumb::ellipsis(None))`. Inherited typography and disabled state are passed on to the part's content.
