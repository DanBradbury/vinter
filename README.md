<div align="center">
  <img alt="Vinter logo" width="120" src="assets/logo.svg" />
  <h1>Vinter</h1>
</div>

<p align="center">
  <a href="https://github.com/DanBradbury/vinter/actions/workflows/tests.yaml" target="_blank"><img src="https://img.shields.io/github/actions/workflow/status/DanBradbury/vinter/tests.yaml?branch=main&event=push&style=flat-square&logo=vim&logoColor=ffffff&label=CI&labelColor=1E40AF&color=347D39" alt="CI status" /></a>
  <a href="https://github.com/DanBradbury/vinter/blob/main/LICENSE" target="_blank"><img src="https://img.shields.io/github/license/DanBradbury/vinter?style=flat-square" alt="License" /></a>
</p>

Vinter is a Rust command-line linter for Vim9 and legacy Vim scripts. It reports syntax errors, parser warnings, and style findings with line and column numbers.

## Install and run

Install the CLI from the repository root with stable Rust and Cargo. Cargo places the executable in its bin directory, which must be on your PATH to run the second command.

```sh
cargo install --locked --path rust --bin vinter
vinter samples/example.vim
```

You can also lint a file directly from the checkout.

```sh
cargo run --locked --manifest-path rust/Cargo.toml -- samples/example.vim
```

Save these two lines as `example.vim` and run `vinter example.vim`.

```vim
vim9script
var count = 0
```

Vinter flags `count` with the rule `missing-type-annotation`. Change the second line to `var count: number = 0` and run the command again to get a clean result.

```text
No issues found in example.vim
```

## Check a project

| To check… | Run |
| --- | --- |
| One file | `vinter plugin/example.vim` |
| Every `.vim` file under the current directory | `vinter .` |
| A plugin, skipping directories relative to its root | `vinter my-plugin --exclude=vendor,fixtures` |
| An editor buffer or pipeline | `vinter --stdio < example.vim` |
| A project with JSON output for tooling | `vinter . --format=json` |

Text output gives the path, line, column, and diagnostic. JSON reports contain per-file offenses and a summary. The JSON metadata includes the engine and Vinter version. The exit status is **0** for a clean check and **1** for any finding, including a style rule. A missing path or missing target also exits with **1**.

## Choose your rules

Vinter looks for a YAML file named `.vinter` in the directory where you run the command. If that file is absent, it reads `~/.vinter`. The project file takes precedence as a whole.

For a legacy plugin, for example, you can keep the existing function syntax and skip the Vim9 header check.

```yaml
ignore_rules:
  - missing-vim9script-declaration
  - prefer-def-over-function
```

| Rule | What it checks |
| --- | --- |
| `missing-vim9script-declaration` | The script begins with a `vim9script` declaration. |
| `prefer-def-over-function` | Functions use Vim9 `def` syntax. |
| `missing-type-annotation` | Variable declarations other than `const` have a type annotation. |
| `missing-param-type` | Function parameters in `def` declarations have type annotations. |
| `missing-return-type` | A `def` declaration specifies its return type. |
| `use-full-name` | The `execute` command is spelled out. |

## Use Vinter from Rust

The Rust library exposes `tokenize`, `parse`, `parse_initializer`, and `Linter::lint`. For custom rules, implement the `Rule` trait and pass the rule to `Linter::register_rule`. The rule receives the syntax tree and returns findings with a message, line, and column. Custom rules run in registration order and can be disabled by ID. See the [working example in the linter tests](rust/tests/linter.rs).

## Development

Run tests, inspect a token stream or parse tree, and benchmark the tokenizer from the repository root.

```sh
cargo test --locked --manifest-path rust/Cargo.toml
cargo run --locked --manifest-path rust/Cargo.toml --bin vinter-lex -- samples/example.vim
cargo run --locked --manifest-path rust/Cargo.toml --example parse -- samples/example.vim
cargo bench --locked --manifest-path rust/Cargo.toml --bench tokenize
```

The [Rust plugin benchmark](reports/rust-plugin-benchmark.md) covers 44 pinned checkouts. To run it on your own plugins, pass their checkout directories to the benchmark example. It prints a Markdown table with revisions, timings, and diagnostic counts for files with a first-line `vim9script` declaration.

```sh
cargo run --release --locked --manifest-path rust/Cargo.toml --example plugin_benchmark -- path/to/plugin
```
