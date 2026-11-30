# Quickstart: Scene Validation

## Structural Check

```rust
use nsi_intermediate::Recorder;
use nsi_trait::Nsi;

let recorder = Recorder::new();
recorder.create("mesh", "mesh", None)?;
recorder.connect("mesh", None, ".root", "objects", None)?;

let scene = recorder.into_scene();
scene.validate_links()?;
```

## Product Schema

```rust,ignore
use nsi_intermediate::{OwnedArgument, Required, Scene, SceneSchema};

struct Schema;

impl SceneSchema for Schema {
    fn node_type(&self, name: &str) -> Option<&str> {
        // Accept the names this product implements.
        matches!(name, "mesh" | "attributes" | "shader").then_some(name)
    }

    fn required(&self, node_type: &str) -> &[Required<'_>] {
        match node_type {
            "mesh" => &[Required {
                name: "surfaceshader",
                connection: true,
            }],
            _ => &[],
        }
    }

    fn input_stream(
        &self,
        node_type: &str,
        attribute: &str,
    ) -> Option<&str> {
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
            _ => None,
        }
    }

    fn default_value(
        &self,
        node_type: &str,
        attribute: &str,
    ) -> Option<OwnedArgument> {
        // Every required attribute answers here; the lowering writes it.
        None
    }
}

let errors = match scene.validate(&Schema) {
    Ok(()) => Vec::new(),
    Err(errors) => errors,
};

for error in errors {
    eprintln!("{error}");
}
```

`node_type` returning `None`, or a stream returning `None`, skips the
check. Neither is an error.

## Verification

```sh
cargo test -p nsi-intermediate --lib validate
cargo fmt --check
cargo clippy -p nsi-intermediate --all-targets -- -W warnings
```

## Manual QA Path

There is no UI. Read the error vector for one malformed scene and
confirm the printed report names the handles and attributes the fixture
used; the `Display` test checks the same strings programmatically.
