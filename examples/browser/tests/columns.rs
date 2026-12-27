//! Stable column identity across translations and changes in display order.
use data_table::{Order, Value, keyed};
use iced::Size;
use iced::event::Status;
use iced::keyboard::key::Named;
use iced_test::core::Settings;
use iced_test::{Selector, Simulator, selector, simulator};
use iced_widget::core::widget::Operation;
use iced_widget::core::widget::operation::{self, Outcome, focusable};
use icedcn::widget::{data_table, menu, text};
use icedcn::{Element, Theme};
use std::borrow::Cow;
use std::collections::BTreeSet;
use std::convert;

struct Stock {
    sku: u8,
    units: [u8; 2],
}

const STOCK: &[Stock] = &[
    Stock {
        sku: 1,
        units: [7, 12],
    },
    Stock {
        sku: 2,
        units: [2, 30],
    },
    Stock {
        sku: 3,
        units: [11, 4],
    },
];

#[test]
fn legacy_selection_alone_infers_the_value_type() {
    let mut value = Value::default();
    value.selected.insert(2_u8);
    assert_eq!(value.selected.len(), 1);
}

#[test]
fn legacy_constructor_arities_and_static_sort_keys_still_work() {
    let column: data_table::Column<'_, Stock, ()> =
        data_table::column::<Stock, (), _>("Units", |row| text::small(row.units[0].to_string()))
            .sort_by(|a, b| a.units[0].cmp(&b.units[0]));
    let table: data_table::Table<'_, Stock, u8, ()> =
        data_table::<Stock, u8, ()>(STOCK, |row| row.sku, [column]).default_value(Value {
            sort: Some(("Units", Order::Ascending)),
            ..Value::default()
        });
    let mut ui: Simulator<'_, (), Theme> = Simulator::with_size(
        Settings::default(),
        Size::new(500., 400.),
        Element::from(table),
    );
    assert!(ui.find("2").unwrap().bounds().y < ui.find("7").unwrap().bounds().y);
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Id(String);

fn warehouse(slot: usize) -> Id {
    Id(format!("warehouse-{slot}"))
}

type Reading = keyed::Value<u8, Id>;
type Report<'a> = data_table::Table<'a, Stock, u8, Reading, Id>;
type Ui<'a> = Simulator<'a, Reading, Theme>;

fn report<const N: usize>(slots: [usize; N], label: &str) -> Report<'_> {
    let columns = slots.map(|slot| {
        let title = match slot {
            0 => Cow::Borrowed(label),
            _ => Cow::Owned(label.to_owned()),
        };
        keyed::column(warehouse(slot), title, move |row: &Stock| {
            text::small(row.units[slot].to_string())
        })
        .sort_by(move |a, b| a.units[slot].cmp(&b.units[slot]))
    });
    data_table::keyed(STOCK, |row| row.sku, columns)
        .unwrap()
        .on_value_change(convert::identity)
}

fn open(report: Report<'_>) -> Ui<'_> {
    Simulator::with_size(
        Settings::default(),
        Size::new(500., 400.),
        Element::from(report),
    )
}

fn changed(ui: &mut Ui<'_>) -> Reading {
    let mut messages = ui.drain();
    let value = messages.next().expect("one proposal per action");
    assert_eq!(messages.next(), None);
    value
}

fn tab<M: 'static>(ui: &mut Simulator<'_, M, Theme>, stops: usize) {
    for _ in 0..stops {
        let mut next = focusable::focus_next::<()>();
        ui.operate(&mut next);
        if let Outcome::Chain(mut step) = next.finish() {
            ui.operate(step.as_mut());
        }
    }
}

fn point(ui: &mut Ui<'_>, label: &str, index: usize) {
    let mut find = label.find_all();
    ui.operate(&mut operation::black_box(&mut find));
    let Outcome::Some(headings) = find.finish() else {
        panic!("missing repeated heading {label}");
    };
    assert_eq!(headings.len(), 2);
    assert!(headings[0].bounds().x < headings[1].bounds().x);
    ui.point_at(headings[index].bounds().center());
}

fn heading(ui: &mut Ui<'_>, label: &str, index: usize) -> Reading {
    point(ui, label, index);
    ui.simulate(simulator::click());
    changed(ui)
}

fn toggle(ui: &mut Ui<'_>, edge: Named) -> Reading {
    ui.click("Columns").unwrap();
    ui.draw(&Theme::light());
    ui.tap_key(edge);
    ui.tap_key(Named::Enter);
    changed(ui)
}

fn ordered(ui: &mut Ui<'_>, cells: [&str; 3]) {
    let [a, b, c] = cells.map(|cell| ui.find(cell).unwrap().bounds().y);
    assert!(a < b && b < c, "expected {cells:?} in that order");
}

#[test]
fn moving_a_column_during_a_press_does_not_order_its_replacement() {
    let mut ui = open(report([0, 1], "Units"));
    point(&mut ui, "Units", 0);
    ui.simulate(simulator::click().take(1));
    let mut ui = ui.rebuild(Element::from(report([1, 0], "Units")));
    point(&mut ui, "Units", 0);
    ui.simulate(simulator::click().skip(1));
    assert_eq!(ui.drain().next(), None);
    assert_eq!(
        heading(&mut ui, "Units", 0).sort,
        Some((warehouse(1), Order::Ascending))
    );
}

#[test]
fn enter_follows_the_focused_heading_through_a_swap_and_translation() {
    let mut ui = open(report([0, 1], "Units"));
    tab(&mut ui, 2); // Columns, first heading
    let mut ui = ui.rebuild(Element::from(report([1, 0], "Unités")));
    ui.tap_key(Named::Enter);
    assert_eq!(
        changed(&mut ui).sort,
        Some((warehouse(0), Order::Ascending))
    );
}

#[test]
fn hiding_or_removing_a_heading_drops_its_press_and_focus() {
    let hidden = report([0, 1], "Units").value(Reading {
        hidden: [warehouse(0)].into(),
        ..Reading::default()
    });
    for replacement in [hidden, report([1], "Units")] {
        let mut ui = open(report([0, 1], "Units"));
        point(&mut ui, "Units", 0);
        ui.simulate(simulator::click().take(1));
        let mut ui = ui.rebuild(Element::from(replacement));
        let remaining = ui.find("Units").unwrap().bounds().center();
        ui.point_at(remaining);
        ui.simulate(simulator::click().skip(1));
        ui.tap_key(Named::Enter);
        assert_eq!(ui.drain().next(), None);
        ui.simulate(simulator::click());
        assert_eq!(
            changed(&mut ui).sort,
            Some((warehouse(1), Order::Ascending))
        );
    }
}

#[test]
fn an_open_columns_menu_keeps_focus_on_the_hidden_column_across_a_swap() {
    let mut ui = open(report([0, 1], "Units").default_value(Reading {
        hidden: [warehouse(0)].into(),
        ..Reading::default()
    }));
    ui.click("Columns").unwrap();
    ui.draw(&Theme::light());
    ui.tap_key(Named::Home);
    let mut ui = ui.rebuild(Element::from(report([1, 0], "Unités")));
    ui.draw(&Theme::light());
    ui.tap_key(Named::Enter);
    assert!(changed(&mut ui).hidden.is_empty());
}

fn selectable(order_by: Option<usize>) -> Report<'static> {
    report([0, 1], "Units")
        .selectable(true)
        .page_size(2)
        .value(Reading {
            sort: order_by.map(|slot| (warehouse(slot), Order::Ascending)),
            ..Reading::default()
        })
}

#[test]
fn held_space_on_page_selection_survives_reordering_but_not_a_change_of_members() {
    let mut ui = open(selectable(None));
    tab(&mut ui, 2); // Columns, page checkbox
    ui.simulate([simulator::press_key(Named::Space, None)]);
    let mut ui = ui.rebuild(Element::from(selectable(Some(0)))); // [1, 2] to [2, 1]
    ui.simulate([simulator::release_key(Named::Space)]);
    assert_eq!(changed(&mut ui).selected, BTreeSet::from([1, 2]));

    let pressed = ui.simulate([simulator::press_key(Named::Space, None)]);
    assert_eq!(pressed, [Status::Captured]);
    let mut ui = ui.rebuild(Element::from(selectable(Some(1)))); // [2, 1] to [3, 1]
    ui.find("11").unwrap();
    ui.simulate([simulator::release_key(Named::Space)]);
    assert_eq!(ui.drain().next(), None);
}

#[test]
fn releasing_over_a_replacement_row_keeps_focus_on_the_original_sku() {
    let mut ui = open(selectable(None));
    tab(&mut ui, 5); // Columns, page checkbox, two headings, first row checkbox
    let checkbox = ui.find(selector::is_focused()).unwrap().bounds();
    ui.point_at(checkbox.center());
    ui.simulate(simulator::click().take(1));
    let mut ui = ui.rebuild(Element::from(selectable(Some(0))));
    ui.simulate(simulator::click().skip(1));
    assert_eq!(ui.drain().next(), None);
    ui.tap_key(Named::Space);
    assert_eq!(changed(&mut ui).selected, BTreeSet::from([1]));
}

#[test]
fn an_open_action_menu_follows_its_sku_when_a_row_is_inserted() {
    fn inventory(rows: &[Stock]) -> Element<'_, u8, Theme> {
        let sku = data_table::column("SKU", |row: &Stock| text::small(row.sku.to_string()));
        data_table(rows, |row| row.sku, [sku])
            .actions(|row| menu::item("Inspect").on_select(row.sku))
            .into()
    }

    let mut ui = Simulator::new(inventory(&STOCK[1..]));
    tab(&mut ui, 2); // Columns, first row actions
    ui.tap_key(Named::Enter);
    ui.draw(&Theme::light());
    ui.find("Inspect").unwrap();
    let mut ui = ui.rebuild(inventory(STOCK));
    ui.draw(&Theme::light());
    ui.click("Inspect").unwrap();
    assert_eq!(ui.drain().collect::<Vec<_>>(), [2]);
}

#[test]
fn duplicate_headings_keep_independent_sort_and_visibility_through_refresh() {
    let translated = String::from("Unités");
    let mut ui = open(report([0, 1], "Units"));
    assert_eq!(
        heading(&mut ui, "Units", 0).sort,
        Some((warehouse(0), Order::Ascending))
    );
    ordered(&mut ui, ["2", "7", "11"]);
    assert_eq!(
        heading(&mut ui, "Units", 1).sort,
        Some((warehouse(1), Order::Ascending))
    );
    ordered(&mut ui, ["4", "12", "30"]);

    let hidden = toggle(&mut ui, Named::End);
    assert_eq!(hidden.hidden, BTreeSet::from([warehouse(1)]));
    assert_eq!(hidden.sort, Some((warehouse(1), Order::Ascending)));
    // Apply the menu overlay's change with the same columns before relabeling.
    let mut ui = ui.rebuild(Element::from(report([0, 1], "Units")));
    assert!(ui.find("4").is_err());
    ordered(&mut ui, ["11", "7", "2"]);

    let mut ui = ui.rebuild(Element::from(report([1, 0], &translated)));
    assert!(ui.find("Units").is_err());
    assert!(ui.find("4").is_err());
    ordered(&mut ui, ["11", "7", "2"]);
    assert!(toggle(&mut ui, Named::Home).hidden.is_empty());
    let mut ui = ui.rebuild(Element::from(report([1, 0], &translated)));
    assert_eq!(
        heading(&mut ui, &translated, 0).sort,
        Some((warehouse(1), Order::Descending))
    );
    ordered(&mut ui, ["30", "12", "4"]);
    assert_eq!(
        toggle(&mut ui, Named::End).hidden,
        BTreeSet::from([warehouse(0)])
    );
    let mut ui = ui.rebuild(Element::from(report([1, 0], &translated)));
    assert!(ui.find("7").is_err());
    ordered(&mut ui, ["30", "12", "4"]);
}

#[test]
fn a_controlled_table_proposes_the_full_change_and_waits_for_acceptance() {
    let value = Reading {
        sort: Some((warehouse(0), Order::Ascending)),
        selected: [3].into(),
        ..Reading::default()
    };
    let mut ui = open(report([0, 1], "Units").value(value.clone()));
    let proposed = heading(&mut ui, "Units", 1);
    assert_eq!(
        proposed,
        Reading {
            sort: Some((warehouse(1), Order::Ascending)),
            ..value.clone()
        }
    );
    ordered(&mut ui, ["2", "7", "11"]);
    assert_eq!(
        toggle(&mut ui, Named::Home),
        Reading {
            hidden: [warehouse(0)].into(),
            ..value
        }
    );
    ordered(&mut ui, ["2", "7", "11"]);
    let mut ui = ui.rebuild(Element::from(report([1, 0], "Count").value(proposed)));
    ordered(&mut ui, ["4", "12", "30"]);
}

#[test]
fn missing_keys_in_uncontrolled_defaults_never_match_display_text() {
    let stale = Id("Units".into());
    let mut ui = open(report([0, 1], "Units").default_value(Reading {
        sort: Some((stale.clone(), Order::Ascending)),
        hidden: [stale].into(),
        selected: [2].into(),
        ..Reading::default()
    }));
    ordered(&mut ui, ["7", "2", "11"]);
    let changed = heading(&mut ui, "Units", 0);
    assert_eq!(changed.sort, Some((warehouse(0), Order::Ascending)));
    assert_eq!(changed.selected, BTreeSet::from([2]));
    ordered(&mut ui, ["2", "7", "11"]);
}

#[test]
fn different_labels_cannot_disambiguate_a_repeated_id() {
    let columns = ["North", "South"].map(|label| {
        keyed::column(warehouse(0), label, |row: &Stock| {
            text::small(row.sku.to_string())
        })
    });
    let table = data_table::keyed::<Stock, u8, (), Id>(STOCK, |row| row.sku, columns);
    assert!(matches!(table, Err(keyed::Duplicate)));
}

#[test]
fn borrowed_storage_keys_use_the_same_sort_cycle() {
    let key = String::from("amount");
    let ascending = Order::next(None, key.as_str());
    assert_eq!(ascending, Order::Ascending);
    let descending = Order::next(Some((key.as_str(), ascending)), "amount");
    assert_eq!(descending, Order::Descending);
    assert_eq!(
        Order::next(Some(("amount", descending)), "amount"),
        ascending
    );
    assert_eq!(Order::next(Some(("amount", ascending)), "count"), ascending);
}
