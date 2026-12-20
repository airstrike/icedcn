### Fallback

```api
/// Sets the content drawn when there is no image, while the image decodes
/// and when decoding fails. The default is empty.
.fallback(content: impl Into<View>)
```

Fallback text is 14px (12px on small avatars), in the muted foreground color, and cannot be selected. Settings made on the content take precedence. A disabled ancestor disables any controls in the fallback.
