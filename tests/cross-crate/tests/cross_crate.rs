//! Tests the main use case of `with_literal_env`: a declarative macro exported from one crate referring to
//! that crate's environment, even when invoked from another crate.

use with_literal_env_test_origin_crate::origin_crate_pkg_name;

#[test]
fn env_var_is_resolved_at_macro_definition_site() {
    assert_eq!(origin_crate_pkg_name!(), "with-literal-env-test-origin-crate");
}
