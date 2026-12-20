### Breadcrumb

```api
/// Creates a trail from the items with a separator between adjacent items.
breadcrumb(items: impl IntoIterator<Item = breadcrumb::Item>) -> Breadcrumb

/// Creates a trail from items whose contents are of different types.
breadcrumb![item: breadcrumb::Item, ..] -> Breadcrumb
```

Inherited size, weight, line height and disabled state are passed on to the items.
