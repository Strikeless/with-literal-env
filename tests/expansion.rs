use with_literal_env::with_literal_env;

#[test]
fn substitutes_with_env_var_value() {
    #[with_literal_env("CARGO_PKG_NAME")]
    const VALUE: &str = CARGO_PKG_NAME;

    assert_eq!(VALUE, env!("CARGO_PKG_NAME"));
}

#[test]
fn substitutes_with_env_var_value_aliased() {
    #[with_literal_env("CARGO_PKG_NAME" as ALIASED_PKG_NAME)]
    const VALUE: &str = ALIASED_PKG_NAME;

    assert_eq!(VALUE, env!("CARGO_PKG_NAME"));
}

#[test]
fn aliased_leaves_default_env_var_identifier_untouched() {
    const CARGO_PKG_VERSION: &str = "not substituted";

    #[with_literal_env("CARGO_PKG_VERSION" as ALIASED_PKG_VERSION)]
    const VALUE: &str = ALIASED_PKG_VERSION;

    assert_eq!(CARGO_PKG_VERSION, "not substituted");
}

#[test]
fn substitutes_all_occurrences() {
    // NOTE: Intentionally not using `[CARGO_PKG_NAME; 3]`, as that defeats the whole point of this test, since the substituted identifier is only present once.
    #[with_literal_env("CARGO_PKG_NAME")]
    const VALUES: [&str; 3] = [CARGO_PKG_NAME, CARGO_PKG_NAME, CARGO_PKG_NAME];

    assert_eq!(VALUES, [env!("CARGO_PKG_NAME"); 3]);
}

#[test]
fn substitutes_within_nested_groups() {
    #[with_literal_env("CARGO_PKG_NAME")]
    fn nested() -> (&'static str, &'static str, [&'static str; 1], &'static str) {
        #[rustfmt::skip]
        return (
            CARGO_PKG_NAME,
            (|| { return CARGO_PKG_NAME; })(),
            [CARGO_PKG_NAME],
            concat!("<", CARGO_PKG_NAME, ">"),
        );
    }

    let expected = env!("CARGO_PKG_NAME");

    #[rustfmt::skip]
    assert_eq!(
        nested(),
        (
            expected,
            expected,
            [expected],
            format!("<{expected}>").as_str(),
        )
    );
}

#[test]
fn substitutes_within_macro_rules() {
    #[with_literal_env("CARGO_PKG_NAME")]
    macro_rules! get_pkg_name {
        () => {
            CARGO_PKG_NAME
        };
    }

    assert_eq!(get_pkg_name!(), env!("CARGO_PKG_NAME"));
}
