# Plan: Scene Validation In `nsi-intermediate`

## Approach

- **Module.** `src/validate/mod.rs` holds `Required`, `SceneSchema`,
  `ValidationError` and the two `Scene` methods. The crate root
  re-exports the three types. `src/validate/tests.rs` holds the tests,
  per the workspace rule that source files do not grow inline test
  modules.
- **Structural walk.** `link_errors` checks every edge endpoint against
  `Scene::is_known`, which accepts `.root` and `.global` without a
  node. `validate_links` wraps it.
- **Cycle walk.** Build the handle order from `Scene::nodes` in
  creation order, then `.root`, `.global`; build adjacency by handle
  index over every edge; run an iterative DFS with white/grey/black
  marks and an explicit path. A grey target closes a cycle; its suffix
  of the path is rotated to the earliest rank and deduplicated by the
  rotated handle list.
- **Schema checks.** `missing_connections` walks nodes in creation
  order and asks the schema for requirements, filtering connections
  and testing `Scene::edges_to_attribute`. `stream_errors` walks edges
  in connection order and asks `input_stream`/`output_stream`; an
  output port comes from `EdgeKind::ShaderNetwork`, because `classify`
  stores it there rather than on `Edge`.
- **Error type.** One `#[non_exhaustive]` enum with the four variants,
  `Display` and `std::error::Error`. Payloads are owned `String`s so a
  caller can keep a report after the scene is dropped.
- **Object safety.** Every trait method has a default, and
  `impl<T: SceneSchema + ?Sized> SceneSchema for &T` forwards, so a
  `&dyn SceneSchema` is accepted by the generic `validate`.

## Boundaries

- No product name, attribute or stream appears in the crate.
- No second graph: the schema is queried, never stored.
- No edit: both methods take `&self`, and the only allocation is the
  error vector plus the cycle walk's stack and marks.
- `default_value` is part of the schema contract because a lowering
  needs it; `Scene::validate` does not use it.

## Gates

1. `cargo test -p nsi-intermediate --lib validate` -- all 22
   validation tests pass.
2. `cargo fmt --check` and `cargo clippy -p nsi-intermediate
   --all-targets -- -W warnings` are clean.
3. Every contract row has source and test evidence, or is marked
   `Partial`/`Open` with the evidence it still needs.

## Artifact Checklist

- [x] `spec.md`
- [x] `plan.md`
- [x] `research.md`
- [x] `data-model.md`
- [x] `contracts/validation.md`
- [x] `quickstart.md`
- [x] `tasks.md`
- [x] `checklists/requirements.md`
