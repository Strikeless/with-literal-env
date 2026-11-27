use with_literal_env::with_literal_env;

#[test]
fn substitutes_env_var_name() {
    #[with_literal_env("CARGO_PKG_NAME")]
    const NAME: &str = CARGO_PKG_NAME;

    assert_eq!(NAME, env!("CARGO_PKG_NAME"));
    assert_eq!(NAME, "with-literal-env");
}

#[test]
fn substitutes_custom_env_var() {
    #[with_literal_env("WLE_TEST_PLAIN")]
    const PLAIN: &str = WLE_TEST_PLAIN;

    assert_eq!(PLAIN, "plain value");
}

#[test]
fn substitutes_empty_value() {
    #[with_literal_env("WLE_TEST_EMPTY")]
    const EMPTY: &str = WLE_TEST_EMPTY;

    assert_eq!(EMPTY, "");
}

#[test]
fn escapes_special_characters() {
    #[with_literal_env("WLE_TEST_SPECIAL")]
    const SPECIAL: &str = WLE_TEST_SPECIAL;

    assert_eq!(SPECIAL, "quote \" backslash \\ newline \n tab \t unicode ä 🦀");
    assert_eq!(SPECIAL, env!("WLE_TEST_SPECIAL"));
}

#[test]
fn substitutes_alias() {
    #[with_literal_env("CARGO_PKG_VERSION" as VERSION)]
    const ALIASED: &str = VERSION;

    assert_eq!(ALIASED, env!("CARGO_PKG_VERSION"));
}

#[test]
fn alias_allows_non_identifier_env_var_name() {
    #[with_literal_env("WLE-TEST-NOT-AN-IDENT" as not_an_ident)]
    const VALUE: &str = not_an_ident;

    assert_eq!(VALUE, "value");
}

#[test]
fn alias_leaves_env_var_name_untouched() {
    const CARGO_PKG_VERSION: &str = "not substituted";

    #[with_literal_env("CARGO_PKG_VERSION" as VERSION)]
    const PAIR: (&str, &str) = (VERSION, CARGO_PKG_VERSION);

    assert_eq!(PAIR, (env!("CARGO_PKG_VERSION"), "not substituted"));
}

#[test]
fn leaves_similar_identifiers_untouched() {
    const CARGO_PKG_NAME_SUFFIXED: &str = "suffixed";
    const PREFIXED_CARGO_PKG_NAME: &str = "prefixed";
    const CARGO_PKG: &str = "prefix";

    #[with_literal_env("CARGO_PKG_NAME")]
    const VALUES: [&str; 4] = [
        CARGO_PKG_NAME,
        CARGO_PKG_NAME_SUFFIXED,
        PREFIXED_CARGO_PKG_NAME,
        CARGO_PKG,
    ];

    assert_eq!(VALUES, [env!("CARGO_PKG_NAME"), "suffixed", "prefixed", "prefix"]);
}

#[test]
fn substitutes_all_occurrences() {
    #[with_literal_env("WLE_TEST_PLAIN")]
    const VALUES: [&str; 3] = [WLE_TEST_PLAIN, WLE_TEST_PLAIN, WLE_TEST_PLAIN];

    assert_eq!(VALUES, ["plain value"; 3]);
}

#[test]
fn substitutes_within_nested_groups() {
    #[with_literal_env("WLE_TEST_PLAIN")]
    fn nested() -> (&'static str, [&'static str; 1], &'static str, &'static str) {
        let block = { WLE_TEST_PLAIN };
        (
            WLE_TEST_PLAIN,
            [WLE_TEST_PLAIN],
            block,
            concat!("<", WLE_TEST_PLAIN, ">"),
        )
    }

    assert_eq!(
        nested(),
        ("plain value", ["plain value"], "plain value", "<plain value>")
    );
}

#[test]
fn substitutes_within_macro_rules() {
    #[with_literal_env("CARGO_PKG_NAME")]
    macro_rules! pkg_name {
        () => {
            CARGO_PKG_NAME
        };
    }

    assert_eq!(pkg_name!(), env!("CARGO_PKG_NAME"));
}
