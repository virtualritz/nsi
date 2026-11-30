# Data Model: Scene Validation In `nsi-intermediate`

## Entities

### `Required<'a>`

| Field | Type | Meaning |
| --- | --- | --- |
| `name` | `&'a str` | The attribute or connection name the schema requires. |
| `connection` | `bool` | `true` for a connection attribute; `false` for a value attribute. |

Copy, `Eq`, `Hash`. Borrowed from the schema; the validator never owns
it.

### `SceneSchema`

A borrowed lookup table, not a stored object. Five queries:

| Method | Answer | `None` means |
| --- | --- | --- |
| `node_type(name)` | Canonical node type, or the draft's spelling for a shipped one. | The schema does not know the type. |
| `required(node_type)` | The slice of `Required` for that type. | -- (default is empty). |
| `input_stream(node_type, attribute)` | The stream an input accepts. | The attribute carries a value, or is unknown. |
| `output_stream(node_type, from_attribute)` | The stream an output carries; the port for a shader-network output. | The schema has nothing to compare. |
| `default_value(node_type, attribute)` | A default for the attribute. | The schema does not know the attribute. |

Ownership: the schema outlives the `validate` call; the crate stores
nothing. Object safe; `&T` forwards to `T`.

### `ValidationError`

| Variant | Fields | Raised by |
| --- | --- | --- |
| `UnresolvedHandle` | `from: String`, `from_attribute: Option<String>`, `to: String`, `to_attribute: String` | `validate_links`, `validate` |
| `Cycle` | `handles: Vec<String>` | `validate` |
| `MissingConnection` | `handle: String`, `attribute: String` | `validate` |
| `WrongStream` | `handle: String`, `attribute: String`, `expected: String`, `found: String` | `validate` |

`#[non_exhaustive]`, `Debug`, `Clone`, `PartialEq`, `Eq`, `Hash`,
`Display`, `std::error::Error`. Owned strings so a report outlives the
scene.

## Derived Structures (internal, per call)

- **Handle order.** Every node handle in creation order, then `.root`,
  then `.global`. Its position is the cycle rotation rank.
- **Adjacency.** `Vec<Vec<usize>>` from source rank to destination
  rank, one entry per edge whose endpoints are both known; edge order
  is preserved inside a row.
- **DFS state.** `state: Vec<u8>` (white/grey/black), `stack:
  Vec<(node, next_edge)>`, `path: Vec<node>`.
- **Seen cycles.** `HashSet<Vec<String>>` of rotated handle lists.

## Wire Formats And Migrations

None. Nothing here crosses a process boundary, is serialised, or is
stored in `Scene`. The API is additive at 0.4.0, so no migration
exists and none is needed.

## Invariants

- A handle appears in a `Cycle` at most once: the DFS path is simple.
- A cycle's first handle has the smallest creation rank in that loop.
- `MissingConnection` is emitted only for `Required { connection: true }`.
- A stream comparison runs only when both sides answered `Some`.
- No error names a handle the scene does not hold, except
  `UnresolvedHandle`, which exists precisely to do so.
