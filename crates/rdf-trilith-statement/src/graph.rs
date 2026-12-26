use std::collections::HashSet;

use rdf_trilith_term::{ObjectBuf, PredicateBuf, SubjectBuf};

use crate::triple::TriplePositions;

pub trait Graph {
    fn triples(&self) -> impl Iterator<Item = &impl TriplePositions>;
    fn contains(&self, triple: impl TriplePositions) -> bool;
    fn len(&self) -> usize;

    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

pub trait GraphMut: Graph {
    fn insert(&mut self, triple: impl TriplePositions) -> bool;
    fn remove(&mut self, triple: impl TriplePositions) -> bool;
}

impl<T: Graph> Graph for &T {
    fn triples(&self) -> impl Iterator<Item = &impl TriplePositions> {
        (**self).triples()
    }

    fn contains(&self, triple: impl TriplePositions) -> bool {
        (**self).contains(triple)
    }

    fn len(&self) -> usize {
        (**self).len()
    }
}

impl<T: Graph> Graph for &mut T {
    fn triples(&self) -> impl Iterator<Item = &impl TriplePositions> {
        (**self).triples()
    }

    fn contains(&self, triple: impl TriplePositions) -> bool {
        (**self).contains(triple)
    }

    fn len(&self) -> usize {
        (**self).len()
    }
}

impl<T: GraphMut> GraphMut for &mut T {
    fn insert(&mut self, triple: impl TriplePositions) -> bool {
        (**self).insert(triple)
    }

    fn remove(&mut self, triple: impl TriplePositions) -> bool {
        (**self).remove(triple)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MemoryGraph(HashSet<(SubjectBuf, PredicateBuf, ObjectBuf)>);

impl MemoryGraph {
    pub fn new() -> Self {
        Self(HashSet::new())
    }
}

impl Graph for MemoryGraph {
    fn triples(&self) -> impl Iterator<Item = &impl TriplePositions> {
        self.0.iter()
    }

    fn contains(&self, triple: impl TriplePositions) -> bool {
        self.0.contains(&owned(triple))
    }

    fn len(&self) -> usize {
        self.0.len()
    }
}

fn owned(triple: impl TriplePositions) -> (SubjectBuf, PredicateBuf, ObjectBuf) {
    (
        triple.subject().into(),
        triple.predicate().into(),
        triple.object().into(),
    )
}

impl GraphMut for MemoryGraph {
    fn insert(&mut self, triple: impl TriplePositions) -> bool {
        self.0.insert(owned(triple))
    }

    fn remove(&mut self, triple: impl TriplePositions) -> bool {
        self.0.remove(&owned(triple))
    }
}

#[cfg(test)]
mod tests {
    use rdf_trilith_term::{Iri, IriBuf, Object, Predicate, Subject};

    use super::*;

    fn iri(text: &str) -> &Iri {
        Iri::new(text).unwrap()
    }

    fn iri_buf(text: &str) -> IriBuf {
        IriBuf::new(text).unwrap()
    }

    fn example() -> (SubjectBuf, PredicateBuf, ObjectBuf) {
        (
            iri_buf("http://x/s").into(),
            iri_buf("http://x/p"),
            iri_buf("http://x/o").into(),
        )
    }

    fn borrowed() -> (Subject<'static>, Predicate<'static>, Object<'static>) {
        (
            iri("http://x/s").into(),
            iri("http://x/p"),
            iri("http://x/o").into(),
        )
    }

    fn subjects(graph: &impl Graph) -> Vec<Subject<'_>> {
        graph.triples().map(|triple| triple.subject()).collect()
    }

    #[test]
    fn insert_owned_borrowed_and_reference() {
        let mut graph = MemoryGraph::new();
        assert!(graph.insert(example()));
        assert!(!graph.insert(borrowed()));
        let owned = example();
        assert!(!graph.insert(&owned));
        assert!(graph.contains(owned));
        assert_eq!(graph.len(), 1);
    }

    #[test]
    fn contains_and_remove() {
        let mut graph = MemoryGraph::new();
        graph.insert(example());
        assert!(graph.contains(borrowed()));
        assert!(graph.remove(example()));
        assert!(graph.is_empty());
    }

    #[test]
    fn subjects_outlive_the_iteration() {
        let mut graph = MemoryGraph::new();
        graph.insert(example());
        assert_eq!(subjects(&graph), vec![Subject::from(iri("http://x/s"))]);
    }

    #[test]
    fn generic_graph_bound_accepts_memory_and_reference() {
        fn count(graph: impl Graph) -> usize {
            graph.len()
        }
        let mut graph = MemoryGraph::new();
        graph.insert(example());
        assert_eq!(count(&graph), 1);
        assert_eq!(count(&mut graph), 1);
        assert_eq!(count(graph), 1);
    }

    #[test]
    fn references_delegate() {
        let mut graph = MemoryGraph::new();
        {
            let mut mutable = &mut graph;
            assert!(GraphMut::insert(&mut mutable, example()));
            assert!(GraphMut::remove(&mut mutable, borrowed()));
            assert!(GraphMut::insert(&mut mutable, example()));
            assert!(Graph::contains(&mutable, borrowed()));
            assert_eq!(subjects(&mutable).len(), 1);
        }
        let shared = &graph;
        assert!(Graph::contains(&shared, borrowed()));
        assert_eq!(subjects(&shared).len(), 1);
        assert_eq!(Graph::len(&shared), 1);
    }

    #[test]
    fn borrowed_store_implements_graph() {
        struct BorrowedGraph<'a>(HashSet<(Subject<'a>, Predicate<'a>, Object<'a>)>);

        impl Graph for BorrowedGraph<'_> {
            fn triples(&self) -> impl Iterator<Item = &impl TriplePositions> {
                self.0.iter()
            }

            fn contains(&self, triple: impl TriplePositions) -> bool {
                self.0
                    .contains(&(triple.subject(), triple.predicate(), triple.object()))
            }

            fn len(&self) -> usize {
                self.0.len()
            }
        }

        let owned = example();
        let graph = BorrowedGraph(HashSet::from([(
            owned.subject(),
            owned.predicate(),
            owned.object(),
        )]));
        assert!(graph.contains(&owned));
        assert_eq!(subjects(&graph), vec![Subject::from(iri("http://x/s"))]);
    }
}
