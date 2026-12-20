## API Reference

### `date_picker()`

```api
/// Creates a button that opens a calendar in an anchored popover. The default
/// placeholder is "Pick a date".
date_picker() -> DatePicker

/// Sets the selection mode. With `calendar::Mode::Range` two months are shown
/// and the popover stays open until it is dismissed. The default is `Single`.
.mode(mode: calendar::Mode)

/// Sets the selection of an uncontrolled picker when it is mounted.
.default_value(value: calendar::Selection)

/// Sets the selection of a controlled picker.
.value(value: Option<calendar::Selection>)

/// Sets the message published with `Some(selection)` when dates are selected,
/// or `None` when the selection is cleared.
.on_value_change(on_change: impl Fn(Option<calendar::Selection>) -> Message)

/// Sets the month shown when there is no selection.
.default_month(month: Date)

/// Adds month and year menus to the calendar caption. The default is `false`.
.caption_dropdown(enabled: bool)

/// Sets the trigger text drawn when nothing is selected.
.placeholder(placeholder: impl Into<String>)

/// Formats a single date in the trigger with a strftime pattern.
.format(format: impl Into<String>)

/// Replaces the trigger content. The closure receives the selection.
.label(label: impl Fn(Option<calendar::Selection>) -> impl Into<View>)

/// Draws the trailing chevron on the single-date trigger. The default is
/// `true`.
.chevron(enabled: bool)

/// Closes a single-date picker after a day is chosen. The default is `true`.
.close_on_select(close: bool)

/// Stacks the months of a range vertically. Set this from the app's window
/// breakpoint.
.stacked(stacked: bool)

/// Sets the width of the trigger. The default is 212px.
.width(width: impl Into<Length>)

/// Disables the picker.
.disabled(disabled: bool)
```

Escape or a press outside the popover closes it.

### `date_picker::input(placeholder)`

```api
/// Creates an input that accepts a typed date or a calendar selection.
date_picker::input(placeholder: impl Into<String>) -> date_picker::Input

/// Sets the date of an uncontrolled input when it is mounted.
.default_value(date: Date)

/// Sets the initial text. It is parsed relative to today.
.default_text(text: impl Into<String>)

/// Sets the date of a controlled input. Text being edited is not replaced.
.value(date: Option<Date>)

/// Sets the message published with the date after a successful parse or a
/// calendar selection.
.on_value_change(on_change: impl Fn(Option<Date>) -> Message)

/// Replaces the parser of absolute dates.
.parse_with(parse: fn(&str, Date) -> Option<Date>)

/// Adds month and year menus to the calendar caption. The default is `false`.
.caption_dropdown(enabled: bool)

/// Sets the text size in pixels. The default is 14.
.text_size(size: f32)

/// Disables the input.
.disabled(disabled: bool)

/// Parses relative phrases such as "tomorrow", "next Friday" and "in 2 weeks",
/// and formatted dates, against `today`.
date_picker::relative(value: &str, today: Date) -> Option<Date>
```

Down Arrow opens the calendar while the text is edited. A partial edit remains visible. The last valid date stays selected in the calendar.
