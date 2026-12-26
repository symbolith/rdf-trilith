use rdf_trilith_graph::Triple;
use rdf_trilith_term::{
    GraphName, GraphNameBuf, Object, ObjectBuf, Predicate, PredicateBuf, Subject, SubjectBuf,
};

pub trait Quad: Triple {
    fn graph_name(&self) -> Option<GraphName<'_>>;
}

impl<Inner: Quad + ?Sized> Quad for &Inner {
    fn graph_name(&self) -> Option<GraphName<'_>> {
        (**self).graph_name()
    }
}

impl Quad
    for (
        Subject<'_>,
        Predicate<'_>,
        Object<'_>,
        Option<GraphName<'_>>,
    )
{
    fn graph_name(&self) -> Option<GraphName<'_>> {
        self.3
    }
}

impl Quad for (SubjectBuf, PredicateBuf, ObjectBuf, Option<GraphNameBuf>) {
    fn graph_name(&self) -> Option<GraphName<'_>> {
        self.3.as_ref().map(GraphName::from)
    }
}

#[cfg(test)]
mod tests {
    use rdf_trilith_term::{Iri, IriBuf};

    use super::*;

    fn iri(text: &str) -> &Iri {
        Iri::new(text).unwrap()
    }

    fn iri_buf(text: &str) -> IriBuf {
        IriBuf::new(text).unwrap()
    }

    #[test]
    fn borrowed_reads_graph_name() {
        let quad = (
            Subject::from(iri("http://x/s")),
            iri("http://x/p"),
            Object::from(iri("http://x/o")),
            Some(GraphName::from(iri("http://x/g"))),
        );
        assert_eq!(quad.graph_name(), Some(GraphName::from(iri("http://x/g"))));
        assert_eq!(quad.subject().as_iri(), Some(iri("http://x/s")));
    }

    #[test]
    fn owned_reads_graph_name() {
        let quad = (
            SubjectBuf::from(iri_buf("http://x/s")),
            iri_buf("http://x/p"),
            ObjectBuf::from(iri_buf("http://x/o")),
            None,
        );
        let reference = &quad;
        assert_eq!(reference.graph_name(), None);
        assert_eq!(quad.object().as_iri(), Some(iri("http://x/o")));
    }
}
