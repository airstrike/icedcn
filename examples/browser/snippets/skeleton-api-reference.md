## API Reference

### `skeleton()`

```api
/// Creates a muted block with rounded corners. Size it like the content it
/// represents.
skeleton() -> Skeleton

/// Sets the width. The default is `Shrink`.
.width(width: impl Into<Length>)

/// Sets the height. The default is `Shrink`.
.height(height: impl Into<Length>)

/// Sets the corner radius. Use `u32::MAX as f32` for fully rounded ends. The
/// default is `radius::MD` (8px).
.radius(radius: impl Into<Radius>)
```

A visible placeholder pulses between full and half opacity on a two-second cycle.
