//! Columns whose labels may repeat or change independently of their IDs.

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::error::Error;
use std::fmt;

use iced_core::alignment::Horizontal;

use super::{Column, Order};
use crate::compose::View;

/// Two or more columns in the same table have the same ID.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Duplicate;

impl fmt::Display for Duplicate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("column IDs must be unique within a table")
    }
}

impl Error for Duplicate {}

/// The complete table value, keyed by row keys `K` and column IDs `I`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Value<K: Ord, I: Ord> {
    /// Filter input before trimming.
    pub query: String,
    /// A hidden column can still order the rows. A missing column has no effect.
    pub sort: Option<(I, Order)>,
    /// Column IDs hidden from the header and body.
    pub hidden: BTreeSet<I>,
    /// Selected row keys across pages and filters.
    pub selected: BTreeSet<K>,
    /// Zero-based page of the filtered and sorted records.
    pub page: usize,
}

impl<K: Ord, I: Ord> Default for Value<K, I> {
    fn default() -> Self {
        Self {
            query: String::new(),
            sort: None,
            hidden: BTreeSet::new(),
            selected: BTreeSet::new(),
            page: 0,
        }
    }
}

#[doc(hidden)]
pub struct State<K: Ord, I: Ord> {
    pub(super) value: Option<Value<K, I>>,
    pub(super) filtered: Vec<usize>,
    pub(super) selected_count: usize,
    pub(super) mobile: bool,
}

impl<K: Ord, I: Ord> Default for State<K, I> {
    fn default() -> Self {
        Self {
            value: None,
            filtered: Vec::new(),
            selected_count: 0,
            mobile: false,
        }
    }
}

/// Define a column with a stable ID and a borrowed or owned display label.
/// Use the same ID across changes to the label or column position.
pub fn column<'a, T, M, C, I>(
    id: I,
    label: impl Into<Cow<'a, str>>,
    cell: impl Fn(&'a T) -> C + 'a,
) -> Column<'a, T, M, I>
where
    C: Into<View<'a, M>>,
{
    Column {
        id,
        label: label.into(),
        cell: Box::new(move |row| cell(row).into()),
        compare: None,
        align: Horizontal::Left,
    }
}
