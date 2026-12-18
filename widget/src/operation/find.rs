//! Find text in a page, as a browser's find bar does.
//!
//! [`search`] marks every match of a [`Query`] in the text under a widget,
//! tells the active match apart and scrolls every scrollable around it
//! until it shows. [`close`] clears the marks and leaves the active match
//! selected.
//!
//! # Example
//! ```no_run
//! use iced_core::widget::Id;
//! use icedcn_widget::operation::find;
//!
//! # #[derive(Debug, Clone)]
//! # enum Message { Found(find::Found) }
//! # fn update(article: Id) -> iced_runtime::Task<Message> {
//! find::search(article, find::Query::new("style"), find::Active::Visible).map(Message::Found)
//! # }
//! ```
use std::ops::Range;

use iced_core::widget::operation::scrollable::{AbsoluteOffset, Scrollable};
use iced_core::widget::operation::{Animation, Outcome, Text};
use iced_core::widget::{Id, Operation};
use iced_core::{Rectangle, Size, Vector};
use iced_runtime::{Action, Task, task};
use unicode_normalization::char::{decompose_canonical, is_combining_mark};

/// What to look for: case, accents and runs of whitespace don't matter, so
/// `resume  draft` finds "Résumé\ndraft".
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Query {
    tokens: Vec<Token>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Token {
    Char(char),
    Space,
}

impl Query {
    /// Creates a [`Query`] from the text typed into a find bar.
    pub fn new(text: &str) -> Self {
        let mut tokens = Vec::new();

        for c in text.chars() {
            if c.is_whitespace() {
                if tokens.last() != Some(&Token::Space) {
                    tokens.push(Token::Space);
                }
            } else {
                fold(c, |c| tokens.push(Token::Char(c)));
            }
        }

        Self { tokens }
    }

    /// Whether the [`Query`] finds nothing, having nothing to find.
    pub fn is_empty(&self) -> bool {
        self.tokens.is_empty()
    }

    /// Returns the byte ranges of the matches of the [`Query`] in `text`,
    /// in order and without overlaps.
    pub fn matches(&self, text: &str) -> Vec<Range<usize>> {
        if self.is_empty() || !self.may_match(text) {
            return Vec::new();
        }

        // Each folded character of the text, with the bytes of the
        // character it came from.
        let mut folded: Vec<(Token, Range<usize>)> = Vec::with_capacity(text.len());

        for (start, c) in text.char_indices() {
            let bytes = start..start + c.len_utf8();

            if c.is_whitespace() {
                folded.push((Token::Space, bytes));
                continue;
            }

            let before = folded.len();
            fold(c, |c| folded.push((Token::Char(c), bytes.clone())));

            // A mark that folds away belongs to the character before it, so
            // a match never ends between the two.
            if folded.len() == before
                && let Some(previous) = folded.last().map(|(_, bytes)| bytes.clone())
            {
                for (_, bytes) in folded.iter_mut().rev().take_while(|(_, b)| *b == previous) {
                    bytes.end = start + c.len_utf8();
                }
            }
        }

        let starts_char = |i: usize| i == 0 || folded[i - 1].1 != folded[i].1;
        let mut matches = Vec::new();
        let mut i = 0;

        while i < folded.len() {
            match self.match_at(&folded, i) {
                Some(end) if starts_char(i) && (end == folded.len() || starts_char(end)) => {
                    matches.push(folded[i].1.start..folded[end - 1].1.end);
                    i = end;
                }
                _ => i += 1,
            }
        }

        matches
    }

    /// The end of the match starting at `start`, if any.
    fn match_at(&self, folded: &[(Token, Range<usize>)], start: usize) -> Option<usize> {
        let mut at = start;

        for token in &self.tokens {
            match token {
                Token::Char(c) => {
                    if folded.get(at)?.0 != Token::Char(*c) {
                        return None;
                    }
                    at += 1;
                }
                Token::Space => {
                    if folded.get(at)?.0 != Token::Space {
                        return None;
                    }
                    while folded
                        .get(at)
                        .is_some_and(|(token, _)| *token == Token::Space)
                    {
                        at += 1;
                    }
                }
            }
        }

        Some(at)
    }

    /// Rules out most text without folding it: plain ASCII text holds a
    /// match only if it holds the first character of the query.
    fn may_match(&self, text: &str) -> bool {
        let Some(Token::Char(first)) = self.tokens.first() else {
            return true;
        };

        if !text.is_ascii() || !first.is_ascii() {
            return true;
        }

        let first = *first as u8;
        text.bytes().any(|byte| byte.to_ascii_lowercase() == first)
    }
}

/// Folds a character to what [`Query`] compares: lowercase, without accents.
fn fold(c: char, mut push: impl FnMut(char)) {
    if c.is_ascii() {
        push(c.to_ascii_lowercase());
        return;
    }

    decompose_canonical(c, |base| {
        if !is_combining_mark(base) {
            base.to_lowercase().for_each(&mut push);
        }
    });
}

/// Which match a [`search`] makes active.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Active {
    /// The first match at or below the top of the searched widget's
    /// viewport, or the first match if none is.
    Visible,
    /// The match at this index, wrapping around the number of matches.
    Index(usize),
}

/// What a [`search`] found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Found {
    /// The number of matches.
    pub count: usize,
    /// The index of the active match, if there are any.
    pub active: Option<usize>,
}

/// Marks every match of the [`Query`] in the text inside the widget with the
/// given [`Id`] and scrolls the active one into view.
///
/// The widget is usually the scrollable of a page. Searching again with the
/// same [`Query`] only redraws the text whose marks changed.
pub fn search(target: impl Into<Id>, query: Query, active: Active) -> Task<Found> {
    scan(target.into(), query, active, true)
}

/// Marks the matches of the [`Query`] again, after the text may have
/// changed, without scrolling anything.
pub fn refresh(target: impl Into<Id>, query: Query, active: Active) -> Task<Found> {
    scan(target.into(), query, active, false)
}

fn scan(target: Id, query: Query, active: Active, reveal: bool) -> Task<Found> {
    task::widget(Scan {
        scope: Scope::new(target),
        query,
        active,
        reveal,
        visits: 0,
        count: 0,
        first_visible: None,
        viewport: None,
        found: Vec::new(),
    })
}

/// Clears the marks inside the widget with the given [`Id`] and selects the
/// match of the [`Query`] at index `active`, if it can be selected.
pub fn close<T>(target: impl Into<Id>, query: Query, active: Option<usize>) -> Task<T> {
    task::effect(Action::widget(Close {
        scope: Scope::new(target.into()),
        query,
        active,
        count: 0,
    }))
}

/// Visits only the text inside the widget with the target [`Id`].
#[derive(Debug, Clone)]
struct Scope {
    target: Id,
    current: Option<Id>,
    inside: bool,
}

impl Scope {
    fn new(target: Id) -> Self {
        Self {
            target,
            current: None,
            inside: false,
        }
    }

    fn traverse<T>(
        operation: &mut T,
        scope: impl Fn(&mut T) -> &mut Self,
        operate: &mut dyn FnMut(&mut T),
    ) {
        let this = scope(operation);
        let entering = this.current.as_ref() == Some(&this.target);
        let inside = this.inside;
        this.inside |= entering;

        operate(operation);

        let this = scope(operation);
        this.inside = inside;
        this.current = None;
    }

    fn container(&mut self, id: Option<&Id>) {
        self.current = id.cloned();
    }
}

/// The n-th text visited inside the scope, with its matches.
struct Paragraph {
    visit: usize,
    first: usize,
    ranges: Vec<Range<usize>>,
}

struct Scan {
    scope: Scope,
    query: Query,
    active: Active,
    reveal: bool,
    visits: usize,
    count: usize,
    first_visible: Option<usize>,
    viewport: Option<Rectangle>,
    found: Vec<Paragraph>,
}

impl Operation<Found> for Scan {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<Found>)) {
        Scope::traverse(self, |scan| &mut scan.scope, &mut |scan| operate(scan));
    }

    fn container(&mut self, id: Option<&Id>, _bounds: Rectangle, _viewport: &Rectangle) {
        self.scope.container(id);
    }

    fn scrollable(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        _content: Size,
        translation: Vector,
        _state: &mut dyn Scrollable,
    ) {
        if id == Some(&self.scope.target) {
            self.viewport = Some(bounds + translation);
        }
    }

    fn text(&mut self, _id: Option<&Id>, bounds: Rectangle, state: &mut dyn Text) {
        if !self.scope.inside {
            return;
        }

        let visit = self.visits;
        let ranges = self.query.matches(&state.text());

        self.visits += 1;
        let _ = state.mark(&ranges, None);

        if ranges.is_empty() {
            return;
        }

        if self.first_visible.is_none()
            && self
                .viewport
                .is_some_and(|viewport| bounds.y + bounds.height > viewport.y)
        {
            self.first_visible = Some(self.count);
        }

        self.count += ranges.len();
        self.found.push(Paragraph {
            visit,
            first: self.count - ranges.len(),
            ranges,
        });
    }

    fn finish(&self) -> Outcome<Found> {
        if self.count == 0 {
            return Outcome::Some(Found::default());
        }

        let active = match self.active {
            Active::Visible => self.first_visible.unwrap_or(0),
            Active::Index(index) => index % self.count,
        };

        let Some(paragraph) = self
            .found
            .iter()
            .find(|paragraph| active < paragraph.first + paragraph.ranges.len())
        else {
            return Outcome::Some(Found::default());
        };

        Outcome::Chain(Box::new(Activate {
            scope: Scope::new(self.scope.target.clone()),
            visits: 0,
            visit: paragraph.visit,
            ranges: paragraph.ranges.clone(),
            local: active - paragraph.first,
            reveal: self.reveal,
            found: Found {
                count: self.count,
                active: Some(active),
            },
            bounds: None,
        }))
    }
}

/// Tells the active match apart in the one paragraph that holds it.
struct Activate {
    scope: Scope,
    visits: usize,
    visit: usize,
    ranges: Vec<Range<usize>>,
    local: usize,
    reveal: bool,
    found: Found,
    bounds: Option<Rectangle>,
}

impl Operation<Found> for Activate {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<Found>)) {
        Scope::traverse(self, |activate| &mut activate.scope, &mut |activate| {
            operate(activate);
        });
    }

    fn container(&mut self, id: Option<&Id>, _bounds: Rectangle, _viewport: &Rectangle) {
        self.scope.container(id);
    }

    fn text(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Text) {
        if !self.scope.inside {
            return;
        }

        if self.visits == self.visit {
            self.bounds = state.mark(&self.ranges, Some(self.local));
        }

        self.visits += 1;
    }

    fn finish(&self) -> Outcome<Found> {
        match self.bounds.filter(|_| self.reveal) {
            Some(target) => Outcome::Chain(Box::new(Reveal {
                target,
                found: self.found,
            })),
            None => Outcome::Some(self.found),
        }
    }
}

/// Scrolls every scrollable around the active match until it shows:
/// centered when it moves along the page, by the least distance across it.
struct Reveal {
    target: Rectangle,
    found: Found,
}

impl Operation<Found> for Reveal {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<Found>)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        content: Size,
        translation: Vector,
        state: &mut dyn Scrollable,
    ) {
        const MARGIN: f32 = 16.0;

        let center = self.target.center();
        let area = Rectangle::new(bounds.position(), content);

        if !area.contains(center) {
            return;
        }

        let visible = bounds + translation;
        let target = self.target;

        let y = if target.y < visible.y || target.y + target.height > visible.y + visible.height {
            center.y - visible.center_y()
        } else {
            0.0
        };

        // A match wider than the viewport shows from its start.
        let x = if target.x < visible.x || target.width > visible.width - 2.0 * MARGIN {
            target.x - MARGIN - visible.x
        } else if target.x + target.width > visible.x + visible.width {
            target.x + target.width + MARGIN - visible.x - visible.width
        } else {
            0.0
        };

        if x != 0.0 || y != 0.0 {
            state.scroll_by(AbsoluteOffset { x, y }, Animation::Instant, bounds, content);
        }
    }

    fn finish(&self) -> Outcome<Found> {
        Outcome::Some(self.found)
    }
}

struct Close {
    scope: Scope,
    query: Query,
    active: Option<usize>,
    count: usize,
}

impl<T> Operation<T> for Close {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<T>)) {
        Scope::traverse(self, |close| &mut close.scope, &mut |close| operate(close));
    }

    fn container(&mut self, id: Option<&Id>, _bounds: Rectangle, _viewport: &Rectangle) {
        self.scope.container(id);
    }

    fn text(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Text) {
        if !self.scope.inside {
            return;
        }

        let _ = state.mark(&[], None);

        let Some(active) = self.active else {
            return;
        };

        // Like a browser, closing replaces any selection with the match.
        state.deselect();

        let ranges = self.query.matches(&state.text());

        if let Some(range) = active
            .checked_sub(self.count)
            .and_then(|index| ranges.get(index))
        {
            state.select_range(range.clone());
        }

        self.count += ranges.len();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found<'a>(query: &str, text: &'a str) -> Vec<&'a str> {
        Query::new(query)
            .matches(text)
            .into_iter()
            .map(|range| &text[range])
            .collect()
    }

    #[test]
    fn ignores_case_and_accents() {
        assert_eq!(found("resume", "Résumé, RESUME"), ["Résumé", "RESUME"]);
        assert_eq!(found("ÉCOLE", "une école"), ["école"]);
    }

    #[test]
    fn any_whitespace_matches_a_space() {
        assert_eq!(
            found("the  end", "the\nend, the\t end"),
            ["the\nend", "the\t end"]
        );
        assert!(found("theend", "the end").is_empty());
    }

    #[test]
    fn matches_do_not_overlap() {
        assert_eq!(found("aa", "aaaa a"), ["aa", "aa"]);
    }

    #[test]
    fn matches_whole_characters() {
        assert_eq!(found("e", "e\u{301}te\u{301}"), ["e\u{301}", "e\u{301}"]);
        assert_eq!(found("s", "Straße"), ["S"]);
    }

    #[test]
    fn empty_query_finds_nothing() {
        assert!(Query::new("").is_empty());
        assert!(Query::new("").matches("text").is_empty());
    }
}
