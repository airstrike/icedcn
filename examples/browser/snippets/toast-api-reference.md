## API Reference

### `toaster(content)`

```api
/// Draws the toasts raised inside `content` over the window. `content` is
/// usually the whole app. Each toast is removed when its duration ends. No
/// subscription is needed.
toaster(content: impl Into<View>) -> Toaster

/// Sets where toasts are stacked. The default is `Position::BottomRight`.
.position(position: toast::Position)

/// Sets how long each toast is shown. The default is 4s.
.duration(duration: Duration)

/// Sets the icon of each kind. A kind that maps to `None` has no icon. The
/// default icons are 16px status icons.
.icons(icons: impl Fn(toast::Kind) -> Option<impl Into<View>>)
```

### `toast::toast(title)`

```api
/// Creates a toast with a title.
toast::toast(title: impl Into<String>) -> Toast

/// Adds supporting text below the title.
.description(description: impl Into<String>)

/// Sets the kind and its icon: `Kind::Default`, `Kind::Loading`,
/// `Kind::Success`, `Kind::Info`, `Kind::Warning` or `Kind::Error`. The
/// loading indicator turns only with the `spinner` feature.
.kind(kind: toast::Kind)

/// Adds an action button. Pressing it publishes `message` and dismisses the
/// toast.
.action(label: impl Into<String>, message: Message)

/// Stacks this toast at `position` in place of the toaster's position.
.position(position: toast::Position)

/// Shows this toast for `duration` in place of the toaster's duration.
.duration(duration: Duration)
```

### Raising a toast

```api
/// Wraps a child that raises `toast` when pressed. The child's own messages
/// are still published.
toast::trigger(child: impl Into<View>, toast: Toast) -> toast::Trigger

/// Returns a task that raises `toast`. It is returned from `update`.
toast::show(toast: Toast) -> Task

/// Returns a task that shows a loading toast while `future` is pending. The
/// toast is replaced by a success or error toast according to the result. The
/// usual timer then starts. The future and the closures are `Send + 'static`.
toast::promise(
    loading: impl Into<String>,
    future: impl Future<Output = Result<Value, Error>>,
    success: impl FnOnce(Value) -> String,
    error: impl FnOnce(Error) -> String,
) -> Task
```
