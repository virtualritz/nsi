# Research: Scene Validation In `nsi-intermediate`

## D1: A Schema Trait, Not A Built-In Vocabulary

**Decision.** The crate owns traversal and structure; the consumer
supplies node types, requirements and streams through `SceneSchema`.

**Rejected.** Hard-coding 3Delight's node vocabulary. It would make
`nsi-intermediate` lose its renderer-agnostic property and force every
backend to accept names it does not implement. A JSON schema would add
a parser and a runtime format to a crate that currently has neither.

**Consequence.** An empty schema accepts any structurally valid scene;
that is a feature, not a gap.

## D2: Required Attributes Are Never Scene Errors

**Decision.** A required attribute is valid when it is absent, provided
the schema returns a default from `default_value`. The validator does
not call `default_value`; a schema that lists a required attribute
without a default is a schema defect, proved by the schema's own tests.

**Why.** ɴsɪ gives every attribute a default; an absent attribute is
not a missing input, it is the default. The lowering writes that
default when a product needs it. Turning the schema's defect into a
scene error would blame the scene for the schema's omission.

**Rejected.** Reporting `MissingConnection` for a required attribute.
It would fail scenes the renderer accepts.

## D3: Iterative DFS, Cycles Rotated To The Earliest Handle

**Decision.** Depth-first search over an explicit stack, with marks and
a path vector. A back edge closes a cycle; the path suffix is rotated
to start at the earliest handle in creation order and deduplicated by
the rotated list.

**Why not recursion.** A 2,000-node chain is a realistic asset and a
recursive walk overflows the caller's stack. The gate tests one.

**Why rotate.** The same loop can be discovered from a different
starting node depending on insertion order. Rotating makes the report
stable and comparable. `.root` and `.global` have no creation order, so
they rank after every created node; the choice is documented.

**Rejected.** Tarjan's strongly connected components. It reports
components, not cycles, and a self-loop is a component of one, which
loses the "report each loop once" shape a flush gate wants.

## D4: Report Every Error Class In One Pass

**Decision.** `Scene::validate` returns links, cycles, missing
connections and stream mismatches together, in that order.

**Why.** An exporter fixing a malformed scene wants the whole list, not
one class per run. The plan allowed stopping after links; reporting all
is a superset and is what the order fixture tests.

**Cost.** The cycle walk must skip edges with an unknown endpoint,
because a link error no longer short-circuits it. That is one `is_known`
test per edge in that walk.

## D5: The Output Port Comes From `EdgeKind`

**Decision.** An edge's `from_attribute` is read from
`EdgeKind::ShaderNetwork { from_port, .. }`, not stored again on
`Edge`.

**Why.** `classify_on` creates that variant exactly when a named source
port exists, so the kind already carries the port. A second field or a
public accessor would duplicate it and could disagree.

**Rejected.** Adding `Edge::from_attribute()`. Additive, but another
public name for a fact the kind already holds.

## D6: Reserved Endpoints Are Structural Only

**Decision.** `.root` and `.global` count as known endpoints in
`validate_links`. They have no node type, so required checks never see
them and stream comparisons skip an edge that touches one.

**Why.** ɴsɪ reserves them and they need no `create`; refusing an edge
to `.root` would reject every real scene. But the product schema owns
node types, and the crate cannot invent one for a reserved handle.

## D7: `WrongStream` Names The Destination

**Decision.** The variant's `handle` is the destination node and
`attribute` its destination attribute; `expected` is the input stream
and `found` the output stream.

**Why.** The mismatch is discovered at the input; the source is already
implicit in `found`. A caller printing the error can find the edge by
its destination.

## D8: Object Safety Plus A Reference Forward

**Decision.** Every trait method has a default. `&T` implements
`SceneSchema` when `T` does, so `&dyn SceneSchema` satisfies the
generic bound on `Scene::validate`.

**Why.** A consumer may store its schema behind `dyn` (a plugin, a
configuration choice). The plan asked that a `&dyn` caller be usable;
the blanket impl makes that literal rather than aspirational.

**Rejected.** Taking `&dyn SceneSchema` directly in `validate`. It
would erase the concrete type for every caller and lose the ability to
inline a hot schema lookup.
