require 'json'
require 'open3'

module Vinter
  # Adapter for running the Rust lexer with the existing parser and lint rules.
  class RustLexer
    def initialize(binary)
      @binary = File.expand_path(binary)
    end

    def tokenize(content)
      input = content.encoding == Encoding::BINARY ? content : content.encode(Encoding::UTF_8)
      output, error, status = Open3.capture3([@binary, @binary], stdin_data: input, binmode: true)
      raise IOError, "Rust lexer failed: #{error.strip}" unless status.success?

      tokens = JSON.parse(output, symbolize_names: true)
      tokens.each { |token| token[:type] = token.fetch(:type).to_sym }
    end
  end
end
