# Vinter

Vinter checks Vim9 and legacy Vim scripts from the command line. Point it at a file while editing or scan a plugin before committing. Each finding includes a location and a message so you can jump back to the code.

## Your first lint check

Install Vinter with RubyGems:

```sh
gem install vinter
```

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

Text output gives the path, line, column, and diagnostic. JSON reports contain per-file offenses and a summary. The exit status is **0** for a clean check and **1** for any finding, including a style rule. A missing path or missing target also exits with **1**.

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

## Try the Rust lexer

The Rust rewrite starts with tokenization. From a checkout, build the lexer and set `VINTER_LEXER_BIN` to its executable path to use it with the normal Vinter CLI. Ruby still handles parsing, lint rules, configuration, and diagnostics. The default lexer is Ruby.

```sh
cargo build --release --manifest-path rust/Cargo.toml
VINTER_LEXER_BIN="$PWD/rust/target/release/vinter-lex" ruby -Ilib bin/vinter samples
```

In PowerShell, use the same build command and select the Windows executable.

```powershell
$env:VINTER_LEXER_BIN = (Resolve-Path rust/target/release/vinter-lex.exe).Path
ruby -Ilib bin/vinter samples
```

The standalone `vinter-lex` executable reads a UTF-8 file argument or standard input and writes a JSON token array. The CLI adapter launches it once per file, so process startup and JSON conversion affect end-to-end speed.

Run the tests and benchmark from the repository root with Cargo and Ruby on PATH.

```sh
cargo test --manifest-path rust/Cargo.toml
cargo bench --manifest-path rust/Cargo.toml --bench tokenize
```

The tests compare token types, values, positions, and mapping arguments with the Ruby reference on the fixtures and samples. They also compare CLI output and exit codes. To include a plugin checkout, pass its directory to `ruby rust/tests/lexer_parity.rb PATH_TO_VINTER_LEX PLUGIN_DIR`. The benchmark measures lexer time over the same preloaded inputs in both runtimes.

To run the full Ruby spec suite with Rust supplying tokens, set `VINTER_LEXER_BIN` to the release binary in your environment and run `bundle exec rspec -Ilib --require ./rust/tests/rspec_lexer.rb`. This also exercises custom rules against the resulting syntax tree.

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
