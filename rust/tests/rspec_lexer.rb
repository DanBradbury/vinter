# Run the existing Ruby specs against the Rust scanner, including specs that
# instantiate Vinter::Lexer directly. The normal token parity harness uses Ruby
# as its reference in a separate process.
require 'vinter'
require 'vinter/rust_lexer'

module RustLexerForSpecs
  BINARY = ENV.fetch('VINTER_LEXER_BIN')

  def tokenize
    Vinter::RustLexer.new(BINARY).tokenize(@input)
  end
end

Vinter::Lexer.prepend(RustLexerForSpecs)
