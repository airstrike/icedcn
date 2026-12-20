## API Reference

The sidebar is built from a container, a provider and the parts below.

### Containers

```api
/// Creates a sidebar flush against the window edge with a solid background.
sidebar::fixed(content: impl Into<View>) -> Container

/// Creates a sidebar with rounded corners, a border and a shadow. The space
/// around it is set by its parent.
sidebar::floating(content: impl Into<View>) -> Container

/// Creates a sidebar with no border. The rounded corners, border and shadow
/// are drawn on the main area beside it.
sidebar::inset(content: impl Into<View>) -> Container

/// Creates the main area beside a fixed or floating sidebar. It is sized to
/// the remaining width and height. Beside an inset sidebar, style it with
/// `.style(container::SidebarInset)`.
sidebar::main(content: impl Into<View>) -> Container
```

Each returns an icedcn container with its width, padding and style builders.

### Sections

```api
/// Creates the top section for the brand and a `sidebar::trigger()`. Padding
/// and spacing are 8px.
sidebar::header(children: impl IntoIterator<Item = impl Into<View>>) -> Column

/// Creates the middle section for groups and menus. It is sized to the
/// remaining height. Long navigation is wrapped in a scrollable by the caller.
sidebar::content(children: impl IntoIterator<Item = impl Into<View>>) -> Column

/// Creates the bottom section for account and settings controls. Padding and
/// spacing are 8px.
sidebar::footer(children: impl IntoIterator<Item = impl Into<View>>) -> Column

/// Creates a group of related items with 8px of padding.
sidebar::group(children: impl IntoIterator<Item = impl Into<View>>) -> Column

/// Creates a group heading in small, medium-weight, muted text.
sidebar::group::label(label: impl IntoFragment) -> Text

/// Creates a column for the items of a group.
sidebar::group::content(
    children: impl IntoIterator<Item = impl Into<View>>,
) -> Column

/// Creates a 1px horizontal rule in the sidebar border color with 8px of
/// horizontal margin.
sidebar::separator() -> Container

/// Creates a column of menu rows.
sidebar::menu(children: impl IntoIterator<Item = impl Into<View>>) -> Column

/// Creates a menu row for children such as a `sidebar::menu::button(..)`.
sidebar::menu::item(children: impl IntoIterator<Item = impl Into<View>>) -> Row

/// Creates a 32px text input. Typing publishes `on_input` with the new value.
sidebar::input(
    placeholder: &str,
    value: &str,
    on_input: impl Fn(String) -> Message,
) -> Container
```

### `sidebar::menu::button(content)`

```api
/// Creates a menu button sized to its row. Hovered and active buttons are
/// drawn with the sidebar accent.
sidebar::menu::button(content: impl Into<View>) -> sidebar::menu::Button

/// Sets the size: `Size::Sm` (28px, 12px text), `Size::Default` (32px, 14px
/// text) or `Size::Lg` (48px, 14px text). The default is `Size::Default`.
.size(size: menu::button::Size)

/// Marks the current destination. It is drawn with the sidebar accent and
/// medium-weight text. The default is `false`.
.active(active: bool)

/// Draws the button as a 32px square icon for a `Collapsible::Icon` sidebar.
/// The default is `false`.
.collapsed(collapsed: bool)

/// Sets the tooltip drawn to the right of a collapsed button on hover.
.tooltip(tooltip: impl ToString)

/// Sets the space between the bounds of the button and its painted
/// background. The bounds still respond to the pointer.
.inset(inset: impl Into<Padding>)

/// Sets the message published when the button is pressed.
.on_press(message: Message)
```

### Row parts

```api
/// Creates a nested list with a left border and an indent. It is placed below
/// a menu row.
sidebar::menu::sub(children: impl IntoIterator<Item = impl Into<View>>) -> Row

/// Creates a row of a nested list.
sidebar::menu::sub::item(
    children: impl IntoIterator<Item = impl Into<View>>,
) -> Row

/// Creates a 28px slot in a nested list. Use a menu button as its content for
/// a destination that publishes a message.
sidebar::menu::sub::button(content: impl Into<View>) -> Container

/// Creates a 20px ghost button at the end of a menu row.
sidebar::menu::action(content: impl Into<View>) -> sidebar::menu::Action

/// Sets the message published when the action is pressed.
.on_press(message: Message)

/// Creates a 20px badge for a count or a status. It is drawn in 12px muted
/// text at the end of a menu row.
sidebar::menu::badge(label: impl IntoFragment) -> Container

/// Creates a 32px muted placeholder for a menu row that is loading.
sidebar::menu::skeleton() -> Container
```

### Triggers

```api
/// Creates a 28px square ghost button that opens or closes the enclosing
/// `sidebar::provider(..)`.
sidebar::trigger() -> View

/// Creates a 16px target along the sidebar edge with a resize cursor. A press
/// publishes `on_press`.
sidebar::rail(on_press: Message) -> sidebar::Rail

/// Creates a rail that opens or closes the enclosing provider.
sidebar::rail::trigger() -> View
```

### `sidebar::provider(body)`

```api
/// Creates an uncontrolled provider around the whole layout. The closure
/// receives a `sidebar::Handle`. Cmd+B (Ctrl+B elsewhere) and any
/// `sidebar::trigger()` inside open or close the sidebar.
sidebar::provider(
    body: impl Fn(&Handle) -> impl Into<View>,
) -> sidebar::Provider

/// Sets whether an uncontrolled sidebar starts open. The default is `true`.
.default_open(open: bool)

/// Sets the open state of a controlled sidebar. Triggers publish the message
/// from `.on_open_change(..)` without changing the state.
.open(open: bool)

/// Sets the message published with the new open state.
.on_open_change(on_change: impl Fn(bool) -> Message)

/// Sets how the sidebar collapses. With `Collapsible::Offcanvas` it is hidden.
/// With `Collapsible::Icon` it is narrowed to `WIDTH_ICON`. With
/// `Collapsible::None` it remains open. The default is
/// `Collapsible::Offcanvas`.
.collapsible(collapsible: sidebar::Collapsible)
```

### `sidebar::Handle`

```api
/// Sizes the sidebar for the current state. It is drawn at full width while
/// open, cut to its icons or hidden while collapsed.
.sidebar(sidebar: impl Into<View>) -> View

/// Returns `true` while the sidebar is open.
.is_open() -> bool

/// Returns `true` while the narrow-window sheet is in use.
.is_mobile() -> bool

/// Returns the width of the sidebar in its current state.
.width() -> f32
```

`WIDTH` (256px), `WIDTH_ICON` (48px) and `WIDTH_MOBILE` (288px) are the default widths. On narrow windows the sidebar opens as a sheet from the left. Panel styles are in `icedcn::theme::sidebar`.
