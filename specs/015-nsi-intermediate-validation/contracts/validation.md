# Contract: Scene Validation

| Behavior | Status | Source evidence | Test evidence | Notes |
| --- | --- | --- | --- | --- |
| The validation API is exported at the crate root | Covered | `src/lib.rs` `pub use validate::{Required, SceneSchema, ValidationError}`; `src/validate/mod.rs` | Every test below imports from `super`/`crate` | Additive at 0.4.0 |
| An empty scene is valid | Covered | `Scene::validate_links`, `Scene::validate` | `an_empty_scene_is_valid` | |
| An edge to a missing handle is `UnresolvedHandle` with every field | Covered | `Scene::link_errors` | `an_edge_to_a_missing_handle_names_every_field` | Test-only `Scene::forget_node` builds the malformed scene |
| An edge from a missing handle keeps its output port | Covered | `from_attribute` | `an_edge_from_a_missing_handle_keeps_its_output_port` | |
| Reserved endpoints are accepted | Covered | `Scene::is_known`, `link_errors` | `reserved_handles_are_known_endpoints` | `.root`/`.global` need no `create` |
| A two-node loop is reported once | Covered | `Scene::cycle_errors` | `a_two_node_loop_is_reported_once_in_insertion_order` | The cycle is deduplicated by its rotated handle list |
| A three-node loop starts at the earliest handle | Covered | `cycle_errors` rotation | `a_three_node_loop_starts_at_the_earliest_handle` | |
| A self-loop is one handle | Covered | `cycle_errors` | `a_self_loop_is_one_handle` | |
| A loop through an output port is found | Covered | `cycle_errors` walks all edges | `a_loop_through_a_port_edge_is_found` | |
| A loop through a composition edge is found | Covered | `cycle_errors` walks all edges | `a_loop_through_a_composition_edge_is_found` | |
| An absent required attribute with a default is accepted | Covered | `missing_connections` filters to connections | `an_absent_required_attribute_with_a_default_is_accepted` | The default is not written to the scene |
| A required attribute without a default is not a scene error | Covered | `missing_connections` never consults `default_value` | `a_required_attribute_without_a_default_is_a_schema_defect_not_a_scene_error` | Schema defect |
| A missing required connection is `MissingConnection` | Covered | `missing_connections` + `edges_to_attribute` | `an_absent_required_connection_is_reported` | |
| A present required connection is accepted | Covered | `missing_connections` + `edges_to_attribute` | `a_present_required_connection_is_accepted` | |
| A stream mismatch is `WrongStream` | Covered | `stream_errors` | `a_stream_mismatch_names_both_streams` | Destination handle |
| Matching streams are accepted | Covered | `stream_errors` | `matching_streams_are_accepted` | |
| An unknown stream on one side skips the comparison | Covered | `stream_errors` | `an_unknown_stream_on_either_side_skips_the_comparison` | |
| Error order is links, cycles, missing connections | Covered | `Scene::validate` | `link_errors_come_before_cycles_and_missing_connections` | 3 links, 1 cycle, 2 missing connections |
| A 2,000-node chain does not recurse | Covered | `cycle_errors` iterative DFS | `a_chain_of_two_thousand_nodes_does_not_recurse` | |
| A 10,000-edge wide graph validates | Covered | `link_errors`, `cycle_errors` | `a_wide_graph_of_ten_thousand_edges_is_validated` | |
| An empty schema accepts a valid scene | Covered | trait method defaults | `the_default_schema_accepts_a_structurally_valid_scene` | |
| `&dyn SceneSchema` is accepted | Covered | `impl<T: SceneSchema + ?Sized> SceneSchema for &T` | `a_dyn_schema_is_accepted` | |
| `Display` names every handle and attribute | Covered | `impl fmt::Display for ValidationError` | `display_names_handles_and_attributes` | |
| Validation is read-only | Covered | `&self` on both entry points | Compiler-enforced; no mutation in the module | |
| The crate is 0.4.0 | Covered | `crates/nsi-intermediate/Cargo.toml` | -- (manifest) | Dependents require `0.4` |
| Exhaustive elementary-cycle enumeration | Open | -- | -- | DFS back-edge cycles only; see spec Risks |
| Required-attribute default completeness | Open | -- | -- | The consuming schema's tests, not this crate's |

## Required Evidence Before Marking Complete

- `cargo test -p nsi-intermediate --lib validate` -- all validation
  tests pass.
- `cargo fmt --check`.
- `cargo clippy -p nsi-intermediate --all-targets -- -W warnings`.
- A consuming crate's `SceneSchema` tests prove every `Required {
  connection: false }` row answers `Some` from `default_value`.
- If exhaustive elementary-cycle enumeration is ever required, a
  contract row names the algorithm and its test.
