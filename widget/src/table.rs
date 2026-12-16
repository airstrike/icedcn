//! Table rows, headers, and cells accept arbitrary [`View`] content.

mod grid;
pub use grid::{Grid, Track, grid};

use iced_core::Length::{Fill, Shrink};
use iced_core::alignment::{Horizontal, Vertical};
use iced_core::{Length, Padding};
use iced_widget::Renderer;
use icedcn_core::theme::container::Style;
use icedcn_core::{Border, Theme};

use crate::compose::{Compose, Inherited, View};
use crate::scrollable::{Direction, Visibility, scrollbar};
use crate::{Size, Weight, column, container, rule, scrollable};

/// Root table slot.
pub struct Table<W> {
    children: Vec<W>,
    width: Length,
}

/// Header row group.
pub struct Header<W> {
    rows: Vec<Row<W>>,
}

/// Body row group.
pub struct Body<W> {
    rows: Vec<Row<W>>,
}

/// Footer row group.
pub struct Footer<W> {
    rows: Vec<Row<W>>,
}

/// A table row.
pub struct Row<W> {
    cells: Vec<Cell<W>>,
    border: bool,
    selected: bool,
}

/// A table cell.
pub struct Cell<W> {
    content: W,
    kind: cell::Kind,
    span: usize,
    width: Length,
    height: Length,
    padding: Padding,
    align_x: Horizontal,
    align_y: Vertical,
}

/// Caption slot.
pub struct Caption<W> {
    content: W,
}

/// Cell internals.
pub mod cell {
    /// Cell kind.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Kind {
        /// Body cell.
        Body,
        /// Header cell.
        Head,
    }
}

/// Create a [`Table`] from table child slots.
pub fn table<W>(children: impl IntoIterator<Item = W>) -> Table<W> {
    Table::new(children)
}

/// Create a [`Header`] from rows.
pub fn header<W>(rows: impl IntoIterator<Item = Row<W>>) -> Header<W> {
    Header {
        rows: rows.into_iter().collect(),
    }
}

/// Create a [`Body`] from rows.
pub fn body<W>(rows: impl IntoIterator<Item = Row<W>>) -> Body<W> {
    Body {
        rows: rows.into_iter().collect(),
    }
}

/// Create a [`Footer`] from rows.
pub fn footer<W>(rows: impl IntoIterator<Item = Row<W>>) -> Footer<W> {
    let rows = rows.into_iter().collect();
    Footer { rows }
}

/// Create a [`Row`] from cells.
pub fn row<W>(cells: impl IntoIterator<Item = Cell<W>>) -> Row<W> {
    Row {
        cells: cells.into_iter().collect(),
        border: true,
        selected: false,
    }
}

/// Create a body [`Cell`].
pub fn cell<W>(content: W) -> Cell<W> {
    Cell {
        content,
        kind: cell::Kind::Body,
        span: 1,
        width: Shrink,
        height: Shrink,
        padding: Padding::from(8.0),
        align_x: Horizontal::Left,
        align_y: Vertical::Center,
    }
}

/// Create a header [`Cell`].
pub fn head<W>(content: W) -> Cell<W> {
    cell(content)
        .kind(cell::Kind::Head)
        .height(40.0)
        .padding([0., 8.])
}

/// Create a [`Caption`].
pub fn caption<W>(content: W) -> Caption<W> {
    Caption { content }
}

impl<W> Table<W> {
    /// Create a table from table child slots.
    pub fn new(children: impl IntoIterator<Item = W>) -> Self {
        Self {
            children: children.into_iter().collect(),
            width: Fill,
        }
    }

    /// Set the table width.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }
}

impl<W> Row<W> {
    /// Tint the row with Nova's selected background.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Set whether the row draws a bottom separator.
    pub fn border(mut self, border: bool) -> Self {
        self.border = border;
        self
    }
}

impl<W> Cell<W> {
    /// Number of adjacent tracks occupied in a shared grid.
    pub fn span(mut self, columns: usize) -> Self {
        self.span = columns.max(1);
        self
    }

    /// Set the cell width.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Set the cell height.
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    /// Set the cell padding.
    pub fn padding(mut self, padding: impl Into<icedcn_core::Padding>) -> Self {
        let padding: icedcn_core::Padding = padding.into();
        self.padding = padding.into();
        self
    }

    /// Set the horizontal alignment of the cell content.
    pub fn align_x(mut self, alignment: impl Into<Horizontal>) -> Self {
        self.align_x = alignment.into();
        self
    }

    /// Set the vertical alignment of the cell content.
    pub fn align_y(mut self, alignment: impl Into<Vertical>) -> Self {
        self.align_y = alignment.into();
        self
    }

    fn kind(mut self, kind: cell::Kind) -> Self {
        self.kind = kind;
        self
    }
}

/// A mixed row retains cell layout and styling while giving the contents one type.
#[doc(hidden)]
#[macro_export]
macro_rules! __table_row {
    () => { $crate::table::row::<$crate::View<'_, _>>([]) };
    ($($cell:expr),+ $(,)?) => {
        $crate::table::row([$($crate::table::Cell::into_slot($cell)),+])
    };
}

pub use crate::__table_row as row;

/// Stack different table sections, such as a grid and a caption.
#[macro_export]
macro_rules! table {
    () => { $crate::table::<$crate::View<'_, _>>([]) };
    ($($section:expr),+ $(,)?) => {
        $crate::table([$($crate::View::from($section)),+])
    };
}

impl<W> Cell<W> {
    #[doc(hidden)]
    pub fn into_slot<'a, Message>(self) -> Cell<View<'a, Message>>
    where
        W: Into<View<'a, Message>>,
    {
        let Cell {
            content,
            kind,
            span,
            width,
            height,
            padding,
            align_x,
            align_y,
        } = self;
        Cell {
            content: content.into(),
            kind,
            span,
            width,
            height,
            padding,
            align_x,
            align_y,
        }
    }
}

impl<W> Row<W> {
    fn into_slots<'a, Message>(self) -> Row<View<'a, Message>>
    where
        W: Into<View<'a, Message>>,
    {
        Row {
            cells: self.cells.into_iter().map(Cell::into_slot).collect(),
            border: self.border,
            selected: self.selected,
        }
    }
}

fn rows<'a, Message: 'a, W: Into<View<'a, Message>>>(
    rows: Vec<Row<W>>,
    footer: bool,
) -> Vec<Row<View<'a, Message>>> {
    let style = Inherited::default().with_weight(Weight::Medium);
    rows.into_iter()
        .map(|row| {
            let mut row = row.into_slots();
            if footer {
                row.inherit(&style);
            }
            row
        })
        .collect()
}

crate::compose::from_list!(Table { children, width });

impl<'a, Message: 'a> Compose<Message> for Table<View<'a, Message>> {
    fn inherit(&mut self, from: &Inherited) {
        for child in &mut self.children {
            child.inherit(from);
        }
    }

    fn compose<'b>(self: Box<Self>) -> iced_core::Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
    {
        let Table { children, width } = *self;

        scrollable(column(children).spacing(0).width(Fill))
            .direction(Direction::Horizontal(scrollbar()))
            .visibility(Visibility::Scroll)
            .focus_group()
            .width(width)
            .into()
    }
}

crate::compose::from_slots!([W] Header<W>, |header| Header { rows: rows(header.rows,false) });

impl<'a, Message: 'a> Compose<Message> for Header<View<'a, Message>> {
    fn inherit(&mut self, from: &Inherited) {
        for child in &mut self.rows {
            child.inherit(from);
        }
    }

    fn compose<'b>(self: Box<Self>) -> iced_core::Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
    {
        let Header { rows } = *self;
        let rows = rows.into_iter().map(View::from);

        column(rows).spacing(0).width(Fill).into()
    }
}

crate::compose::from_slots!([W] Body<W>, |body| Body { rows: rows(body.rows,false) });

impl<'a, Message: 'a> Compose<Message> for Body<View<'a, Message>> {
    fn inherit(&mut self, from: &Inherited) {
        for child in &mut self.rows {
            child.inherit(from);
        }
    }

    fn compose<'b>(self: Box<Self>) -> iced_core::Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
    {
        let Body { mut rows } = *self;

        if let Some(last) = rows.last_mut() {
            last.border = false;
        }

        let rows = rows.into_iter().map(View::from);

        column(rows).spacing(0).width(Fill).into()
    }
}

crate::compose::from_slots!([W] Footer<W>, |footer| Footer { rows: rows(footer.rows,true) });

impl<'a, Message: 'a> Compose<Message> for Footer<View<'a, Message>> {
    fn inherit(&mut self, from: &Inherited) {
        for child in &mut self.rows {
            child.inherit(from);
        }
    }

    fn compose<'b>(self: Box<Self>) -> iced_core::Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
    {
        let Footer { mut rows } = *self;

        if let Some(last) = rows.last_mut() {
            last.border = false;
        }

        let rows = rows.into_iter().map(View::from);
        let content = column(rows).spacing(0).width(Fill);

        column([
            separator(),
            View::from(container(content).width(Fill).style(footer_style)),
        ])
        .spacing(0)
        .width(Fill)
        .into()
    }
}

crate::compose::from_slots!([W] Row<W>, |row| row.into_slots());

impl<'a, Message: 'a> Compose<Message> for Row<View<'a, Message>> {
    fn inherit(&mut self, from: &Inherited) {
        for child in &mut self.cells {
            child.inherit(from);
        }
    }

    fn compose<'b>(self: Box<Self>) -> iced_core::Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
    {
        let Row {
            cells,
            border,
            selected,
        } = *self;
        let cells = cells.into_iter().map(View::from);
        let row = crate::Row::with_children(cells)
            .align_y(iced_core::Alignment::Center)
            .width(Fill);

        let row: View<'_, Message> = if selected {
            container(row)
                .width(Fill)
                .style(|theme: &Theme| Style {
                    background: Some(theme.muted.base.into()),
                    ..Style::default()
                })
                .into()
        } else {
            row.into()
        };
        if border {
            column([row, separator()]).spacing(0).width(Fill).into()
        } else {
            row.compose()
        }
    }
}

crate::compose::from_slots!([W] Cell<W>, |cell| cell.into_slot());

impl<'a, Message: 'a> Compose<Message> for Cell<View<'a, Message>> {
    fn inherit(&mut self, from: &Inherited) {
        self.content.inherit(from);
    }

    fn compose<'b>(self: Box<Self>) -> iced_core::Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
    {
        let Cell {
            mut content,
            kind,
            span: _,
            width,
            height,
            padding,
            align_x,
            align_y,
        } = *self;

        let mut inherited = Inherited::default().with_size(Size::Default);
        if kind == cell::Kind::Head {
            inherited = inherited.with_weight(Weight::Medium);
        }
        content.inherit(&inherited);

        container(content)
            .padding(padding)
            .width(width)
            .height(height)
            .align_x(align_x)
            .align_y(align_y)
            .into()
    }
}

crate::compose::from_child!(Caption {});

impl<'a, Message: 'a> Compose<Message> for Caption<View<'a, Message>> {
    fn inherit(&mut self, from: &Inherited) {
        self.content.inherit(from);
    }

    fn compose<'b>(self: Box<Self>) -> iced_core::Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
    {
        let Caption { mut content } = *self;
        content.inherit(&Inherited::default().with_size(Size::Default));

        container(content)
            .padding(Padding::ZERO.top(16.0))
            .width(Fill)
            .align_x(Horizontal::Center)
            .style(caption_style)
            .into()
    }
}

fn separator_style() -> rule::StyleFn<'static, Theme> {
    Box::new(|theme| rule::Style {
        background: theme.neutral.border.into(),
        ..rule::Style::default()
    })
}

fn separator<'a, Message: 'a>() -> View<'a, Message> {
    let line: iced_core::Element<'a, Message, Theme, Renderer> =
        rule::horizontal(1).style(separator_style()).into();

    View::from(line)
}

fn footer_style(theme: &Theme) -> Style {
    Style {
        background: Some(theme.muted.base.alpha(0.5).into()),
        border: Border::default(),
        ..Style::default()
    }
}

fn caption_style(theme: &Theme) -> Style {
    Style {
        text_color: Some(theme.muted.foreground),
        ..Style::default()
    }
}
