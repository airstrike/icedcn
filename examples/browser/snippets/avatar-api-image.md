### Image

```api
/// Creates an avatar from a borrowed handle. With `None` the fallback is
/// drawn.
avatar(image: impl Into<Option<&image::Handle>>) -> Avatar

/// Loads an image from a file.
image::Handle::from_path(path: impl Into<PathBuf>) -> image::Handle

/// Decodes an encoded image, such as a PNG or a JPEG.
image::Handle::from_bytes(bytes: impl Into<Bytes>) -> image::Handle

/// Takes raw RGBA pixels.
image::Handle::from_rgba(
    width: u32,
    height: u32,
    pixels: impl Into<Bytes>,
) -> image::Handle
```

The image is scaled to cover the circle and is never stretched. The fallback is drawn while the image decodes and when decoding fails. A `&image::Handle` converts into an avatar, so `avatar::group![..]` accepts handles directly.

Place the user’s name next to the avatar when the identity must be explicit.
