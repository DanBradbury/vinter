# frozen_string_literal: true

require 'json'
require 'open3'
require_relative '../../lib/vinter/lexer'

abort 'Usage: ruby lexer_parity.rb PATH_TO_VINTER_LEX [FILE_OR_DIRECTORY ...]' if ARGV.empty?
binary = File.expand_path(ARGV.shift)
root = File.expand_path('../..', __dir__)

def vim_files(path)
  return [path] if File.file?(path)
  abort "Missing test input #{path}" unless File.directory?(path)

  files = Dir.glob('**/*.vim', base: path).map { |name| File.join(path, name) }
  files.select! { |file| File.file?(file) }
  abort "No .vim files in #{path}" if files.empty?
  files
end

def compare(binary, source)
  expected = Vinter::Lexer.new(source).tokenize
  output, error, status = Open3.capture3([binary, binary], stdin_data: source, binmode: true)
  raise "vinter-lex exited #{status.exitstatus}: #{error}" unless status.success?

  actual = JSON.parse(output, symbolize_names: true)
  raise 'expected a JSON array' unless actual.is_a?(Array)
  # JSON represents the Ruby token kind as a string.
  expected.each { |token| token[:type] = token[:type].to_s }
  difference = (0...[expected.size, actual.size].max).find { |i| expected[i] != actual[i] }
  if difference
    raise "token #{difference + 1} (Ruby #{expected.size}, Rust #{actual.size})\n" \
          "  Ruby #{expected[difference].inspect}\n  Rust #{actual[difference].inspect}"
  end
  expected.size
end

examples = {
  'empty buffer' => '',
  'whitespace characters' => " \t\r\n\v\f",
  'multibyte characters, combining marks, tabs, and CRLF' =>
    "vim9script\r\n\tvar x = \"Ã©ä¸­ðŸ™‚e\u0301\" .. 'ÃŸ' # cafÃ©\r\n\tðŸ™‚ ä¸­ abc\r\n",
  'quoted and unquoted control characters' => "vim9script\nvar x = \"\x00\x07\"\x00\r\n",
  'legacy comments and adjacent strings' => <<~'VIM',
    " a legacy comment
    let x = "a" " trailing comment
    echo "a" "b"
    endif  " done
    if !has('vim9script') | finish | endif
    vim9script
    var items = [
      "first",
    ]
  VIM
  'nested interpolation, quote escapes, doubled apostrophes' => <<~'VIM',
    vim9script
    var x = $"left {'"'} end" .. $'right {"x"} end'
    var y = 'can''t' .. "a\"b\\c"
  VIM
  'multiline interpolated string and unterminated string at EOF' =>
    "vim9script\nvar x = $\"left\n{y}right\" .. 'unterminated",
  'syntax patterns and continuation columns' =>
    "syn region MyGroup start=+a\\+b+ skip=// end=+x+\r\n \t\\ contains=@A | syn match G /z/\n",
  'escaped pipes and terminal mapping arguments' =>
    "tnoremap <C-A> a\\|b\x16|c | tmap <Esc> <CR>\ntmap\n",
  'ranges, pattern context, division and registers' => <<~'VIM',
    :'[,'] sort
    :substitute/old/new\|x/ | echo 1
    var b = x =~# /a\/b/ && 6 / 2
    var reg = @" .. @/ .. @-
  VIM
  'scopes, namespaces and shadowed keywords' => <<~'VIM',
    var command = 'x'
    command ..= 'y'
    echo g:a#b a:000 a:2 l:_s w:w s:s b:b t:t v:true &l:ts &g:sw &nu
    var g: dict<any> = g:
  VIM
  'command words, placeholders, keys and colors' => <<~'VIM',
    echohl Normal | echo "group"
    normal! gv"xy
    normality execute(x) exe:m exec.foo
    execute 'echo "hello"'
    command! Test <args> <q-args> <f-args> <q-mods> <Tab> <C-X>
    highlight X guifg=#AbCdEf # comment
  VIM
  'numbers and boundaries' =>
    '0xF 0Xff 0o7 0B101 12.50e-3 3s 44h 0x 12abc 0b12 utf-16le latin1 iso-2022 utf-8',
  'operator precedence and longest match' =>
    'x += -= *= /= ..= .= ... =~# =~? !~# !~? ==# ==? !=# !=? =>? >=# <=? <# >? -># ->? .. || && ?? =<<',
  'keyword, builtin, number and encoding transitions at Unicode boundaries' =>
    %w[if norm exec latin1 utf-16le number 12.5 1.0e-3 add(].product(
      ["", "_", "#", "a", "3", "Ã©", "ã‚«", "ðŸ¦Š", "\u0301", "\u200d"]
    ).map { |prefix, suffix| "echo #{prefix}#{suffix} | echo 0" }.join("\n"),
  'escaped and unclosed syntax delimiters' => <<~'VIM',
    syn match Odd ?first\?middle? nextgroup=After
    syn match EscapedCloser /a\/ tail
    echo x =~ /a\/ tail
    syn region Even start=/first\\/ end=+no terminator
    syn keyword Words foo\ bar contains=One,Two | echo "done"
  VIM
  'all builtin names with adjoining arguments' =>
    Vinter::Lexer::BUILTINS.uniq.map { |name| "#{name}x) #{name})" }.join("\n")
}

inputs = [File.join(root, 'samples'), File.join(root, 'spec/fixtures'), *ARGV]
paths = inputs.flat_map { |path| vim_files(path) }.uniq
total_tokens = 0
failures = 0
check = lambda do |label, source|
  total_tokens += compare(binary, source)
rescue StandardError => e
  warn "#{label}: #{e.message}"
  failures += 1
end
examples.each { |label, source| check.call(label, source) }
paths.each { |path| check.call(path, File.binread(path).force_encoding(Encoding::UTF_8)) }
abort "#{failures} input(s) differed." unless failures.zero?
puts "#{paths.size} files and #{examples.size} edge cases matched (#{total_tokens} tokens)."
