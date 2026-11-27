# with-literal-env
A small Rust crate providing an attribute macro for including a compile-time environment variable evaluated at the site of the attribute as a string literal.

[crates.io](https://crates.io/crates/with-literal-env) | [docs.rs](https://docs.rs/with-literal-env)

## Comparison to `env!()`
Under most circumstances, `with_literal_env` and Rust's own `env!()` behave similarly, though there is a use-case where they differ significantly:
When `env!()` is inserted into the body of a declarative macro, it is evaluated when the macro is expanded (i.e. at the site of the macro being used), this is fundamental to how declarative macros work. `with_literal_env` looks up the environment variable directly at the site where it is inserted.

The unique behavior of `with_literal_env` is useful whenever you want a declarative macro to have access to a `CARGO_PKG_XXX` environment variable that refers to the package/crate where your macro is declared, instead of the package where your macro is expanded/used (as you'd get with `env!()`).

An example real-world-adjacent use case for `with_literal_env`, where `env!()` does not suffice:
```rs
// crates/foo/lib.rs:
#[macro_export]
#[with_literal_env("CARGO_MANIFEST_DIR")]
macro_rules! include_query {
    ($relative_query_path:literal) => {
        include_str!(
            concat!(
                // Filled in as "crates/foo" by with_literal_env.
                // If you instead used `env!("CARGO_MANIFEST_DIR")`, this would be filled as "crates/bar" when expanded/used in the bar crate.
                CARGO_MANIFEST_DIR,
                "/queries/",
                $relative_query_path,
            )
        )
    }
}
```
```rs
// crates/bar/lib.rs
// This gets the query from "crates/foo/queries/get_all_examples.sql".
const EXAMPLE_QUERY_FROM_FOO: &'static str = foo::include_query!("get_all_examples.sql");
```
```sql
-- crates/foo/queries/get_all_examples.sql
SELECT * FROM Examples;
```

## Rebuilding when environment variables change
On stable Rust, Cargo does not know that `with_literal_env` read an environment variable, so changing a custom variable's value will not by itself trigger a rebuild. `CARGO_*` variables are unaffected, since they only change along with `Cargo.toml`.

On a nightly compiler, enable the `nightly` feature to have the variable tracked as a build dependency (via `proc_macro::tracked::env_var`), so a changed value triggers a rebuild. On stable, you can achieve the same with a build script in the crate using the attribute:
```rs
// build.rs
fn main() {
    println!("cargo:rerun-if-env-changed=MY_VAR");
}
```

## License
This project, including any associated files or copyrightable material, is dual-licensed under the MIT license or the Apache-2.0 license.
You may choose either one of them as you prefer.
Both of these licenses are very permissive and open, and such dual-licensing is very common in the Rust ecosystem.

You should have received a copy of the MIT license and the Apache license. See these links:
  - MIT license at [LICENSE-MIT](./LICENSE-MIT) or https://opensource.org/license/mit
  - Apache license at [LICENSE-APACHE](./LICENSE-APACHE) or https://www.apache.org/licenses/LICENSE-2.0.txt

Copyright 2026 https://github.com/Strikeless

THE SOFTWARE IS PROVIDED “AS IS”, WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

## Contributing
Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual-licensed as above, without any additional terms or conditions.
