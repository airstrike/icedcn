//! URL fragments for the headings and example cards of a page.
use super::Block;
use super::heading::Outline;
use std::collections::HashSet;

/// A fragment a page can be opened at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Anchor {
    pub id: String,
    /// The flat index of the block the anchor belongs to.
    pub block: usize,
    pub place: Place,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// An example card without a heading.
    Card,
    /// The heading of a group, an example or a Markdown section.
    Title,
    /// The nth heading in the body of a Markdown section.
    Body(usize),
}

/// The anchors of a page's flattened blocks, in page order.
///
/// A heading's id is its GitHub slug, prefixed with `api-` below an "API
/// Reference" heading. An example keeps its id. A heading that would repeat an
/// id already taken gets GitHub's `-1`, `-2` suffix.
pub fn anchors<'a>(
    blocks: &[(&'static Block, u8)],
    outline: impl Fn(&'static str) -> Outline<'a>,
) -> Vec<Anchor> {
    let mut ids = Ids {
        taken: blocks
            .iter()
            .filter_map(|(block, _)| match block {
                Block::Example { id, .. } | Block::Expanded { id, .. } => Some((*id).to_owned()),
                _ => None,
            })
            .collect(),
        api: None,
    };
    let mut anchors = Vec::new();
    for (index, &(block, depth)) in blocks.iter().enumerate() {
        // Sections rank as the headings they render: h2 at the top level.
        let rank = i32::from(depth) + 2;
        let anchor = |id: String, place: Place| Anchor {
            id,
            block: index,
            place,
        };
        match block {
            Block::Example { id, title, .. } if title.is_empty() => {
                anchors.push(anchor((*id).to_owned(), Place::Card));
            }
            Block::Example { id, .. } => {
                ids.scope(rank, false);
                anchors.push(anchor((*id).to_owned(), Place::Title));
            }
            Block::Expanded { id, .. } => anchors.push(anchor((*id).to_owned(), Place::Card)),
            Block::Group { title, .. } if !title.is_empty() => {
                anchors.push(anchor(ids.heading(rank, title), Place::Title));
            }
            Block::Md(path) => {
                let outline = outline(path);
                let offset = match outline.title {
                    Some((level, title)) => {
                        anchors.push(anchor(ids.heading(rank, title), Place::Title));
                        rank - i32::from(level)
                    }
                    None => i32::from(depth),
                };
                for (n, &(level, text)) in outline.body.iter().enumerate() {
                    let id = ids.heading(offset + i32::from(level), text);
                    anchors.push(anchor(id, Place::Body(n)));
                }
            }
            Block::Group { .. } | Block::Inline { .. } => {}
        }
    }
    anchors
}

struct Ids {
    taken: HashSet<String>,
    /// The rank of the "API Reference" heading whose section is open.
    api: Option<i32>,
}

impl Ids {
    /// Close the API section at a heading of `rank`, and report whether the
    /// heading falls inside it.
    fn scope(&mut self, rank: i32, opens: bool) -> bool {
        if self.api.is_some_and(|open| rank <= open) {
            self.api = None;
        }
        let inside = self.api.is_some() && !opens;
        if opens {
            self.api = Some(rank);
        }
        inside
    }

    fn heading(&mut self, rank: i32, text: &str) -> String {
        let slug = slug(text);
        let base = if self.scope(rank, slug == "api-reference") {
            format!("api-{slug}")
        } else {
            slug
        };
        let mut id = base.clone();
        let mut n = 0;
        while self.taken.contains(&id) {
            n += 1;
            id = format!("{base}-{n}");
        }
        self.taken.insert(id.clone());
        id
    }
}

/// GitHub's heading slug: lowercase, spaces become hyphens, and punctuation
/// other than hyphens and underscores is dropped.
pub fn slug(text: &str) -> String {
    text.trim()
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            '-' | '_' => Some(c),
            c if c.is_alphanumeric() => Some(c),
            _ => None,
        })
        .flat_map(char::to_lowercase)
        .collect()
}

#[cfg(test)]
mod tests;
