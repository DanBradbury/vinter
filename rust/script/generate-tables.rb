# frozen_string_literal: true

# Run with: ruby rust/script/generate-tables.rb
# Regenerate after changing the reference lexer or updating the Unicode version
# used for word boundaries. Cargo builds use only the generated Rust sources.
require_relative '../../lib/vinter/lexer'

source = File.expand_path('../src', __dir__)
names = Vinter::Lexer::BUILTINS.map { |builtin| builtin.delete_suffix('(') }.uniq.sort
File.write(File.join(source, 'builtins.rs'),
           "// Sorted names from Vinter::Lexer::BUILTINS.\n&[\n" +
           names.map { |name| "    \"#{name}\",\n" }.join + "]\n")

boundaries = []
previous_word = false
(128..0x10ffff).each do |codepoint|
  word = !(0xd800..0xdfff).cover?(codepoint) && /\A\b/u.match?(codepoint.chr(Encoding::UTF_8))
  boundaries << codepoint if word != previous_word
  previous_word = word
end

rows = boundaries.each_slice(10).map do |row|
  "    " + row.map { |n| format('0x%X', n) }.join(', ') + ",\n"
end
File.write(File.join(source, 'word_boundaries.rs'),
           "// Unicode word boundaries from Ruby #{RUBY_VERSION} /\\b/u. Each pair is [start, end).\n" +
           "// Regenerate with ruby rust/script/generate-tables.rb.\n&[\n" + rows.join + "]\n")
