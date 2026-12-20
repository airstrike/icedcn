### Fallback

```api
/// Sets the content drawn when there is no image, while the image decodes
/// and when decoding fails. The default is empty.
.fallback(content: impl Into<View>)
```

Fallback text is 14px, or 12px on small avatars. It is drawn in the muted foreground color and cannot be selected. Properties set on the content have priority over inherited properties. A disabled ancestor disables any controls in the fallback.
