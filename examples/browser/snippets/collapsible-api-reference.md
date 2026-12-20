### Collapsible

```api
/// Creates a closed, uncontrolled collapsible. `body` receives a
/// `collapsible::Handle` and returns the content in the app's message type.
collapsible(
    body: impl Fn(&collapsible::Handle) -> impl Into<View>,
) -> Collapsible

/// Sets whether an uncontrolled collapsible starts open. The default is
/// `false`.
.default_open(open: bool)

/// Sets the open state of a controlled collapsible. Pressing a trigger
/// publishes the message from `.on_open_change(..)` without changing the
/// state.
.open(open: bool)

/// Sets the message published with the new open state when a trigger is
/// pressed. It does not make the collapsible controlled.
.on_open_change(on_change: impl Fn(bool) -> Message)

/// Disables the triggers. Controls in open content remain enabled. The default
/// is `false`.
.disabled(disabled: bool)

/// Sets the width. The default is `Shrink`.
.width(width: impl Into<Length>)
```

#### Handle

```api
/// Returns `true` while the collapsible is open.
.is_open() -> bool

/// Returns `true` when the triggers are disabled by the root or an ancestor.
.is_disabled() -> bool
```

All descendants of a disabled ancestor are disabled. Inherited text settings are passed on to the content.

[Read the collapsible implementation](https://github.com/airstrike/icedcn/blob/HEAD/widget/src/collapsible.rs).
