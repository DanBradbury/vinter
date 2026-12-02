require 'time'
require "open3"
$LOAD_PATH.unshift(File.expand_path("../lib", __dir__))
require "vinter"

abort 'Usage: ruby script/plugin-benchmark.rb PLUGIN_CHECKOUT ...' if ARGV.empty?
rows = ARGV.map do |arg|
  root = File.realpath(arg)
  rev, status = Open3.capture2('git', '-C', root, 'rev-parse', 'HEAD')
  abort "Missing Git revision for #{arg}" unless status.success?
  files = Dir.glob("#{root}/**/*.vim").select do |path|
    File.realpath(path).start_with?(root + '/') &&
      File.open(path, 'rb') { |file| file.gets&.match?(/\A(?:\xEF\xBB\xBF)?[ \t]*vim9script(?:\s|\z)/n) }
  end
  loc = files.sum { |path| File.foreach(path, mode: 'rb').count }
  counts = Hash.new(0)
  elapsed = Process.clock_gettime(Process::CLOCK_MONOTONIC)
  linter = Vinter::Linter.new(config_path: File.join(File::NULL, 'unused'))
  files.each do |path|
    linter.lint(File.read(path)).each { |issue| counts[issue[:type]] += 1 }
  end
  elapsed = Process.clock_gettime(Process::CLOCK_MONOTONIC) - elapsed
  origin, = Open3.capture2('git', '-C', root, 'config', '--get', 'remote.origin.url')
  github = origin.strip.match(%r{\Ahttps://github\.com/([\w.-]+/[\w.-]+?)(?:\.git)?\z})
  name = github ? "[#{github[1]}](https://github.com/#{github[1]}/tree/#{rev.strip})" : File.basename(root)
  [name, rev.strip, files.size, loc, elapsed, counts[:error], counts[:warning], counts.values.sum]
end
puts "# Vinter plugin benchmark\n\n#{Time.now.utc.iso8601} · Vinter #{Vinter::VERSION} · Ruby #{RUBY_VERSION} · #{RUBY_PLATFORM}"
puts "\nPhysical lines include comments and blanks in .vim files with a vim9script declaration on line 1. Single-process wall time includes file reads and linting. Discovery and line counting are excluded. Findings are Vinter diagnostics.\n\n"
puts '| Checkout | Revision | Files | LOC | Seconds | LOC/s | Errors | Warnings | All findings |',
     '|---|---|---:|---:|---:|---:|---:|---:|---:|'
rows << ['Total', '', *(2..7).map { |i| rows.sum { |row| row[i] } }]
rows.each do |name, rev, files, loc, seconds, errors, warnings, findings|
  puts format('| %s | %s | %d | %d | %.4f | %.0f | %d | %d | %d |',
              name, rev, files, loc, seconds, loc / seconds, errors, warnings, findings)
end
