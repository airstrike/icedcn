### Image

```api
/// Shows the image, borrowing its handle. `None` shows the fallback.
avatar(image: impl Into<Option<&image::Handle>>) -> Avatar

/// Loads an image file.
image::Handle::from_path(path: impl Into<PathBuf>) -> image::Handle

/// Decodes an encoded image, such as a PNG or JPEG.
image::Handle::from_bytes(bytes: impl Into<Bytes>) -> image::Handle

/// Uses raw RGBA pixels.
image::Handle::from_rgba(
    width: u32,
    height: u32,
    pixels: impl Into<Bytes>,
) -> image::Handle
```

The image covers the circle without stretching. The fallback shows while the image decodes and if decoding fails. A borrowed handle converts into an avatar on its own, so `avatar::group![..]` takes `&handle` directly.

Show the user’s name next to the avatar when their identity needs to be explicit.
