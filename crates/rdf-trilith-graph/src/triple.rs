use rdf_trilith_term::{
    GraphName, GraphNameBuf, Object, ObjectBuf, Predicate, PredicateBuf, Subject, SubjectBuf,
};

pub trait Triple {
    fn subject(&self) -> Subject<'_>;
    fn predicate(&self) -> Predicate<'_>;
    fn object(&self) -> Object<'_>;
}

impl<Inner: Triple + ?Sized> Triple for &Inner {
    fn subject(&self) -> Subject<'_> {
        (**self).subject()
    }

    fn predicate(&self) -> Predicate<'_> {
        (**self).predicate()
    }

    fn object(&self) -> Object<'_> {
        (**self).object()
    }
}

impl Triple for (Subject<'_>, Predicate<'_>, Object<'_>) {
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

impl Triple for (SubjectBuf, PredicateBuf, ObjectBuf) {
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

impl Triple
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

impl Triple for (SubjectBuf, PredicateBuf, ObjectBuf, Option<GraphNameBuf>) {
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

#[cfg(test)]
mod tests {
    use rdf_trilith_term::{Iri, IriBuf, LexicalFormBuf, Literal};

    use super::*;

    fn iri(text: &str) -> &Iri {
        Iri::new(text).unwrap()
    }

    fn iri_buf(text: &str) -> IriBuf {
        IriBuf::new(text).unwrap()
    }

    fn simple(text: &str) -> Literal {
        Literal::Simple {
            lexical_form: LexicalFormBuf::new(text).unwrap(),
        }
    }

    #[test]
    fn borrowed_reads_positions() {
        let literal = simple("hello");
        let triple = (
            Subject::from(iri("http://x/s")),
            iri("http://x/p"),
            Object::from(&literal),
        );
        assert_eq!(triple.subject().as_iri(), Some(iri("http://x/s")));
        assert_eq!(triple.predicate(), iri("http://x/p"));
        assert_eq!(triple.object().as_literal(), Some(&literal));
    }

    #[test]
    fn owned_reads_positions() {
        let triple = (
            SubjectBuf::from(iri_buf("http://x/s")),
            iri_buf("http://x/p"),
            ObjectBuf::from(simple("hello")),
        );
        assert_eq!(triple.subject().as_iri(), Some(iri("http://x/s")));
        assert_eq!(triple.predicate(), iri("http://x/p"));
        assert_eq!(triple.object().as_literal(), Some(&simple("hello")));
    }

    #[test]
    fn quads_read_as_triples() {
        let owned = (
            SubjectBuf::from(iri_buf("http://x/s")),
            iri_buf("http://x/p"),
            ObjectBuf::from(iri_buf("http://x/o")),
            Some(GraphNameBuf::from(iri_buf("http://x/g"))),
        );
        let borrowed = (owned.subject(), owned.predicate(), owned.object(), None);
        assert_eq!(borrowed.subject(), owned.subject());
        assert_eq!(borrowed.predicate(), owned.predicate());
        assert_eq!(borrowed.object(), owned.object());
    }

    #[test]
    fn references_delegate() {
        let owned = (
            SubjectBuf::from(iri_buf("http://x/s")),
            iri_buf("http://x/p"),
            ObjectBuf::from(iri_buf("http://x/o")),
        );
        let reference = &owned;
        assert_eq!(reference.subject(), owned.subject());
        assert_eq!(reference.predicate(), owned.predicate());
        assert_eq!(reference.object(), owned.object());
    }
}
