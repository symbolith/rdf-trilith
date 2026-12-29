#![doc = include_str!("../README.md")]

mod autolink;
mod link;
mod markdown;
#[cfg(feature = "scanner")]
mod scan;
mod wiki;

pub use autolink::Autolink;
pub use link::{ConversionError, Key, KeyBuf, Link, ParseError, Target, ValidationError};
pub use markdown::MarkdownLink;
pub use rdf_trilith_iri::{IriBuf, IriRelativeBuf};
pub use wiki::WikiLink;
