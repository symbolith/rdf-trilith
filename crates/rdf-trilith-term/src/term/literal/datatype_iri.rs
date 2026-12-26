use rdf_trilith_macro_validated::{morphism, validated};

use crate::{Iri, IriBuf, ValidationError};

validated!(pub DatatypeIriBuf for DatatypeIri, validate_datatype_iri => ValidationError);
morphism!(DatatypeIriBuf for DatatypeIri => IriBuf for Iri);

const XSD_STRING: &str = "http://www.w3.org/2001/XMLSchema#string";
const RDF_LANG_STRING: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#langString";

fn validate_datatype_iri(input: &str) -> Result<(), ValidationError> {
    match input {
        XSD_STRING => Err(ValidationError::StringDatatype),
        RDF_LANG_STRING => Err(ValidationError::LanguageStringDatatype),
        _ => Iri::new(input)
            .map(|_| ())
            .map_err(|_| ValidationError::InvalidDatatypeIri),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_other_datatypes() {
        assert!(DatatypeIriBuf::new("http://www.w3.org/2001/XMLSchema#integer").is_ok());
    }

    #[test]
    fn rejects_string_and_language_string() {
        assert_eq!(
            DatatypeIriBuf::new(XSD_STRING),
            Err(ValidationError::StringDatatype)
        );
        assert_eq!(
            DatatypeIriBuf::new(RDF_LANG_STRING),
            Err(ValidationError::LanguageStringDatatype)
        );
    }

    #[test]
    fn rejects_invalid_iris() {
        assert_eq!(
            DatatypeIriBuf::new("not an iri"),
            Err(ValidationError::InvalidDatatypeIri)
        );
    }

    #[test]
    fn widens_into_iri() {
        let datatype = DatatypeIriBuf::new("http://www.w3.org/2001/XMLSchema#integer").unwrap();
        let iri: IriBuf = datatype.into();
        assert_eq!(
            &*iri,
            Iri::new("http://www.w3.org/2001/XMLSchema#integer").unwrap()
        );
    }
}
