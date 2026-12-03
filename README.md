# Vinter

A Ruby gem that provides linting capabilities for Vim9 script files. This linter helps identify syntax errors and enforce best practices for for Vim9 script.

## Installation

Install the gem:

```bash
gem install vinter
```

## Configure
Vinter will read config files on the following priority order
- User config (`~/.vinter`)
- Project config (`path/to/proj/.vinter`)

```yaml
ignore_rules:
  - missing-vim9script-declaration
  - prefer-def-over-function
```

## Usage

### Command Line

Updated vim linter for legacy and vim9script

```bash
vinter path/to/your/script.vim
```

### Ruby API

```ruby
require 'vinter'

content = File.read('path/to/your/script.vim')
linter = Vinter::Linter.new
issues = linter.lint(content)

issues.each do |issue|
  puts "#{issue[:type]}: #{issue[:message]} at line #{issue[:line]}, column #{issue[:column]}"
end
```

## Supported Rules

The linter includes several built-in rules:

1. **missing-vim9script-declaration**: Checks if Vim9 script files start with the required `vim9script` declaration
2. **prefer-def-over-function**: Encourages using `def` instead of `function` in Vim9 scripts
3. **missing-type-annotation**: Identifies variable declarations without type annotations
4. **missing-return-type**: Identifies functions without return type annotations

## Adding Custom Rules

You can extend the linter with your own custom rules:

```ruby
linter = Vinter::Linter.new

# Define a custom rule
custom_rule = Vinter::Rule.new(
  "my-custom-rule",
  "Description of what the rule checks"
) do |ast|
  issues = []

  # Analyze the AST and identify issues
  # ...

  issues
end

# Register the custom rule
linter.register_rule(custom_rule)

# Run the linter with your custom rule
issues = linter.lint(content)
```

## Architecture

For a detailed explanation of how Vinter parses VimScript content and transforms it into an AST, see the [Architecture Documentation](docs/ARCHITECTURE.md). This includes:

- Mermaid diagrams showing the parsing flow
- Token and AST node structures
- Class relationships
- Step-by-step parsing examples

## Vim9 Script Resources

- [Vim9 Script Documentation](https://vimhelp.org/vim9.txt.html)
- [Upgrading to Vim9 Script](https://www.baeldung.com/linux/vim-script-upgrade)

## Contributing

1. Fork the repository
2. Create a feature branch: `git checkout -b my-new-feature`
3. Commit your changes: `git commit -am 'Add some feature'`
4. Push to the branch: `git push origin my-new-feature`
5. Submit a pull request

## Real-world plugin benchmark

See the [plugin benchmark report](reports/plugin-benchmark.md) for source revisions,
physical LOC, lint time, throughput, and diagnostic counts. To refresh it from
clean plugin checkouts, run these commands from the Vinter repository.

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
