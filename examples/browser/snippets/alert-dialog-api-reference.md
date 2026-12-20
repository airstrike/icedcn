### AlertDialog

```api
/// Creates a closed alert dialog. `trigger` builds the content drawn in place
/// and `content` builds the panel drawn while the dialog is open.
alert_dialog(
    trigger: impl Fn(&alert_dialog::Handle) -> impl Into<View>,
    content: impl Fn(&alert_dialog::Handle) -> impl Into<View>,
) -> AlertDialog

/// Sets the size: `Size::Default` or `Size::Sm`. At `Size::Sm`, the panel is
/// 320px wide with a centered header and footer buttons in equal halves. The
/// default is `Size::Default`.
.size(size: impl Into<Size>)

/// Sets the open state of a controlled dialog.
.open(open: bool)

/// Sets whether an uncontrolled dialog starts open. The default is `false`.
.default_open(open: bool)

/// Sets the message published with the new open state.
.on_open_change(on_change: impl Fn(bool) -> Message)
```

The dialog has no close button in the corner, and a press outside the panel does not dismiss it. The dialog closes when the cancel or action button is pressed or when Escape is pressed.

#### Handle

```api
/// Returns `true` while the dialog is open.
.is_open() -> bool

/// Sets `child` to open the dialog when pressed.
.trigger(child: impl Into<View>) -> dialog::Trigger

/// Sets the button to close the dialog. Style the button at the call site.
.cancel(button: Button) -> dialog::Trigger

/// Sets the button to close the dialog. The button's own `on_press` message is
/// still published.
.action(button: Button) -> dialog::Trigger

/// Creates the header: the title above the muted description.
.header(title: &str, description: &str) -> alert_dialog::Header

/// Creates a header with composed content for the description, such as rich
/// text with a link.
.header_content(
    title: &str,
    description: impl Into<View>,
) -> alert_dialog::Header

/// Creates the footer: the buttons on a muted band below a border. At the
/// default size they are placed at the end. At `Size::Sm` they are split into
/// equal halves.
.footer(buttons: impl IntoIterator<Item = impl Into<View>>) -> View
```

Set `.width(Fill)` on the column containing the header and footer so that the band spans the panel. In a narrow default dialog the buttons are stacked in reverse visual order and the focus order is kept.

#### Header

```api
/// Sets the content of the media tile beside the title, usually an icon. The
/// icon is drawn at 24px.
.media(content: impl Into<View>)

/// Sets the style of the media tile: `alert_dialog::Media` with tweaks.
.media_style(style: impl Into<Spec>)
```

[Read the alert_dialog implementation](https://github.com/airstrike/icedcn/blob/HEAD/widget/src/alert_dialog.rs).
