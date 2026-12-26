mod datatype_iri;
mod language_tag;

pub use datatype_iri::{DatatypeIri, DatatypeIriBuf};
pub use language_tag::{LanguageTag, LanguageTagBuf};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Literal {
    Simple {
        lexical_form: String,
    },
    Typed {
        lexical_form: String,
        datatype_iri: DatatypeIriBuf,
    },
    LanguageTagged {
        lexical_form: String,
        language_tag: LanguageTagBuf,
    },
}

pub type LiteralBuf = Literal;

impl From<&Literal> for LiteralBuf {
    fn from(literal: &Literal) -> Self {
        literal.clone()
    }
}
