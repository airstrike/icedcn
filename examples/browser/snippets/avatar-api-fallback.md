### Fallback

```api
/// Shown without an image, while the image decodes and if decoding fails.
/// Without it, the avatar shows only its surface.
.fallback(content: impl Into<View>)
```

Fallback text is 14px, 12px on small avatars, in the muted foreground color, and can’t be selected. Settings on the content win. A disabled ancestor disables controls placed here.
