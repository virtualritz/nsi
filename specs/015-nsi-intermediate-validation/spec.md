# Feature Spec: Scene Validation In `nsi-intermediate`

## Problem

`nsi-intermediate` records ɴsɪ calls into a `Scene` and resolves the
graph's facts. It does not check whether the scene can be flushed. A
consumer that must guard its own export limits, required inputs and
stream types today either re-walks the `Scene` or keeps a second graph,
and a second walker drifts from the resolver it sits beside.

Scene validation splits on vocabulary. Every ɴsɪ scene shares structure:
an edge names two nodes, and no connection loop exists. Which node types
exist, which attributes a node must carry and which streams a connection
may join belong to a product. The crate owns the first half and the
traversal; the consumer supplies the second half through a trait.

## User Stories

### User Story 1: Reject A Structurally Broken Scene (P1)

As a backend author, I want one call that proves every edge endpoint is
a node in the scene and that the graph has no cycle, so that I do not
re-discover those rules in every consumer.

**Acceptance Criteria**

- Given an empty scene, when it is validated, then both functions
  return `Ok(())`.
- Given an edge whose `from` or `to` is not a node, when
  `validate_links` runs, then the result is one `UnresolvedHandle` with
  the edge's source handle, output port, destination handle and
  destination attribute.
- Given `.root` or `.global` as an endpoint, when the scene is
  validated, then the endpoint is accepted, because ɴsɪ reserves those
  handles and they need no `create`.
- Given a two-node loop, a three-node loop, a self-loop, a loop through
  an output port, or a loop through a composition edge, when the scene
  is validated, then exactly one `Cycle` reports the loop with its
  handles in visit order.
- Given a cycle, when it is reported, then its handle list starts at the
  earliest handle the scene holds.

### User Story 2: Apply A Product's Schema (P1)

As a product author, I want the crate to apply my node vocabulary,
required connections and stream rules to a recorded scene, so that the
rules live in one place and the error type is not mine to invent.

**Acceptance Criteria**

- Given a schema with no opinions, when a structurally valid scene is
  validated with it, then the result is `Ok(())`.
- Given a required connection with no incoming edge, when the scene is
  validated, then `MissingConnection` names the node and the attribute.
- Given a required connection with an incoming edge, then no error is
  produced.
- Given a required attribute that is absent, then no error is produced;
  the schema's `default_value` is the answer, not a scene edit.
- Given a connection whose input stream and output stream differ, then
  `WrongStream` names the destination handle, the attribute, the
  expected stream and the found stream.
- Given matching streams, or a stream the schema does not know, then no
  error is produced.
- Given a `&dyn SceneSchema`, when it is passed to `Scene::validate`,
  then it is accepted.

### User Story 3: Show Every Problem In One Pass (P2)

As an exporter, I want all validation failures in one deterministic
list, so that I can print them and fix the scene without iterating.

**Acceptance Criteria**

- Given a scene with unresolved handles, a cycle and missing
  connections, when it is validated, then the error vector contains all
  of them in the documented order.
- Given the same scene twice, when it is validated twice, then the
  error vectors are equal.
- Given a cycle, then it appears once, not once per back edge.

## Non-Goals

- Product vocabulary: CineForge types, `cineforge@1`, raster-space
  rules, export limits and lowering stay in the consuming crate.
- Mutation, rendering and I/O. Validation is read-only and returns
  data.
- Changing `Recorder`, `Scene` storage or any existing public
  signature. The API is additive.
- A default for a schema's required attribute. `SceneSchema` exposes
  `default_value`; writing it into a scene belongs to the consumer.
- Recursion. Nothing in the validator recurses.

## Requirements

- R1: `nsi-intermediate` exports `Required`, `SceneSchema` and
  `ValidationError` from a `validate` module at the crate root, and adds
  `Scene::validate_links` and `Scene::validate`.

- R2: `Scene::validate_links` reports `UnresolvedHandle` for every edge
  whose `from` or `to` is neither a node nor a reserved handle. It is
  linear in nodes plus edges, and allocates only the error vector.

- R3: The cycle search follows every edge, including an edge that names
  an output port and an edge between compositions. It is an iterative
  depth-first search over an explicit stack, so 2,000 chained nodes do
  not overflow the caller's stack. Each simple cycle is reported once.
  Its handle list is rotated to start at the earliest handle in the
  scene's creation order; `.root` and `.global` rank after every created
  node. Two loops with the same handles in a different order are
  different loops and both are reported.

- R4: A node's requirements are looked up through
  `SceneSchema::node_type`. A node type the schema does not know is not
  an error. A required **connection** is present when an edge ends at
  that `(handle, attribute)`; its absence is `MissingConnection`. A
  required **attribute** never produces a scene error: ɴsɪ gives every
  attribute a default, and a schema that lists an attribute as required
  but answers `None` from `default_value` is its own defect, proved by
  the schema's own tests. `Scene::validate` does not call
  `default_value`.

- R5: For an edge, the validator asks `input_stream` for the
  destination node type and attribute, and `output_stream` for the
  source node type and its output port. An edge that reads a port is
  the shader-network edge and its port comes from
  `EdgeKind::ShaderNetwork`; every other edge asks about the node
  itself. When either side answers `None`, the comparison is skipped.
  A reserved endpoint has no node type, so an edge into or out of one
  is not compared.

- R6: Errors are deterministic. Order: unresolved handles in edge
  insertion order, then cycles in discovery order, then missing
  connections in node insertion order and schema order, then stream
  mismatches in edge insertion order. `Scene::validate` reports every
  class in one pass; it does not stop after link errors. A cycle is
  never reported twice; a schema that lists the same requirement twice
  is its own defect and is not deduplicated.

- R7: `ValidationError` is `#[non_exhaustive]`, derives `Debug`,
  `Clone`, `PartialEq`, `Eq` and `Hash`, implements `Display` and
  `std::error::Error`, and never panics. `Display` names every handle
  and attribute in the variant.

- R8: `SceneSchema` is object safe, every method has a default, and
  `&T` implements `SceneSchema` when `T: SceneSchema + ?Sized`, so a
  `&dyn SceneSchema` is a `SceneSchema`. No method requires `Self:
  Sized`.

- R9: The API is additive. `Recorder`, `Scene`'s storage and every
  existing public signature are unchanged. The crate's minor version
  becomes 0.4.0.

- R10: Validation does not mutate the scene, render, or read a file.
  Both entry points take `&self`.

- R11: `Scene::validate` adds one schema lookup per node and per edge
  to the structural walk.

## Risks

- **A schema is only as good as its tests.** The validator cannot tell
  a required attribute that the schema forgot to default. The
  consuming crate proves that invariant itself.
- **Cycle enumeration is DFS enumeration.** A graph with many
  overlapping loops reports the simple cycles its back edges close,
  not every elementary cycle. Identical rotations are deduplicated;
  distinct loops are not merged. This is the useful set for a flush
  gate and is cheaper than an exhaustive elementary-cycle search.
- **Reserved-handle ranking is chosen, not dictated.** `ɴsɪ` assigns
  `.root` and `.global` no creation order, so a cycle containing one
  ranks it after every created node. Documented in the module.
- **`UnresolvedHandle` is unreachable through the recorder.** `connect`
  refuses an unknown handle and `delete` removes its edges, so the
  variant guards scenes produced another way. Its test uses a
  test-only helper that removes a node and keeps its edges.
- **Product vocabulary drift.** The crate holds no names. A product
  that changes its vocabulary changes its `SceneSchema`, not this
  crate.
