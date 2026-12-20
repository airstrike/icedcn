/// Split off the first nonblank line when it is a level 1–3 ATX heading, and
/// return its level, its text and the rest of the source. Both the build-time
/// navigation index and the loaded article use this rule.
pub fn split(source: &str) -> Option<(u8, &str, &str)> {
    let first = source.trim_start();
    let (line, body) = first.split_once('\n').unwrap_or((first, ""));
    let (level, title) = [(3, "### "), (2, "## "), (1, "# ")]
        .into_iter()
        .find_map(|(level, marker)| Some((level, line.strip_prefix(marker)?)))?;
    Some((level, title.trim(), body))
}

/// The headings of a Markdown file with their levels: the title [`split`]
/// takes off, if it is not empty, then the ATX headings of the remaining body.
pub struct Outline<'a> {
    pub title: Option<(u8, &'a str)>,
    pub body: Vec<(u8, &'a str)>,
}

pub fn outline(source: &str) -> Outline<'_> {
    let (title, body) = match split(source) {
        Some((level, title, body)) => ((!title.is_empty()).then_some((level, title)), body),
        None => (None, source),
    };
    Outline {
        title,
        body: headings(body).collect(),
    }
}

/// The ATX headings of `source` outside fenced code blocks, in order.
pub fn headings(source: &str) -> impl Iterator<Item = (u8, &str)> {
    let mut fence: Option<(char, usize)> = None;
    source.lines().filter_map(move |line| {
        let indent = line.len() - line.trim_start_matches(' ').len();
        if indent > 3 {
            return None;
        }
        let line = line.trim_start_matches(' ');
        let marker = line.chars().next()?;
        let run = line.chars().take_while(|&c| c == marker).count();
        if let Some((open, length)) = fence {
            if marker == open && run >= length && line[run..].trim().is_empty() {
                fence = None;
            }
            return None;
        }
        if matches!(marker, '`' | '~') && run >= 3 {
            fence = Some((marker, run));
            return None;
        }
        if marker != '#' || run > 6 {
            return None;
        }
        let rest = &line[run..];
        if !rest.is_empty() && !rest.starts_with([' ', '\t']) {
            return None;
        }
        let text = rest.trim();
        let text = text.trim_end_matches('#');
        let text = if text.is_empty() || text.ends_with([' ', '\t']) {
            text.trim_end()
        } else {
            rest.trim()
        };
        Some((run as u8, text))
    })
}
