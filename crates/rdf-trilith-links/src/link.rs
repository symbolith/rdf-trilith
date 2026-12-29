use rdf_trilith_iri::{IriBuf, IriRelativeBuf};
use rdf_trilith_macro_validated::validated;
use snafu::Snafu;

use crate::autolink::Autolink;
use crate::markdown::MarkdownLink;
use crate::wiki::WikiLink;

/// A link in its common form: target, text and title, unescaped and owned.
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct Link {
    pub target: Target,
    pub text: Option<String>,
    pub title: Option<String>,
}

impl Link {
    /// Parses one markdown link, wiki link or autolink; the input is the link and nothing else.
    pub fn parse(input: &str) -> Result<Self, ParseError> {
        match input.as_bytes() {
            [b'<', ..] => Ok(Link::from(Autolink::parse(input)?)),
            [b'[', b'[', ..] if input.ends_with("]]") => {
                Ok(Link::try_from(WikiLink::parse(input)?)?)
            }
            [b'[', ..] => Ok(Link::try_from(MarkdownLink::parse(input)?)?),
            _ => NotLinkSnafu.fail(),
        }
    }
}

/// Where a link points, sorted into the case that decides how it resolves.
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum Target {
    Key(KeyBuf),
    Relative(IriRelativeBuf),
    Absolute(IriBuf),
    Empty,
}

impl Target {
    /// Sorts an unescaped target string into its case.
    pub fn parse(input: &str) -> Result<Self, rdf_trilith_iri::ValidationError> {
        if input.is_empty() {
            return Ok(Target::Empty);
        }
        if let Ok(iri) = IriBuf::new(input) {
            return Ok(Target::Absolute(iri));
        }
        if let Ok(key) = KeyBuf::new(input) {
            return Ok(Target::Key(key));
        }
        Ok(Target::Relative(IriRelativeBuf::new(input)?))
    }
}

/// A string breaks the rule of a checked type.
#[derive(Debug, Clone, PartialEq, Eq, Snafu)]
pub enum ValidationError {
    #[snafu(display("newline is not allowed"))]
    ContainsNewline,
    #[snafu(display("must not be empty"))]
    Empty,
    #[snafu(display("segment must not be empty"))]
    EmptySegment,
    #[snafu(display("character {character:?} is not allowed"))]
    ForbiddenCharacter { character: char },
    #[snafu(display("unescaped square brackets must be balanced"))]
    UnbalancedBrackets,
    #[snafu(display("backslash must escape an ASCII punctuation character"))]
    InvalidEscape,
    #[snafu(display("unescaped double quote, single quote and parenthesis cannot occur together"))]
    UnescapedDelimiters,
}

/// A [`Link`] has a part that the requested form cannot spell.
#[derive(Debug, Clone, PartialEq, Eq, Snafu)]
#[snafu(visibility(pub))]
pub enum ConversionError {
    #[snafu(display("target cannot be expressed in this link form"))]
    UnsupportedTarget,
    #[snafu(display("display text cannot be expressed in this link form"))]
    UnsupportedText,
    #[snafu(display("title cannot be expressed in this link form"))]
    UnsupportedTitle,
    #[snafu(transparent)]
    Component { source: ValidationError },
    #[snafu(transparent)]
    Iri {
        source: rdf_trilith_iri::ValidationError,
    },
}

/// A string is not a link, or one of its parts is invalid.
#[derive(Debug, Clone, PartialEq, Eq, Snafu)]
#[snafu(visibility(pub))]
pub enum ParseError {
    #[snafu(display("not a markdown link, a wiki link or an autolink"))]
    NotLink,
    #[snafu(display("not a markdown inline link"))]
    NotMarkdownLink,
    #[snafu(display("not a wiki link"))]
    NotWikiLink,
    #[snafu(display("not an autolink"))]
    NotAutolink,
    #[snafu(transparent)]
    Component { source: ValidationError },
    #[snafu(transparent)]
    Iri {
        source: rdf_trilith_iri::ValidationError,
    },
    #[snafu(transparent)]
    Conversion { source: ConversionError },
}

validated!(pub KeyBuf for Key, validate_key => ValidationError);

fn validate_key(input: &str) -> Result<(), ValidationError> {
    validate_newline_free(input)?;
    if input.is_empty() {
        return Err(ValidationError::Empty);
    }
    validate_no_forbidden_characters(input, &['/', '.', '#'])
}

pub fn validate_newline_free(input: &str) -> Result<(), ValidationError> {
    if input.contains(['\n', '\r']) {
        return Err(ValidationError::ContainsNewline);
    }
    Ok(())
}

pub fn validate_no_forbidden_characters(
    input: &str,
    forbidden: &[char],
) -> Result<(), ValidationError> {
    match input
        .chars()
        .find(|character| forbidden.contains(character))
    {
        Some(character) => Err(ValidationError::ForbiddenCharacter { character }),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(input: &str) -> Target {
        Target::Key(KeyBuf::new(input).unwrap())
    }

    fn relative(input: &str) -> Target {
        Target::Relative(IriRelativeBuf::new(input).unwrap())
    }

    fn absolute(input: &str) -> Target {
        Target::Absolute(IriBuf::new(input).unwrap())
    }

    fn target(input: &str) -> Target {
        Link::parse(input).unwrap().target
    }

    #[test]
    fn parse_tells_the_forms_apart() {
        assert_eq!(target("[a](x)"), key("x"));
        assert_eq!(target("[[x]]"), key("x"));
        assert_eq!(target("<https://x.y/b#s>"), absolute("https://x.y/b#s"));
        assert_eq!(Link::parse("hello"), Err(ParseError::NotLink));
    }

    #[test]
    fn parse_takes_one_link_and_nothing_else() {
        assert_eq!(Link::parse(" [a](x)"), Err(ParseError::NotLink));
        assert_eq!(Link::parse("see [a](x)"), Err(ParseError::NotLink));
        assert_eq!(Link::parse("[a](x) "), Err(ParseError::NotMarkdownLink));
        assert_eq!(
            Link::parse("[a](x) and [b](y)"),
            Err(ParseError::NotMarkdownLink)
        );
        assert!(Link::parse("[[x]] ").is_err());
        assert!(Link::parse("<https://x.y/b> ").is_err());
    }

    #[test]
    fn target_sorts_a_string_into_its_case() {
        assert_eq!(Target::parse(""), Ok(Target::Empty));
        assert_eq!(Target::parse("x"), Ok(key("x")));
        assert_eq!(Target::parse("a b"), Ok(key("a b")));
        assert_eq!(Target::parse("./x.md"), Ok(relative("./x.md")));
        assert_eq!(Target::parse("#s"), Ok(relative("#s")));
        assert_eq!(
            Target::parse("https://x.y/b#s"),
            Ok(absolute("https://x.y/b#s"))
        );
        assert!(Target::parse("a b/x").is_err());
        assert!(Target::parse("git@github.com:symbolith/faces.git").is_err());
    }

    #[test]
    fn destination_is_unescaped_into_the_target() {
        let written = r"[LLMs and knowledge graphs](https://doi.org/10.1007/978-3-658-43705-3\_8)";
        let markdown = MarkdownLink::parse(written).unwrap();
        assert_eq!(
            markdown.destination(),
            r"https://doi.org/10.1007/978-3-658-43705-3\_8"
        );
        assert_eq!(markdown.to_string(), written);
        let link = Link::try_from(markdown).unwrap();
        assert_eq!(
            link.target,
            absolute("https://doi.org/10.1007/978-3-658-43705-3_8")
        );
        assert_eq!(
            MarkdownLink::try_from(&link).unwrap().to_string(),
            "[LLMs and knowledge graphs](https://doi.org/10.1007/978-3-658-43705-3_8)"
        );
    }

    #[test]
    fn escaped_destinations_keep_their_meaning() {
        for (written, unescaped, rewritten) in [
            (r"[a](x\_y)", key("x_y"), "[a](x_y)"),
            (r"[a](a\(b)", key("a(b"), "[a](<a(b>)"),
            (r"[a](a<b)", key("a<b"), "[a](a<b)"),
            (r"[a](./x\_y.md)", relative("./x_y.md"), "[a](./x_y.md)"),
        ] {
            let link = Link::parse(written).unwrap();
            assert_eq!(link.target, unescaped);
            assert_eq!(
                MarkdownLink::try_from(&link).unwrap().to_string(),
                rewritten
            );
            assert_eq!(target(rewritten), unescaped);
        }
    }

    #[test]
    fn targets_keep_their_case_across_forms() {
        for (wiki, markdown) in [
            ("[[x]]", "[](x)"),
            ("[[a b]]", "[](<a b>)"),
            ("[[a/x]]", "[](a/x)"),
            ("[[x#s]]", "[](x#s)"),
            ("[[20250320132259.md]]", "[](20250320132259.md)"),
        ] {
            let from_wiki = Link::parse(wiki).unwrap();
            assert_eq!(from_wiki.target, target(markdown));
            assert_eq!(
                MarkdownLink::try_from(&from_wiki).unwrap().to_string(),
                markdown
            );
            assert_eq!(WikiLink::try_from(&from_wiki).unwrap().to_string(), wiki);
        }
    }

    #[test]
    fn wiki_target_follows_the_shape_rule() {
        assert_eq!(target("[[offers]]"), key("offers"));
        assert_eq!(target("[[a/x#s]]"), relative("a/x#s"));
        for input in ["[[a b/x]]", "[a](<a b/x>)"] {
            assert!(matches!(
                Link::parse(input),
                Err(ParseError::Conversion {
                    source: ConversionError::Iri { .. }
                })
            ));
        }
    }

    #[test]
    fn markdown_relative_to_wiki() {
        let link = Link::parse("[a](x#s)").unwrap();
        let wiki = WikiLink::try_from(&link).unwrap();
        assert_eq!(wiki.path(), "x");
        assert_eq!(wiki.section(), Some("s"));
        assert_eq!(wiki.to_string(), "[[x#s|a]]");
    }

    #[test]
    fn wiki_without_text_becomes_markdown_with_empty_text() {
        let link = Link::parse("[[a/x#s]]").unwrap();
        let markdown = MarkdownLink::try_from(&link).unwrap();
        assert_eq!(markdown.destination(), "a/x#s");
        assert_eq!(markdown.text(), "");
    }

    #[test]
    fn empty_destination_becomes_empty_target() {
        assert_eq!(target("[a]()"), Target::Empty);
        assert_eq!(target("[a](<>)"), Target::Empty);
    }

    #[test]
    fn autolink_round_trip() {
        let link = Link::parse("<https://x.y/b>").unwrap();
        assert_eq!(
            Autolink::try_from(&link).unwrap().to_string(),
            "<https://x.y/b>"
        );
        assert_eq!(
            MarkdownLink::try_from(&link).unwrap().to_string(),
            "[](https://x.y/b)"
        );
        assert_eq!(
            WikiLink::try_from(&link),
            Err(ConversionError::UnsupportedTarget)
        );
    }

    #[test]
    fn link_owns_its_text_unescaped() {
        let link = Link::parse(r"[a\*b](x)").unwrap();
        assert_eq!(link.text.as_deref(), Some("a*b"));
        assert_eq!(
            MarkdownLink::try_from(&link).unwrap().to_string(),
            "[a*b](x)"
        );
        assert_eq!(WikiLink::try_from(&link).unwrap().to_string(), "[[x|a*b]]");
    }

    #[test]
    fn wiki_text_has_no_escapes() {
        let link = Link::parse(r"[[x|a\*b]]").unwrap();
        assert_eq!(link.text.as_deref(), Some(r"a\*b"));
        assert_eq!(
            WikiLink::try_from(&link).unwrap().to_string(),
            r"[[x|a\*b]]"
        );
        assert_eq!(
            MarkdownLink::try_from(&link),
            Err(ConversionError::UnsupportedText)
        );
    }

    #[test]
    fn text_that_needs_escaping_fits_no_form() {
        let link = Link::parse(r"[a\]b](x)").unwrap();
        assert_eq!(link.text.as_deref(), Some("a]b"));
        assert_eq!(
            MarkdownLink::try_from(&link),
            Err(ConversionError::UnsupportedText)
        );
        assert_eq!(
            WikiLink::try_from(&link),
            Err(ConversionError::Component {
                source: ValidationError::ForbiddenCharacter { character: ']' }
            })
        );
    }

    #[test]
    fn title_rejected_by_wiki_and_autolink() {
        let link = Link::parse(r#"[a](x "t\"u")"#).unwrap();
        assert_eq!(link.title.as_deref(), Some(r#"t"u"#));
        assert_eq!(
            WikiLink::try_from(&link),
            Err(ConversionError::UnsupportedTitle)
        );
        assert_eq!(
            Autolink::try_from(&link),
            Err(ConversionError::UnsupportedText)
        );
        assert_eq!(
            MarkdownLink::try_from(&link).unwrap().to_string(),
            r#"[a](x 't"u')"#
        );
    }

    #[test]
    fn targets_fall_into_the_cases_of_the_docs() {
        for input in ["[a](https://example.org/b)", "<https://example.org/b>"] {
            assert!(matches!(target(input), Target::Absolute(_)), "{input}");
        }
        for input in ["[a](x)", "[[x]]"] {
            assert!(matches!(target(input), Target::Key(_)), "{input}");
        }
        for input in [
            "[a](./x.md)",
            "[a](#s)",
            "[a](//example.org/a)",
            "[a](a/x.md)",
            "[a](a/x)",
            "[a](x.md)",
            "[a](x#s)",
            "[a](x.md#s)",
            "[[a/x]]",
            "[[x#s]]",
        ] {
            assert!(matches!(target(input), Target::Relative(_)), "{input}");
        }
    }

    #[test]
    fn key_valid() {
        for input in ["x", "a b", "offers", "Dashing"] {
            assert_eq!(validate_key(input), Ok(()));
        }
    }

    #[test]
    fn key_invalid() {
        assert_eq!(validate_key(""), Err(ValidationError::Empty));
        assert_eq!(validate_key("a\nb"), Err(ValidationError::ContainsNewline));
        for (input, character) in [("a/x", '/'), ("x.md", '.'), ("x#s", '#')] {
            assert_eq!(
                validate_key(input),
                Err(ValidationError::ForbiddenCharacter { character })
            );
        }
    }
}
