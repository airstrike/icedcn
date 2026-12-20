use super::{Anchor, Place, anchors, slug};
use crate::page::heading::{Outline, outline, split};
use crate::page::{Block, api, flatten};
use icedcn::widget::markdown;
use std::fs;
use std::path::Path;

#[test]
fn slugs_follow_github() {
    assert_eq!(slug("API Reference"), "api-reference");
    assert_eq!(slug("Badge with Icon"), "badge-with-icon");
    assert_eq!(slug("  Previous and Next  "), "previous-and-next");
    assert_eq!(
        slug("Glyphs · Image playground"),
        "glyphs--image-playground"
    );
    assert_eq!(slug("`Handle`: open_state?"), "handle-open_state");
    assert_eq!(slug("Input OTP"), "input-otp");
}

static PAGE: &[Block] = &[
    Block::Example {
        id: "item",
        title: "",
        description: None,
        snippet: "",
    },
    Block::Md("usage.md"),
    Block::Example {
        id: "badge",
        title: "Badge",
        description: None,
        snippet: "",
    },
    Block::Group {
        title: "API Reference",
        children: &[Block::Md("api-item.md"), Block::Md("api-handle.md")],
    },
    Block::Md("notes.md"),
];

fn outlines(path: &str) -> Outline<'static> {
    let (title, body): (_, &[(u8, &str)]) = match path {
        "usage.md" => (Some((2, "Usage")), &[(3, "Item"), (3, "Badge")]),
        "api-item.md" => (Some((3, "Item")), &[(4, "Item"), (4, "Badge")]),
        "api-handle.md" => (Some((3, "Item")), &[]),
        "notes.md" => (Some((2, "Item")), &[(2, "API Reference"), (3, "Usage")]),
        _ => (None, &[]),
    };
    Outline {
        title,
        body: body.to_vec(),
    }
}

#[test]
fn headings_take_the_api_prefix_and_github_suffixes() {
    let ids: Vec<_> = anchors(&flatten(PAGE), outlines)
        .into_iter()
        .map(|Anchor { id, block, place }| (id, block, place))
        .collect();
    let expected = [
        ("item", 0, Place::Card),
        ("usage", 1, Place::Title),
        // Example ids are taken first, so the headings get the suffix.
        ("item-1", 1, Place::Body(0)),
        ("badge-1", 1, Place::Body(1)),
        ("badge", 2, Place::Title),
        ("api-reference", 3, Place::Title),
        ("api-item", 4, Place::Title),
        ("api-item-1", 4, Place::Body(0)),
        ("api-badge", 4, Place::Body(1)),
        ("api-item-2", 5, Place::Title),
        // An h2 closes the API section; a second one opens another.
        ("item-2", 6, Place::Title),
        ("api-reference-1", 6, Place::Body(0)),
        ("api-usage", 6, Place::Body(1)),
    ];
    let expected: Vec<_> = expected
        .into_iter()
        .map(|(id, block, place)| (id.to_owned(), block, place))
        .collect();
    assert_eq!(ids, expected);
    assert_eq!(
        anchors(&flatten(PAGE), outlines),
        anchors(&flatten(PAGE), outlines),
        "ids are the same on every pass"
    );
}

/// The heading scan behind the bundled outlines finds exactly the headings
/// the article renders, so the nth link belongs to the nth heading.
#[test]
fn outlines_match_the_rendered_headings_of_every_snippet() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("snippets");
    let mut files = 0;
    for entry in fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|extension| extension != "md") {
            continue;
        }
        let source = fs::read_to_string(&path).unwrap();
        let body = match split(&source) {
            Some((_, _, body)) => body,
            None => &source,
        };
        let rendered: Vec<_> = markdown::parse(body)
            .map(api::prepare)
            .filter_map(|item| match item {
                markdown::Item::Heading(level, _) => Some(level as u8),
                _ => None,
            })
            .collect();
        let scanned: Vec<_> = outline(&source)
            .body
            .iter()
            .map(|&(level, _)| level)
            .collect();
        assert_eq!(scanned, rendered, "{}", path.display());
        files += 1;
    }
    assert!(files > 100);
}
