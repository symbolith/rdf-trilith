use std::fmt;

use rdf_trilith_iri::IriRelativeBuf;
use rdf_trilith_macro_validated::validated_str;
use snafu::{OptionExt, ensure};

use crate::link::{
    ConversionError, KeyBuf, Link, NotWikiLinkSnafu, ParseError, Target, UnsupportedTargetSnafu,
    UnsupportedTitleSnafu, ValidationError, validate_newline_free,
    validate_no_forbidden_characters,
};

/// A wiki link `[[target|text]]`, each part as written.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub struct WikiLink<'a> {
    target: &'a WikiTarget,
    text: Option<&'a WikiText>,
}

impl<'a> WikiLink<'a> {
    /// Parses one wiki link; the input is the link and nothing else.
    pub fn parse(input: &'a str) -> Result<Self, ParseError> {
        let inner = input
            .strip_prefix("[[")
            .and_then(|rest| rest.strip_suffix("]]"))
            .context(NotWikiLinkSnafu)?;
        let (target, text) = match inner.split_once('|') {
            Some((target, text)) => (target, Some(text)),
            None => (inner, None),
        };
        Ok(WikiLink {
            target: WikiTarget::new(target)?,
            text: text.map(WikiText::new).transpose()?,
        })
    }

    /// The target as written, path and section.
    pub fn target(&self) -> &'a str {
        self.target
    }

    /// The target without its section: `a/x` of `a/x#s`.
    pub fn path(&self) -> &'a str {
        self.target.path()
    }

    /// The section after `#`, if the target has one.
    pub fn section(&self) -> Option<&'a str> {
        self.target.section().map(|section| -> &str { section })
    }

    /// The text after `|`, if the link has one.
    pub fn text(&self) -> Option<&'a str> {
        self.text.map(|text| -> &str { text })
    }
}

impl fmt::Display for WikiLink<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.text {
            Some(text) => write!(formatter, "[[{}|{text}]]", self.target),
            None => write!(formatter, "[[{}]]", self.target),
        }
    }
}

validated_str!(pub WikiTarget, validate_wiki_target => ValidationError);

impl WikiTarget {
    pub fn path(&self) -> &str {
        WikiTargetParts::split(self).path
    }

    pub fn section(&self) -> Option<&WikiSection> {
        WikiTargetParts::split(self)
            .section
            .and_then(|section| WikiSection::new(section).ok())
    }
}

fn validate_wiki_target(input: &str) -> Result<(), ValidationError> {
    validate_newline_free(input)?;
    let parts = WikiTargetParts::split(input);
    if parts.path.is_empty() {
        return Err(ValidationError::Empty);
    }
    parts.path.split('/').try_for_each(validate_wiki_segment)?;
    parts.section.map_or(Ok(()), validate_wiki_section)
}

fn validate_wiki_segment(segment: &str) -> Result<(), ValidationError> {
    if segment.is_empty() {
        return Err(ValidationError::EmptySegment);
    }
    validate_no_forbidden_characters(segment, &['|', '[', ']'])
}

struct WikiTargetParts<'a> {
    path: &'a str,
    section: Option<&'a str>,
}

impl<'a> WikiTargetParts<'a> {
    fn split(target: &'a str) -> Self {
        match target.split_once('#') {
            Some((path, section)) => WikiTargetParts {
                path,
                section: Some(section),
            },
            None => WikiTargetParts {
                path: target,
                section: None,
            },
        }
    }
}

validated_str!(pub WikiSection, validate_wiki_section => ValidationError);

fn validate_wiki_section(input: &str) -> Result<(), ValidationError> {
    validate_newline_free(input)?;
    if input.is_empty() {
        return Err(ValidationError::Empty);
    }
    validate_no_forbidden_characters(input, &['|', '[', ']'])
}

validated_str!(pub WikiText, validate_wiki_text => ValidationError);

fn validate_wiki_text(input: &str) -> Result<(), ValidationError> {
    validate_newline_free(input)?;
    if input.is_empty() {
        return Err(ValidationError::Empty);
    }
    validate_no_forbidden_characters(input, &['[', ']'])
}

impl TryFrom<WikiLink<'_>> for Link {
    type Error = ConversionError;

    fn try_from(link: WikiLink<'_>) -> Result<Self, ConversionError> {
        Ok(Link {
            target: target(link.target)?,
            text: link.text.map(ToString::to_string),
            title: None,
        })
    }
}

fn target(target: &WikiTarget) -> Result<Target, ConversionError> {
    match KeyBuf::new(target) {
        Ok(key) => Ok(Target::Key(key)),
        Err(_) => Ok(Target::Relative(IriRelativeBuf::new(target)?)),
    }
}

impl<'a> TryFrom<&'a Link> for WikiLink<'a> {
    type Error = ConversionError;

    fn try_from(link: &'a Link) -> Result<Self, ConversionError> {
        ensure!(link.title.is_none(), UnsupportedTitleSnafu);
        Ok(WikiLink {
            target: wiki_target(&link.target)?,
            text: link.text.as_deref().map(WikiText::new).transpose()?,
        })
    }
}

fn wiki_target(target: &Target) -> Result<&WikiTarget, ConversionError> {
    match target {
        Target::Key(key) => Ok(WikiTarget::new(key)?),
        Target::Relative(iri) => Ok(WikiTarget::new(iri)?),
        Target::Absolute(_) | Target::Empty => UnsupportedTargetSnafu.fail(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_target_and_text() {
        let link = WikiLink::parse("[[a/x#s|shown]]").unwrap();
        assert_eq!(link.target.path(), "a/x");
        assert_eq!(link.target.section(), Some(WikiSection::new("s").unwrap()));
        assert_eq!(link.text, Some(WikiText::new("shown").unwrap()));
        assert_eq!(WikiLink::parse("[[x]]").unwrap().text, None);
        assert_eq!(
            WikiLink::parse("[[x|a|b]]").unwrap().text,
            Some(WikiText::new("a|b").unwrap())
        );
    }

    #[test]
    fn parse_rejects_what_is_no_wiki_link() {
        for input in ["[x]", "[[x]", "[x]]", "x", "[[x]] "] {
            assert_eq!(WikiLink::parse(input), Err(ParseError::NotWikiLink));
        }
        for input in ["[[]]", "[[x|]]", "[[#s]]"] {
            assert_eq!(
                WikiLink::parse(input),
                Err(ParseError::Component {
                    source: ValidationError::Empty
                })
            );
        }
    }

    #[test]
    fn display_writes_what_parse_reads() {
        for input in ["[[x]]", "[[a b/x y]]", "[[a/x#s|shown]]", "[[x|a|b]]"] {
            assert_eq!(WikiLink::parse(input).unwrap().to_string(), input);
        }
    }

    #[test]
    fn wiki_target_valid() {
        for input in ["x", "a/x", "a b/x y", "x.y", "x#s", "a/x#s b", "x#s#t"] {
            assert_eq!(validate_wiki_target(input), Ok(()));
        }
    }

    #[test]
    fn wiki_target_invalid() {
        assert_eq!(validate_wiki_target(""), Err(ValidationError::Empty));
        assert_eq!(validate_wiki_target("#s"), Err(ValidationError::Empty));
        assert_eq!(validate_wiki_target("x#"), Err(ValidationError::Empty));
        assert_eq!(
            validate_wiki_target("/x"),
            Err(ValidationError::EmptySegment)
        );
        assert_eq!(
            validate_wiki_target("a/"),
            Err(ValidationError::EmptySegment)
        );
        assert_eq!(
            validate_wiki_target("a//x"),
            Err(ValidationError::EmptySegment)
        );
        for (input, character) in [("a|b", '|'), ("a[b", '['), ("a]b", ']'), ("x#s|t", '|')] {
            assert_eq!(
                validate_wiki_target(input),
                Err(ValidationError::ForbiddenCharacter { character })
            );
        }
    }

    #[test]
    fn wiki_section_valid() {
        for input in ["s", "a#b", "a/b"] {
            assert_eq!(validate_wiki_section(input), Ok(()));
        }
    }

    #[test]
    fn wiki_section_invalid() {
        assert_eq!(validate_wiki_section(""), Err(ValidationError::Empty));
        for (input, character) in [("a|b", '|'), ("a[b", '['), ("a]b", ']')] {
            assert_eq!(
                validate_wiki_section(input),
                Err(ValidationError::ForbiddenCharacter { character })
            );
        }
    }

    #[test]
    fn wiki_text_valid() {
        for input in ["a", "a|b", "a#b"] {
            assert_eq!(validate_wiki_text(input), Ok(()));
        }
    }

    #[test]
    fn wiki_text_invalid() {
        assert_eq!(validate_wiki_text(""), Err(ValidationError::Empty));
        for (input, character) in [("a[b", '['), ("a]b", ']')] {
            assert_eq!(
                validate_wiki_text(input),
                Err(ValidationError::ForbiddenCharacter { character })
            );
        }
    }
}
