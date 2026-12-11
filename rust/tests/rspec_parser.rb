# Run the original parser specs against the Rust parse example, and compare
# each complete tree and diagnostic list with the Ruby implementation.
require 'vinter'
require 'open3'
require 'json'

module RustParserSpecSource
  def tokenize
    tokens = super
    tokens.instance_variable_set(:@vinter_spec_source, @input)
    tokens
  end
end

module RustParserForSpecs
  BINARY = File.expand_path(ENV.fetch('VINTER_PARSER_BIN'))

  def parse
    return super unless @tokens.instance_variable_defined?(:@vinter_spec_source)
    check_rust_parse(super, [])
  end

  def parse_initializer
    return super unless @tokens.instance_variable_defined?(:@vinter_spec_source)
    check_rust_parse(super, ['--initializer'])
  end

  private

  def check_rust_parse(reference, args)
    input = @tokens.instance_variable_get(:@vinter_spec_source)
    out, err, status = Open3.capture3([BINARY, BINARY], *args, stdin_data: input, binmode: true)
    raise "Rust parser failed: #{err}" unless status.success?
    actual = JSON.parse(out, symbolize_names: true, max_nesting: false)
    expected = JSON.parse(JSON.generate(reference, max_nesting: false), symbolize_names: true, max_nesting: false)
    unless actual == expected
      raise "Rust parser differs for #{input.inspect}\nRuby: #{expected.inspect}\nRust: #{actual.inspect}"
    end
    restore_token_types(actual)
  end

  # Rust transports the symbols used by the Ruby AST as JSON strings.
  def restore_token_types(value)
    case value
    when Hash
      value.each do |key, child|
        if [:type, :token_type].include?(key) && child.is_a?(String)
          value[key] = child.to_sym
        else
          restore_token_types(child)
        end
      end
    when Array
      value.each { |item| restore_token_types(item) }
    end
    value
  end
end

Vinter::Lexer.prepend(RustParserSpecSource)
Vinter::Parser.prepend(RustParserForSpecs)
