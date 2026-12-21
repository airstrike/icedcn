mod anchor;
mod api;
mod heading;
pub mod permalink;
#[allow(
    dead_code,
    reason = "the fields, radios, checkboxes and switches wait for a Rhea Home"
)]
pub(crate) mod rhea;
mod sections;
#[cfg(test)]
mod tests;
pub(crate) mod theme_blue;

use iced::mouse::Interaction;
use iced::widget::{column, lazy, stack, themer};
use iced::{Subscription, Task};
use icedcn::Alignment::*;
use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeSet, HashMap};
use std::path::Path;
#[cfg(not(target_arch = "wasm32"))]
use tokio::fs::read_to_string;

mod bundled {
    include!(concat!(env!("OUT_DIR"), "/headings.rs"));
    #[cfg(target_arch = "wasm32")]
    include!(concat!(env!("OUT_DIR"), "/snippets.rs"));
}

use icedcn::Size::{Lg, Sm};
use icedcn::core::{Border, Radius};
use icedcn::theme::container::{
    Style, code_block, code_block_panel, code_fade_overlay, transparent,
};
use icedcn::theme::opaque;
use icedcn::widget::markdown::widget::{Column, Highlight, Row};
use icedcn::widget::markdown::{HeadingLevel, LineHeight};
use icedcn::widget::sidebar::menu::button::Size::Docs;
use icedcn::widget::{Id, Widget, markdown};
use icedcn::widget::{Text, button, rule, text};
use icedcn::widget::{container, toast};
use icedcn::{
    Background, Center, Element, Fill, Font, FontFamily, Padding, Pixels, Shrink, border,
};
use icedcn::{Theme, View, Weight, radius, theme};

use crate::component::code_block;
use crate::font;
use crate::icon;
use icedcn::widget::scroller;

pub use anchor::{Anchor, Place};
use heading::Outline;

/// Height for preview containers, in logical pixels. Per-example
/// cards stay at this fixed height; tall content (the typography
/// article) lives in a `Block::Inline` instead, which has no card chrome
/// and grows naturally.
const PREVIEW_HEIGHT: f32 = 288.0;

/// Padding around the live preview, in logical pixels.
const PREVIEW_PADDING: f32 = 24.0;

/// Collapsed code-snippet height when not expanded by the user (px).
const COLLAPSED_CODE_HEIGHT: f32 = 160.0;

/// Lines of source a collapsed code panel previews.
const PREVIEW_LINES: usize = 3;

/// The docs article has its own type scale, independent of the widgets in it.
const BODY: f32 = 15.0;
pub(crate) const MOBILE_BODY: f32 = 16.8;
const LEADING: f32 = 1.75;

/// Static metadata for a component page.
pub struct Meta {
    pub title: &'static str,
    pub description: &'static str,
}

/// Composition primitive for a component page. A page is a `&'static [Block]`
/// rendered in order between the page title/description and the bottom of
/// the scroll area.
///
/// Four flavors:
///
/// - [`Block::Md`] is text-shaped content (Installation, Usage, API
///   Reference, Cursor, free-standing prose) loaded asynchronously from a
///   markdown file. The first `# `, `## `, or `### ` heading in the file
///   is extracted as the section title for the right-side TOC and
///   rendered with the depth-aware heading style.
/// - [`Block::Example`] is a live preview rendered by `Page::preview(id)`
///   wrapped in card chrome (288px-tall preview area + collapsible
///   code block underneath). Empty `title` skips the heading + TOC entry —
///   used for the page hero.
/// - [`Block::Inline`] is a live preview rendered into the page flow with
///   no card chrome. Used by typography for the joke-tax article.
/// - [`Block::Group`] wraps a section heading + nested children. The
///   heading's depth is derived from the group's nesting level: depth 0
///   uses h2, depth >= 1 uses h3. Children inherit
///   `depth + 1` for THEIR own headings, and the right-side TOC indents
///   them by 12px per level with a 0.85x alpha multiplier on each level
///   below the top.
pub enum Block {
    /// A pre-rendered markdown section. Path is relative to the repo root,
    /// loaded asynchronously via `page::State::init`.
    #[allow(dead_code)]
    Md(&'static str),

    /// A live interactive example with a `preview()` view, optional
    /// description, and a code snippet.
    Example {
        /// Stable id; `Page::preview(id)` dispatches by this string.
        id: &'static str,
        /// Heading rendered above the card; also drives the TOC anchor.
        /// `""` means no heading and no TOC entry — used for the page hero.
        title: &'static str,
        /// Inline description rendered between the heading and the preview card.
        description: Option<&'static str>,
        /// Path to a `.md` file containing the code snippet. Empty string
        /// means no code block under the preview.
        snippet: &'static str,
    },

    /// An untitled [`Block::Example`] whose code shows in full from the start,
    /// with no "View Code" button. For guides, where the code is the point.
    Expanded {
        id: &'static str,
        snippet: &'static str,
    },

    /// An interactive `preview(id)` rendered as page-level prose (no card
    /// chrome). For typography demos and similar inline content.
    #[allow(dead_code)]
    Inline { id: &'static str },

    /// A grouping section with an explicit heading and nested children.
    /// Replaces the auto-h2-injection trick the older renderer used to
    /// drop an "Examples" heading before the first non-hero example.
    /// Children render at the parent's indentation; only the heading
    /// level + TOC indent change with depth.
    #[allow(dead_code)]
    Group {
        /// Section heading rendered at the group's depth.
        title: &'static str,
        /// Nested blocks, rendered after the group heading.
        children: &'static [Block],
    },
}

impl Block {
    /// Title used for the right-side TOC. `None` skips the entry.
    fn toc_title<'a>(&'a self, state: &'a State) -> Option<&'a str> {
        match self {
            Block::Md(p) => state.title(p),
            Block::Example { title, .. } => {
                if title.is_empty() {
                    None
                } else {
                    Some(*title)
                }
            }
            Block::Group { title, .. } => {
                if title.is_empty() {
                    None
                } else {
                    Some(*title)
                }
            }
            Block::Expanded { .. } | Block::Inline { .. } => None,
        }
    }

    /// Path to the markdown source file loaded asynchronously, if any.
    /// For [`Block::Group`], children expose their own paths via the
    /// recursive walk in [`for_each_path`].
    fn path(&self) -> &'static str {
        match self {
            Block::Md(p) => p,
            Block::Example { snippet, .. } | Block::Expanded { snippet, .. } => snippet,
            Block::Inline { .. } => "",
            Block::Group { .. } => "",
        }
    }
}

/// Recursively visit every block and invoke `f(path)` for every non-empty
/// markdown source path — used by `State::init` to schedule snippet/markdown
/// loads across nested groups.
fn for_each_path(blocks: &[Block], f: &mut impl FnMut(&'static str)) {
    for b in blocks {
        let p = b.path();
        if !p.is_empty() {
            f(p);
        }
        if let Block::Group { children, .. } = b {
            for_each_path(children, f);
        }
    }
}

/// Flatten the recursive block tree into a depth-tagged visit order.
/// Each yielded entry corresponds to ONE addressable position in the
/// page (sensor + scroll target + TOC entry), keyed by a flat `usize`
/// index in visit order. Groups precede their children — a group's
/// flat index points at its heading, and each nested child gets its
/// own subsequent flat index.
pub(crate) fn flatten(blocks: &'static [Block]) -> Vec<(&'static Block, u8)> {
    fn walk(out: &mut Vec<(&'static Block, u8)>, blocks: &'static [Block], depth: u8) {
        for b in blocks {
            out.push((b, depth));
            if let Block::Group { children, .. } = b {
                walk(out, children, depth + 1);
            }
        }
    }
    let mut out = Vec::new();
    walk(&mut out, blocks, 0);
    out
}

/// A searchable TOC destination.
pub(crate) struct Section<'a> {
    /// Title of the group the block is nested in.
    pub group: Option<&'a str>,
    pub title: &'a str,
    /// The fragment of the section's heading.
    pub anchor: &'a str,
}

/// Searchable TOC destinations, in page order.
pub(crate) fn sections(page: &dyn Page) -> impl Iterator<Item = Section<'_>> {
    let blocks = flatten(page.blocks());
    let state = page.state();
    (0..blocks.len()).filter_map(move |index| {
        let (block, depth) = blocks[index];
        let title = block.toc_title(state)?;
        let anchor = state.heading(index, Place::Title)?;
        // In visit order, a block's group is the nearest earlier block one level up.
        let group = depth
            .checked_sub(1)
            .and_then(|parent| blocks[..index].iter().rev().find(|(_, d)| *d == parent))
            .and_then(|(group, _)| group.toc_title(state));
        Some(Section {
            group,
            title,
            anchor,
        })
    })
}

/// Messages produced by page infrastructure and component interactions.
#[derive(Debug, Clone)]
pub enum Message {
    /// Markdown bodies for one page, keyed by source path.
    Loaded(Vec<(&'static str, String)>),
    LinkClicked(markdown::Uri),
    ChooseFile,
    Notice(String, String),
    CodeBlock(code_block::Event),
    FileSelected(Option<String>),
    /// The blocks in view, and the block under the reading line.
    VisibleSections(BTreeSet<usize>, usize),
    /// Scroll to a flat block index.
    ScrollTo(usize),
    /// Scroll to the heading or card with this anchor id.
    Reveal(String),
    ScrollTranscript(Id, scroller::Target, scroller::Animation),
    ExpandCode(usize),
    CopyCode(usize),
    Noop,
}

/// Spacing and surfaces around an installed example.
pub struct Backdrop {
    /// Minimum preview height in logical pixels, before the code panel.
    pub min_height: f32,
    pub padding: Padding,
    pub surface: fn(&Theme) -> theme::container::Style,
    pub border: fn(&Theme) -> theme::container::Style,
}

impl Default for Backdrop {
    fn default() -> Self {
        Self {
            min_height: PREVIEW_HEIGHT,
            padding: PREVIEW_PADDING.into(),
            surface: transparent,
            border: |theme| Style {
                border: Border {
                    width: 1.0,
                    color: theme.neutral.border,
                    radius: radius::XL2.into(),
                },
                snap: true,
                ..Style::default()
            },
        }
    }
}

/// Object-safe trait for a component page.
pub trait Page: Send {
    fn meta(&self) -> &'static Meta;
    fn blocks(&self) -> &'static [Block];
    fn page_index(&self) -> usize;
    fn state(&self) -> &State;
    fn scrollable_id(&self) -> Id;

    fn init(&self) -> Task<super::Message>;
    fn update(&mut self, message: Message) -> Task<super::Message>;
    fn preview(&self, id: &str) -> Element<'_, super::Message, Theme>;

    /// Update the window width used by viewport-dependent example recipes.
    fn window_width(&mut self, _width: f32) {}

    fn backdrop(&self) -> Backdrop {
        Backdrop::default()
    }

    /// Preferred width for the examples, subject to the article's available space.
    fn preview_width(&self) -> f32 {
        PROSE
    }

    /// The preview frame for an individual example.
    fn example_backdrop(&self, _id: &str) -> Backdrop {
        self.backdrop()
    }

    /// Some upstream recipes ship a particular palette inside the preview.
    fn preview_theme(&self, _outer: &Theme) -> Option<Theme> {
        None
    }

    fn themed_preview(&self, id: &str, outer: &Theme) -> Element<'_, super::Message, Theme> {
        let content = self.preview(id);
        match self.preview_theme(outer) {
            Some(theme) => themer(Some(theme), content)
                .text_color(|t| t.neutral.foreground.into())
                .boxed(),
            None => content,
        }
    }

    /// The installed documentation may constrain a recipe's width, height
    /// and alignment independently of the standalone component example.
    fn docs_preview(&self, id: &str, outer: &Theme) -> Element<'_, super::Message, Theme> {
        self.themed_preview(id, outer)
    }

    /// Subscription for pages that drive animations or timers. Default:
    /// `Subscription::none()`. Only the currently active page's subscription
    /// is wired by `App`, so pages don't waste cycles when the user is on
    /// a different tab.
    fn subscription(&self) -> Subscription<Message> {
        Subscription::none()
    }

    /// Reset state that should NOT persist across navigation away from this
    /// page (e.g., expanded-code dismissal). Default: clear nothing —
    /// pages with `page::State` should override to call `state.reset_volatile()`.
    fn reset_volatile(&mut self) {}

    /// Called by `App` whenever the user navigates TO this page. Use it for
    /// "first-paint" triggers that iced's `sensor` can't reliably catch when
    /// the example is already in the viewport at mount time. Default: no-op.
    fn on_visible(&mut self) -> Task<super::Message> {
        Task::none()
    }
}

/// Render a page's body and optional "On This Page" nav. The `viewer`
/// owns the active code-theme `Map`; the caller (App) keeps it in
/// state and rebuilds it on theme toggle so the viewer reference here
/// outlives the returned Element.
pub fn view<'a>(
    page: &'a dyn Page,
    viewer: &'a SnippetViewer,
) -> (View<'a, super::Message>, Option<View<'a, super::Message>>) {
    (body(page, viewer, true), has_toc(page).then(|| toc(page)))
}

/// Render a page's body. `show_toc` reports the visible sections to the
/// "On This Page" nav.
pub fn body<'a>(
    page: &'a dyn Page,
    viewer: &'a SnippetViewer,
    show_toc: bool,
) -> View<'a, super::Message> {
    render_blocks(page, viewer, show_toc)
}

/// Whether the page has enough sections for an "On This Page" nav.
pub fn has_toc(page: &dyn Page) -> bool {
    sections(page).nth(1).is_some()
}

/// Font size and relative line height for both section titles and Markdown headings.
fn heading_metrics(body: f32, level: HeadingLevel) -> (f32, f32) {
    match level {
        HeadingLevel::H1 => (body * 1.75, 1.3),
        HeadingLevel::H2 => (body * 1.25, 1.4),
        HeadingLevel::H3 => (body * 1.125, 1.45),
        HeadingLevel::H4 => (body, 1.5),
        HeadingLevel::H5 => (body * 0.875, 1.5),
        HeadingLevel::H6 => (body * 0.8125, 1.5),
    }
}

fn heading_level(depth: u8) -> HeadingLevel {
    if depth == 0 {
        HeadingLevel::H2
    } else {
        HeadingLevel::H3
    }
}

fn heading_for<'a>(body: f32, depth: u8, title: &'a str) -> Element<'a, super::Message, Theme> {
    let (size, leading) = heading_metrics(body, heading_level(depth));
    text(title)
        .size(size)
        .line_height(leading)
        .semibold()
        .into()
}

/// The heading of the block at flat index `block`, with its link.
fn title<'a>(
    page_index: usize,
    block: usize,
    depth: u8,
    title: &'a str,
    st: &'a State,
    viewer: &'a SnippetViewer,
) -> Element<'a, super::Message, Theme> {
    let body = viewer.settings.text_size.0;
    anchored(
        page_index,
        st.heading(block, Place::Title),
        heading_metrics(body, heading_level(depth)),
        viewer,
        heading_for(body, depth, title),
    )
}

/// `heading` with a link to `anchor` beside it under the pointer.
fn anchored<'a>(
    page_index: usize,
    anchor: Option<&str>,
    (size, leading): (f32, f32),
    viewer: &SnippetViewer,
    heading: Element<'a, super::Message, Theme>,
) -> Element<'a, super::Message, Theme> {
    match anchor {
        Some(anchor) => permalink::Permalink {
            content: heading,
            id: permalink::id(anchor),
            on_press: super::Message::Anchor(page_index, anchor.to_owned()),
            size,
            leading,
            font: viewer.settings.style.font,
        }
        .boxed(),
        None => heading,
    }
}

fn render_blocks<'a>(
    page: &'a dyn Page,
    viewer: &'a SnippetViewer,
    show_toc: bool,
) -> View<'a, super::Message> {
    let pi = page.page_index();
    let st = page.state();
    let mut items: Vec<Element<'_, super::Message, Theme>> = Vec::new();
    let mut flat_idx: usize = 0;
    walk_blocks(
        page.blocks(),
        0,
        page,
        viewer,
        st,
        pi,
        &mut flat_idx,
        &mut items,
    );
    sections::Sections::new(items, pi, show_toc).boxed().into()
}

#[allow(clippy::too_many_arguments)]
fn walk_blocks<'a>(
    blocks: &'static [Block],
    depth: u8,
    page: &'a dyn Page,
    viewer: &'a SnippetViewer,
    st: &'a State,
    pi: usize,
    flat_idx: &mut usize,
    items: &mut Vec<Element<'a, super::Message, Theme>>,
) {
    for block in blocks {
        let i = *flat_idx;
        *flat_idx += 1;
        let block_id = st.block_ids[i].clone();

        let body: Element<'_, super::Message, Theme> = match block {
            Block::Md(path) => render_md(pi, i, depth, path, st, viewer),
            Block::Example {
                id,
                title,
                description,
                snippet,
            } => render_example(
                pi,
                i,
                depth,
                id,
                title,
                *description,
                snippet,
                st.code_expanded.contains(&i),
                st,
                viewer,
                page,
            ),
            Block::Expanded { id, snippet } => {
                render_example(pi, i, depth, id, "", None, snippet, true, st, viewer, page)
            }
            Block::Inline { id } => prose(page.themed_preview(id, &viewer.theme)),
            Block::Group { title: heading, .. } => prose(title(pi, i, depth, heading, st, viewer)),
        };

        items.push(container(body).id(block_id).width(Fill).into());

        if let Block::Group { children, .. } = block {
            walk_blocks(children, depth + 1, page, viewer, st, pi, flat_idx, items);
        }
    }
}

fn render_md<'a>(
    page_index: usize,
    block: usize,
    depth: u8,
    path: &'static str,
    st: &'a State,
    viewer: &'a SnippetViewer,
) -> Element<'a, super::Message, Theme> {
    let size = viewer.settings.text_size.0;
    let mut col = column![].spacing(size).width(Fill);
    if let Some(t) = st.title(path) {
        col = col.push(prose(title(page_index, block, depth, t, st, viewer)));
    }
    match st.md_items.get(path) {
        Some(Some(items)) if !items.is_empty() => {
            let anchors = st.anchors.iter().filter(|anchor| anchor.block == block);
            let headings = anchors
                .filter_map(|anchor| match anchor.place {
                    Place::Body(_) => Some(anchor.id.as_str()),
                    Place::Card | Place::Title => None,
                })
                .collect();
            col = col.push(article(page_index, items, headings, viewer));
        }
        Some(Some(_)) => {
            // Body is empty (heading-only file) — nothing to render below.
        }
        _ => {
            let loading: Element<'_, super::Message, Theme> = text("Loading...").into();
            col = col.push(loading);
        }
    };
    col.boxed()
}

#[allow(clippy::too_many_arguments)]
fn render_example<'a>(
    page_index: usize,
    block_pos: usize,
    depth: u8,
    id: &'static str,
    title: &'static str,
    description: Option<&'static str>,
    snippet_path: &'static str,
    expanded: bool,
    st: &'a State,
    viewer: &'a SnippetViewer,
    page: &'a dyn Page,
) -> Element<'a, super::Message, Theme> {
    let backdrop = page.example_backdrop(id);
    let code: Option<Element<'_, super::Message, Theme>> = (!snippet_path.is_empty()).then(|| {
        let body = st
            .md_items
            .get(snippet_path)
            .and_then(|opt| opt.as_ref())
            .map(|items| panel_snippet(page_index, items, viewer, !expanded))
            .unwrap_or_else(|| text("Missing snippet!").into());
        code_panel_with_border(
            page_index,
            block_pos,
            body,
            expanded,
            (backdrop.border)(&viewer.theme).border,
        )
    });

    let description = description
        .and_then(|copy| st.descriptions().get(copy))
        .map(|items| prose(snippet(page_index, items, viewer).compose()));
    let columns = st
        .md_items
        .get(snippet_path)
        .and_then(|items| items.as_deref())
        .map_or(0, columns);
    let heading = (!title.is_empty())
        .then(|| prose(self::title(page_index, block_pos, depth, title, st, viewer)));
    let example = framed_example(
        viewer.settings.text_size.0,
        heading,
        description,
        page.docs_preview(id, &viewer.theme),
        code,
        backdrop,
    );
    fit(
        example,
        page.preview_width().max(PANEL + columns as f32 * CHAR),
    )
}

/// Render example-card chrome: an optional depth-aware heading
/// (`h2`/`h3`) and muted description, then the bordered card — a preview at least
/// 288px tall over an optional collapsible code block. Tall previews grow
/// with their content. An empty `title` omits the heading.
pub fn example_card<'a>(
    depth: u8,
    title: &'a str,
    description: Option<&'a str>,
    preview: Element<'a, super::Message, Theme>,
    code: Option<Element<'a, super::Message, Theme>>,
) -> Element<'a, super::Message, Theme> {
    let description = description.map(|d| {
        text(d)
            .size(BODY)
            .line_height(LEADING)
            .style(theme::text::Muted)
            .into()
    });
    framed_example(
        BODY,
        (!title.is_empty()).then(|| prose(heading_for(BODY, depth, title))),
        description,
        preview,
        code,
        Backdrop::default(),
    )
}

fn framed_example<'a>(
    size: f32,
    heading: Option<Element<'a, super::Message, Theme>>,
    description: Option<Element<'a, super::Message, Theme>>,
    preview: Element<'a, super::Message, Theme>,
    code: Option<Element<'a, super::Message, Theme>>,
    backdrop: Backdrop,
) -> Element<'a, super::Message, Theme> {
    let preview_el: Element<'_, super::Message, Theme> = container(preview)
        .center_x(Fill)
        .align_y(Center)
        .height(Shrink.min(backdrop.min_height))
        .padding(backdrop.padding)
        .style(backdrop.surface)
        .into();

    let divider: Option<Element<'_, super::Message, Theme>> =
        code.as_ref().map(|_| rule::horizontal(1).into());

    let card_el: Element<'_, super::Message, Theme> = container(column![preview_el, divider, code])
        .style(backdrop.border)
        .padding(1)
        .clip(true)
        .width(Fill)
        .into();

    // Hero: no h3, no description, just the card.
    let Some(heading) = heading else {
        return card_el;
    };

    let mut col = column![].spacing(size).width(Fill);
    col = col.push(heading);
    if let Some(d) = description {
        col = col.push(prose(d));
    }
    col = col.push(card_el);
    col.boxed()
}

/// The collapsible code panel beneath a preview. Until expanded it is
/// clipped to [`COLLAPSED_CODE_HEIGHT`] under a fade overlay carrying
/// the "View Code" button; once expanded it shows the full snippet. A
/// top-right copy button sits over both.
pub fn code_panel<'a>(
    page_index: usize,
    block_pos: usize,
    body: View<'a, super::Message>,
    expanded: bool,
) -> Element<'a, super::Message, Theme> {
    code_panel_with_border(
        page_index,
        block_pos,
        body,
        expanded,
        Border::default().rounded(radius::XL2).width(1),
    )
}

fn code_panel_with_border<'a>(
    page_index: usize,
    block_pos: usize,
    body: View<'a, super::Message>,
    expanded: bool,
    border: Border,
) -> Element<'a, super::Message, Theme> {
    // The container clips to a rectangle. Fit the code surface and fade to the
    // frame's inner arc so neither paints over the border.
    let inner_radius = Radius {
        bottom_left: (border.radius.bottom_left - border.width).max(0.0),
        bottom_right: (border.radius.bottom_right - border.width).max(0.0),
        ..Radius::default()
    };
    let style = move |base: fn(&Theme) -> Style| {
        move |theme: &Theme| {
            let mut panel = base(theme);
            panel.border.radius = inner_radius;
            panel.snap = true;
            panel
        }
    };
    let inner = container(body)
        .padding(Padding::default().top(12).bottom(12).left(16))
        .width(Fill)
        .style(style(code_block_panel));

    let copy = super::Message::Page(page_index, Message::CopyCode(block_pos));
    if expanded {
        with_copy(inner, copy)
    } else {
        let truncated = inner.height(Shrink.max(COLLAPSED_CODE_HEIGHT)).clip(true);

        let view_code_btn: View<'_, super::Message> = button("View Code")
            .style(button::Outline + opaque() + radius(Lg))
            .on_press(super::Message::Page(
                page_index,
                Message::ExpandCode(block_pos),
            ))
            .into();

        let overlay = container(view_code_btn)
            .center(Fill)
            .padding(Padding::default().bottom(16))
            .style(style(code_fade_overlay));
        with_copy(
            stack![Element::from(truncated), Element::from(overlay)].boxed(),
            copy,
        )
    }
}

/// Right-side "On This Page" navigation.
///
/// Visible headings brighten toward the center of the viewport. The active
/// heading uses the foreground color and medium weight.
pub fn toc<'a>(page: &'a dyn Page) -> View<'a, super::Message> {
    /// Keep off-screen links legible against both documentation surfaces.
    const TOC_ALPHA_FLOOR: f32 = 0.9;

    let pi = page.page_index();
    let st = page.state();

    // Walk the block tree in flat-visit order, capturing each TOC-bearing
    // entry's flat index, depth, and title.
    let entries: Vec<(usize, u8, String)> = flatten(page.blocks())
        .into_iter()
        .enumerate()
        .filter_map(|(flat, (b, depth))| b.toc_title(st).map(|t| (flat, depth, t.to_owned())))
        .collect();

    let visible_in_toc: Vec<usize> = st
        .visible
        .iter()
        .copied()
        .filter(|i| entries.iter().any(|(j, _, _)| j == i))
        .collect();

    let toc_count = visible_in_toc.len();

    // Rank-distance fade. Center of visible set → 1.0, edges → floor.
    // Off-visible entries → floor flat. Empty-visible → floor flat.
    // Closure is `Fn` (read-only) so each map call below can re-invoke it.
    let alpha_for = |i: usize| -> f32 {
        if toc_count == 0 || !visible_in_toc.contains(&i) {
            return TOC_ALPHA_FLOOR;
        }
        let Some(rank) = visible_in_toc.iter().position(|&v| v == i) else {
            return TOC_ALPHA_FLOOR;
        };
        let center = (toc_count - 1) as f32 / 2.0;
        let distance = (rank as f32 - center).abs() / center.max(1.0);
        1.0 - (1.0 - TOC_ALPHA_FLOOR) * distance
    };

    // The active entry is the section holding the reading line. Blocks
    // before the first entry belong to it.
    let active_index = entries
        .get(
            entries
                .partition_point(|(i, _, _)| *i <= st.reading)
                .saturating_sub(1),
        )
        .map(|(i, _, _)| *i);

    use iced_widget::button::StyleFn;
    use theme::button::{Status, Style};
    let nav_items = entries.into_iter().map(|(i, depth, title)| {
        let indent = match depth {
            0 => 0.0,
            1 => 16.0,
            _ => 24.0,
        };
        let is_active = Some(i) == active_index;
        let alpha = alpha_for(i);
        let toc_style: StyleFn<'_, Theme> = Box::new(move |theme, status| {
            let p = theme;
            // Active entry promotes to `foreground` at full opacity (no
            // alpha math). Inactive entries stay at `muted_foreground` and
            // pick up the rank-distance alpha so they recede toward the
            // edges of the reader's viewport but never drop below the
            // legibility floor. Hover/press promote to `foreground` for
            // affordance. No backgrounds at any state.
            let base = match status {
                Status::Active if is_active => p.neutral.foreground,
                Status::Active => p.muted.foreground.alpha(alpha),
                Status::Hovered | Status::Pressed | Status::Disabled => p.neutral.foreground,
            };
            Style {
                background: None,
                text_color: base,
                ..Style::default()
            }
            .into()
        });
        let weight = if is_active {
            Weight::Medium
        } else {
            Weight::Normal
        };
        let entry: View<'_, super::Message> = button(Text::new(title).width(Fill))
            .size(Docs.text())
            .height(Shrink)
            .padding(0)
            .width(Fill)
            .weight(weight)
            .translate(false)
            .style(toc_style)
            .interaction(Interaction::Pointer)
            .on_press(match st.heading(i, Place::Title) {
                Some(anchor) => super::Message::Navigate(pi, Some(anchor.to_owned())),
                None => super::Message::Page(pi, Message::ScrollTo(i)),
            })
            .into();
        let row: Element<'_, super::Message, Theme> = container(entry)
            .width(Fill)
            .padding(Padding::ZERO.left(indent))
            .into();
        row
    });

    // `flex flex-col gap-2 p-4 pt-0`, headed by an `h-6 text-xs font-medium` label.
    let header = container(
        text::xs("On This Page")
            .selectable(false)
            .weight(Weight::Medium)
            .style(theme::text::Muted),
    )
    .height(24);
    column![Element::from(header)]
        .extend(nav_items)
        .spacing(8)
        .padding(Padding::ZERO.right(16).bottom(16).left(16))
        .width(Fill)
        .into()
}

pub fn snippet<'a>(
    page_index: usize,
    items: &'a Vec<markdown::Item>,
    viewer: &'a SnippetViewer,
) -> View<'a, super::Message> {
    markdown::view_with(items, viewer.settings.clone(), viewer)
        .map(move |event| event.route(page_index))
        .boxed()
        .into()
}

/// The width of the docs column's text. Example cards and code blocks run
/// wider, up to [`WIDE`].
pub const PROSE: f32 = 640.0;

/// The widest a code block or example card gets: 80 columns of code in an
/// example's panel, the width snippets are formatted to
/// (`examples/browser/snippets/rustfmt.toml`).
pub const WIDE: f32 = PANEL + 80.0 * CHAR;

/// The advance of 13px Geist Mono: 600 of 1000 units.
const CHAR: f32 = 7.8;

/// An example's code panel around its code: the card's 1px borders, 16px of
/// padding, the line numbers and the gap after them on the left, and 15px to
/// spare on the right.
const PANEL: f32 = 2.0 + 16.0 + 24.0 + 24.0 + 15.0;

/// A docs code block around its code: 16px of padding a side and 15px to spare.
const BLOCK: f32 = 32.0 + 15.0;

/// The longest line, in characters, of the code blocks in `items`.
fn columns(items: &[markdown::Item]) -> usize {
    items
        .iter()
        .filter_map(|item| match item {
            markdown::Item::CodeBlock { language, code, .. }
                if language.as_deref() == Some(api::LANGUAGE) =>
            {
                api::columns(code)
            }
            markdown::Item::CodeBlock { code, .. } => code.lines().map(|l| l.chars().count()).max(),
            _ => None,
        })
        .max()
        .unwrap_or(0)
}

/// Centres `content` at [`PROSE`] wide, or wider up to [`WIDE`] when it needs
/// `width` to show its code without scrolling.
fn fit<'a>(
    content: impl Into<View<'a, super::Message>>,
    width: f32,
) -> Element<'a, super::Message, Theme> {
    container(container(content).width(Fill.max(width.clamp(PROSE, WIDE))))
        .center_x(Fill)
        .into()
}

/// Centres `content` at most [`PROSE`] wide in the docs column.
pub fn prose<'a>(
    content: impl Into<View<'a, super::Message>>,
) -> Element<'a, super::Message, Theme> {
    container(container(content).width(Fill.max(PROSE)))
        .center_x(Fill)
        .into()
}

/// A markdown article at [`PROSE`] width, with each code block as wide as its
/// longest line needs, up to [`WIDE`]. Its headings link to `anchors`, in order.
fn article<'a>(
    page_index: usize,
    items: &'a [markdown::Item],
    anchors: Vec<&str>,
    viewer: &'a SnippetViewer,
) -> Element<'a, super::Message, Theme> {
    let settings = &viewer.settings;
    let mut anchors = anchors.into_iter();
    let blocks = items.iter().enumerate().map(move |(index, item)| {
        let block = markdown::item(viewer, settings.clone(), item, index)
            .map(move |event: Snippet| event.route(page_index))
            .boxed();
        let block = match item {
            markdown::Item::Heading(level, _) => anchored(
                page_index,
                anchors.next(),
                heading_metrics(settings.text_size.0, *level),
                viewer,
                block,
            ),
            _ => block,
        };
        let width = BLOCK + columns(std::slice::from_ref(item)) as f32 * CHAR;
        fit(block, width)
    });
    blocks
        .fold(
            column![].spacing(settings.spacing).width(Fill),
            |col, block| col.push(block),
        )
        .boxed()
}

/// What a rendered snippet publishes: a clicked link, or a code block's
/// copy button. It owns the code: iced caches and maps elements only
/// with `'static` messages.
#[derive(Debug, Clone)]
pub enum Snippet {
    Link(markdown::Uri),
    Copy(String),
}

impl Snippet {
    fn route(self, page_index: usize) -> super::Message {
        match self {
            Snippet::Link(url) => super::Message::Page(page_index, Message::LinkClicked(url)),
            Snippet::Copy(code) => super::Message::CopyText(code),
        }
    }
}

/// A ghost copy button inset in the top-right corner, layered over `body`.
fn with_copy<'a, Message: Clone + 'a>(
    body: impl Into<Element<'a, Message, Theme>>,
    on_copy: Message,
) -> Element<'a, Message, Theme> {
    let copy: View<'a, Message> = button(icon::copy().size(14))
        .style(button::Ghost)
        .size(Sm)
        .square()
        .on_press(on_copy)
        .into();
    let corner = container(copy)
        .align_x(End)
        .align_y(Start)
        .padding(8)
        .width(Fill)
        .height(Fill);
    stack![body.into(), Element::from(corner)].boxed()
}

/// The body of an example's code panel. Its source is numbered like a
/// component source; collapsed, it shows the first lines of the first one.
fn panel_snippet<'a>(
    page_index: usize,
    items: &'a [markdown::Item],
    viewer: &'a SnippetViewer,
    collapsed: bool,
) -> View<'a, super::Message> {
    let settings = &viewer.settings;
    let source = |item: &'a markdown::Item, limit: usize| match item {
        markdown::Item::CodeBlock {
            language,
            code,
            lines,
        } => Some(viewer.numbered(
            settings.clone(),
            language.as_deref(),
            code,
            &lines[..lines.len().min(limit)],
        )),
        _ => None,
    };

    let preview = collapsed
        .then(|| items.iter().find_map(|item| source(item, PREVIEW_LINES)))
        .flatten();

    let body = preview.unwrap_or_else(|| {
        column(items.iter().map(|item| {
            source(item, usize::MAX).unwrap_or_else(|| {
                markdown::view_with(std::slice::from_ref(item), settings.clone(), viewer)
            })
        }))
        .spacing(settings.spacing)
        .boxed()
    });

    body.map(move |event| event.route(page_index))
        .boxed()
        .into()
}

fn snippet_settings(theme: &Theme, font: Font, size: f32) -> markdown::Settings {
    let style = inline_style_from_theme(theme, font, size * 0.85);
    markdown::Settings {
        code_size: Pixels(13.0),
        line_height: LineHeight::Relative(LEADING),
        spacing: Pixels(size),
        // Keep the docs' 0.85em inline code instead of the Markdown default.
        style: style.clone(),
        ..markdown::Settings::with_text_size(size, style)
    }
}

/// Build a [`markdown::Style`] whose inline-code chip pulls from the
/// active [`Theme`]. Mirrors `--color-code` / `--color-code-foreground`
/// pair: light-mode chip is a near-white bg with body fg; dark-mode chip
/// is a dark gray bg with a desaturated fg. Both flavors hand off via the
/// same field and stay in sync with the page's `code_block` container.
fn inline_style_from_theme(theme: &Theme, body: Font, em: f32) -> markdown::Style {
    markdown::Style {
        font: body,
        inline_code_color: theme.neutral.foreground.into(),
        inline_code_highlight: Highlight {
            background: Background::Color(theme.muted.base.into()),
            border: border::rounded(0.35 * em),
        },
        inline_code_padding: [0.125 * em, 0.3 * em].into(),
        inline_code_font: font::GEIST_MONO_NAME.into(),
        inline_code_size: Pixels(em),
        code_block_font: font::GEIST_MONO_NAME.into(),
        // Snippet bodies rarely contain links, but when they do the
        // primary base reads as a "clickable" accent in either theme
        // (dark text on light, light text on dark).
        link_color: theme.primary.base.into(),
    }
}

/// Markdown viewer shared by the docs articles and example snippets.
/// The app updates its settings when the theme, font or type scale changes.
///
/// Overrides `code_block` to skip iced's default container chrome —
/// bg + radius + padding come from the page-level container, the
/// markdown widget emits a selectable highlighted paragraph inside a horizontal
/// scrollable.
pub struct SnippetViewer {
    theme: Theme,
    code_theme_id: Id,
    map: markdown::highlighter::Map,
    /// Prepared once per type scale or theme change.
    settings: markdown::Settings,
}

impl SnippetViewer {
    /// Build a viewer with an explicit code-theme map (typically a
    /// VS Code theme parsed by `Map::from_vscode_theme`) and a
    /// palette-derived [`markdown::Style`]. App-level construction site
    /// recomputes both whenever the user toggles light/dark, mirroring
    /// the existing `Map` rebuild path.
    pub fn new(map: markdown::highlighter::Map, theme: &Theme) -> Self {
        let mut viewer = Self {
            map,
            code_theme_id: Id::unique(),
            theme: theme.clone(),
            settings: snippet_settings(theme, font::BODY.into(), BODY),
        };
        viewer.set_font(font::BODY.into());
        viewer
    }

    pub(crate) fn set_width(&mut self, width: f32) {
        let size = if width < 640.0 {
            MOBILE_BODY * 1.125
        } else if width < 768.0 {
            BODY * 1.125
        } else {
            BODY
        };
        if self.settings.text_size.0 != size {
            self.settings = snippet_settings(&self.theme, self.settings.style.font, size);
        }
    }

    pub(crate) fn set_font(&mut self, body: Font) {
        self.settings.style.font = body;
        self.theme = Theme::new(self.theme.design().clone().with_font_sans(FontFamily {
            regular: body,
            medium: body.weight(Weight::Medium.into()),
            semibold: body.weight(Weight::Semibold.into()),
            bold: body.weight(Weight::Bold.into()),
        }));
    }

    pub(crate) fn theme(&self) -> &Theme {
        &self.theme
    }

    pub(crate) fn set_theme(&mut self, map: markdown::highlighter::Map, theme: Theme) {
        let theme = Theme::new(
            theme
                .design()
                .clone()
                .with_font_sans(self.theme.font_sans.clone()),
        );
        self.settings =
            snippet_settings(&theme, self.settings.style.font, self.settings.text_size.0);
        self.theme = theme;
        self.map = map;
        self.code_theme_id = Id::unique();
    }

    /// Highlighted source after a gutter of line numbers, without chrome:
    /// the code panel around it provides that. The numbers stay put while
    /// the source scrolls sideways and are left out of a selection.
    fn numbered<'a>(
        &'a self,
        settings: markdown::Settings,
        language: Option<&'a str>,
        code: &'a str,
        lines: &'a [markdown::Text],
    ) -> Element<'a, Snippet, Theme> {
        use iced::widget::{row, text};
        use icedcn::alignment::Horizontal;
        use icedcn::core::oklch;
        use icedcn::widget::scrollable;

        let font = settings.style.code_block_font;
        let size = settings.code_size;
        let key = (
            code,
            lines.len(),
            language,
            &self.code_theme_id,
            font,
            size.0.to_bits(),
        );
        let body = lazy(key, move |_| {
            markdown::code(settings.clone(), lines, Some(&self.map)).on_link_click(Snippet::Link)
        })
        .boxed();
        let source: Element<'a, Snippet, Theme> =
            scrollable::scrollable(body).horizontal().spacing(2).into();

        let numbers = (1..=lines.len())
            .map(|number| number.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        let color = if self.theme.neutral.is_dark {
            oklch(0.72, 0.0, 0.0)
        } else {
            oklch(0.56, 0.0, 0.0)
        };
        let gutter = text(numbers)
            .font(font)
            .size(size)
            .color(color)
            .align_x(Horizontal::Right)
            .width(24);

        row![gutter, source].spacing(24).boxed()
    }
}

impl<'a> markdown::Viewer<'a, Snippet, Theme> for SnippetViewer {
    fn on_link_click(url: markdown::Uri) -> Snippet {
        Snippet::Link(url)
    }

    fn heading(
        &self,
        mut settings: markdown::Settings,
        level: &'a HeadingLevel,
        text: &'a markdown::Text,
        _index: usize,
    ) -> Element<'a, Snippet, Theme> {
        let (size, leading) = heading_metrics(settings.text_size.0, *level);
        let weight = match level {
            HeadingLevel::H5 | HeadingLevel::H6 => Weight::Medium,
            _ => Weight::Semibold,
        };
        let font = settings.style.font.weight(weight.into());
        settings.style = inline_style_from_theme(&self.theme, font, size * 0.9);
        settings.text_size = Pixels(size);
        settings.line_height = LineHeight::Relative(leading);
        self.paragraph(settings, text)
    }

    fn table(
        &'a self,
        mut settings: markdown::Settings,
        columns: &'a [Column],
        rows: &'a [Row],
    ) -> Element<'a, Snippet, Theme> {
        settings.line_height = LineHeight::Relative(1.5);
        markdown::table(self, settings, columns, rows)
    }

    fn paragraph(
        &self,
        settings: markdown::Settings,
        text: &'a markdown::Text,
    ) -> Element<'a, Snippet, Theme> {
        use icedcn::widget::rich_text;

        rich_text::markdown(settings, text, Self::on_link_click, |link| {
            link.medium().underline(true).underline_opacity(0.3)
        })
        .boxed()
    }

    fn code_theme(&'a self) -> Option<&'a dyn markdown::highlighter::Theme> {
        Some(&self.map)
    }

    fn code_block(
        &'a self,
        settings: markdown::Settings,
        language: Option<&'a str>,
        code: &'a str,
        lines: &'a [markdown::Text],
    ) -> Element<'a, Snippet, Theme> {
        use icedcn::widget::scrollable;

        if language == Some(api::LANGUAGE) {
            return self.api(settings, code, lines);
        }

        // Span construction clones every highlighted token. Reuse the selectable
        // paragraph while only the viewport or the active heading has changed.
        let key = (
            code,
            language,
            &self.code_theme_id,
            settings.style.code_block_font,
            settings.code_size.0.to_bits(),
        );
        let body = lazy(key, move |_| {
            markdown::code(settings.clone(), lines, Some(&self.map)).on_link_click(Snippet::Link)
        })
        .boxed();
        let scroll = scrollable::scrollable(body).horizontal().spacing(2);

        let body = container(scroll)
            .padding([12, 16])
            .width(Fill)
            .style(code_block);
        with_copy(body, Snippet::Copy(code.to_owned()))
    }
}

/// Common state that each page owns via composition.
///
/// Sensor / scroll / code-expansion bookkeeping uses a FLAT index space
/// keyed by `flatten(blocks)` visit order. Top-level blocks AND every
/// nested child of a `Block::Group` each get their own flat index, their
/// own widget [`Id`], and their own sensor — clicking a TOC entry for a
/// nested example scrolls to the example, not its parent group, and
/// expanding a child example's code block doesn't ripple to siblings.
pub struct State {
    pub page_index: usize,
    load: RefCell<Load>,
    descriptions: OnceCell<HashMap<&'static str, Vec<markdown::Item>>>,
    /// Parsed markdown items keyed by path. For `Block::Example`, this is
    /// the code-snippet body. For `Block::Md`, this is the body with the
    /// first heading peeled off (rendered separately as a depth-aware heading).
    pub md_items: HashMap<&'static str, Option<Vec<markdown::Item>>>,
    /// Raw markdown source keyed by path — kept for the copy button.
    pub md_raw: HashMap<&'static str, String>,
    /// Extracted first-heading title for `Block::Md` paths. `None` if not
    /// loaded yet; `Some("")` if the file had no heading.
    pub md_titles: HashMap<&'static str, Option<String>>,
    /// Sections in the last mounted table of contents, indexed by flat block position.
    pub visible: BTreeSet<usize>,
    /// The flat block under the reading line.
    pub reading: usize,
    /// Per-flat-block widget ids for `scroll_into_view` and sensors.
    /// `block_ids.len() == flatten(blocks).len()`.
    pub block_ids: Vec<Id>,
    pub scrollable_id: Id,
    /// FLAT block positions whose code block is expanded.
    pub code_expanded: BTreeSet<usize>,
    /// The page's anchors, from the loaded Markdown or the bundled outlines.
    pub anchors: Vec<Anchor>,
    blocks: &'static [Block],
}

enum Load {
    Unvisited,
    Loading { pending: Option<Target> },
    Ready,
}

/// Where to scroll once the page's Markdown has loaded.
enum Target {
    Block(usize),
    Anchor(String),
}

impl State {
    pub fn new(page_index: usize, blocks: &'static [Block]) -> Self {
        let flat_count = flatten(blocks).len();
        let mut state = Self {
            page_index,
            load: RefCell::new(Load::Unvisited),
            descriptions: OnceCell::new(),
            md_items: HashMap::new(),
            md_raw: HashMap::new(),
            md_titles: HashMap::new(),
            visible: BTreeSet::new(),
            reading: 0,
            block_ids: (0..flat_count).map(|_| Id::unique()).collect(),
            scrollable_id: Id::unique(),
            code_expanded: BTreeSet::new(),
            anchors: Vec::new(),
            blocks,
        };
        let anchors = anchor::anchors(&flatten(blocks), |path| state.outline(path));
        state.anchors = anchors;
        state
    }

    /// The headings of the Markdown at `path`: loaded, or bundled at build time.
    fn outline(&self, path: &'static str) -> Outline<'_> {
        if let Some(source) = self.md_raw.get(path) {
            return heading::outline(source);
        }
        bundled::OUTLINES
            .binary_search_by_key(&path, |&(key, ..)| key)
            .map_or(
                Outline {
                    title: None,
                    body: Vec::new(),
                },
                |i| Outline {
                    title: bundled::OUTLINES[i].1,
                    body: bundled::OUTLINES[i].2.to_vec(),
                },
            )
    }

    /// The anchor id of the heading at `place` in the block at flat index `block`.
    pub(crate) fn heading(&self, block: usize, place: Place) -> Option<&str> {
        self.anchors
            .iter()
            .find(|anchor| anchor.block == block && anchor.place == place)
            .map(|anchor| anchor.id.as_str())
    }

    /// Resolve a URL fragment to an anchor. A fragment may also name a
    /// section by the slug of its title or by the end of its file's name.
    pub(crate) fn anchor(&self, fragment: &str) -> Option<&Anchor> {
        if let Some(anchor) = self.anchors.iter().find(|anchor| anchor.id == fragment) {
            return Some(anchor);
        }
        let block = flatten(self.blocks).iter().position(|(block, _)| {
            if block
                .toc_title(self)
                .is_some_and(|title| anchor::slug(title) == fragment)
            {
                return true;
            }
            match block {
                Block::Md(path) => Path::new(path)
                    .file_stem()
                    .and_then(|stem| stem.to_str())
                    .is_some_and(|stem| {
                        stem.strip_suffix(fragment)
                            .is_some_and(|p| p.ends_with('-'))
                    }),
                _ => false,
            }
        })?;
        self.anchors.iter().find(|anchor| {
            anchor.block == block && matches!(anchor.place, Place::Card | Place::Title)
        })
    }

    /// The widget to scroll to for `anchor`.
    fn target(&self, anchor: &Anchor) -> Option<Id> {
        match anchor.place {
            Place::Card => self.block_ids.get(anchor.block).cloned(),
            Place::Title | Place::Body(_) => Some(permalink::id(&anchor.id)),
        }
    }

    fn descriptions(&self) -> &HashMap<&'static str, Vec<markdown::Item>> {
        self.descriptions.get_or_init(|| {
            flatten(self.blocks)
                .into_iter()
                .filter_map(|(block, _)| match block {
                    Block::Example {
                        description: Some(copy),
                        ..
                    } => Some((*copy, markdown::parse(copy).collect())),
                    _ => None,
                })
                .collect()
        })
    }

    fn title(&self, path: &str) -> Option<&str> {
        if let Some(loaded) = self.md_titles.get(path) {
            return loaded.as_deref().filter(|s| !s.is_empty());
        }
        let i = bundled::OUTLINES
            .binary_search_by_key(&path, |&(key, ..)| key)
            .ok()?;
        bundled::OUTLINES[i].1.map(|(_, title)| title)
    }

    pub(crate) fn unvisited(&self) -> bool {
        matches!(*self.load.borrow(), Load::Unvisited)
    }

    fn loading(&self) -> bool {
        matches!(*self.load.borrow(), Load::Loading { .. })
    }

    /// Collapse the code panels and forget any pending section jump when leaving.
    pub fn reset_volatile(&mut self) {
        self.code_expanded.clear();
        if self.loading() {
            self.load.replace(Load::Loading { pending: None });
        }
    }

    pub fn init(&self) -> Task<super::Message> {
        if !self.unvisited() {
            return Task::none();
        }
        self.load.replace(Load::Loading { pending: None });
        self.descriptions();
        let page = self.page_index;
        let mut paths = Vec::new();
        for_each_path(self.blocks, &mut |path| paths.push(path));
        paths.sort_unstable();
        paths.dedup();
        Task::perform(
            async move {
                let mut sources = Vec::with_capacity(paths.len());
                for path in paths {
                    if let Ok(source) = load_snippet(path).await {
                        sources.push((path, source));
                    }
                }
                sources
            },
            move |sources| super::Message::Page(page, Message::Loaded(sources)),
        )
    }

    pub fn update(&mut self, event: &Message) -> Task<super::Message> {
        match event {
            Message::Loaded(sources) => {
                let articles: BTreeSet<_> = flatten(self.blocks)
                    .into_iter()
                    .filter_map(|(block, _)| {
                        if let Block::Md(path) = block {
                            Some(*path)
                        } else {
                            None
                        }
                    })
                    .collect();
                for (path, content) in sources {
                    let path = *path;
                    let mut body = content.as_str();
                    if articles.contains(path) {
                        let title = heading::split(content).map(|(_, title, remainder)| {
                            body = remainder;
                            title.to_owned()
                        });
                        self.md_titles.insert(path, title);
                    }
                    self.md_raw.insert(path, content.clone());
                    self.md_items.insert(
                        path,
                        Some(markdown::parse(body).map(api::prepare).collect()),
                    );
                }
                let anchors = anchor::anchors(&flatten(self.blocks), |path| self.outline(path));
                self.anchors = anchors;
                let message = match self.load.replace(Load::Ready) {
                    Load::Loading {
                        pending: Some(Target::Block(i)),
                    } => Message::ScrollTo(i),
                    Load::Loading {
                        pending: Some(Target::Anchor(id)),
                    } => Message::Reveal(id),
                    _ => return Task::none(),
                };
                Task::done(super::Message::Page(self.page_index, message))
            }
            Message::ScrollTranscript(id, target, animation) => {
                scroller::scroll_to(id.clone(), *target, *animation)
            }
            Message::Notice(title, detail) => {
                toast::show(toast::toast::<super::Message>(title).description(detail))
            }
            Message::ChooseFile => {
                let page = self.page_index;
                Task::perform(
                    async {
                        rfd::AsyncFileDialog::new()
                            .pick_file()
                            .await
                            .map(|file| file.file_name())
                    },
                    move |file| super::Message::Page(page, Message::FileSelected(file)),
                )
            }
            Message::FileSelected(_) | Message::CodeBlock(_) => Task::none(),
            Message::LinkClicked(url) => match url.strip_prefix('#') {
                Some("") => self.update(&Message::ScrollTo(0)),
                Some(fragment) => self.anchor(fragment).map_or_else(Task::none, |anchor| {
                    Task::done(super::Message::Navigate(
                        self.page_index,
                        Some(anchor.id.clone()),
                    ))
                }),
                None => open_link(url),
            },
            Message::VisibleSections(indices, reading) => {
                self.visible.clone_from(indices);
                self.reading = *reading;
                Task::none()
            }
            Message::ScrollTo(idx) if self.loading() => {
                self.load.replace(Load::Loading {
                    pending: Some(Target::Block(*idx)),
                });
                Task::none()
            }
            Message::Reveal(id) if self.loading() => {
                self.load.replace(Load::Loading {
                    pending: Some(Target::Anchor(id.clone())),
                });
                Task::none()
            }
            Message::Reveal(id) => self
                .anchor(id)
                .and_then(|anchor| self.target(anchor))
                .map(|target| reveal(self.scrollable_id.clone(), target))
                .unwrap_or_else(Task::none),
            Message::ScrollTo(idx) => self
                .block_ids
                .get(*idx)
                .cloned()
                .map(|id| reveal(self.scrollable_id.clone(), id))
                .unwrap_or_else(Task::none),
            Message::ExpandCode(idx) => {
                self.code_expanded.insert(*idx);
                Task::none()
            }
            Message::CopyCode(idx) => {
                let code = flatten(self.blocks)
                    .get(*idx)
                    .and_then(|(b, _)| match b {
                        Block::Example { snippet, .. } | Block::Expanded { snippet, .. }
                            if !snippet.is_empty() =>
                        {
                            Some(*snippet)
                        }
                        Block::Example { .. }
                        | Block::Expanded { .. }
                        | Block::Md(_)
                        | Block::Inline { .. }
                        | Block::Group { .. } => None,
                    })
                    .and_then(|p| self.md_raw.get(p))
                    .map(|raw| extract_code_from_markdown(raw))
                    .unwrap_or_default();
                let pi = self.page_index;
                iced::clipboard::write(code).map(move |_| super::Message::Page(pi, Message::Noop))
            }
            Message::Noop => Task::none(),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
async fn load_snippet(path: &str) -> Result<String, String> {
    let name = path
        .strip_prefix("examples/browser/")
        .ok_or_else(|| format!("Unknown snippet: {path}"))?;
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    read_to_string(file)
        .await
        .map_err(|error| error.to_string())
}

#[cfg(target_arch = "wasm32")]
async fn load_snippet(path: &str) -> Result<String, String> {
    bundled::snippet(path)
        .map(str::to_owned)
        .ok_or_else(|| format!("Unknown snippet: {path}"))
}

/// The path segment of a page title.
pub(crate) fn slug(title: &str) -> String {
    title.to_lowercase().replace(' ', "-")
}

/// Route documentation links to installed pages and external URLs to the system handler.
pub fn open_link(url: &str) -> Task<super::Message> {
    if url == "icedcn://examples/glyphs" {
        return Task::done(super::Message::GoTo("/examples/glyphs"));
    }
    if let Some(target) = url
        .strip_prefix("icedcn://component/")
        .or_else(|| url.strip_prefix("icedcn://guide/"))
    {
        return Task::done(super::Message::OpenComponent(target.to_owned()));
    }
    if url.starts_with("https://") || url.starts_with("http://") || url.starts_with("mailto:") {
        #[cfg(target_arch = "wasm32")]
        if let Some(window) = web_sys::window() {
            let _ =
                window.open_with_url_and_target_and_features(url, "_blank", "noopener,noreferrer");
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let url = url.to_owned();
            return Task::perform(async move { open::that_detached(url) }, |result| {
                if let Err(error) = result {
                    eprintln!("Could not open link: {error}");
                }
            })
            .discard();
        }
    }
    Task::none()
}

/// Extract the contents of the FIRST fenced code block from a markdown
/// source — strips the opening ```lang fence and the closing ```. Falls
/// back to the full input if no fence is present.
pub fn extract_code_from_markdown(raw: &str) -> String {
    let mut inside = false;
    let mut out: Vec<&str> = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            if inside {
                break;
            }
            inside = true;
            continue;
        }
        if inside {
            out.push(line);
        }
    }
    if out.is_empty() {
        raw.to_string()
    } else {
        out.join("\n")
    }
}

/// Scroll the page so `child` sits just below the sticky header, as nova's
/// `scroll-m` keeps a heading clear of it.
fn reveal<T: Send + 'static>(page: Id, child: Id) -> Task<T> {
    use iced::widget::operation::Animation;
    use iced::widget::operation::scrollable::{AbsoluteOffset, scroll_to};
    use iced::widget::selector::find;

    find(page.clone()).and_then(move |scroller| {
        let (page, child) = (page.clone(), child.clone());
        find(crate::app::HEADER).and_then(move |header| {
            let (page, top) = (page.clone(), scroller.bounds().y + header.bounds().height);
            find(child.clone()).and_then(move |child| {
                scroll_to(
                    page.clone(),
                    AbsoluteOffset {
                        x: None,
                        y: Some(child.bounds().y - top),
                    },
                    Animation::Instant,
                )
            })
        })
    })
}
