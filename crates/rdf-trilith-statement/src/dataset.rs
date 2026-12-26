use std::collections::{HashMap, HashSet};

use rdf_trilith_term::{GraphName, GraphNameBuf, ObjectBuf, PredicateBuf, SubjectBuf};

use crate::graph::{Graph, MemoryGraph};
use crate::quad::QuadPositions;
use crate::triple::TriplePositions;

pub trait Dataset {
    fn quads(&self) -> impl Iterator<Item = &impl QuadPositions>;
    fn graph(&self, graph_name: Option<GraphName<'_>>) -> Option<&(impl Graph + use<Self>)>;
    fn graph_names(&self) -> impl Iterator<Item = GraphName<'_>>;
    fn contains(&self, quad: impl QuadPositions) -> bool;
    fn len(&self) -> usize;

    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

pub trait DatasetMut: Dataset {
    fn insert(&mut self, quad: impl QuadPositions) -> bool;
    fn remove(&mut self, quad: impl QuadPositions) -> bool;
}

impl<'a, T: Dataset> Dataset for &'a T {
    fn quads(&self) -> impl Iterator<Item = &impl QuadPositions> {
        (**self).quads()
    }

    fn graph(&self, graph_name: Option<GraphName<'_>>) -> Option<&(impl Graph + use<'a, T>)> {
        (**self).graph(graph_name)
    }

    fn graph_names(&self) -> impl Iterator<Item = GraphName<'_>> {
        (**self).graph_names()
    }

    fn contains(&self, quad: impl QuadPositions) -> bool {
        (**self).contains(quad)
    }

    fn len(&self) -> usize {
        (**self).len()
    }
}

impl<'a, T: Dataset> Dataset for &'a mut T {
    fn quads(&self) -> impl Iterator<Item = &impl QuadPositions> {
        (**self).quads()
    }

    fn graph(&self, graph_name: Option<GraphName<'_>>) -> Option<&(impl Graph + use<'a, T>)> {
        (**self).graph(graph_name)
    }

    fn graph_names(&self) -> impl Iterator<Item = GraphName<'_>> {
        (**self).graph_names()
    }

    fn contains(&self, quad: impl QuadPositions) -> bool {
        (**self).contains(quad)
    }

    fn len(&self) -> usize {
        (**self).len()
    }
}

impl<T: DatasetMut> DatasetMut for &mut T {
    fn insert(&mut self, quad: impl QuadPositions) -> bool {
        (**self).insert(quad)
    }

    fn remove(&mut self, quad: impl QuadPositions) -> bool {
        (**self).remove(quad)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemoryDataset(HashMap<Option<GraphNameBuf>, QuadGraph>);

#[derive(Clone, Debug, PartialEq, Eq)]
struct QuadGraph {
    graph_name: Option<GraphNameBuf>,
    quads: HashSet<(SubjectBuf, PredicateBuf, ObjectBuf, Option<GraphNameBuf>)>,
}

impl QuadGraph {
    fn new(graph_name: Option<GraphNameBuf>) -> Self {
        Self {
            graph_name,
            quads: HashSet::new(),
        }
    }
}

impl Graph for QuadGraph {
    fn triples(&self) -> impl Iterator<Item = &impl TriplePositions> {
        self.quads.iter()
    }

    fn contains(&self, triple: impl TriplePositions) -> bool {
        self.quads.contains(&owned(triple, self.graph_name.clone()))
    }

    fn len(&self) -> usize {
        self.quads.len()
    }
}

fn owned(
    triple: impl TriplePositions,
    graph_name: Option<GraphNameBuf>,
) -> (SubjectBuf, PredicateBuf, ObjectBuf, Option<GraphNameBuf>) {
    (
        triple.subject().into(),
        triple.predicate().into(),
        triple.object().into(),
        graph_name,
    )
}

impl MemoryDataset {
    pub fn new() -> Self {
        Self(HashMap::from([(None, QuadGraph::new(None))]))
    }
}

impl Default for MemoryDataset {
    fn default() -> Self {
        Self::new()
    }
}

impl From<MemoryGraph> for MemoryDataset {
    fn from(graph: MemoryGraph) -> Self {
        let quads = graph.triples().map(|triple| owned(triple, None)).collect();
        Self(HashMap::from([(
            None,
            QuadGraph {
                graph_name: None,
                quads,
            },
        )]))
    }
}

impl Dataset for MemoryDataset {
    fn quads(&self) -> impl Iterator<Item = &impl QuadPositions> {
        self.0.values().flat_map(|graph| graph.quads.iter())
    }

    fn graph(&self, graph_name: Option<GraphName<'_>>) -> Option<&(impl Graph + use<>)> {
        self.0.get(&graph_name.map(GraphNameBuf::from))
    }

    fn graph_names(&self) -> impl Iterator<Item = GraphName<'_>> {
        self.0.keys().flatten().map(GraphName::from)
    }

    fn contains(&self, quad: impl QuadPositions) -> bool {
        let quad = owned_quad(quad);
        self.0
            .get(&quad.3)
            .is_some_and(|graph| graph.quads.contains(&quad))
    }

    fn len(&self) -> usize {
        self.0.values().map(Graph::len).sum()
    }
}

fn owned_quad(
    quad: impl QuadPositions,
) -> (SubjectBuf, PredicateBuf, ObjectBuf, Option<GraphNameBuf>) {
    let graph_name = quad.graph_name().map(GraphNameBuf::from);
    owned(quad, graph_name)
}

impl DatasetMut for MemoryDataset {
    fn insert(&mut self, quad: impl QuadPositions) -> bool {
        let quad = owned_quad(quad);
        self.0
            .entry(quad.3.clone())
            .or_insert_with_key(|graph_name| QuadGraph::new(graph_name.clone()))
            .quads
            .insert(quad)
    }

    fn remove(&mut self, quad: impl QuadPositions) -> bool {
        let quad = owned_quad(quad);
        let Some(graph) = self.0.get_mut(&quad.3) else {
            return false;
        };
        let removed = graph.quads.remove(&quad);
        if removed && graph.quads.is_empty() && quad.3.is_some() {
            self.0.remove(&quad.3);
        }
        removed
    }
}

#[cfg(test)]
mod tests {
    use rdf_trilith_term::{BlankNodeBuf, Iri, IriBuf, Object, Predicate, Subject};

    use super::*;
    use crate::graph::GraphMut;

    fn iri(text: &str) -> &Iri {
        Iri::new(text).unwrap()
    }

    fn iri_buf(text: &str) -> IriBuf {
        IriBuf::new(text).unwrap()
    }

    fn named(graph: &str) -> GraphNameBuf {
        GraphNameBuf::from(iri_buf(graph))
    }

    fn owned_in(
        graph_name: Option<GraphNameBuf>,
    ) -> (SubjectBuf, PredicateBuf, ObjectBuf, Option<GraphNameBuf>) {
        (
            iri_buf("http://x/s").into(),
            iri_buf("http://x/p"),
            iri_buf("http://x/o").into(),
            graph_name,
        )
    }

    fn borrowed_in(
        graph_name: Option<GraphName<'_>>,
    ) -> (
        Subject<'_>,
        Predicate<'_>,
        Object<'_>,
        Option<GraphName<'_>>,
    ) {
        (
            iri("http://x/s").into(),
            iri("http://x/p"),
            iri("http://x/o").into(),
            graph_name,
        )
    }

    fn dataset() -> MemoryDataset {
        let mut dataset = MemoryDataset::new();
        dataset.insert(owned_in(None));
        dataset.insert(owned_in(Some(named("http://x/g"))));
        dataset
    }

    #[test]
    fn insert_separates_graphs() {
        let dataset = dataset();
        assert_eq!(dataset.len(), 2);
        assert_eq!(dataset.graph(None).unwrap().len(), 1);
        let name = GraphName::from(iri("http://x/g"));
        assert_eq!(dataset.graph(Some(name)).unwrap().len(), 1);
        assert!(
            dataset
                .graph(Some(GraphName::from(iri("http://x/other"))))
                .is_none()
        );
    }

    #[test]
    fn quads_carry_graph_names() {
        let dataset = dataset();
        let names: HashSet<Option<GraphName<'_>>> =
            dataset.quads().map(|quad| quad.graph_name()).collect();
        assert_eq!(
            names,
            HashSet::from([None, Some(GraphName::from(iri("http://x/g")))])
        );
    }

    #[test]
    fn graph_names_lists_named_graphs_only() {
        let dataset = dataset();
        let names: Vec<GraphName<'_>> = dataset.graph_names().collect();
        assert_eq!(names, vec![GraphName::from(iri("http://x/g"))]);
    }

    #[test]
    fn contains_by_borrowed() {
        let dataset = dataset();
        assert!(dataset.contains(borrowed_in(None)));
        assert!(dataset.contains(borrowed_in(Some(GraphName::from(iri("http://x/g"))))));
        let absent = (
            Subject::from(iri("http://x/s")),
            iri("http://x/p"),
            Object::from(iri("http://x/s")),
            None,
        );
        assert!(!dataset.contains(absent));
    }

    #[test]
    fn remove_drops_empty_graphs() {
        let mut dataset = dataset();
        let in_named = borrowed_in(Some(GraphName::from(iri("http://x/g"))));
        assert!(dataset.remove(in_named));
        assert!(!dataset.remove(in_named));
        assert_eq!(dataset.graph_names().count(), 0);
        assert_eq!(dataset.len(), 1);
    }

    #[test]
    fn borrowed_quad_round_trips_through_insert() {
        let mut dataset = MemoryDataset::new();
        let quad = borrowed_in(Some(GraphName::from(iri("http://x/g"))));
        assert!(dataset.insert(quad));
        assert!(dataset.contains(quad));
    }

    #[test]
    fn blank_node_named_graph() {
        let mut dataset = MemoryDataset::new();
        let blank_node_buf = BlankNodeBuf::new("b0").unwrap();
        dataset.insert(owned_in(Some(GraphNameBuf::from(blank_node_buf.clone()))));
        let name = GraphName::from(&*blank_node_buf);
        assert!(dataset.graph(Some(name)).is_some());
        assert_eq!(dataset.graph_names().collect::<Vec<_>>(), vec![name]);
        assert!(dataset.contains(borrowed_in(Some(name))));
    }

    #[test]
    fn default_graph_always_exists() {
        let mut dataset = MemoryDataset::new();
        assert!(dataset.graph(None).unwrap().is_empty());
        dataset.insert(owned_in(None));
        assert!(dataset.remove(borrowed_in(None)));
        assert!(dataset.is_empty());
        assert!(dataset.graph(None).unwrap().is_empty());
    }

    #[test]
    fn graph_widens_into_dataset() {
        let mut graph = MemoryGraph::new();
        graph.insert((
            SubjectBuf::from(iri_buf("http://x/s")),
            iri_buf("http://x/p"),
            ObjectBuf::from(iri_buf("http://x/o")),
        ));
        let dataset = MemoryDataset::from(graph);
        assert_eq!(dataset.len(), 1);
        assert_eq!(dataset.graph_names().count(), 0);
        assert!(dataset.contains(borrowed_in(None)));
    }

    #[test]
    fn graph_of_dataset_reads_triples() {
        let dataset = dataset();
        let graph = dataset
            .graph(Some(GraphName::from(iri("http://x/g"))))
            .unwrap();
        let subjects: Vec<Subject<'_>> = graph.triples().map(|triple| triple.subject()).collect();
        assert_eq!(subjects, vec![Subject::from(iri("http://x/s"))]);
        assert!(graph.contains(borrowed_in(None)));
    }

    #[test]
    fn references_delegate() {
        let mut dataset = MemoryDataset::new();
        let quad = owned_in(Some(named("http://x/g")));
        {
            let mut mutable = &mut dataset;
            assert!(DatasetMut::insert(&mut mutable, &quad));
            assert!(DatasetMut::remove(&mut mutable, &quad));
            assert!(DatasetMut::insert(&mut mutable, &quad));
            assert!(Dataset::contains(&mutable, &quad));
        }
        let shared = &dataset;
        assert!(Dataset::contains(&shared, &quad));
        assert_eq!(Dataset::quads(&shared).count(), 1);
        assert_eq!(Dataset::graph_names(&shared).count(), 1);
        assert_eq!(Dataset::len(&shared), 1);
    }

    #[test]
    fn generic_code_drills_into_graphs() {
        fn lookup(dataset: &impl Dataset, quad: impl QuadPositions) -> bool {
            dataset
                .graph(quad.graph_name())
                .is_some_and(|graph| graph.contains(&quad))
        }

        let dataset = dataset();
        assert!(lookup(
            &dataset,
            borrowed_in(Some(GraphName::from(iri("http://x/g"))))
        ));
        assert!(!lookup(
            &dataset,
            borrowed_in(Some(GraphName::from(iri("http://x/other"))))
        ));
    }

    #[test]
    fn borrowed_store_implements_dataset() {
        struct BorrowedQuads<'a>(
            HashSet<(
                Subject<'a>,
                Predicate<'a>,
                Object<'a>,
                Option<GraphName<'a>>,
            )>,
        );

        impl Graph for BorrowedQuads<'_> {
            fn triples(&self) -> impl Iterator<Item = &impl TriplePositions> {
                self.0.iter()
            }

            fn contains(&self, triple: impl TriplePositions) -> bool {
                self.0
                    .contains(&(triple.subject(), triple.predicate(), triple.object(), None))
            }

            fn len(&self) -> usize {
                self.0.len()
            }
        }

        impl<'a> Dataset for BorrowedQuads<'a> {
            fn quads(&self) -> impl Iterator<Item = &impl QuadPositions> {
                self.0.iter()
            }

            fn graph(&self, graph_name: Option<GraphName<'_>>) -> Option<&(impl Graph + use<'a>)> {
                graph_name.is_none().then_some(self)
            }

            fn graph_names(&self) -> impl Iterator<Item = GraphName<'_>> {
                std::iter::empty()
            }

            fn contains(&self, quad: impl QuadPositions) -> bool {
                self.0.contains(&(
                    quad.subject(),
                    quad.predicate(),
                    quad.object(),
                    quad.graph_name(),
                ))
            }

            fn len(&self) -> usize {
                self.0.len()
            }
        }

        let owned = owned_in(None);
        let dataset = BorrowedQuads(HashSet::from([(
            owned.subject(),
            owned.predicate(),
            owned.object(),
            None,
        )]));
        assert!(Dataset::contains(&dataset, &owned));
        assert!(dataset.graph(None).unwrap().contains(&owned));
        assert_eq!(dataset.quads().count(), 1);
    }
}
