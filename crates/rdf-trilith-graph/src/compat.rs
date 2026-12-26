#[cfg(feature = "oxrdf")]
mod oxrdf;

#[cfg(feature = "oxrdf")]
pub use oxrdf::{from_oxrdf, to_oxrdf};
