## API Reference

[Read the calendar implementation](https://github.com/airstrike/icedcn/blob/HEAD/widget/src/calendar.rs).

### `calendar()`

```api
/// Creates a calendar for single dates that opens at the current month.
calendar() -> Calendar

/// Sets the selection mode: `calendar::Mode::Single` for one date or
/// `calendar::Mode::Range` for an inclusive range. The default is `Single`.
.mode(mode: calendar::Mode)

/// Sets the selection of an uncontrolled calendar when it is mounted. The
/// default is no selection.
.default_selected(selected: calendar::Selection)

/// Sets the selection of a controlled calendar. `None` is drawn as no
/// selection.
.selected(selected: Option<calendar::Selection>)

/// Sets the message published with the complete new selection. The calendar
/// can be used without it.
.on_select(on_select: impl Fn(Option<calendar::Selection>) -> Message)

/// Sets the month shown when an uncontrolled calendar is mounted. The default
/// is the month of the selected date, otherwise the current month.
.default_month(month: Date)

/// Sets the month shown by a controlled calendar.
.month(month: Date)

/// Sets the message published with the new month when the user navigates.
.on_month_change(on_change: impl Fn(Date) -> Message)

/// Sets the number of consecutive months, from 1 to 12. The default is 1.
.number_of_months(months: usize)

/// Stacks the months vertically when `true` and lays them out in a row when
/// `false`. Without it, the months wrap to the available width.
.stacked(stacked: bool)

/// Adds month and year menus to the caption. The default is `false`.
.caption_dropdown(enabled: bool)

/// Spells out the month names in the month menu and its trigger. The default is
/// `false`.
.long_months(long: bool)

/// Adds a column of week numbers. Weeks start on Sunday and the week that
/// contains January 1 is week 01. The default is `false`.
.week_numbers(enabled: bool)

/// Draws six week rows in every month. The default is `false`.
.fixed_weeks(fixed: bool)

/// Sets the width and height of each date cell in pixels. The default is 28.
.cell_size(size: f32)

/// Adds a rounded border and a background. The default is `false`.
.bordered(bordered: bool)

/// Sets the padding around the months in pixels. The default is 8.
.padding(padding: f32)

/// Sets the line height of the weekday row in pixels. The default is 22.4, or
/// about 18.3 inside a card.
.weekday_line_height(height: f32)

/// Disables the calendar. A disabled ancestor disables it too.
.disabled(disabled: bool)

/// Disables the dates for which `predicate` returns `true`. They cannot be
/// selected with the pointer or the keyboard.
.unavailable(predicate: impl Fn(Date) -> bool)

/// Crosses out unavailable dates. The default is `false`.
.strike_unavailable(strike: bool)

/// Preserves the selection when the selected date is picked again. In range
/// mode this applies to a one-day range. The default is `false`.
.required(required: bool)

/// Sets the fewest nights in a range. A shorter range restarts at the picked
/// date.
.min(nights: u32)

/// Sets the most nights in a range. A longer range restarts at the picked
/// date.
.max(nights: u32)

/// Restarts a range at the picked date when the range would contain an
/// unavailable date. The default is `false`.
.exclude_unavailable(exclude: bool)

/// Adds a second line of text below each date of the shown month.
.annotate(annotate: impl Fn(Date) -> String)

/// Sets the calendar system. `calendar::System::Persian` has Solar Hijri
/// months, Persian numerals and right-to-left weeks. The default is
/// `calendar::System::Gregorian`.
.system(system: calendar::System)
```

### `calendar::Selection`

```api
/// Creates a selection of one date. In range mode it is a range with only its
/// start set.
calendar::Selection::single(date: Date) -> calendar::Selection

/// Creates an inclusive range. The earlier date becomes the start.
calendar::Selection::range(a: Date, b: Date) -> calendar::Selection
```

### Keyboard interaction

Tab moves to the navigation controls and to one date in the grid. The arrow keys move by day or by week. Home and End move to the start and end of the week. Page Up and Page Down move by month, or by year with Shift. Shift with Left or Right moves by month, and Shift with Up or Down moves by year. Enter and Space select the focused date. Disabled dates are skipped. Escape closes a caption menu and returns focus to its trigger.
