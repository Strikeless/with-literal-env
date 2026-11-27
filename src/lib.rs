#![cfg_attr(feature = "nightly", feature(proc_macro_tracked_env))]

use std::env;

use proc_macro::{Group, Literal, TokenStream, TokenTree};
use syn::{Ident, LitStr, Token};

struct WithLiteralEnvArgs {
    pub name: LitStr,
    pub alias: Option<Ident>,
}

impl WithLiteralEnvArgs {
    pub fn identifier(&self) -> Ident {
        match &self.alias {
            Some(alias) => alias.clone(),
            None => match syn::parse_str::<Ident>(&self.name.value()) {
                Ok(name_as_ident) => name_as_ident,
                Err(..) => panic!(
                    r#"Environment variable key "{}" can not be used as an identifier; Specify an identifier for the value explicitly using the syntax #[with_literal_env("ENV_VAR_KEY" as env_var)]"#,
                    self.name.value()
                ),
            },
        }
    }
}

impl syn::parse::Parse for WithLiteralEnvArgs {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let name = input.parse()?;

        let alias = match input.peek(Token![as]) {
            true => Some({
                input.parse::<Token![as]>().unwrap();
                input.parse()?
            }),
            false => None,
        };

        Ok(Self { name, alias })
    }
}

#[proc_macro_attribute]
pub fn with_literal_env(args: TokenStream, item: TokenStream) -> TokenStream {
    let args: WithLiteralEnvArgs = syn::parse_macro_input!(args);

    let env_name = args.name.value();
    let env_value = match read_env_var(&env_name) {
        Ok(env_value) => env_value,
        Err(env::VarError::NotPresent) => {
            panic!(r#"Environment variable "{}" is not set"#, env_name)
        }
        Err(env::VarError::NotUnicode(..)) => {
            panic!(
                r#"Environment variable "{}" is not valid unicode; It is not a valid string literal"#,
                env_name
            )
        }
    };

    substitute_ident_with(
        item,
        &args.identifier().to_string(),
        &TokenTree::Literal(Literal::string(&env_value)),
    )
}

/// Reads an environment variable, registering it as a build dependency when the `nightly` feature is enabled
/// so that the build system knows to rebuild when its value changes.
fn read_env_var(name: &str) -> Result<String, env::VarError> {
    #[cfg(feature = "nightly")]
    return proc_macro::tracked::env_var(name);

    #[cfg(not(feature = "nightly"))]
    return env::var(name);
}

fn substitute_ident_with(item: TokenStream, from_ident_value: &str, to: &TokenTree) -> TokenStream {
    item.into_iter()
        .map(|token_tree| token_tree_substitute_ident_with(token_tree, from_ident_value, to))
        .collect()
}

fn token_tree_substitute_ident_with(token_tree: TokenTree, from_ident_value: &str, to: &TokenTree) -> TokenTree {
    match token_tree {
        #[rustfmt::skip]
        TokenTree::Ident(ident) if ident.to_string() == from_ident_value => {
            to.clone()
        },
        TokenTree::Group(group) => {
            let substituted_group_body = substitute_ident_with(group.stream(), from_ident_value, to);

            let mut substituted_group = Group::new(group.delimiter(), substituted_group_body);
            substituted_group.set_span(group.span());

            TokenTree::Group(substituted_group)
        }
        token_tree => token_tree,
    }
}
