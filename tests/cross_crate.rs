//! Tests the main use case of `with_literal_env`: a declarative macro exported from one crate referring to
//! that crate's environment, even when invoked from another crate.

use with_literal_env_test_helper::{helper_include_data, helper_pkg_name, helper_pkg_name_via_env};

#[test]
fn resolves_env_var_at_macro_definition_site() {
    assert_eq!(helper_pkg_name!(), "with-literal-env-test-helper");
}

#[test]
fn env_macro_resolves_env_var_at_use_site() {
    // Contrast with `env!()`, which resolves to the invoking crate's environment.
    assert_eq!(helper_pkg_name_via_env!(), "with-literal-env");
}

#[test]
fn includes_file_relative_to_defining_crate() {
    assert_eq!(helper_include_data!("hello.txt"), "hello from helper");
}
