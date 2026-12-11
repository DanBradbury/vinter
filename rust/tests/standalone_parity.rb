# frozen_string_literal: true
# Compare the standalone executable with the Ruby CLI. Optional arguments are
# additional plugin directories or files; the Ruby engine metadata is specific to that runtime.
require 'json'
require 'open3'
require 'rbconfig'
require 'tmpdir'
require 'fileutils'

binary = File.expand_path(ARGV.shift || abort('expected path to vinter'))
root = File.expand_path('../..', __dir__)
reference = [RbConfig.ruby, '-EUTF-8', '-I', File.join(root, 'lib'), File.join(root, 'bin/vinter')]
totals = Hash.new(0)

Dir.mktmpdir('vinter parity') do |dir|
  home = File.join(dir, 'home')
  Dir.mkdir(home)
  env = { 'HOME' => home, 'USERPROFILE' => home, 'VINTER_LEXER_BIN' => nil }
  compare = lambda do |args, source = '', expected_status = nil|
    reports = [reference, [binary]].map do |cmd|
      out, err, status = Open3.capture3(env, *cmd, *args, stdin_data: source, binmode: true, chdir: dir)
      raise "#{cmd.first} #{args.inspect} failed: #{err}" unless err.empty? && [0, 1].include?(status.exitstatus)
      if out.start_with?('{')
        report = JSON.parse(out)
        metadata = report.delete('metadata')
        raise 'missing report version' unless metadata['rubocop_version']
        [status.exitstatus, report]
      else
        [status.exitstatus, out]
      end
    end
    ruby, native = reports
    unless native == ruby
      if ruby.last.is_a?(Hash) && native.last.is_a?(Hash)
        ruby.last.fetch('files').zip(native.last.fetch('files')).each do |a,b|
          next if a == b
          raise "File paths differed: Ruby #{a['path']}, Rust #{b&.fetch('path')}" unless b && a['path'] == b['path']
          left, right = a['offenses'], b['offenses']
          index = (0...[left.length, right.length].max).find { |i| left[i] != right[i] }
          raise "Different finding #{index + 1} in #{a['path']}: Ruby #{left[index].inspect}, Rust #{right[index].inspect}"
        end
      end
      raise "#{args.inspect}: Ruby #{ruby.inspect[0,450]}, Rust #{native.inspect[0,450]}"
    end
    if expected_status && ruby.first != expected_status
      raise "#{args.inspect}: expected status #{expected_status}, got #{ruby.first}"
    end
    totals[:runs] += 1
    if ruby.last.is_a?(Hash)
      summary = ruby.last.fetch('summary')
      totals[:files] += summary.fetch('inspected_file_count')
      totals[:findings] += summary.fetch('offense_count')
    end
    ruby.last
  end

  clean = "vim9script\nvar n: number = 0\n"
  dirty = "def Greet(who)\n  var greeting = '你好'\nenddef\n"
  compare.call([], '', 1)
  compare.call(['--format'], '', 1)
  compare.call(['missing.vim'], '', 1)
  compare.call(['--stdio'], '', 0)
  compare.call(['--stdio'], clean, 0)
  compare.call(['--stdio'], dirty, 1)
  compare.call(['--stdio', '--format=json'], dirty, 1)
  compare.call(['--stdio', '--format=json'], "vim9script\r\nvar n = 'é'\r\n", 1)
  compare.call(['--stdio', '--format=json'], "vim9script\ndef Broken(\nvar zz = {'k': (\n", 1)

  File.write(File.join(home, '.vinter'), "ignore_rules: [missing-type-annotation]\n")
  compare.call(['--stdio'], "vim9script\nvar n = 1\n", 0)
  File.write(File.join(dir, '.vinter'), "ignore_rules:\n  - missing-return-type\n")
  compare.call(['--stdio'], "vim9script\nvar n = 1\n", 1)
  Dir.mkdir(File.join(dir, 'project'))
  compare.call(['project'], '', 0)
  %w[project/vendor project/vendor-extra project/.hidden].each { |s| Dir.mkdir(File.join(dir,s)) }
  %w[project/a.vim project/b.VIM project/vendor/c.vim project/vendor-extra/d.vim project/.hidden/e.vim].each do |s|
    File.write(File.join(dir, s), dirty)
  end
  compare.call(['--format', 'json', '--exclude', 'vendor', 'project'], '', 1)
  FileUtils.rm(File.join(dir, '.vinter'))
  FileUtils.rm(File.join(home, '.vinter'))

  %w[samples spec/fixtures].each { |relative| compare.call([File.join(root, relative), '--format=json']) }
  ARGV.each do |path|
    report = compare.call([File.expand_path(path), '--format=json'])
    summary = report.fetch('summary')
    totals[:corpus_files] += summary.fetch('inspected_file_count')
    totals[:corpus_findings] += summary.fetch('offense_count')
  end
end
puts "Standalone CLI matched Ruby in #{totals[:runs]} scenarios (#{totals[:files]} JSON file results, #{totals[:findings]} findings)."
unless ARGV.empty?
  puts "Additional corpus: #{ARGV.size} inputs, #{totals[:corpus_files]} files, #{totals[:corpus_findings]} findings."
end
