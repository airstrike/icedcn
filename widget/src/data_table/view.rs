use super::{Event, Table, keyed};
use crate::compose::View;
use crate::icon::Icon;
use crate::scrollable::{Direction, Visibility, scrollbar};
use crate::table::Track;
use crate::{
    Size, button, checkbox, column, container, dropdown_menu, input, menu::item, row, scrollable,
    table, text,
};
use iced_core::Length::Fill;
use iced_core::alignment::Horizontal;
use iced_widget::Widget as _;
use iced_widget::keyed_column;
use icedcn_core::theme::container::Style;
use icedcn_core::{Border, Theme};
use std::collections::BTreeSet;

// Keep transient interaction state with the exact owner of a pending gesture.
// The header checkbox acts on a set of rows, independent of their display order.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Target<K, I> {
    Header,
    Page(BTreeSet<K>),
    Heading(I),
    ActionsHeading,
    Row(K),
    Selection(K),
    Cell(K, I),
    Actions(K),
    Empty,
}

fn border(t: &Theme) -> Style {
    Style {
        border: Border {
            color: t.neutral.border,
            width: 1.,
            radius: 8.into(),
        },
        ..Style::default()
    }
}
impl<'a, T: 'a, K, M, I> Table<'a, T, K, M, I>
where
    K: Ord + Clone + 'static,
    M: Clone + 'static,
    I: Ord + Clone + 'static,
{
    pub(super) fn body(
        &self,
        value: &keyed::Value<K, I>,
        filtered: &[usize],
        filtered_selected: usize,
        mobile: bool,
    ) -> View<'a, Event<K, M, I>> {
        let toggles: Vec<_> = self
            .columns
            .iter()
            .map(|c| (c.id.clone(), c.label.clone(), !value.hidden.contains(&c.id)))
            .collect();
        let inherited = self.inherited;
        let columns = dropdown_menu(
            |m| {
                m.trigger(
                    button!["Columns", Icon::Chevron.boxed()]
                        .style(button::Outline)
                        .has_popup(true),
                )
            },
            move |_| {
                keyed_column(toggles.iter().map(|(id, label, shown)| {
                    let mut item = View::from(item::checkbox(label.clone(), *shown, |show| {
                        Event::Visible(id.clone(), show)
                    }));
                    item.inherit(&inherited);
                    (id.clone(), item.compose())
                }))
                .width(Fill)
            },
        )
        .align(dropdown_menu::Align::End);
        let mut toolbar = row![];
        if let Some((placeholder, _)) = &self.filter {
            let field = container(
                input(*placeholder)
                    .text_size(if mobile { 16. } else { 14. })
                    .value(value.query.clone())
                    .on_input(Event::Filter)
                    .width(Fill),
            )
            .width(Fill.max(384));
            toolbar = toolbar.push(container(field).width(Fill).into());
        } else {
            toolbar = toolbar.push(crate::space::horizontal().into());
        }
        toolbar = toolbar.push(columns.into()).width(Fill);

        let cols: Vec<_> = self
            .columns
            .iter()
            .filter(|c| !value.hidden.contains(&c.id))
            .collect();
        let page = self.page(value, filtered);
        let keys: Vec<_> = page.iter().map(|&i| (self.key)(&self.records[i])).collect();
        let mut row_keys = vec![Target::Header];
        let mut cell_keys = Vec::new();
        let mut heads = Vec::new();
        if self.selectable {
            cell_keys.push(Target::Page(keys.iter().cloned().collect()));
            let count = keys
                .iter()
                .filter(|key| value.selected.contains(*key))
                .count();
            let selection = if count == 0 {
                checkbox::State::Unchecked
            } else if count == page.len() {
                checkbox::State::Checked
            } else {
                checkbox::State::Indeterminate
            };
            heads.push(
                table::head(View::from(
                    checkbox()
                        .checked(selection)
                        .on_checked_change(Event::PageSelection),
                ))
                .padding([0., 0., 0., 8.])
                .height(39.),
            );
        }
        for col in &cols {
            cell_keys.push(Target::Heading(col.id.clone()));
            let head = if col.compare.is_some() {
                table::head(View::from(
                    button![col.label.clone(), Icon::Sort.boxed()]
                        .style(button::Ghost)
                        .on_press(Event::Sort(col.id.clone())),
                ))
            } else {
                table::head(View::from(col.label.clone()))
            };
            heads.push(head.align_x(col.align).padding([0., 8.]).height(39.));
        }
        if self.actions.is_some() {
            cell_keys.push(Target::ActionsHeading);
            heads.push(table::head(View::from("")).height(39.));
        }
        let tracks = heads.len().max(1);
        let mut rows = Vec::new();
        for (&i, key) in page.iter().zip(keys) {
            let record = &self.records[i];
            let checked = self.selectable && value.selected.contains(&key);
            let mut cells = Vec::new();
            if self.selectable {
                cell_keys.push(Target::Selection(key.clone()));
                let selected = key.clone();
                cells.push(
                    table::cell(View::from(
                        checkbox()
                            .checked(checked)
                            .on_checked_change(move |s| Event::Select(selected.clone(), s)),
                    ))
                    .padding([8., 0., 8., 8.]),
                );
            }
            for col in &cols {
                cell_keys.push(Target::Cell(key.clone(), col.id.clone()));
                cells.push(table::cell((col.cell)(record).map(Event::App)).align_x(col.align));
            }
            if let Some(render) = &self.actions {
                cell_keys.push(Target::Actions(key.clone()));
                let render = render.clone();
                let actions = dropdown_menu(
                    |m| {
                        m.trigger(
                            button(Icon::More.boxed())
                                .square()
                                .size(Size::Xs)
                                .style(button::Ghost)
                                .has_popup(true),
                        )
                    },
                    move |_| render(record).map(Event::App),
                )
                .align(dropdown_menu::Align::End)
                .width(160);
                cells.push(table::cell(View::from(actions)));
            }
            row_keys.push(Target::Row(key));
            rows.push(table::row(cells).selected(checked));
        }
        if rows.is_empty() {
            row_keys.push(Target::Empty);
            cell_keys.push(Target::Empty);
            rows.push(table::row([table::cell(View::from("No results."))
                .span(tracks)
                .height(96)
                .align_x(Horizontal::Center)]));
        }
        let grid = table::grid(std::iter::repeat_n(Track::Auto, tracks))
            .header(table::header([table::row(heads)]))
            .body(table::body(rows))
            .keyed(row_keys, cell_keys);
        let overflow = Direction::Horizontal(scrollbar());
        let body = container(
            scrollable(grid)
                .direction(overflow)
                .visibility(Visibility::Scroll)
                .width(Fill),
        )
        .padding(1)
        .width(Fill)
        .clip(true)
        .style(border);
        let mut footer = row![];
        if self.selectable {
            footer = footer.push(
                text::muted(format!(
                    "{filtered_selected} of {} row(s) selected.",
                    filtered.len()
                ))
                .size(14.)
                .width(Fill)
                .into(),
            );
        } else {
            footer = footer.push(crate::space::horizontal().into());
        }
        for (label, target, disabled) in [
            ("Previous", value.page.saturating_sub(1), value.page == 0),
            (
                "Next",
                value.page.saturating_add(1),
                value.page >= filtered.len().saturating_sub(1) / self.page_size,
            ),
        ] {
            footer = footer.push(
                button(label)
                    .size(Size::Sm)
                    .style(button::Outline)
                    .disabled(disabled)
                    .on_press(Event::Page(target))
                    .into(),
            );
        }
        column![toolbar, body, footer.width(Fill).spacing(8)]
            .padding([16., 0.])
            .spacing(16)
            .width(Fill)
            .into()
    }
}
