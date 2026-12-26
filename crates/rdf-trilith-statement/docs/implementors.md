# Implementors

## `TriplePositions`

### Borrowed

- `(Subject<'a>, Predicate<'a>, Object<'a>)`
- `[&Iri; 3]`
- `&T`, `&mut T`, `Cow<'_, T>`

### Owned

- `(SubjectBuf, PredicateBuf, ObjectBuf)`
- `[IriBuf; 3]`
- `Box<T>`, `Rc<T>`, `Arc<T>`

## `QuadPositions`

Every implementor is a `TriplePositions` too.

### Borrowed

- `(Subject<'a>, Predicate<'a>, Object<'a>, Option<GraphName<'a>>)`
- `(T, Option<GraphName<'a>>)`
- `&T`, `&mut T`, `Cow<'_, T>`

### Owned

- `(SubjectBuf, PredicateBuf, ObjectBuf, Option<GraphNameBuf>)`
- `(T, Option<GraphNameBuf>)`
- `Box<T>`, `Rc<T>`, `Arc<T>`
