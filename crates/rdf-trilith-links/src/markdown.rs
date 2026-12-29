use std::fmt;

use rdf_trilith_macro_validated::validated_str;
use snafu::{OptionExt, ensure};

use crate::link::{
    ConversionError, Link, NotMarkdownLinkSnafu, ParseError, Target, UnsupportedTargetSnafu,
    UnsupportedTextSnafu, UnsupportedTitleSnafu, ValidationError, validate_newline_free,
};

/// A markdown inline link `[text](destination "title")`, each part as written.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub struct MarkdownLink<'a> {
    text: &'a MarkdownText,
    destination: &'a MarkdownDestination,
    title: Option<&'a MarkdownTitle>,
}

impl<'a> MarkdownLink<'a> {
    /// Parses one inline link; the input is the link and nothing else.
    pub fn parse(input: &'a str) -> Result<Self, ParseError> {
        let rest = input.strip_prefix('[').context(NotMarkdownLinkSnafu)?;
        let text = split_text(rest);
        let parenthesized = text
            .rest
            .strip_prefix("](")
            .and_then(|rest| rest.strip_suffix(')'))
            .context(NotMarkdownLinkSnafu)?;
        let destination = split_destination(parenthesized.trim_matches(WHITESPACE))?;
        Ok(MarkdownLink {
            text: MarkdownText::new(text.part)?,
            destination: MarkdownDestination::new(destination.part)?,
            title: split_title(destination.rest)?
                .map(MarkdownTitle::new)
                .transpose()?,
        })
    }

    /// The text as written, backslash escapes included.
    pub fn text(&self) -> &'a str {
        self.text
    }

    /// The destination as written, without angle brackets.
    pub fn destination(&self) -> &'a str {
        self.destination
    }

    /// The title as written, without its delimiters.
    pub fn title(&self) -> Option<&'a str> {
        self.title.map(|title| -> &str { title })
    }
}

fn split_text(input: &str) -> Split<'_> {
    let end = BRACKETS.unmatched_closing(input).unwrap_or(input.len());
    Split::at(input, end)
}

fn split_destination(input: &str) -> Result<Split<'_>, ParseError> {
    match input.strip_prefix('<') {
        Some(bracketed) => split_bracketed_destination(bracketed),
        None => split_plain_destination(input),
    }
}

fn split_bracketed_destination(input: &str) -> Result<Split<'_>, ParseError> {
    let closing = unescaped(input)
        .find(|character| matches!(character.value, '<' | '>'))
        .filter(|character| character.value == '>')
        .context(NotMarkdownLinkSnafu)?;
    Ok(Split {
        part: &input[..closing.offset],
        rest: &input[closing.offset + 1..],
    })
}

fn split_plain_destination(input: &str) -> Result<Split<'_>, ParseError> {
    let split = Split::at(input, input.find(WHITESPACE).unwrap_or(input.len()));
    ensure!(PARENTHESES.balanced(split.part), NotMarkdownLinkSnafu);
    Ok(split)
}

fn split_title(rest: &str) -> Result<Option<&str>, ParseError> {
    let title = rest.trim_start_matches(WHITESPACE);
    if title.is_empty() {
        return Ok(None);
    }
    ensure!(title.len() < rest.len(), NotMarkdownLinkSnafu);
    TITLE_DELIMITERS
        .iter()
        .find_map(|delimiters| delimiters.strip(title))
        .map(Some)
        .context(NotMarkdownLinkSnafu)
}

impl fmt::Display for MarkdownLink<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let destination: &str = self.destination;
        let bare = plain(destination) && !(destination.is_empty() && self.title.is_some());
        if bare {
            write!(formatter, "[{}]({destination}", self.text)?;
        } else {
            write!(formatter, "[{}](<{destination}>", self.text)?;
        }
        if let Some(title) = self.title {
            write!(formatter, " {}", Delimited(title))?;
        }
        formatter.write_str(")")
    }
}

struct Delimited<'a>(&'a MarkdownTitle);

impl fmt::Display for Delimited<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let delimiters = TITLE_DELIMITERS
            .iter()
            .find(|delimiters| delimiters.fit(self.0))
            .unwrap_or(&DOUBLE_QUOTES);
        write!(
            formatter,
            "{}{}{}",
            delimiters.opening, self.0, delimiters.closing
        )
    }
}

validated_str!(pub MarkdownText, validate_markdown_text => ValidationError);

fn validate_markdown_text(input: &str) -> Result<(), ValidationError> {
    validate_newline_free(input)?;
    validate_escapes(input)?;
    if BRACKETS.balanced(input) {
        Ok(())
    } else {
        Err(ValidationError::UnbalancedBrackets)
    }
}

validated_str!(pub MarkdownDestination, validate_markdown_destination => ValidationError);

fn validate_markdown_destination(input: &str) -> Result<(), ValidationError> {
    validate_newline_free(input)?;
    validate_escapes(input)?;
    let angle_bracket = unescaped(input).find(|character| matches!(character.value, '<' | '>'));
    match angle_bracket.filter(|_| !plain(input)) {
        Some(Character { value, .. }) => {
            Err(ValidationError::ForbiddenCharacter { character: value })
        }
        None => Ok(()),
    }
}

fn plain(destination: &str) -> bool {
    !destination.starts_with('<')
        && !destination.contains(WHITESPACE)
        && PARENTHESES.balanced(destination)
}

validated_str!(pub MarkdownTitle, validate_markdown_title => ValidationError);

fn validate_markdown_title(input: &str) -> Result<(), ValidationError> {
    validate_newline_free(input)?;
    validate_escapes(input)?;
    if TITLE_DELIMITERS
        .iter()
        .any(|delimiters| delimiters.fit(input))
    {
        Ok(())
    } else {
        Err(ValidationError::UnescapedDelimiters)
    }
}

impl TryFrom<MarkdownLink<'_>> for Link {
    type Error = ConversionError;

    fn try_from(link: MarkdownLink<'_>) -> Result<Self, ConversionError> {
        Ok(Link {
            target: Target::parse(&unescape(link.destination))?,
            text: Some(unescape(link.text)),
            title: link.title.map(|title| unescape(title)),
        })
    }
}

fn unescape(escaped: &str) -> String {
    characters(escaped)
        .filter_map(Result::ok)
        .map(|character| character.value)
        .collect()
}

impl<'a> TryFrom<&'a Link> for MarkdownLink<'a> {
    type Error = ConversionError;

    fn try_from(link: &'a Link) -> Result<Self, ConversionError> {
        Ok(MarkdownLink {
            text: verbatim_text(link.text.as_deref().unwrap_or_default())?,
            destination: verbatim_destination(&link.target)?,
            title: link.title.as_deref().map(verbatim_title).transpose()?,
        })
    }
}

fn verbatim_text(text: &str) -> Result<&MarkdownText, ConversionError> {
    MarkdownText::new(text)
        .ok()
        .filter(|_| !text.contains('\\'))
        .context(UnsupportedTextSnafu)
}

fn verbatim_destination(target: &Target) -> Result<&MarkdownDestination, ConversionError> {
    let unescaped: &str = match target {
        Target::Key(key) => key,
        Target::Relative(iri) => iri,
        Target::Absolute(iri) => iri,
        Target::Empty => "",
    };
    MarkdownDestination::new(unescaped)
        .ok()
        .filter(|_| !unescaped.contains('\\'))
        .context(UnsupportedTargetSnafu)
}

fn verbatim_title(title: &str) -> Result<&MarkdownTitle, ConversionError> {
    MarkdownTitle::new(title)
        .ok()
        .filter(|_| !title.contains('\\'))
        .context(UnsupportedTitleSnafu)
}

const WHITESPACE: [char; 4] = [' ', '\t', '\n', '\r'];

struct Split<'a> {
    part: &'a str,
    rest: &'a str,
}

impl<'a> Split<'a> {
    fn at(input: &'a str, end: usize) -> Self {
        let (part, rest) = input.split_at(end);
        Split { part, rest }
    }
}

struct Delimiters {
    opening: char,
    closing: char,
}

const BRACKETS: Delimiters = Delimiters {
    opening: '[',
    closing: ']',
};

const DOUBLE_QUOTES: Delimiters = Delimiters {
    opening: '"',
    closing: '"',
};

const SINGLE_QUOTES: Delimiters = Delimiters {
    opening: '\'',
    closing: '\'',
};

const PARENTHESES: Delimiters = Delimiters {
    opening: '(',
    closing: ')',
};

const TITLE_DELIMITERS: [Delimiters; 3] = [DOUBLE_QUOTES, SINGLE_QUOTES, PARENTHESES];

impl Delimiters {
    fn strip<'a>(&self, delimited: &'a str) -> Option<&'a str> {
        delimited
            .strip_prefix(self.opening)?
            .strip_suffix(self.closing)
            .filter(|content| self.fit(content))
    }

    fn fit(&self, content: &str) -> bool {
        !unescaped(content).any(|character| [self.opening, self.closing].contains(&character.value))
    }

    fn balanced(&self, input: &str) -> bool {
        unescaped(input).try_fold(0, |depth, character| self.nest(depth, character.value))
            == Some(0)
    }

    fn unmatched_closing(&self, input: &str) -> Option<usize> {
        let mut depth = 0;
        unescaped(input)
            .find(|character| {
                let nested = self.nest(depth, character.value);
                depth = nested.unwrap_or_default();
                nested.is_none()
            })
            .map(|character| character.offset)
    }

    fn nest(&self, depth: usize, character: char) -> Option<usize> {
        if character == self.opening {
            Some(depth + 1)
        } else if character == self.closing {
            depth.checked_sub(1)
        } else {
            Some(depth)
        }
    }
}

#[derive(Clone, Copy)]
struct Character {
    offset: usize,
    value: char,
    escaped: bool,
}

fn validate_escapes(input: &str) -> Result<(), ValidationError> {
    characters(input).try_for_each(|character| character.map(drop))
}

fn unescaped(input: &str) -> impl Iterator<Item = Character> {
    characters(input)
        .filter_map(Result::ok)
        .filter(|character| !character.escaped)
}

fn characters(input: &str) -> impl Iterator<Item = Result<Character, ValidationError>> {
    let mut indices = input.char_indices();
    std::iter::from_fn(move || {
        let (offset, value) = indices.next()?;
        if value != '\\' {
            return Some(Ok(Character::plain(offset, value)));
        }
        let escaped = indices
            .next()
            .filter(|(_, value)| value.is_ascii_punctuation())
            .map(|(_, value)| Character::escaped(offset, value));
        Some(escaped.ok_or(ValidationError::InvalidEscape))
    })
}

impl Character {
    fn plain(offset: usize, value: char) -> Self {
        Character {
            offset,
            value,
            escaped: false,
        }
    }

    fn escaped(offset: usize, value: char) -> Self {
        Character {
            offset,
            value,
            escaped: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_keeps_the_destination_as_written() {
        for (input, destination) in [
            ("[a]()", ""),
            ("[a](<>)", ""),
            ("[a](x)", "x"),
            ("[a]( x )", "x"),
            ("[a](<x y>)", "x y"),
            ("[a](x(y))", "x(y)"),
            ("[a](a<b)", "a<b"),
            ("[a](./x.md)", "./x.md"),
            (r"[a](x\_y)", r"x\_y"),
            (r"[a](a\(b)", r"a\(b"),
            ("[a](https://x.y/b#s)", "https://x.y/b#s"),
        ] {
            assert_eq!(
                MarkdownLink::parse(input).unwrap().destination,
                MarkdownDestination::new(destination).unwrap()
            );
        }
    }

    #[test]
    fn parse_text() {
        for (input, text) in [
            ("[](x)", ""),
            ("[a](x)", "a"),
            ("[a[b]c](x)", "a[b]c"),
            (r"[a\]b](x)", r"a\]b"),
            ("[Type Act](20260608023505.md)", "Type Act"),
        ] {
            assert_eq!(
                MarkdownLink::parse(input).unwrap().text,
                MarkdownText::new(text).unwrap()
            );
        }
    }

    #[test]
    fn parse_title() {
        for (input, title) in [
            (r#"[a](x "t")"#, "t"),
            ("[a](x 't')", "t"),
            ("[a](x (t))", "t"),
            ("[a](x\n\"t\" )", "t"),
            (r#"[a](<> "t")"#, "t"),
            (r#"[a](x "t\"u")"#, r#"t\"u"#),
            (r#"[a](x 't"u')"#, r#"t"u"#),
        ] {
            assert_eq!(
                MarkdownLink::parse(input).unwrap().title,
                Some(MarkdownTitle::new(title).unwrap())
            );
        }
        assert_eq!(MarkdownLink::parse("[a](x)").unwrap().title, None);
    }

    #[test]
    fn parse_rejects_what_is_no_inline_link() {
        for input in [
            "a](x)",
            "[a]",
            "[a] (x)",
            "[a](x",
            "[a](x(y)",
            "[a](<x)",
            "[a](<x<y>)",
            "[a](x y)",
            r#"[a](x "t)"#,
            r#"[a](<x>"t")"#,
            r#"[a](x "t"u")"#,
            "[a][ref]",
        ] {
            assert_eq!(
                MarkdownLink::parse(input),
                Err(ParseError::NotMarkdownLink),
                "{input}"
            );
        }
    }

    #[test]
    fn parse_rejects_invalid_components() {
        for (input, source) in [
            ("[two\nlines](z)", ValidationError::ContainsNewline),
            (r"[a\x](z)", ValidationError::InvalidEscape),
            (r"[a](x\y)", ValidationError::InvalidEscape),
            (r#"[a](x "t\u")"#, ValidationError::InvalidEscape),
        ] {
            assert_eq!(
                MarkdownLink::parse(input),
                Err(ParseError::Component { source }),
                "{input}"
            );
        }
    }

    #[test]
    fn display_writes_what_parse_reads() {
        for input in [
            "[a](x)",
            "[a]()",
            "[](x)",
            "[a](<x y>)",
            "[a[b]c](x(y))",
            "[Type Act](20260608023505.md)",
            "[a](https://x.y/b#s)",
            r"[a](https://doi.org/10.1007/978-3-658-43705-3\_8)",
            r"[a\*b](a\(b)",
            r#"[a](./x.md "t")"#,
            r#"[a](<> "t")"#,
            r#"[a](x 't"u')"#,
            r#"[a](x (t"u'v))"#,
            r#"[a](<x y> "t")"#,
        ] {
            assert_eq!(MarkdownLink::parse(input).unwrap().to_string(), input);
        }
    }

    #[test]
    fn display_picks_one_spelling() {
        for (input, spelling) in [
            ("[a]( x )", "[a](x)"),
            ("[a](<x>)", "[a](x)"),
            ("[a](<>)", "[a]()"),
            ("[a](x 't')", r#"[a](x "t")"#),
            ("[a](x\t(t) )", r#"[a](x "t")"#),
        ] {
            assert_eq!(MarkdownLink::parse(input).unwrap().to_string(), spelling);
        }
    }

    #[test]
    fn markdown_text_valid() {
        for input in ["", "plain", "a[b]c", "[[x]]", r"a\]b", r"\[", r"\\"] {
            assert_eq!(validate_markdown_text(input), Ok(()));
        }
    }

    #[test]
    fn markdown_text_invalid() {
        assert_eq!(
            validate_markdown_text("a]b"),
            Err(ValidationError::UnbalancedBrackets)
        );
        assert_eq!(
            validate_markdown_text("[a"),
            Err(ValidationError::UnbalancedBrackets)
        );
        assert_eq!(
            validate_markdown_text(r"a\x"),
            Err(ValidationError::InvalidEscape)
        );
        assert_eq!(
            validate_markdown_text("a\\"),
            Err(ValidationError::InvalidEscape)
        );
        assert_eq!(
            validate_markdown_text("a\nb"),
            Err(ValidationError::ContainsNewline)
        );
    }

    #[test]
    fn markdown_destination_valid() {
        for input in ["", "x", "x y", "a<b", "a>b", "x(y", r"x\_y", r"a\<b c"] {
            assert_eq!(validate_markdown_destination(input), Ok(()), "{input}");
        }
    }

    #[test]
    fn markdown_destination_invalid() {
        assert_eq!(
            validate_markdown_destination(r"x\y"),
            Err(ValidationError::InvalidEscape)
        );
        assert_eq!(
            validate_markdown_destination("a\nb"),
            Err(ValidationError::ContainsNewline)
        );
        for (input, character) in [("<a", '<'), ("a<b c", '<'), ("a>b c", '>'), ("a(b>", '>')] {
            assert_eq!(
                validate_markdown_destination(input),
                Err(ValidationError::ForbiddenCharacter { character }),
                "{input}"
            );
        }
    }

    #[test]
    fn markdown_title_valid() {
        for input in [
            "",
            "plain",
            r#"a\"b"#,
            r#"a"b"#,
            "'single'",
            "(paren)",
            r#"a"b'c"#,
            r#"a"b'c\(d\)"#,
        ] {
            assert_eq!(validate_markdown_title(input), Ok(()));
        }
    }

    #[test]
    fn markdown_title_invalid() {
        assert_eq!(
            validate_markdown_title(r#"a"b'c(d"#),
            Err(ValidationError::UnescapedDelimiters)
        );
        assert_eq!(
            validate_markdown_title("a\\"),
            Err(ValidationError::InvalidEscape)
        );
        assert_eq!(
            validate_markdown_title(r"a\x"),
            Err(ValidationError::InvalidEscape)
        );
        assert_eq!(
            validate_markdown_title("a\nb"),
            Err(ValidationError::ContainsNewline)
        );
    }
}
