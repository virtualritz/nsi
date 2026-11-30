#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
// Bindgen output mirrors the C header: enums like `NSIType_t` carry the
// `NSI`-prefixed variant names (`NSITypeFloat`, etc.) by construction.
#![allow(clippy::enum_variant_names)]
//! Auto-generated Rust bindings for *Illumination Research*'s *Nodal
//! Scene Interface* -- ɴsɪ.
//!
//! You should not need to use this crate directly except for two
//! reasons. You are likely either:
//!
//! * a masochist who wants to use the C-API directly from Rust.
//!
//! * Not happy with my high level Rust binding (see below) -- consider
//!   opening an issue [here](https://github.com/virtualritz/nsi/issues)
//!   instead.
//!
//! * writing a renderer that exposes an ɴsɪ C-API.
//!
//! # High Level Bindings
//!
//! There are high level Rust bindings for this API in the
//! [ɴsɪ crate](https://crates.io/crates/nsi/).
//!
//! ## Differences From The C API
//!
//! All `enum`s have been rustified -- they were mapped to actual Rust `enum`s.
//!
//! Postfixes were stripped on `enum` and `struct` type names. E.g.:
//!
//! [`NSIParam_t`](https://github.com/virtualritz/nsi/blob/master/crates/nsi-sys/include/nsi.h#L69-L77)
//! ⟶ [`NSIParam`](https://docs.rs/nsi-sys/latest/nsi_sys/struct.NSIParam.html)
//!
//! `enum` variants were renamed to mirror Rust primitive type names where
//! applicable (`Float` ⟶ `F32`, `Double` ⟶ `F64`, `Integer` ⟶ `I32`,
//! `Matrix` ⟶ `MatrixF32`, `DoubleMatrix` ⟶ `MatrixF64`) and to drop the
//! redundant `NSIType` / `NSI` prefix everywhere else. The full mapping for
//! [`NSIType`](https://docs.rs/nsi-sys/latest/nsi_sys/enum.NSIType.html):
//!
//! | C-API name            | Rust variant |
//! |-----------------------|--------------|
//! | `NSITypeInvalid`      | `Invalid`    |
//! | `NSITypeFloat`        | `F32`        |
//! | `NSITypeDouble`       | `F64`        |
//! | `NSITypeInteger`      | `I32`        |
//! | `NSITypeInt64`        | `I64`        |
//! | `NSITypeString`       | `String`     |
//! | `NSITypeColor`        | `Color`      |
//! | `NSITypePoint`        | `Point`      |
//! | `NSITypeVector`       | `Vector`     |
//! | `NSITypeNormal`       | `Normal`     |
//! | `NSITypeMatrix`       | `MatrixF32`  |
//! | `NSITypeDoubleMatrix` | `MatrixF64`  |
//! | `NSITypePointer`      | `Pointer`    |
//!
//! Rationale: make code using the bindings a bit less convoluted resp. easier
//! to read.
//!
//! Finally,
//! [`NSIParamFlags`](https://docs.rs/nsi-sys/latest/nsi_sys/struct.NSIParamFlags.html)
//! is a [`bitflags`](https://docs.rs/bitflags) `struct` that wraps the
//! `NSIParam*` flags from the C-API for ergonomics.
//!
//! # Compile- vs. Runtime
//!
//! The crate builds as-is, with default features. The bindings ship
//! pregenerated, so neither `bindgen` nor libclang is needed to build.
//!
//! However, at runtime this crate requires a library/renderer that
//! implements the ɴsɪ C-API to link against. Currently the only
//! renderer that does is [*3Delight*](https://www.3delight.com/).
//!
//! # Features
//!
//! * `omit_functions` -- Omit generating bindings for the API's functions. This
//!   is for the case where you want to expose your own C-API hooks from your
//!   renderer.
//!
//! * `bindgen` -- Regenerate the bindings from the bundled headers at build
//!   time instead of using the pregenerated ones. Needs libclang.
use bitflags::bitflags;
use std::os::raw::c_int;

mod c_api {
    #[cfg(all(feature = "bindgen", not(feature = "omit_functions")))]
    include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
    #[cfg(all(feature = "bindgen", feature = "omit_functions"))]
    include!(concat!(env!("OUT_DIR"), "/bindings_omit_functions.rs"));
    #[cfg(all(not(feature = "bindgen"), not(feature = "omit_functions")))]
    include!("bindings.rs");
    #[cfg(all(not(feature = "bindgen"), feature = "omit_functions"))]
    include!("bindings_omit_functions.rs");
}

pub use c_api::{
    NSI_ALL_ATTRIBUTES, NSI_ALL_NODES, NSI_SCENE_GLOBAL, NSI_SCENE_ROOT,
    NSI_VERSION, NSIContext, NSIErrorHandler, NSIErrorLevel, NSIHandle,
    NSIParam, NSIProcedural, NSIProceduralExecute, NSIProceduralLoad,
    NSIProceduralUnload, NSIRenderStopped, NSIReport, NSIStoppingStatus,
    NSIType,
};

#[cfg(not(feature = "omit_functions"))]
pub use c_api::{
    NSIBegin, NSIConnect, NSICreate, NSIDelete, NSIDeleteAttribute,
    NSIDisconnect, NSIEnd, NSIEvaluate, NSIRenderControl, NSISetAttribute,
    NSISetAttributeAtTime,
};

bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct NSIParamFlags: c_int {
        const InterpolateLinear = c_api::NSIParamInterpolateLinear as _;
        const IsArray = c_api::NSIParamIsArray as _;
        const PerFace = c_api::NSIParamPerFace as _;
        const PerVertex = c_api::NSIParamPerVertex as _;
    }
}

impl From<i32> for NSIErrorLevel {
    fn from(level: i32) -> Self {
        match level {
            0 => NSIErrorLevel::Message,
            1 => NSIErrorLevel::Info,
            2 => NSIErrorLevel::Warning,
            _ => NSIErrorLevel::Error,
        }
    }
}

/// The shipped `src/bindings*.rs` must be what `bindgen` produces from
/// `include/`. Run with `--features bindgen` after changing a header.
#[cfg(all(test, feature = "bindgen"))]
mod tests {
    use std::{fs, path::Path};

    #[test]
    fn shipped_bindings_match_generated() {
        for file in ["bindings.rs", "bindings_omit_functions.rs"] {
            let generated = Path::new(env!("OUT_DIR")).join(file);
            let shipped =
                Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(file);
            assert!(
                fs::read_to_string(&generated).unwrap()
                    == fs::read_to_string(&shipped).unwrap(),
                "{} is stale; regenerate it with\n  cp {} {}",
                shipped.display(),
                generated.display(),
                shipped.display(),
            );
        }
    }
}
