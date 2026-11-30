//! Tests for [`super`].
//!
//! Separate file per the workspace rule: source files do not grow
//! inline `#[cfg(test)]` modules.

use super::{Required, SceneSchema, ValidationError};
use crate::{OwnedArgument, OwnedData, Scene};
use nsi_trait::Type;

const MESH_REQUIRED: &[Required<'static>] = &[Required {
    name: "surfaceshader",
    connection: true,
}];

const CAMERA_REQUIRED: &[Required<'static>] = &[Required {
    name: "field-of-view",
    connection: false,
}];

fn fov() -> OwnedArgument {
    OwnedArgument::new(
        "field-of-view",
        Type::RealF32,
        1,
        0,
        OwnedData::F32(vec![45.0]),
    )
}

/// The canonical spelling of a node type the test schema knows.
fn canonical(name: &str) -> Option<&'static str> {
    match name {
        "mesh" => Some("mesh"),
        "shader" => Some("shader"),
        "camera" => Some("camera"),
        _ => None,
    }
}

/// A product schema: `mesh` needs a surface shader, a shader emits the
/// `surface` stream, and the `port` output emits `displacement`.
struct AnySchema;

impl SceneSchema for AnySchema {
    fn node_type(&self, name: &str) -> Option<&str> {
        canonical(name)
    }

    fn required(&self, node_type: &str) -> &[Required<'_>] {
        match node_type {
            "mesh" => MESH_REQUIRED,
            "camera" => CAMERA_REQUIRED,
            _ => &[],
        }
    }

    fn input_stream(&self, node_type: &str, attribute: &str) -> Option<&str> {
        match (node_type, attribute) {
            ("mesh", "surfaceshader") => Some("surface"),
            _ => None,
        }
    }

    fn output_stream(
        &self,
        node_type: &str,
        from_attribute: Option<&str>,
    ) -> Option<&str> {
        match (node_type, from_attribute) {
            ("shader", None) => Some("surface"),
            ("shader", Some("port")) => Some("displacement"),
            _ => None,
        }
    }

    fn default_value(
        &self,
        node_type: &str,
        attribute: &str,
    ) -> Option<OwnedArgument> {
        match (node_type, attribute) {
            ("camera", "field-of-view") => Some(fov()),
            _ => None,
        }
    }
}

/// A schema that knows no attribute defaults.
struct UnknownDefault;

impl SceneSchema for UnknownDefault {
    fn node_type(&self, name: &str) -> Option<&str> {
        canonical(name)
    }

    fn required(&self, node_type: &str) -> &[Required<'_>] {
        match node_type {
            "camera" => CAMERA_REQUIRED,
            _ => &[],
        }
    }
}

/// The trait's defaults.
struct Empty;

impl SceneSchema for Empty {}

fn scene(handles: &[&str], node_type: &str) -> Scene {
    let mut scene = Scene::default();
    for &handle in handles {
        scene
            .create(handle, node_type)
            .expect("a fresh handle is creatable");
    }
    scene
}

fn connect(
    scene: &mut Scene,
    from: &str,
    from_attribute: Option<&str>,
    to: &str,
    to_attribute: &str,
) {
    scene
        .connect(from, from_attribute, to, to_attribute)
        .expect("both endpoints exist");
}

#[test]
fn an_empty_scene_is_valid() {
    let scene = Scene::default();
    assert_eq!(scene.validate_links(), Ok(()));
    assert_eq!(scene.validate(&AnySchema), Ok(()));
}

#[test]
fn an_edge_to_a_missing_handle_names_every_field() {
    let mut scene = scene(&["a", "b"], "node");
    connect(&mut scene, "a", None, "b", "objects");
    scene.forget_node("b");
    assert_eq!(
        scene.validate_links(),
        Err(vec![ValidationError::UnresolvedHandle {
            from: "a".to_string(),
            from_attribute: None,
            to: "b".to_string(),
            to_attribute: "objects".to_string(),
        }])
    );
}

#[test]
fn an_edge_from_a_missing_handle_keeps_its_output_port() {
    let mut scene = scene(&["a", "b"], "node");
    connect(&mut scene, "a", Some("port"), "b", "input");
    scene.forget_node("a");
    assert_eq!(
        scene.validate_links(),
        Err(vec![ValidationError::UnresolvedHandle {
            from: "a".to_string(),
            from_attribute: Some("port".to_string()),
            to: "b".to_string(),
            to_attribute: "input".to_string(),
        }])
    );
}

#[test]
fn reserved_handles_are_known_endpoints() {
    let mut scene = Scene::default();
    scene.create("mesh", "mesh").expect("creatable");
    connect(&mut scene, "mesh", None, ".root", "objects");
    assert_eq!(scene.validate_links(), Ok(()));
    assert_eq!(scene.validate(&Empty), Ok(()));
}

#[test]
fn a_two_node_loop_is_reported_once_in_insertion_order() {
    let mut scene = scene(&["a", "b"], "transform");
    connect(&mut scene, "a", None, "b", "objects");
    connect(&mut scene, "b", None, "a", "objects");
    assert_eq!(
        scene.validate(&Empty),
        Err(vec![ValidationError::Cycle {
            handles: vec!["a".to_string(), "b".to_string()],
        }])
    );
}

#[test]
fn a_three_node_loop_starts_at_the_earliest_handle() {
    let mut scene = scene(&["a", "b", "c"], "transform");
    connect(&mut scene, "b", None, "c", "objects");
    connect(&mut scene, "c", None, "a", "objects");
    connect(&mut scene, "a", None, "b", "objects");
    assert_eq!(
        scene.validate(&Empty),
        Err(vec![ValidationError::Cycle {
            handles: vec!["a".to_string(), "b".to_string(), "c".to_string(),],
        }])
    );
}

#[test]
fn a_self_loop_is_one_handle() {
    let mut scene = scene(&["a"], "transform");
    connect(&mut scene, "a", None, "a", "objects");
    assert_eq!(
        scene.validate(&Empty),
        Err(vec![ValidationError::Cycle {
            handles: vec!["a".to_string()],
        }])
    );
}

#[test]
fn a_loop_through_a_port_edge_is_found() {
    let mut scene = scene(&["a", "b"], "shader");
    connect(&mut scene, "a", Some("out"), "b", "in");
    connect(&mut scene, "b", Some("out"), "a", "in");
    assert_eq!(
        scene.validate(&Empty),
        Err(vec![ValidationError::Cycle {
            handles: vec!["a".to_string(), "b".to_string()],
        }])
    );
}

#[test]
fn a_loop_through_a_composition_edge_is_found() {
    let mut scene = scene(&["a", "b"], "transform");
    connect(&mut scene, "a", None, "b", "objects");
    connect(&mut scene, "b", None, "a", "objects");
    let errors = scene.validate(&Empty).expect_err("the loop is an error");
    assert!(matches!(errors.as_slice(), [ValidationError::Cycle { .. }]));
}

#[test]
fn an_absent_required_attribute_with_a_default_is_accepted() {
    let scene = scene(&["cam"], "camera");
    assert_eq!(scene.validate(&AnySchema), Ok(()));
    // The default is the schema's answer, never written to the scene.
    assert!(
        scene
            .node("cam")
            .expect("created")
            .attribute("field-of-view")
            .is_none()
    );
}

#[test]
fn a_required_attribute_without_a_default_is_a_schema_defect_not_a_scene_error()
{
    let scene = scene(&["cam"], "camera");
    assert_eq!(scene.validate(&UnknownDefault), Ok(()));
}

#[test]
fn an_absent_required_connection_is_reported() {
    let scene = scene(&["m"], "mesh");
    assert_eq!(
        scene.validate(&AnySchema),
        Err(vec![ValidationError::MissingConnection {
            handle: "m".to_string(),
            attribute: "surfaceshader".to_string(),
        }])
    );
}

#[test]
fn a_present_required_connection_is_accepted() {
    let mut scene = Scene::default();
    scene.create("m", "mesh").expect("creatable");
    scene.create("s", "shader").expect("creatable");
    connect(&mut scene, "s", None, "m", "surfaceshader");
    assert_eq!(scene.validate(&AnySchema), Ok(()));
}

#[test]
fn a_stream_mismatch_names_both_streams() {
    let mut scene = Scene::default();
    scene.create("m", "mesh").expect("creatable");
    scene.create("s", "shader").expect("creatable");
    connect(&mut scene, "s", Some("port"), "m", "surfaceshader");
    assert_eq!(
        scene.validate(&AnySchema),
        Err(vec![ValidationError::WrongStream {
            handle: "m".to_string(),
            attribute: "surfaceshader".to_string(),
            expected: "surface".to_string(),
            found: "displacement".to_string(),
        }])
    );
}

#[test]
fn matching_streams_are_accepted() {
    let mut scene = Scene::default();
    scene.create("m", "mesh").expect("creatable");
    scene.create("s", "shader").expect("creatable");
    connect(&mut scene, "s", None, "m", "surfaceshader");
    assert_eq!(scene.validate(&AnySchema), Ok(()));
}

#[test]
fn an_unknown_stream_on_either_side_skips_the_comparison() {
    let mut scene = Scene::default();
    scene.create("m", "mesh").expect("creatable");
    scene.create("other", "shader").expect("creatable");
    connect(&mut scene, "other", Some("unlisted"), "m", "surfaceshader");
    assert_eq!(scene.validate(&AnySchema), Ok(()));
}

#[test]
fn link_errors_come_before_cycles_and_missing_connections() {
    let mut scene = Scene::default();
    for handle in ["m1", "m2"] {
        scene.create(handle, "mesh").expect("creatable");
    }
    for handle in ["a", "b", "c", "x1", "y1", "x2", "y2", "x3", "y3"] {
        scene.create(handle, "node").expect("creatable");
    }
    for (from, to) in [("x1", "y1"), ("x2", "y2"), ("x3", "y3")] {
        connect(&mut scene, from, None, to, "objects");
    }
    for (from, to) in [("a", "b"), ("b", "c"), ("c", "a")] {
        connect(&mut scene, from, None, to, "objects");
    }
    for handle in ["y1", "y2", "y3"] {
        scene.forget_node(handle);
    }

    let errors = scene.validate(&AnySchema).expect_err("malformed");
    assert_eq!(errors.len(), 6, "{errors:#?}");
    assert!(matches!(
        &errors[..3],
        [
            ValidationError::UnresolvedHandle { to: first, .. },
            ValidationError::UnresolvedHandle { to: second, .. },
            ValidationError::UnresolvedHandle { to: third, .. },
        ] if first == "y1" && second == "y2" && third == "y3"
    ));
    assert_eq!(
        errors[3],
        ValidationError::Cycle {
            handles: vec!["a".to_string(), "b".to_string(), "c".to_string()],
        }
    );
    assert!(matches!(
        &errors[4..],
        [
            ValidationError::MissingConnection { handle: first, .. },
            ValidationError::MissingConnection { handle: second, .. },
        ] if first == "m1" && second == "m2"
    ));
}

#[test]
fn a_chain_of_two_thousand_nodes_does_not_recurse() {
    let handles = (0..2000)
        .map(|index| format!("t{index}"))
        .collect::<Vec<_>>();
    let mut scene = Scene::default();
    for handle in &handles {
        scene.create(handle, "transform").expect("creatable");
    }
    for pair in handles.windows(2) {
        connect(&mut scene, &pair[0], None, &pair[1], "objects");
    }
    assert_eq!(scene.validate_links(), Ok(()));
    assert_eq!(scene.validate(&Empty), Ok(()));
}

#[test]
fn a_wide_graph_of_ten_thousand_edges_is_validated() {
    let mut scene = Scene::default();
    scene.create("hub", "transform").expect("creatable");
    for index in 0..10_000 {
        let leaf = format!("leaf{index}");
        scene.create(&leaf, "transform").expect("creatable");
        connect(&mut scene, &leaf, None, "hub", "objects");
    }
    assert_eq!(scene.validate_links(), Ok(()));
    assert_eq!(scene.validate(&Empty), Ok(()));
}

#[test]
fn the_default_schema_accepts_a_structurally_valid_scene() {
    let mut scene = scene(&["a", "b"], "transform");
    connect(&mut scene, "a", None, "b", "objects");
    assert_eq!(scene.validate(&Empty), Ok(()));
}

#[test]
fn a_dyn_schema_is_accepted() {
    let mut scene = Scene::default();
    scene.create("m", "mesh").expect("creatable");
    scene.create("s", "shader").expect("creatable");
    connect(&mut scene, "s", None, "m", "surfaceshader");
    let schema: &dyn SceneSchema = &AnySchema;
    assert_eq!(scene.validate(&schema), Ok(()));
}

#[test]
fn display_names_handles_and_attributes() {
    let cases = [
        (
            ValidationError::UnresolvedHandle {
                from: "a".to_string(),
                from_attribute: None,
                to: "b".to_string(),
                to_attribute: "objects".to_string(),
            },
            &["a", "b", "objects"][..],
        ),
        (
            ValidationError::Cycle {
                handles: vec!["a".to_string(), "b".to_string()],
            },
            &["a", "b"][..],
        ),
        (
            ValidationError::MissingConnection {
                handle: "m".to_string(),
                attribute: "surfaceshader".to_string(),
            },
            &["m", "surfaceshader"][..],
        ),
        (
            ValidationError::WrongStream {
                handle: "m".to_string(),
                attribute: "surfaceshader".to_string(),
                expected: "surface".to_string(),
                found: "displacement".to_string(),
            },
            &["m", "surfaceshader", "surface", "displacement"][..],
        ),
    ];
    for (error, names) in cases {
        let text = error.to_string();
        for name in names {
            assert!(
                text.contains(&format!("{name:?}")),
                "{text:?} does not name {name:?}"
            );
        }
    }
}
