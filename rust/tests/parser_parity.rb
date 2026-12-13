# frozen_string_literal: true

require 'json'
require 'open3'
require_relative '../../lib/vinter/lexer'
require_relative '../../lib/vinter/parser'

abort 'Usage: ruby parser_parity.rb PATH_TO_PARSE_EXAMPLE [FILE_OR_DIRECTORY ...]' if ARGV.empty?
binary = File.expand_path(ARGV.shift)
root = File.expand_path('../..', __dir__)
inputs = ARGV.empty? ? [File.join(root, 'samples'), File.join(root, 'spec/fixtures')] : ARGV
paths = inputs.flat_map do |input|
  path = File.expand_path(input)
  next [path] if File.file?(path)
  abort "Missing test input #{input}" unless File.directory?(path)

  files = Dir.glob('**/*.vim', base: path).map { |name| File.join(path, name) }.select { |f| File.file?(f) }
  abort "No .vim files in #{path}" if files.empty?
  files
end.uniq

# Find the first differing key or array index without printing an entire plugin's tree.
def difference(expected, actual, location = 'result')
  return if expected == actual

  if expected.is_a?(Hash) && actual.is_a?(Hash)
    (expected.keys | actual.keys).each do |key|
      return "#{location}.#{key}: missing key" unless expected.key?(key) && actual.key?(key)
      mismatch = difference(expected[key], actual[key], "#{location}.#{key}")
      return mismatch if mismatch
    end
  elsif expected.is_a?(Array) && actual.is_a?(Array)
    [expected.size, actual.size].min.times do |i|
      mismatch = difference(expected[i], actual[i], "#{location}[#{i}]")
      return mismatch if mismatch
    end
    return "#{location}: Ruby length #{expected.size}, Rust length #{actual.size}"
  end
  "#{location}: Ruby #{expected.inspect[0, 200]}, Rust #{actual.inspect[0, 200]}"
end

failures = 0
paths.each do |path|
  begin
    source = File.binread(path).force_encoding(Encoding::UTF_8)
    reference = Vinter::Parser.new(Vinter::Lexer.new(source).tokenize, source).parse
    # JSON converts Ruby's symbol-valued node kinds into strings.
    expected = JSON.parse(JSON.generate(reference, max_nesting: false), max_nesting: false)
    output, error, status = Open3.capture3([binary, binary], path, binmode: true)
    raise "parse exited #{status.exitstatus}: #{error}" unless status.success?

    mismatch = difference(expected, JSON.parse(output, max_nesting: false))
    raise mismatch if mismatch
  rescue StandardError => e
    failures += 1
    warn "#{path}: #{e.message}"
  end
end
abort "#{failures} of #{paths.size} parser inputs differed" unless failures.zero?
puts "#{paths.size} parse trees, error lists, and warning lists match Ruby."
