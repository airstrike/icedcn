## API Reference

### `trace(children)`

```api
/// Stacks lines and disclosures with an 8px gap.
trace(children: impl IntoIterator<Item = impl Into<View>>) -> Column

/// Stacks children of different types.
trace![child: impl Into<View>, ..] -> Column
```

### `trace::line(title)`

```api
/// Creates a line with a title in muted 14px text.
trace::line(title: impl Into<Cow<str>>) -> trace::Line

/// Adds a 16px indicator before the title.
.icon(icon: impl Into<View>)

/// Adds a 16px link or navigation glyph after the title.
.trailing(icon: impl Into<View>)

/// Adds secondary text in muted 12px type, such as a duration or a count of
/// changes.
.description(detail: impl Into<Cow<str>>)

/// Sets the status: `Status::Complete`, `Status::Running`, `Status::Error`
/// or `Status::Pending`. A running title is drawn with a shimmer. An error is
/// drawn in the destructive color and a pending line is dimmed. The default
/// is `Status::Complete`.
.status(status: trace::Status)
```

### Interactive lines

```api
/// Wraps a line in a ghost button. Pressing it publishes `message`.
trace::action(content: impl Into<View>, message: Option<Message>) -> View

/// Creates a disclosure. The summary is a trigger with a chevron. The details
/// are shown below it with a rule on the left.
trace::disclosure(
    summary: impl Fn() -> impl Into<View>,
    details: impl Fn() -> impl Into<View>,
) -> Collapsible

/// Sets whether an uncontrolled disclosure starts open. The default is
/// `false`.
.default_open(open: bool)

/// Sets the open state of a controlled disclosure. The trigger publishes the
/// message from `.on_open_change(..)` without changing the state.
.open(open: bool)

/// Sets the message published with the new open state.
.on_open_change(on_change: impl Fn(bool) -> Message)
```
