//! Conversions between [`oxrdf`] triples and rdf-trilith-graph triples.
//!
//! - `oxrdf::Triple` -from_oxrdf-> `(SubjectBuf, PredicateBuf, ObjectBuf)`
//! - `impl Triple` -to_oxrdf-> `oxrdf::Triple`

use rdf_trilith_term::{ConversionError, ObjectBuf, PredicateBuf, SubjectBuf};

use crate::Triple;

pub fn from_oxrdf(
    triple: oxrdf::Triple,
) -> Result<(SubjectBuf, PredicateBuf, ObjectBuf), ConversionError> {
    Ok((
        triple.subject.into(),
        triple.predicate.into(),
        triple.object.try_into()?,
    ))
}

pub fn to_oxrdf(triple: impl Triple) -> oxrdf::Triple {
    oxrdf::Triple::new(
        oxrdf::NamedOrBlankNode::from(triple.subject()),
        oxrdf::NamedNodeRef::from(triple.predicate()),
        oxrdf::Term::from(triple.object()),
    )
}

#[cfg(test)]
mod tests {
    use rdf_trilith_term::{Iri, IriBuf, LexicalFormBuf, Literal};

    use super::*;

    fn iri(text: &str) -> IriBuf {
        IriBuf::new(text).unwrap()
    }

    #[test]
    fn owned_round_trip() {
        let triple = (
            SubjectBuf::from(iri("http://x/s")),
            iri("http://x/p"),
            ObjectBuf::from(Literal::Simple {
                lexical_form: LexicalFormBuf::new("hello").unwrap(),
            }),
        );
        let converted = to_oxrdf(&triple);
        assert_eq!(converted.to_string(), "<http://x/s> <http://x/p> \"hello\"");
        assert_eq!(from_oxrdf(converted), Ok(triple));
    }

    #[test]
    fn borrowed_converts() {
        let triple = (
            Iri::new("http://x/s").unwrap().into(),
            Iri::new("http://x/p").unwrap(),
            Iri::new("http://x/o").unwrap().into(),
        );
        assert_eq!(
            to_oxrdf(triple).to_string(),
            "<http://x/s> <http://x/p> <http://x/o>",
        );
    }
}
