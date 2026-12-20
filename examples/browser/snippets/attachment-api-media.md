### Media

```api
/// Sets the icon or preview in the media slot. The default is no media.
.media(media: impl Into<View>)
```

For a photo, use `icedcn::widget::image` with an image handle and `ContentFit::Cover`.
