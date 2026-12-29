use std::borrow::Cow;
use std::rc::Rc;
use std::sync::Arc;

use rdf_trilith_term::{
    Iri, IriBuf, Object, ObjectBuf, Predicate, PredicateBuf, Subject, SubjectBuf,
};

pub trait TriplePositions {
    fn subject(&self) -> Subject<'_>;
    fn predicate(&self) -> Predicate<'_>;
    fn object(&self) -> Object<'_>;

    fn eq_triple(&self, other: impl TriplePositions) -> bool
    where
        Self: Sized,
    {
        self.subject() == other.subject()
            && self.predicate() == other.predicate()
            && self.object() == other.object()
    }
}

impl TriplePositions for (Subject<'_>, Predicate<'_>, Object<'_>) {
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

impl TriplePositions for [&Iri; 3] {
    fn subject(&self) -> Subject<'_> {
        self[0].into()
    }

    fn predicate(&self) -> Predicate<'_> {
        self[1]
    }

    fn object(&self) -> Object<'_> {
        self[2].into()
    }
}

impl TriplePositions for (SubjectBuf, PredicateBuf, ObjectBuf) {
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

impl TriplePositions for [IriBuf; 3] {
    fn subject(&self) -> Subject<'_> {
        Subject::from(&*self[0])
    }

    fn predicate(&self) -> Predicate<'_> {
        &self[1]
    }

    fn object(&self) -> Object<'_> {
        Object::from(&*self[2])
    }
}

macro_rules! forward_triple_positions {
    ($($pointer:ty),+) => {
        $(
            impl<T: TriplePositions + ?Sized> TriplePositions for $pointer {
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
        )+
    };
}

forward_triple_positions!(&T, &mut T, Box<T>, Rc<T>, Arc<T>);

impl<T: TriplePositions + ToOwned + ?Sized> TriplePositions for Cow<'_, T> {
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

#[cfg(test)]
mod tests {
    use rdf_trilith_term::Literal;

    use super::*;

    fn iri(text: &str) -> &Iri {
        Iri::new(text).unwrap()
    }

    fn iri_buf(text: &str) -> IriBuf {
        IriBuf::new(text).unwrap()
    }

    fn simple(text: &str) -> Literal {
        Literal::Simple {
            lexical_form: text.to_owned(),
        }
    }

    fn owned() -> (SubjectBuf, PredicateBuf, ObjectBuf) {
        (
            SubjectBuf::from(iri_buf("http://x/s")),
            iri_buf("http://x/p"),
            ObjectBuf::from(iri_buf("http://x/o")),
        )
    }

    fn predicate_of(triple: impl TriplePositions) -> IriBuf {
        triple.predicate().into()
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
    fn iri_arrays_read_positions() {
        let borrowed = [iri("http://x/s"), iri("http://x/p"), iri("http://x/o")];
        assert_eq!(borrowed.subject().as_iri(), Some(iri("http://x/s")));
        assert_eq!(borrowed.predicate(), iri("http://x/p"));
        assert_eq!(borrowed.object().as_iri(), Some(iri("http://x/o")));
        let owned = [
            iri_buf("http://x/s"),
            iri_buf("http://x/p"),
            iri_buf("http://x/o"),
        ];
        assert_eq!(owned.subject(), borrowed.subject());
        assert_eq!(owned.predicate(), borrowed.predicate());
        assert_eq!(owned.object(), borrowed.object());
    }

    #[test]
    fn eq_triple_compares_across_forms() {
        let borrowed = [iri("http://x/s"), iri("http://x/p"), iri("http://x/o")];
        let different = [iri("http://x/s"), iri("http://x/p"), iri("http://x/other")];
        assert!(owned().eq_triple(borrowed));
        assert!(borrowed.eq_triple(owned()));
        assert!(!owned().eq_triple(different));
    }

    #[test]
    fn references_delegate() {
        let owned = owned();
        let reference = &owned;
        assert_eq!(reference.subject(), owned.subject());
        assert_eq!(reference.predicate(), owned.predicate());
        assert_eq!(reference.object(), owned.object());
    }

    #[test]
    fn pointers_delegate() {
        let expected = iri_buf("http://x/p");
        let mut triple = owned();
        assert_eq!(predicate_of(&mut triple), expected);
        assert_eq!(predicate_of(Box::new(owned())), expected);
        assert_eq!(predicate_of(Rc::new(owned())), expected);
        assert_eq!(predicate_of(Arc::new(owned())), expected);
        assert_eq!(predicate_of(Cow::Borrowed(&triple)), expected);
    }
}
