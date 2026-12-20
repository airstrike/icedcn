### Title

```api
/// Sets the title. The default is no title.
.title(title: impl IntoFragment)

/// Sets the title's text size and line height. The default is 14px text with
/// a 20px line height.
.title_size(size: impl Into<Size>)
```

The title is drawn in medium weight. When an icon is set, the title is drawn in the column after the icon.
