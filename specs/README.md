# Specs

Feature specs live in this directory. The active feature directory is stored
in `.specify/feature.json`.

## Coverage Order

Surfaces on the path from "interactive" (the API's design target) to
"realtime" (frame-budget) use, in intended coverage order:

1. Pixel streaming/output contract -- how rendered pixels reach a client with
   GPU residency (`001-gpu-pixel-streaming`).
2. Input-side data residency -- zero-copy/GPU-handle geometry and attribute
   handoff via `Reference`-style arguments.
3. Frame pacing and temporal semantics -- publication deadlines, edit-class
   fast paths across `synchronize`.
4. Shading profile -- the fixed closure/node vocabulary for network
   translation to SPIR-V (`002-shading-profile`; direction decided in
   `001-gpu-pixel-streaming/research.md` D7; arbitrary ᴏsʟ stays offline).
5. Realtime backend -- an `Nsi`-trait renderer implementation consuming
   1--4.

Directory numbers reflect creation order, not coverage order.

## Surfaces

| # | Surface | Status |
| --- | --- | --- |
| `001-gpu-pixel-streaming` | Pixel streaming/output contract | active |
| `002-shading-profile` | Shading profile for network translation | -- |
| `003-nsi-intermediate-representation` | The `nsi-intermediate` crate: the renderer-agnostic IR between ɴsɪ and any back end | implemented; `Partial` and `Open` rows remain |
| `004-nsi-parse` | The `nsi-parse` crate: reading ɴsɪ streams and Lua scenes into any `Nsi` sink | implemented |
| `005-scene-changes` | What changed since the last `synchronize`, and which nodes to re-resolve | active; implemented, unproven by a backend |
| `006-stream-filter` | Filtering an ɴsɪ stream: reading with `nsi-parse`, writing with `nsi-intermediate`, and anything in between | active; implemented |
| `007-tessellation` | `nsi-tessellate`: explicit geometry from subdivision surfaces and ɴsɪ's undocumented `nurbs`, for consumers that cannot intersect them analytically | active; specified, not implemented |
| `008-fuzzing` | Fuzzing the untrusted boundaries: `nsi-parse` first, `nsi-ffi-wrap`'s C boundary next | active; parser done, C boundary open |
| `009-procedurals` | Procedurals in Rust: a trait and an export macro, standalone through C or compiled into a Rust renderer | active; T8, T9 partial |
| `010-parallel-parse` | Parsing a stream in parallel: phases per segment, barriers between; connection order rendered, 3Delight's serial context measured | active; T8 (parallel scan) open |
| `011-type-names` | Type names by role, components and machine type; `hpoint` sent, parsed and written | done |
| `012-attribute-vocabulary` | Draft attribute and node names as the default, legacy names deprecated | in progress |
| `013-welds` | Weld declarations in `nsi-intermediate`: parse, validate, group by `(weld, id)` | active; T7, T8 open |
| `014-license-server` | The 3Delight license server helper in `nsi-3delight`: is a license configured, is the server running, start it | active; `start_license_server` manual QA open |
| `015-nsi-intermediate-validation` | Read-only scene validation in `nsi-intermediate`: link structure, cycles, and a product-supplied `SceneSchema` for required connections and streams | implemented |

`003` arrived with the crate, which was extracted from `nsi-mitsuba`
once a second backend made its renderer-agnosticism structural rather
than notional. It is the reference implementation of the `Nsi` trait
declared in `nsi-trait`, which is why it belongs beside it, and it is
consumed by [`nsi-mitsuba`](https://github.com/virtualritz/nsi-mitsuba)
and [`nsi-moonray`](https://github.com/virtualritz/nsi-moonray).

Coverage-order item 5 above -- an `Nsi`-trait renderer implementation --
is what those backend repositories are. `003` is the half of that work
which is common to all of them.

## Definition Of Covered

A surface is covered only when all of these are present:

- A feature spec exists in `specs/<feature>/spec.md`.
- Contracts exist in `specs/<feature>/contracts/`.
- Implementation tasks exist in `specs/<feature>/tasks.md`.
- Every contract matrix row is `Covered`, `Partial`, or `Open`.
- Each `Covered` row cites source evidence and either executable test
  evidence or explicit manual QA evidence.
- Each contract file contains a `Required Evidence Before Marking Complete`
  section.

Docs, checkboxes, and TODOs are not evidence by themselves.

## Active Spec

Current active feature:
`specs/015-nsi-intermediate-validation/spec.md`, as
`.specify/feature.json` says.

It exists because a consumer of `nsi-intermediate` needs one validated
flush gate and must not write a second scene walker: the crate owns the
structure and the error type, the product supplies its vocabulary
through `SceneSchema`. `014-license-server` remains active work in
`nsi-3delight`; the pointer names the feature currently being edited.
