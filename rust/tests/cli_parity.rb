# frozen_string_literal: true

require 'open3'
require 'rbconfig'
require 'tmpdir'

def run_cli(root, directory, lexer, args, source = '')
  out, err, status = Open3.capture3(
    { 'VINTER_LEXER_BIN' => lexer }, RbConfig.ruby, '-EUTF-8', '-I', File.join(root, 'lib'),
    File.join(root, 'bin/vinter'), *args, chdir: directory, stdin_data: source, binmode: true
  )
  [status.exitstatus, out, err]
end

binary = File.expand_path(ARGV.fetch(0))
root = File.expand_path('../..', __dir__)
Dir.mktmpdir('vinter cli parity') do |directory|
  File.write(File.join(directory, '.vinter'), "ignore_rules: [missing-vim9script-declaration]\n")
  clean = "vim9script\nvar count: number = 0\n"
  dirty = "vim9script\nvar count = 'é'\n"
  File.write(File.join(directory, 'clean.vim'), clean)
  File.write(File.join(directory, 'dirty.vim'), dirty)
  vendor = File.join(directory, 'vendor')
  Dir.mkdir(vendor)
  File.write(File.join(vendor, 'excluded.vim'), dirty)
  scenarios = [
    ['clean stdin', ['--stdio'], clean, 0],
    ['configured rule ignored', ['--stdio'], "var count: number = 0\n", 0],
    ['diagnostic stdin', ['--stdio'], dirty, 1],
    ['directory JSON', ['.', '--format=json', '--exclude=vendor'], '', 1]
  ]
  scenarios.each do |label, args, source, expected_status|
    reference = run_cli(root, directory, nil, args, source)
    native = run_cli(root, directory, binary, args, source)
    raise "#{label}: reference failed: #{reference.inspect}" unless reference[0] == expected_status && reference[2].empty?
    raise "#{label}: Ruby #{reference.inspect}, Rust #{native.inspect}" unless native == reference
  end

  # Explicit opt-in must reach the configured executable, even for a clean file.
  missing = File.join(directory, 'missing-lexer')
  status, = run_cli(root, directory, missing, ['--stdio'], clean)
  raise 'the CLI ignored the selected lexer' if status == 0
end
