#![cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
//! Bindings ship pregenerated in `src/bindings.rs` and
//! `src/bindings_omit_functions.rs`, so a default build needs neither
//! `bindgen` nor libclang. The `bindgen` feature regenerates both files
//! into `OUT_DIR` from the headers in `include/`, and the crate then
//! compiles against those instead.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    #[cfg(feature = "bindgen")]
    generate::bindings();
}

#[cfg(feature = "bindgen")]
mod generate {
    use bindgen::callbacks::{EnumVariantValue, ItemInfo, ParseCallbacks};
    use std::{env, path::PathBuf};

    #[derive(Debug)]
    struct CleanNsiNamingCallbacks {}

    impl ParseCallbacks for CleanNsiNamingCallbacks {
        fn item_name(&self, item_info: ItemInfo<'_>) -> Option<String> {
            if item_info.name.starts_with("NSI") {
                Some(item_info.name.trim_end_matches("_t").to_string())
            } else {
                None
            }
        }

        fn enum_variant_name(
            &self,
            enum_name: Option<&str>,
            original_variant_name: &str,
            _variant_value: EnumVariantValue,
        ) -> Option<String> {
            if let Some(enum_name) = enum_name {
                match enum_name {
                    "enum NSIErrorLevel" => Some(
                        original_variant_name
                            .trim_start_matches("NSIErr")
                            .to_string(),
                    ),
                    "enum NSIStoppingStatus" => Some(
                        original_variant_name
                            .trim_start_matches("NSI")
                            .to_string(),
                    ),
                    "enum NSIType_t" => Some(
                        match original_variant_name {
                            "NSITypeFloat" => "F32",
                            "NSITypeDouble" => "F64",
                            "NSITypeInteger" => "I32",
                            "NSITypeInt64" => "I64",
                            "NSITypeMatrix" => "MatrixF32",
                            "NSITypeDoubleMatrix" => "MatrixF64",
                            other => other.trim_start_matches("NSIType"),
                        }
                        .to_string(),
                    ),
                    _ => None,
                }
            } else {
                None
            }
        }
    }

    /// Writes both variants, with and without the `NSI*` functions, so
    /// the drift test in `src/lib.rs` can check both shipped files
    /// whichever features are on.
    pub fn bindings() {
        // SAFETY: cargo sets `CARGO_MANIFEST_DIR` and `OUT_DIR` for every
        // build script.
        let include_path =
            PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap())
                .join("include");
        let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());

        for (file, omit_functions) in
            [("bindings.rs", false), ("bindings_omit_functions.rs", true)]
        {
            let mut builder = bindgen::Builder::default()
                .header("include/wrapper.h")
                .allowlist_type("NSI.*")
                .allowlist_type("nsi.*")
                .allowlist_var("NSI.*")
                .rustified_enum("NSI.*")
                .prepend_enum_name(false)
                // NSIProcedural_t is forward-declared in nsi_procedural.h and
                // used by function-pointer typedefs before its full
                // definition; bindgen emits an opaque `_address: u8` body but
                // still computes the layout assertion against the real
                // (24-byte) C size, which then fails. Treat it as opaque so
                // the generated `[u8; 24]` blob matches.
                .opaque_type("NSIProcedural_t")
                .clang_arg(format!("-I{}", include_path.display()))
                // Tell cargo to invalidate the built crate whenever any of
                // the included header files changed.
                .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
                .parse_callbacks(Box::new(CleanNsiNamingCallbacks {}));

            builder = if omit_functions {
                builder.blocklist_function("NSI.*")
            } else {
                builder.allowlist_function("NSI.*")
            };

            // A build script reports a real failure by stopping the build:
            // the user asked for regenerated bindings, and libclang missing
            // is the usual cause.
            builder
                .generate()
                .expect("Unable to generate bindings")
                .write_to_file(out_path.join(file))
                .expect("Could not write bindings.");
        }
    }
}
