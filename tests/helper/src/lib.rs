//! Helper crate for testing `with_literal_env` across crate boundaries.
//! Its macros are invoked from the `with-literal-env` integration tests, i.e. from a different package.

use with_literal_env::with_literal_env;

/// Expands to this (helper) crate's package name.
#[macro_export]
#[with_literal_env("CARGO_PKG_NAME")]
macro_rules! helper_pkg_name {
    () => {
        CARGO_PKG_NAME
    };
}

/// Expands to the package name of the crate invoking the macro, as `env!()` is evaluated at the use site.
#[macro_export]
macro_rules! helper_pkg_name_via_env {
    () => {
        env!("CARGO_PKG_NAME")
    };
}

/// Includes a file relative to this (helper) crate's manifest directory, mirroring the README example.
#[macro_export]
#[with_literal_env("CARGO_MANIFEST_DIR")]
macro_rules! helper_include_data {
    ($relative_path:literal) => {
        include_str!(concat!(CARGO_MANIFEST_DIR, "/data/", $relative_path))
    };
}
