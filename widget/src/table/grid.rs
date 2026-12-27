//! Shared tracks for invoice and data tables. The first layout pass measures
//! intrinsic columns across all row groups. The second lays out each cell
//! against its final (possibly spanning) column width.
use super::{Body, Footer, Header, Row};
use crate::animation::cubic_bezier;
use crate::compose::{Compose, Inherited, View};
use iced_core::animation::Easing;
use iced_core::time::{Duration, Instant};
use iced_core::widget::tree;
use iced_core::widget::{Meta, Operation, Tree};
use iced_core::{Animation, window};
use iced_core::{
    Element, Event, Layout, Length, Rectangle, Renderer as _, Shell, Size, Vector, Widget, layout,
    mouse, overlay, renderer,
};
use iced_widget::Renderer;
use icedcn_core::Theme;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Track {
    Auto,
    Fixed(f32),
    Flex(u16),
}

pub struct Grid<W, K = ()> {
    tracks: Vec<Track>,
    groups: Vec<(Kind, Vec<Row<W>>)>,
    ruled: bool,
    keys: Option<Box<Keys<K>>>,
}
struct Keys<K> {
    rows: Vec<K>,
    cells: Vec<K>,
}
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Header,
    Body,
    Footer,
}
pub fn grid<W>(tracks: impl IntoIterator<Item = Track>) -> Grid<W> {
    Grid {
        tracks: tracks.into_iter().collect(),
        groups: Vec::new(),
        ruled: false,
        keys: None,
    }
}
impl<W> Grid<W> {
    /// Static article tables have column rules and alternating body rows.
    pub(crate) fn ruled(mut self) -> Self {
        self.ruled = true;
        self
    }

    pub fn header(mut self, group: Header<W>) -> Self {
        self.groups.push((Kind::Header, group.rows));
        self
    }
    pub fn body(mut self, group: Body<W>) -> Self {
        self.groups.push((Kind::Body, group.rows));
        self
    }
    pub fn footer(mut self, group: Footer<W>) -> Self {
        self.groups.push((Kind::Footer, group.rows));
        self
    }
    fn into_slots<'a, Message: 'a, K>(self, keys: Option<Keys<K>>) -> Grid<View<'a, Message>, K>
    where
        W: Into<View<'a, Message>>,
    {
        Grid {
            tracks: self.tracks,
            groups: self
                .groups
                .into_iter()
                .map(|(kind, rows)| (kind, super::rows(rows, kind == Kind::Footer)))
                .collect(),
            ruled: self.ruled,
            keys: keys.map(Box::new),
        }
    }
}

crate::compose::from_slots!([W] Grid<W>, |grid| grid.into_slots::<_, ()>(None));

impl<'a, Message: 'a> Grid<View<'a, Message>> {
    /// Keys follow the rows and their flattened cells in display order, including headers.
    pub(crate) fn keyed<K: Ord + Clone + 'static>(
        self,
        row_keys: Vec<K>,
        cell_keys: Vec<K>,
    ) -> View<'a, Message> {
        View::new(self.into_slots(Some(Keys {
            rows: row_keys,
            cells: cell_keys,
        })))
    }
}

impl<'a, Message: 'a, K: Ord + Clone + 'static> Compose<Message> for Grid<View<'a, Message>, K> {
    fn inherit(&mut self, from: &Inherited) {
        for (_, rows) in &mut self.groups {
            for row in rows {
                for cell in &mut row.cells {
                    cell.content.inherit(from);
                }
            }
        }
    }
    fn compose<'b>(self: Box<Self>) -> Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
    {
        let mut cells = Vec::new();
        let mut rows = Vec::new();
        let mut spans = Vec::new();
        let mut tracks = self.tracks;
        let mut preferred = Vec::<f32>::new();
        for (kind, group) in self.groups {
            let count = group.len();
            for (index, row) in group.into_iter().enumerate() {
                let start = cells.len();
                let mut col = 0;
                for mut cell in row.cells {
                    let span = cell.span;
                    if span == 1
                        && let Length::Fixed(width) = cell.width
                    {
                        preferred.resize(preferred.len().max(col + 1), 0.);
                        preferred[col] = preferred[col].max(width);
                    }
                    spans.push((col, span));
                    col += span;
                    cell.width = Length::Fill;
                    cells.push(Element::from(cell));
                }
                tracks.resize(tracks.len().max(col), Track::Auto);
                rows.push(Line {
                    first: start,
                    end: cells.len(),
                    selected: row.selected || self.ruled && kind == Kind::Body && index % 2 == 1,
                    kind,
                    border: row.border && (kind == Kind::Header || index + 1 < count),
                    top: kind == Kind::Footer && index == 0,
                });
            }
        }
        if let Some(keys) = &self.keys {
            assert_eq!(keys.rows.len(), rows.len(), "each grid row has one key");
            assert_eq!(keys.cells.len(), cells.len(), "each grid cell has one key");
        }
        LayoutGrid {
            cells,
            spans,
            rows,
            preferred,
            tracks,
            ruled: self.ruled,
            keys: self.keys,
        }
        ._boxed()
    }
}
struct Line {
    first: usize,
    end: usize,
    kind: Kind,
    selected: bool,
    border: bool,
    top: bool,
}
struct LayoutGrid<W, K> {
    cells: Vec<W>,
    spans: Vec<(usize, usize)>,
    rows: Vec<Line>,
    preferred: Vec<f32>,
    tracks: Vec<Track>,
    ruled: bool,
    keys: Option<Box<Keys<K>>>,
}
struct State<K> {
    surfaces: Vec<Surface>,
    rows: Vec<Option<K>>,
    cells: Vec<Option<K>>,
}
struct Surface {
    tint: Animation<f32>,
    now: Instant,
    hovered: bool,
}

impl Surface {
    fn new(alpha: f32) -> Self {
        Self {
            tint: Animation::new(alpha)
                .duration(Duration::from_millis(150))
                .easing(Easing::Custom(|t| cubic_bezier(0.4, 0.0, 0.2, 1.0, t))),
            now: Instant::now(),
            hovered: false,
        }
    }

    fn update(&mut self, alpha: f32, now: Instant) {
        self.now = now;
        if self.tint.value() != alpha {
            self.tint.go_mut(alpha, now);
        }
    }
}

impl Line {
    fn alpha(&self, hovered: bool) -> f32 {
        if self.selected {
            1.0
        } else if self.kind == Kind::Footer || hovered {
            0.5
        } else {
            0.0
        }
    }
}

// A duplicate has no unique owner on either side of a diff. Leave both copies
// unkeyed so neither can pass a press or focus to a later occurrence.
fn reconcile<K: Ord + Clone, T>(
    previous: &mut Vec<Option<K>>,
    mounted: &mut Vec<T>,
    keys: &[K],
    fresh: impl Fn(usize) -> T,
) {
    if previous
        .iter()
        .map(Option::as_ref)
        .eq(keys.iter().map(Some))
    {
        return;
    }
    let mut old: BTreeMap<K, T> = previous
        .drain(..)
        .zip(mounted.drain(..))
        .filter_map(|(key, item)| key.map(|key| (key, item)))
        .collect();
    let mut positions = BTreeMap::new();
    for (index, key) in keys.iter().enumerate() {
        if let Some(other) = positions.insert(key, index) {
            previous[other] = None;
            previous.push(None);
        } else {
            previous.push(Some(key.clone()));
        }
    }
    for (index, key) in previous.iter().enumerate() {
        mounted.push(
            key.as_ref()
                .and_then(|key| old.remove(key))
                .unwrap_or_else(|| fresh(index)),
        );
    }
}

impl<W, K> Meta for LayoutGrid<W, K> {}
impl<Message, W: Widget<Message, Theme, Renderer>, K: Ord + Clone + 'static>
    Widget<Message, Theme, Renderer> for LayoutGrid<W, K>
{
    fn tag(&self) -> tree::Tag {
        // Switching to positional children must discard even a grid keyed by ().
        if self.keys.is_some() {
            tree::Tag::of::<State<K>>()
        } else {
            tree::Tag::of::<Vec<Surface>>()
        }
    }
    fn state(&self) -> tree::State {
        tree::State::new(State::<K> {
            surfaces: Vec::new(),
            rows: Vec::new(),
            cells: Vec::new(),
        })
    }
    fn diff(&mut self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State<K>>();
        let surfaces = &mut state.surfaces;
        if let Some(keys) = &self.keys {
            reconcile(&mut state.rows, surfaces, &keys.rows, |i| {
                Surface::new(self.rows[i].alpha(false))
            });
            reconcile(&mut state.cells, &mut tree.children, &keys.cells, |i| {
                Tree::new(&self.cells[i])
            });
        } else {
            surfaces.truncate(self.rows.len());
            for row in self.rows.iter().skip(surfaces.len()) {
                surfaces.push(Surface::new(row.alpha(false)));
            }
        }
        tree::diff_children(&mut tree.children, &mut self.cells);
        let now = Instant::now();
        for (row, surface) in self.rows.iter().zip(surfaces) {
            surface.update(row.alpha(surface.hovered), now);
        }
    }
    fn size(&self) -> Size<Length> {
        // Measure the grid before stretching its caption in a horizontal scrollport.
        Size::new(Length::Fit, Length::Shrink)
    }
    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) {
        let width = limits.bounds().width;
        let mut widths: Vec<f32> = self
            .tracks
            .iter()
            .map(|t| match t {
                Track::Fixed(w) => w.max(0.0),
                _ => 0.0,
            })
            .collect();
        let natural =
            layout::Limits::new(Size::ZERO, Size::new(width, f32::INFINITY)).width(Length::Shrink);
        for ((cell, state), &(col, span)) in self
            .cells
            .iter_mut()
            .zip(&mut tree.children)
            .zip(&self.spans)
        {
            if span == 1 && self.tracks[col] == Track::Auto {
                cell.layout(state, renderer, &natural);
                // Round outward to a layout subpixel so subtracting cumulative
                // track positions cannot wrap a label at its measured width.
                let intrinsic = (state.size.width * 64.).ceil() / 64.;
                widths[col] = widths[col].max(intrinsic);
            }
        }
        // A horizontal scroller preserves its viewport in max.width while
        // making bounds() infinite. Fill that hint, and overflow only when
        // the intrinsic columns need more room.
        let width = if width.is_finite() {
            width
        } else {
            let intrinsic = widths.iter().sum::<f32>();
            if limits.max.width.is_finite() {
                intrinsic.max(limits.max.width)
            } else {
                intrinsic
            }
        };
        let rigid: f32 = widths.iter().sum();
        let mut remaining = (width - rigid).max(0.);
        // Honor preferred widths on auto columns after every column has room for
        // its content. When space is tight, the scrollport uses the intrinsic widths.
        let requested = |col: usize, natural: f32| {
            if self.tracks[col] == Track::Auto {
                (self.preferred.get(col).copied().unwrap_or_default() - natural).max(0.)
            } else {
                0.
            }
        };
        let needed: f32 = widths
            .iter()
            .enumerate()
            .map(|(col, &w)| requested(col, w))
            .sum();
        if needed > 0. {
            let share = (remaining / needed).min(1.);
            for (col, w) in widths.iter_mut().enumerate() {
                *w += share * requested(col, *w);
            }
            remaining = (remaining - needed).max(0.);
        }
        let units: u32 = self
            .tracks
            .iter()
            .filter_map(|t| {
                if let Track::Flex(n) = t {
                    Some(u32::from(*n))
                } else {
                    None
                }
            })
            .sum();
        let has_unsized = self.tracks.iter().enumerate().any(|(col, t)| {
            *t == Track::Auto && self.preferred.get(col).copied().unwrap_or_default() <= 0.
        });
        let grows = |col: usize, track: Track| {
            track == Track::Auto
                && (!has_unsized || self.preferred.get(col).copied().unwrap_or_default() <= 0.)
        };
        let automatic: f32 = widths
            .iter()
            .zip(&self.tracks)
            .enumerate()
            .filter_map(|(col, (w, t))| grows(col, *t).then_some(*w))
            .sum();
        for (col, (w, t)) in widths.iter_mut().zip(&self.tracks).enumerate() {
            if let Track::Flex(n) = t {
                *w = remaining * f32::from(*n) / units.max(1) as f32;
            } else if rigid > width {
                *w *= width / rigid;
            } else if units == 0 && grows(col, *t) && automatic > 0.0 {
                *w += remaining * *w / automatic;
            }
        }
        let mut x = vec![0.0];
        for w in widths {
            x.push(x.last().copied().unwrap_or_default() + w);
        }
        let mut y = 0.0;
        for row in &self.rows {
            if row.top {
                y += 1.0;
            }
            let mut height = 0.0_f32;
            for i in row.first..row.end {
                let (col, span) = self.spans[i];
                let w = x[col + span] - x[col];
                let child = &mut tree.children[i];
                self.cells[i].layout(
                    child,
                    renderer,
                    &layout::Limits::new(Size::new(w, 0.0), Size::new(w, f32::INFINITY)),
                );
                height = height.max(child.size.height);
            }
            for i in row.first..row.end {
                let child = &mut tree.children[i];
                child.translation =
                    Vector::new(x[self.spans[i].0], y + (height - child.size.height) * 0.5);
            }
            y += height + f32::from(row.border);
        }
        tree.size = Size::new(width, y);
    }
    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        for (cell, (layout, state)) in self
            .cells
            .iter_mut()
            .zip(layout.iter_mut(&mut tree.children))
        {
            cell.update(state, event, layout, cursor, renderer, shell, viewport);
        }
        let now = match event {
            Event::Window(window::Event::RedrawRequested(now)) => *now,
            _ => Instant::now(),
        };
        let mut y = layout.bounds().y;
        let surfaces = &mut tree.state.downcast_mut::<State<K>>().surfaces;
        for (row, surface) in self.rows.iter().zip(surfaces) {
            y += f32::from(row.top);
            let height = tree.children[row.first..row.end]
                .iter()
                .map(|node| node.size.height)
                .fold(0.0, f32::max);
            let bounds = Rectangle {
                x: layout.bounds().x,
                y,
                width: layout.bounds().width,
                height,
            };
            surface.hovered = !self.ruled && cursor.is_over(bounds) && cursor.is_over(*viewport);
            surface.update(row.alpha(surface.hovered), now);
            if surface.tint.is_animating(now) {
                shell.request_redraw();
            }
            y += height + f32::from(row.border);
        }
    }
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        for (cell, (layout, state)) in self
            .cells
            .iter_mut()
            .zip(layout.iter_mut(&mut tree.children))
        {
            cell.operate(state, layout, viewport, renderer, operation);
        }
    }
    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.cells
            .iter()
            .zip(layout.iter(&tree.children))
            .map(|(cell, (layout, state))| {
                cell.mouse_interaction(state, layout, cursor, viewport, renderer)
            })
            .max()
            .unwrap_or_default()
    }
    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let mut y = layout.bounds().y;
        let surfaces = &tree.state.downcast_ref::<State<K>>().surfaces;
        for (row, surface) in self.rows.iter().zip(surfaces) {
            let height = tree.children[row.first..row.end]
                .iter()
                .map(|node| node.size.height)
                .fold(0.0, f32::max);
            let band = |y, height| renderer::Quad {
                bounds: Rectangle {
                    x: layout.bounds().x,
                    y,
                    width: layout.bounds().width,
                    height,
                },
                ..Default::default()
            };
            if row.top {
                renderer.fill_quad(band(y, 1.0), theme.neutral.border);
                y += 1.0;
            }
            let background = band(y, height);
            let alpha = surface.tint.interpolate(surface.now);
            if alpha > 0.0 {
                renderer.fill_quad(background, theme.muted.base.alpha(alpha));
            }
            if self.ruled {
                // Cell origins follow the actual shared tracks, including wrapped headers.
                for cell in tree.children[row.first..row.end].iter().skip(1) {
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: Rectangle {
                                x: layout.bounds().x + cell.translation.x,
                                y,
                                width: 1.,
                                height,
                            },
                            ..Default::default()
                        },
                        theme.neutral.border,
                    );
                }
            }
            y += height;
            if row.border {
                renderer.fill_quad(band(y, 1.0), theme.neutral.border);
                y += 1.0;
            }
        }
        // Focus rings may extend into a cell's padding or neighboring cell.
        // The scroll viewport, not the individual cell, owns their clipping.
        if let Some(visible) = viewport.intersection(&layout.bounds().expand(3.0)) {
            renderer.with_layer(visible, |renderer| {
                for (cell, (layout, state)) in self.cells.iter().zip(layout.iter(&tree.children)) {
                    cell.draw(state, renderer, theme, style, layout, cursor, &visible);
                }
            });
        }
    }
    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
        window: Size,
    ) -> Vec<overlay::Element<'b, Message, Theme, Renderer>> {
        overlay::from_children(
            &mut self.cells,
            tree,
            layout,
            renderer,
            viewport,
            translation,
            window,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{Surface, reconcile};
    use iced_core::time::{Duration, Instant};

    #[test]
    fn row_surfaces_follow_owned_keys_through_a_permutation_and_replacement() {
        let mut order = Vec::new();
        let mut surfaces = Vec::new();
        let keys = ["a", "b", "c"].map(String::from);
        reconcile(&mut order, &mut surfaces, &keys, |_| Surface::new(0.0));
        surfaces[1].hovered = true;
        surfaces[2].update(1.0, Instant::now());

        let keys = ["c", "d", "b"].map(String::from);
        reconcile(&mut order, &mut surfaces, &keys, |_| Surface::new(0.0));
        assert_eq!(surfaces[0].tint.value(), 1.0);
        assert!(!surfaces[1].hovered);
        assert!(surfaces[2].hovered);
        reconcile(&mut order, &mut surfaces, &keys, |_| {
            panic!("all rows survive")
        });
    }

    #[test]
    fn a_repeated_key_cannot_receive_or_pass_on_state() {
        let mut order = vec![Some(1), Some(2)];
        let mut mounted = vec![10, 20];
        reconcile(&mut order, &mut mounted, &[2, 1, 1], |_| 0);
        assert_eq!(mounted, [20, 0, 0]);
        mounted[1] = 30;
        reconcile(&mut order, &mut mounted, &[2, 1, 1], |_| 0);
        assert_eq!(mounted, [20, 0, 0]);
        mounted[2] = 40;
        reconcile(&mut order, &mut mounted, &[1, 2], |_| 0);
        assert_eq!(mounted, [0, 20]);
    }

    #[test]
    fn row_hover_and_selection_start_after_idle_and_reverse_continuously() {
        let mut surface = Surface::new(0.0);
        let idle = Instant::now();
        surface.update(0.0, idle);
        let start = idle + Duration::from_secs(10);
        surface.update(0.5, start);
        assert!(surface.tint.interpolate(start) < 0.001);
        let halfway = start + Duration::from_millis(75);
        let before = surface.tint.interpolate(halfway);
        assert!((before - 0.3878).abs() < 0.01);
        surface.update(1.0, halfway);
        assert!((surface.tint.interpolate(halfway) - before).abs() < 0.001);
        let selected = halfway + Duration::from_millis(151);
        assert!((surface.tint.interpolate(selected) - 1.0).abs() < 0.001);
        surface.update(0.0, selected);
        assert!((surface.tint.interpolate(selected) - 1.0).abs() < 0.001);
        let settled = selected + Duration::from_millis(151);
        assert!(surface.tint.interpolate(settled) < 0.001);
        assert!(!surface.tint.is_animating(settled));
    }
}
