# Tasks: Scene Validation

- [x] T1 `Required`, `SceneSchema` with defaults, `ValidationError` with
  `Display` and `Error`. *Evidence:* `src/validate/mod.rs`.
- [x] T2 `Scene::validate_links`. *Evidence:*
  `an_edge_to_a_missing_handle_names_every_field`,
  `an_edge_from_a_missing_handle_keeps_its_output_port`,
  `reserved_handles_are_known_endpoints`.
- [x] T3 Iterative cycle search with rotation and deduplication.
  *Evidence:* the five cycle tests and
  `a_chain_of_two_thousand_nodes_does_not_recurse`.
- [x] T4 Required connections. *Evidence:*
  `an_absent_required_connection_is_reported`,
  `a_present_required_connection_is_accepted`.
- [x] T5 Required attributes never fail. *Evidence:*
  `an_absent_required_attribute_with_a_default_is_accepted`,
  `a_required_attribute_without_a_default_is_a_schema_defect_not_a_scene_error`.
- [x] T6 Stream comparison. *Evidence:*
  `a_stream_mismatch_names_both_streams`,
  `matching_streams_are_accepted`,
  `an_unknown_stream_on_either_side_skips_the_comparison`.
- [x] T7 Deterministic order. *Evidence:*
  `link_errors_come_before_cycles_and_missing_connections`.
- [x] T8 Object-safe trait and `&dyn` acceptance. *Evidence:*
  `a_dyn_schema_is_accepted`, `the_default_schema_accepts_a_structurally_valid_scene`.
- [x] T9 Scale gates. *Evidence:*
  `a_wide_graph_of_ten_thousand_edges_is_validated`.
- [x] T10 Re-export, 0.4.0 version bump and dependent requirements.
  *Evidence:* `src/lib.rs`, `Cargo.toml`, `cargo metadata`.
- [x] T11 Spec artifacts and index registration. *Evidence:* this
  directory and `specs/README.md`.

## Follow-Ups

- [ ] T12 A consuming crate's `SceneSchema` tests assert every required
  attribute has a default. Not this crate's task; listed here so the
  contract's `Open` row has an owner.
