# Requirements: scene validation in `nsi-intermediate`

Status: for the NSI agent. Source: the CineForge NSI backend
(`specs/030-nsi-renderer`, plan `2026-11-30-nsi-renderer-backend-on-streams`).
`nsi-intermediate` 0.3.0 records calls and stores a `Scene`; it has no
validation. CineForge must not write a second scene store or a second
generic graph validator.

## Goal

Add a read-only validation API over `Scene` that is independent of any
product vocabulary. A product supplies its schema through a trait; the
crate owns the traversal, the graph rules and the error type.

## Non-goals

- No CineForge types, node names, `cineforge@1`, raster-space rules,
  export limits or lowering. Those stay in the consuming crate.
- No mutation of the scene, no rendering, no I/O.
- No change to `Recorder` or `Scene` storage or to existing public API.
- No CineForge-specific error strings.

## Proposed public API

New module `validate`, re-exported at the crate root.

```rust
/// One requirement of a node type.
pub struct Required<'a> {
    /// The attribute or connection name.
    pub name: &'a str,
    /// True for a connection attribute.
    pub connection: bool,
}

/// What the validator needs to know about a product's node types.
pub trait SceneSchema {
    /// The canonical node type name, or None when the type is unknown.
    /// Implementations may accept draft spellings here.
    fn node_type(&self, name: &str) -> Option<&str>;

    /// The attributes and connections that a node of `node_type` must
    /// have at a flush. The default is empty.
    fn required(&self, node_type: &str) -> &[Required<'_>];

    /// The stream name an input attribute accepts, or None for an
    /// attribute that carries a value rather than a connection.
    fn input_stream(&self, node_type: &str, attribute: &str) -> Option<&str>;

    /// The stream name an output of `node_type` carries. `from_attribute`
    /// is the output port, or None for the node itself.
    fn output_stream(
        &self,
        node_type: &str,
        from_attribute: Option<&str>,
    ) -> Option<&str>;

    /// The default of a known attribute.
    ///
    /// `Some` means the schema knows the attribute and returns its
    /// default. `None` means the schema does not know the attribute;
    /// there is no known attribute without a default, because every
    /// known attribute changes some renderer behaviour and that
    /// behaviour has a default. A schema that lists an attribute as
    /// required but answers `None` here is its own defect; the schema
    /// tests assert that every required attribute has a default. The
    /// scene validator does not turn it into a scene error.
    fn default_value(
        &self,
        node_type: &str,
        attribute: &str,
    ) -> Option<OwnedArgument>;
}

/// Structural validation that needs no schema.
impl Scene {
    /// # Errors
    /// A non-empty vector of errors, in a deterministic order.
    pub fn validate_links(&self) -> Result<(), Vec<ValidationError>>;
}

impl Scene {
    /// # Errors
    /// A non-empty vector of errors, in a deterministic order.
    pub fn validate<P: SceneSchema>(
        &self,
        schema: &P,
    ) -> Result<(), Vec<ValidationError>>;
}

/// One reason a scene cannot be flushed.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ValidationError {
    /// An edge names a handle that the scene does not hold.
    UnresolvedHandle {
        from: String,
        from_attribute: Option<String>,
        to: String,
        to_attribute: String,
    },
    /// A connection loop. The handles are listed once, in visit order.
    Cycle { handles: Vec<String> },
    /// A required connection is absent. Attributes are never this error:
    /// NSI gives a required attribute a default, so it is present.
    MissingConnection { handle: String, attribute: String },
    /// A connection joins two different stream names.
    WrongStream {
        handle: String,
        attribute: String,
        expected: String,
        found: String,
    },
}
```

`ValidationError` derives `Display` and `std::error::Error`; no panic.

## Rules

1. **Unknown handles.** Every edge endpoint, `from` and `to`, must be a
   node in the scene. `validate_links` checks this without a schema.
   `validate` checks it first and may stop there.
2. **Cycles.** Follow every edge, including edges that read an attribute
   (`from_attribute`) and edges between compositions. Use an iterative
   depth-first search; 2,000 nodes must not overflow the stack. Report
   each cycle once; the handle list starts at the smallest handle in the
   scene's insertion order.
3. **Required attributes and connections.** For each node, look up its
   node type in the schema.
   - A required **attribute** is valid when it is absent and
     `default_value` returns `Some`. NSI requires a default for every
     required attribute, so the validator never reports a missing one.
     `None` here means the schema does not know the attribute; that is a
     defect of the schema, proved by the schema's own tests, not a scene
     error. `validate` does not fail the scene for it.
   - A required **connection** is present when an edge ends at that
     `(handle, attribute)`. Only a connection can produce
     `MissingConnection`.
   An unknown node type is the schema's decision: `node_type` returning
   None is not an error in this API.
4. **Stream types.** For an edge to `(to, to_attribute)`, ask
   `input_stream(node_type(to), to_attribute)`; ask
   `output_stream(node_type(from), from_attribute)`. Compare the names.
   When either side is None, skip the comparison; the schema states that
   it has nothing to say.
5. **Order.** Errors are deterministic: nodes in scene insertion order,
   edges in insertion order, cycles after links and before required
   attributes. Do not emit duplicates.
6. **Cost.** `validate_links` is linear in nodes plus edges; `validate`
   adds one schema lookup per node and edge. No allocation in the link
   walk beyond the error vector and the DFS stack.
7. **No recursion.** The cycle search is iterative.

## Tests (in `nsi-intermediate`)

- Empty scene: both functions return `Ok(())`.
- Edge from or to a missing handle: `UnresolvedHandle`, exact fields.
- Two-node loop, three-node loop, self-loop: `Cycle` with the handles in
  order; no duplicate cycle for the same loop.
- A loop that passes through an attribute edge and one that passes
  through a composition.
- An absent required attribute with a default is accepted; the default
  value is returned by the schema, not written to the scene.
- `default_value` answering `None` means the schema does not know the
  attribute; a schema test, not `validate`, proves no required
  attribute is in that state.
- A required connection missing gives `MissingConnection`; present is
  accepted.
- Stream mismatch; matching streams; one side unknown (skipped).
- Error order fixture with 3 links, a cycle and 2 missing connections.
- A chain of 2,000 nodes and a wide graph of 10,000 edges: no stack
  overflow, under the crate's usual test time.
- The schema trait with an empty implementation accepts any scene.
- `Display` of each variant names the handle and the attribute.

## Compatibility and docs

- Additive public API; the existing `Recorder` and `Scene` methods keep
  their signatures.
- Raise the crate's minor version (0.4.0) because the API is new.
- Document the order guarantee, the no-recursion rule and the
  "None means the schema does not say" rule.
- A `SceneSchema` implementation must be usable from a `&dyn` caller
  conceptually; do not require `Sized` on the trait methods.

## What CineForge will implement

`cineforge-nsi` will implement `SceneSchema` with the `cineforge@1`
profile and call `Scene::validate`. Every `Class::Required` attribute in
that profile carries a default value; the lowering writes the default
into the private scene when the stream omits the attribute. The profile
therefore answers `default_value`, and the validator never fails a scene
for an omitted defaulted attribute. `lower` keeps only the
CineForge-specific checks: raster-space rules, export limits, the
`Lowered` output plan and content handles. The generic validator and the
error type come from this crate.
