use std::borrow::Cow;
use std::rc::Rc;
use std::sync::Arc;

use rdf_trilith_term::{
    GraphName, GraphNameBuf, Object, ObjectBuf, Predicate, PredicateBuf, Subject, SubjectBuf,
};

use crate::triple::TriplePositions;

pub trait QuadPositions: TriplePositions {
    fn graph_name(&self) -> Option<GraphName<'_>>;

    fn eq_quad(&self, other: impl QuadPositions) -> bool
    where
        Self: Sized,
    {
        self.eq_triple(&other) && self.graph_name() == other.graph_name()
    }
}

impl TriplePositions
    for (
        Subject<'_>,
        Predicate<'_>,
        Object<'_>,
        Option<GraphName<'_>>,
    )
{
    fn subject(&self) -> Subject<'_> {
        self.0
    }

    fn predicate(&self) -> Predicate<'_> {
        self.1
    }

    fn object(&self) -> Object<'_> {
        self.2
    }
}

impl QuadPositions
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

impl<T: TriplePositions> TriplePositions for (T, Option<GraphName<'_>>) {
    fn subject(&self) -> Subject<'_> {
        self.0.subject()
    }

    fn predicate(&self) -> Predicate<'_> {
        self.0.predicate()
    }

    fn object(&self) -> Object<'_> {
        self.0.object()
    }
}

impl<T: TriplePositions> QuadPositions for (T, Option<GraphName<'_>>) {
    fn graph_name(&self) -> Option<GraphName<'_>> {
        self.1
    }
}

impl TriplePositions for (SubjectBuf, PredicateBuf, ObjectBuf, Option<GraphNameBuf>) {
    fn subject(&self) -> Subject<'_> {
        (&self.0).into()
    }

    fn predicate(&self) -> Predicate<'_> {
        &self.1
    }

    fn object(&self) -> Object<'_> {
        (&self.2).into()
    }
}

impl QuadPositions for (SubjectBuf, PredicateBuf, ObjectBuf, Option<GraphNameBuf>) {
    fn graph_name(&self) -> Option<GraphName<'_>> {
        self.3.as_ref().map(GraphName::from)
    }
}

impl<T: TriplePositions> TriplePositions for (T, Option<GraphNameBuf>) {
    fn subject(&self) -> Subject<'_> {
        self.0.subject()
    }

    fn predicate(&self) -> Predicate<'_> {
        self.0.predicate()
    }

    fn object(&self) -> Object<'_> {
        self.0.object()
    }
}

impl<T: TriplePositions> QuadPositions for (T, Option<GraphNameBuf>) {
    fn graph_name(&self) -> Option<GraphName<'_>> {
        self.1.as_ref().map(GraphName::from)
    }
}

macro_rules! forward_quad_positions {
    ($($pointer:ty),+) => {
        $(
            impl<T: QuadPositions + ?Sized> QuadPositions for $pointer {
                fn graph_name(&self) -> Option<GraphName<'_>> {
                    (**self).graph_name()
                }
            }
        )+
    };
}

forward_quad_positions!(&T, &mut T, Box<T>, Rc<T>, Arc<T>);

impl<T: QuadPositions + ToOwned + ?Sized> QuadPositions for Cow<'_, T> {
    fn graph_name(&self) -> Option<GraphName<'_>> {
        (**self).graph_name()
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

    fn owned() -> (SubjectBuf, PredicateBuf, ObjectBuf, Option<GraphNameBuf>) {
        (
            SubjectBuf::from(iri_buf("http://x/s")),
            iri_buf("http://x/p"),
            ObjectBuf::from(iri_buf("http://x/o")),
            Some(GraphNameBuf::from(iri_buf("http://x/g"))),
        )
    }

    fn graph_name_of(quad: impl QuadPositions) -> Option<GraphNameBuf> {
        quad.graph_name().map(GraphNameBuf::from)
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

    #[test]
    fn quads_read_as_triples() {
        let owned = owned();
        let borrowed = (owned.subject(), owned.predicate(), owned.object(), None);
        assert_eq!(borrowed.subject(), owned.subject());
        assert_eq!(borrowed.predicate(), owned.predicate());
        assert_eq!(borrowed.object(), owned.object());
    }

    #[test]
    fn pairs_add_a_graph_name() {
        let triple = (
            SubjectBuf::from(iri_buf("http://x/s")),
            iri_buf("http://x/p"),
            ObjectBuf::from(iri_buf("http://x/o")),
        );
        let name = GraphName::from(iri("http://x/g"));
        let borrowed = (&triple, Some(name));
        assert_eq!(borrowed.graph_name(), Some(name));
        assert_eq!(borrowed.subject(), triple.subject());
        assert_eq!(borrowed.predicate(), triple.predicate());
        assert_eq!(borrowed.object(), triple.object());
        let owned = (triple.clone(), Some(GraphNameBuf::from(name)));
        assert_eq!(owned.graph_name(), Some(name));
        assert_eq!(owned.subject(), triple.subject());
    }

    #[test]
    fn eq_quad_compares_graph_names() {
        let triple = (
            SubjectBuf::from(iri_buf("http://x/s")),
            iri_buf("http://x/p"),
            ObjectBuf::from(iri_buf("http://x/o")),
        );
        let named = (&triple, Some(GraphName::from(iri("http://x/g"))));
        let default = (&triple, None::<GraphName>);
        assert!(owned().eq_quad(named));
        assert!(!owned().eq_quad(default));
    }

    #[test]
    fn pointers_delegate() {
        let expected = Some(GraphNameBuf::from(iri_buf("http://x/g")));
        let mut quad = owned();
        assert_eq!(graph_name_of(&mut quad), expected);
        assert_eq!(graph_name_of(Box::new(owned())), expected);
        assert_eq!(graph_name_of(Rc::new(owned())), expected);
        assert_eq!(graph_name_of(Arc::new(owned())), expected);
        assert_eq!(graph_name_of(Cow::Borrowed(&quad)), expected);
    }
}
