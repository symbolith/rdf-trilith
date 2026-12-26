#[derive(Debug, Clone, Copy, PartialEq, Eq, snafu::Snafu)]
pub enum ValidationError {
    #[snafu(display("invalid blank node label"))]
    InvalidBlankNodeLabel,
    #[snafu(display("invalid language tag"))]
    InvalidLanguageTag,
    #[snafu(display("invalid datatype IRI"))]
    InvalidDatatypeIri,
    #[snafu(display("xsd:string is the datatype of simple literals"))]
    StringDatatype,
    #[snafu(display("rdf:langString is the datatype of language-tagged literals"))]
    LanguageStringDatatype,
}
