use rdf_trilith_macro_validated::validated;

use crate::ValidationError;

validated!(pub LexicalFormBuf for LexicalForm, validate_lexical_form => ValidationError);

fn validate_lexical_form(_input: &str) -> Result<(), ValidationError> {
    Ok(())
}
