<div align="center">
  <img alt="Vinter logo" width="120" src="assets/logo.svg" />
  <h1>Vinter</h1>
</div>

<p align="center">
  <a href="https://github.com/DanBradbury/vinter/actions/workflows/tests.yaml" target="_blank"><img src="https://img.shields.io/github/actions/workflow/status/DanBradbury/vinter/tests.yaml?branch=main&event=push&style=flat-square&logo=vim&logoColor=ffffff&label=CI&labelColor=1E40AF&color=347D39" alt="CI status" /></a>
  <a href="https://github.com/DanBradbury/vinter/blob/main/LICENSE" target="_blank"><img src="https://img.shields.io/github/license/DanBradbury/vinter?style=flat-square" alt="License" /></a>
</p>

**Vinter** checks Vim9 and legacy Vim scripts from the command line. Point it at a file while editing or scan a plugin before committing. Each finding includes a location and a message so you can jump back to the code.

## Your first lint check

Build the standalone Rust CLI from this checkout. It runs without Ruby.

```sh
cargo build --locked --release --manifest-path rust/Cargo.toml --bin vinter
./rust/target/release/vinter samples/example.vim
```

On Windows, run `.\rust\target\release\vinter.exe samples\example.vim` after the same build command. To install the native command on your Cargo bin path, run `cargo install --locked --path rust --bin vinter`.

If you already use the Ruby gem, try the Rust executable by its full path first. Point your editor or CI at that path to switch. Both CLIs read the same `.vinter` file. The gem is still available with `gem install vinter` for projects that use the Ruby API or register Ruby rule blocks.

Save these two lines as `example.vim` and run `vinter example.vim`:

```vim
vim9script
var count = 0
```

Vinter flags `count` with the rule `missing-type-annotation`. Change the second line to `var count: number = 0` and run the command again:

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

Text output gives the path, line, column, and diagnostic. JSON reports contain per-file offenses and a summary. Rust reports `metadata.engine` as `rust` and includes the tool version in `vinter_version` and the compatibility field `rubocop_version`. The exit status is **0** for a clean check and **1** for any finding, including a style rule. A missing path or missing target also exits with **1**.

## Choose your rules

Vinter looks for a YAML file named `.vinter` in the directory where you run the command. If that file is absent, it reads `~/.vinter`. The project file takes precedence as a whole.

For a legacy plugin, for example, you can keep the existing function syntax and skip the Vim9 header check:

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

## Use Vinter from Ruby

Pass the script **contents** to `lint`. It returns an array of issue hashes with a type, message, line, and column. Style findings also include the rule ID.

```ruby
require "vinter"

linter = Vinter::Linter.new
linter.lint(File.read("example.vim")).each do |issue|
  puts "#{issue[:line]}:#{issue[:column]} #{issue[:rule] || issue[:type]}: #{issue[:message]}"
end
```

To add a project-specific check, register a rule before calling `lint`. Its block receives the parsed syntax tree and returns an array of findings:

```ruby
linter.register_rule(Vinter::Rule.new("require-content", "Flag empty scripts") do |ast|
  ast[:body].empty? ? [{ message: "This script is empty", line: 1, column: 1 }] : []
end)
```

## Use Vinter from Rust

The Rust library exposes `tokenize`, `parse`, `parse_initializer`, and `Linter::lint`. For custom rules, implement the `Rule` trait and pass the rule to `Linter::register_rule`. The rule receives the syntax tree and returns findings with a message, line, and column. Custom rules run in registration order and can be disabled by ID. See the [working example in the linter tests](rust/tests/linter.rs).

## Verify the port

Run the following commands from the repository root with Cargo and Ruby on PATH.

```sh
cargo test --locked --manifest-path rust/Cargo.toml
cargo build --locked --release --manifest-path rust/Cargo.toml --bins --example parse
ruby rust/tests/standalone_parity.rb rust/target/release/vinter
ruby rust/tests/parser_parity.rb rust/target/release/examples/parse
```

Use the corresponding `.exe` paths on Windows. The CLI comparison checks exit status, text diagnostics, JSON file results, and summaries. The parser comparison checks full trees, errors, and warnings. Pass plugin directories as additional arguments to check other inputs.

To exercise the original RSpec suite against the Rust lexer and parser, set `VINTER_LEXER_BIN` to the absolute path of `vinter-lex` and `VINTER_PARSER_BIN` to the absolute path of the `parse` example. Run the suite with both adapters.

```sh
bundle exec rspec -Ilib --require ./rust/tests/rspec_lexer.rb --require ./rust/tests/rspec_parser.rb
```

The separate `vinter-lex` executable reads a UTF-8 file or standard input and prints tokens as JSON. Setting `VINTER_LEXER_BIN` also lets the Ruby gem use it for tokenization. The standalone `vinter` command runs all stages in one process. Use `ruby rust/benches/cli.rb PATH_TO_VINTER [PLUGIN_DIR ...]` to compare complete CLI runs with the gem implementation. To measure tokenization alone, run `cargo bench --locked --manifest-path rust/Cargo.toml --bench tokenize`.

## Development

From a checkout, run `bundle install` and `bundle exec rspec`. To try a local change, run `bundle exec ruby -Ilib bin/vinter example.vim`.

Read the [Vim9 language reference](https://vimhelp.org/vim9.txt.html) or explore the [real-world plugin benchmark](reports/plugin-benchmark.md).

<details>
<summary>Reproduce the plugin benchmark</summary>

Run these commands from the Vinter repository to benchmark two plugin checkouts.

```sh
git clone --depth 1 https://github.com/monkoose/vim9-stargate /tmp/vim9-stargate
git clone --depth 1 https://github.com/ShayHill/vim9-limelight /tmp/vim9-limelight
ruby script/plugin-benchmark.rb /tmp/vim9-stargate /tmp/vim9-limelight > reports/plugin-benchmark.md
```

For later runs, update the checkouts first. Pass additional checkout paths to
expand coverage. Use the same machine and revisions for speed comparisons.

Exclude a plugin revision from the published corpus when Vim rejects a scanned
file or fails to compile a function in it, including test fixtures. Recheck the
failure before adding a newer revision. Two revisions excluded using Vim 9.2:

- `Bakudankun/qline.vim@e51daab` — compiling the palette code reaches
  `GetLightlinePalette()` and raises E1027 (missing return statement).
- `ubaldot/vim9-conversion-aid@a2a49e6` — Vim rejects eight scoped variable
  declarations in `test/expected_script.vim` (E1268 and E1069).

</details>
