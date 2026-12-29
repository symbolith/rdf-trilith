use std::ops::Range;

use pulldown_cmark::{Event, LinkType, Options, Parser, Tag};

use crate::link::{Link, ParseError};

impl Link {
    /// Finds every link in `text` and yields each with its byte range.
    pub fn scan(text: &str) -> impl Iterator<Item = (Result<Self, ParseError>, Range<usize>)> {
        Parser::new_ext(text, Options::ENABLE_WIKILINKS)
            .into_offset_iter()
            .filter(|(event, _)| starts_link(event))
            .map(move |(_, span)| (Link::parse(&text[span.clone()]), span))
    }
}

fn starts_link(event: &Event<'_>) -> bool {
    matches!(
        event,
        Event::Start(Tag::Link {
            link_type: LinkType::Inline | LinkType::Autolink | LinkType::WikiLink { .. },
            ..
        })
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::link::{KeyBuf, Target};

    fn slices(text: &str) -> Vec<&str> {
        Link::scan(text).map(|(_, span)| &text[span]).collect()
    }

    #[test]
    fn scan_yields_each_link_with_its_span() {
        let text = "see [a](x \"t\") and [[k|shown]] and <https://x.y/b#s> end";
        assert_eq!(
            slices(text),
            ["[a](x \"t\")", "[[k|shown]]", "<https://x.y/b#s>"]
        );
        assert!(Link::scan(text).all(|(link, _)| link.is_ok()));
    }

    #[test]
    fn scan_types_the_link() {
        let links: Vec<_> = Link::scan("a [[offers]] b").collect();
        let (link, span) = &links[0];
        assert_eq!(
            link.as_ref().unwrap().target,
            Target::Key(KeyBuf::new("offers").unwrap())
        );
        assert_eq!(*span, 2..12);
    }

    #[test]
    fn scan_skips_code_escapes_and_forms_out_of_scope() {
        for text in [
            "`[no](code)`",
            "    [indented](code)\n",
            "```\n[fenced](code)\n```\n",
            "\\[escaped](y)",
            "[r][ref] and [ref]\n\n[ref]: z\n",
            "![image](p.png)",
            "<me@x.y>",
        ] {
            assert_eq!(slices(text), [""; 0], "{text}");
        }
    }

    #[test]
    fn scan_yields_a_rejected_link_as_an_error() {
        let text = "[two\nlines](z) and [[a b/x]] and [[x|]]";
        let links: Vec<_> = Link::scan(text).collect();
        assert_eq!(slices(text), ["[two\nlines](z)", "[[a b/x]]", "[[x|]]"]);
        assert!(links.iter().all(|(link, _)| link.is_err()));
    }
}
