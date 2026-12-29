# Triple pattern forms

The forms RDF libraries use to write a triple with open positions.
Every call below asks for `s p ?`: subject and predicate given, object open.

Checked 2026-12-26. The Rust forms come from the crate sources: oxrdf 0.3.3, sophia_api 0.9.0,
rdf-types 0.22.5, spargebra 0.3.5. The others come from the docs listed under Sources.

## 1. An `Option` per position

`None` is the open position.

oxrdf `GraphView`:

```rust
pub fn triples_for_pattern(
    &self,
    subject: Option<NamedOrBlankNodeRef<'a>>,
    predicate: Option<NamedNodeRef<'a>>,
    object: Option<TermRef<'a>>,
) -> impl Iterator<Item = TripleRef<'a>> + 'a

graph.triples_for_pattern(Some(s), Some(p), None)
```

oxrdf `Dataset` and oxigraph `Store` take the graph name as a fourth `Option`:

```rust
dataset.quads_for_pattern(Some(s), Some(p), None, None)
store.quads_for_pattern(Some(s), Some(p), None, None)
```

The same form outside Rust, with the language's own empty value:

```text
RDF/JS   dataset.match(s, p, null, null)
N3.js    store.getQuads(s, p, null, null)
rdflib   graph.triples((s, p, None))
RDF4J    model.getStatements(s, p, null)
Jena     graph.find(s, p, Node.ANY)
```

rdf-repository-export holds this form as a struct, in `src/tree.rs`:

```rust
pub struct TriplePattern<'a> {
    pub subject: Option<Subject<'a>>,
    pub predicate: Option<Predicate<'a>>,
    pub object: Option<Object<'a>>,
}

TriplePattern { subject: Some(s), predicate: Some(p), object: None }
```

## 2. A method per shape

The method name says which positions are given. The result holds only the open ones.

oxrdf `Graph` and `GraphView`:

```rust
pub fn objects_for_subject_predicate<'a, 'b>(
    &'a self,
    subject: impl Into<NamedOrBlankNodeRef<'b>>,
    predicate: impl Into<NamedNodeRef<'b>>,
) -> impl Iterator<Item = TermRef<'a>> + 'a
```

```text
s p ?   graph.objects_for_subject_predicate(s, p)    objects
s p ?   graph.object_for_subject_predicate(s, p)     Option of the first object
s ? o   graph.predicates_for_subject_object(s, o)    predicates
? p o   graph.subjects_for_predicate_object(p, o)    subjects
? p o   graph.subject_for_predicate_object(p, o)     Option of the first subject
s ? ?   graph.triples_for_subject(s)                 triples
? p ?   graph.triples_for_predicate(p)               triples
? ? o   graph.triples_for_object(o)                  triples
s p o   graph.contains(triple)                       bool
```

rdflib:

```text
s p ?   graph.objects(s, p)
s p ?   graph.value(s, p)
s ? o   graph.predicates(s, o)
? p o   graph.subjects(p, o)
s ? ?   graph.predicate_objects(s)
? p ?   graph.subject_objects(p)
? ? o   graph.subject_predicates(o)
```

rdf-types `PatternMatchingGraph`:

```rust
graph.triple_objects(s, p)
```

## 3. A matcher per position

Each position takes any value that implements a matcher trait.

sophia_api `Graph`:

```rust
fn triples_matching<'s, S, P, O>(
    &'s self,
    sm: S,
    pm: P,
    om: O,
) -> impl Iterator<Item = GResult<Self, Self::Triple<'s>>> + 's
where
    S: TermMatcher + 's,
    P: TermMatcher + 's,
    O: TermMatcher + 's;

pub trait TermMatcher {
    type Term: Term + ?Sized;

    fn matches<T2: Term + ?Sized>(&self, term: &T2) -> bool;

    fn constant(&self) -> Option<&Self::Term> {
        None
    }
}

graph.triples_matching([s], [p], Any)
```

The matchers sophia ships:

```text
Any                  every term
[s]                  this term
[s1, s2]             any of these terms
&[s1, s2][..]        any of these terms
Some(s)              this term
None                 no term
Not(matcher)         every term the matcher rejects
TermKind::Literal    every term of this kind
closure              every term the closure accepts
(sm, pm, om)         a quoted triple whose three terms match
```

`None` means no term here and the open position in form 1.

`constant` is how a store sees the single given term behind a matcher and picks an index.

## 4. An enum case per shape

The pattern is a nested enum. Each level decides one position, so a store matches on it and every
case is one lookup path.

rdf-types:

```rust
pub enum CanonicalTriplePattern<T> {
    AnySubject(AnySubject<T>),
    GivenSubject(T, GivenSubject<T>),
}

pub enum GivenSubject<T> {
    AnyPredicate(GivenSubjectAnyPredicate<T>),
    GivenPredicate(T, GivenSubjectGivenPredicate<T>),
}

pub enum GivenSubjectGivenPredicate<T> {
    AnyObject,
    GivenObject(T),
}

fn triple_pattern_matching<'p>(
    &self,
    pattern: CanonicalTriplePattern<&'p Self::Resource>,
) -> Self::TriplePatternMatching<'_, 'p>;

graph.triple_pattern_matching(CanonicalTriplePattern::GivenSubject(
    s,
    GivenSubject::GivenPredicate(p, GivenSubjectGivenPredicate::AnyObject),
))
```

The enum is built from form 1:

```rust
graph.triple_pattern_matching(Triple(Some(s), Some(p), None).into())
```

The open cases also say when two open positions hold the same term:

```rust
pub enum AnySubject<T> {
    AnyPredicate(AnySubjectAnyPredicate<T>),
    SameAsSubject(AnySubjectGivenPredicate<T>),
    GivenPredicate(T, AnySubjectGivenPredicate<T>),
}

pub enum AnySubjectAnyPredicate<T> {
    AnyObject,
    SameAsSubject,
    SameAsPredicate,
    GivenObject(T),
}

pub enum AnySubjectGivenPredicate<T> {
    AnyObject,
    SameAsSubject,
    GivenObject(T),
}

pub enum GivenSubjectAnyPredicate<T> {
    AnyObject,
    SameAsPredicate,
    GivenObject(T),
}
```

`?x p ?x`, the triples whose object is their subject:

```rust
CanonicalTriplePattern::AnySubject(AnySubject::GivenPredicate(
    p,
    AnySubjectGivenPredicate::SameAsSubject,
))
```

## 5. A term or a variable per position

An open position carries a name. A query engine evaluates the pattern and answers bindings of
the names, and one name in two patterns joins them.

spargebra, with a quoted triple as one more `TermPattern` case under the `rdf-star` feature:

```rust
pub struct TriplePattern {
    pub subject: TermPattern,
    pub predicate: NamedNodePattern,
    pub object: TermPattern,
}

pub enum TermPattern {
    NamedNode(NamedNode),
    BlankNode(BlankNode),
    Literal(Literal),
    Variable(Variable),
}

pub enum NamedNodePattern {
    NamedNode(NamedNode),
    Variable(Variable),
}

TriplePattern {
    subject: TermPattern::NamedNode(s),
    predicate: NamedNodePattern::NamedNode(p),
    object: TermPattern::Variable(o),
}
```

rdf-types:

```rust
pub type TriplePattern<T, X> = Triple<ResourceOrVar<T, X>>;

pub enum ResourceOrVar<T, X> {
    Resource(T),
    Var(X),
}

Triple(
    ResourceOrVar::Resource(s),
    ResourceOrVar::Resource(p),
    ResourceOrVar::Var(o),
)
```

SPARQL writes the same form as text:

```sparql
<s> <p> ?o
```

## What each form can say

- Given or open, per position: all five
- A set of terms, or a test, in one position: form 3 only
- Two open positions that hold the same term: forms 4 and 5
- A name for an open position, shared across patterns: form 5 only
- Typed positions, a literal never accepted as subject: forms 1 and 2 in oxrdf, form 5 in
  spargebra. sophia and rdf-types use one term type for all three positions.

## What comes back

- The matching triples: `triples_for_pattern`, `triples_matching`, `triple_pattern_matching`
- Only the open position: `objects_for_subject_predicate`, `triple_objects`, rdflib `objects`
- One term or none: `object_for_subject_predicate`, rdflib `value`
- A new dataset: RDF/JS `match`
- Bindings of names: form 5 under a query engine

## Sources

- oxrdf 0.3.3: `src/graph.rs`, `src/dataset.rs`
- sophia_api 0.9.0: `src/graph.rs`, `src/term/matcher/`
- rdf-types 0.22.5: `src/pattern/`, `src/dataset/graph/mod.rs`
- spargebra 0.3.5: `src/term.rs`
- oxigraph `Store`: <https://docs.rs/oxigraph/latest/oxigraph/store/struct.Store.html>
- RDF/JS Dataset specification: <https://rdf.js.org/dataset-spec/>
- N3.js `N3Store`: <https://rdf.js.org/N3.js/docs/N3Store.html>
- rdflib, Navigating Graphs: <https://rdflib.readthedocs.io/en/7.1.2/intro_to_graphs.html>
- RDF4J `Model`: <https://rdf4j.org/javadoc/5.0.1/org/eclipse/rdf4j/model/Model.html>
- Jena `GraphUtil` and `Node.ANY`:
  <https://jena.apache.org/documentation/javadoc/jena/org.apache.jena.core/org/apache/jena/graph/GraphUtil.html>
