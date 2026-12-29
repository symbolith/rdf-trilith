use std::fmt;

use rdf_trilith_iri::Iri;
use snafu::{OptionExt, ensure};

use crate::link::{
    ConversionError, Link, NotAutolinkSnafu, ParseError, Target, UnsupportedTargetSnafu,
    UnsupportedTextSnafu, UnsupportedTitleSnafu,
};

/// An autolink `<iri>`.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub struct Autolink<'a>(&'a Iri);

impl<'a> Autolink<'a> {
    /// Parses one autolink; the input is the link and nothing else.
    pub fn parse(input: &'a str) -> Result<Self, ParseError> {
        let iri = input
            .strip_prefix('<')
            .and_then(|rest| rest.strip_suffix('>'))
            .context(NotAutolinkSnafu)?;
        Ok(Autolink(Iri::new(iri)?))
    }

    /// The IRI between the angle brackets.
    pub fn iri(&self) -> &'a str {
        self.0
    }
}

impl fmt::Display for Autolink<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "<{}>", self.0)
    }
}

impl From<Autolink<'_>> for Link {
    fn from(link: Autolink<'_>) -> Self {
        Link {
            target: Target::Absolute(link.0.to_owned()),
            text: None,
            title: None,
        }
    }
}

impl<'a> TryFrom<&'a Link> for Autolink<'a> {
    type Error = ConversionError;

    fn try_from(link: &'a Link) -> Result<Self, ConversionError> {
        ensure!(link.text.is_none(), UnsupportedTextSnafu);
        ensure!(link.title.is_none(), UnsupportedTitleSnafu);
        let Target::Absolute(iri) = &link.target else {
            return UnsupportedTargetSnafu.fail();
        };
        Ok(Autolink(iri))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_takes_an_iri_with_or_without_fragment() {
        for input in [
            "<https://rustjobs.dev/about/>",
            "<http://www.w3.org/ns/prov#wasAssociatedWith>",
            "<mailto:a@b.c>",
        ] {
            assert_eq!(Autolink::parse(input).unwrap().to_string(), input);
        }
    }

    #[test]
    fn parse_rejects_what_is_no_autolink() {
        for input in ["https://x.y/b", "<https://x.y/b", "https://x.y/b>"] {
            assert_eq!(Autolink::parse(input), Err(ParseError::NotAutolink));
        }
        for input in ["<me@x.y>", "<>", "<https://x.y/a b>"] {
            assert!(matches!(
                Autolink::parse(input),
                Err(ParseError::Iri { .. })
            ));
        }
    }
}
