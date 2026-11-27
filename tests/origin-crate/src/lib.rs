use with_literal_env::with_literal_env;

/// This should always expand to the package name of THIS crate, not `cross-crate` or wherever the macro is called from.
/// Actual testing logic for this is implemented in `cross-crate`, as here we do not have a sensible fail path.
#[macro_export]
#[with_literal_env("CARGO_PKG_NAME")]
macro_rules! origin_crate_pkg_name {
    () => {
        CARGO_PKG_NAME
    };
}
