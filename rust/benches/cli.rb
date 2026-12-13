# Compare fresh Ruby and release Rust CLI processes on identical inputs.
# ruby rust/benches/cli.rb path/to/vinter [plugin-directory ...]
require 'json'
require 'open3'
require 'rbconfig'

binary = File.expand_path(ARGV.shift || abort('expected a release vinter executable'))
root = File.expand_path('../..', __dir__)
commands = {
  'Ruby' => [RbConfig.ruby, '-EUTF-8', '-I', File.join(root, 'lib'), File.join(root, 'bin/vinter')],
  'Rust' => [binary]
}
cases = [
  ['stdin', ['--stdio'], "vim9script\nvar count = 0\n"],
  ['samples', [File.join(root, 'samples')], '']
]
ARGV.each do |directory|
  cases << [File.basename(directory), [File.expand_path(directory)], '']
end

puts RUBY_DESCRIPTION
cases.each do |label, args, source|
  expected = nil
  times = { 'Ruby' => [], 'Rust' => [] }
  # Both processes see warm file caches. Record fresh process startup and complete
  # linting after one unmeasured pass. Alternate order for each measured pair.
  4.times do |round|
    (round.even? ? commands : commands.to_a.reverse).each do |name, command|
      start = Process.clock_gettime(Process::CLOCK_MONOTONIC)
      out, err, status = Open3.capture3(
        { 'VINTER_LEXER_BIN' => nil }, *command, *args, '--format=json',
        stdin_data: source, binmode: true, chdir: root
      )
      seconds = Process.clock_gettime(Process::CLOCK_MONOTONIC) - start
      raise "#{name} failed on #{label}: #{err}" unless err.empty? && [0, 1].include?(status.exitstatus)
      report = JSON.parse(out)
      report.delete('metadata')
      result = [status.exitstatus, report]
      expected ||= result
      raise "CLI diagnostics or exit status differ on #{label}" unless result == expected
      times[name] << seconds unless round.zero?
    end
  end
  median = times.transform_values { |samples| samples.sort.fetch(1) }
  summary = expected.last.fetch('summary')
  puts '%s: %d files, %d findings; Ruby %.3f ms, Rust %.3f ms (%.2fx)' % [
    label, summary.fetch('inspected_file_count'), summary.fetch('offense_count'),
    1000 * median.fetch('Ruby'), 1000 * median.fetch('Rust'), median.fetch('Ruby') / median.fetch('Rust')
  ]
end
