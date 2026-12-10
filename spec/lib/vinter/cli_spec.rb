require 'spec_helper'
require 'json'
require 'tmpdir'

RSpec.describe Vinter::CLI do
  it 'prints text diagnostics for stdin and exits with a finding' do
    allow(STDIN).to receive(:read).and_return("vim9script\nvar count = 0\n")
    expect { expect(subject.run(['--stdio'])).to eq(1) }.to output(
      "stdin:2:1: RULE(missing-type-annotation): Variable count should have a type annotation\n"
    ).to_stdout
  end

  it 'returns success for clean stdin' do
    allow(STDIN).to receive(:read).and_return("vim9script\nvar count: number = 0\n")
    expect { expect(subject.run(['--stdio'])).to eq(0) }.to output("No issues found in stdin\n").to_stdout
  end

  it 'consumes option values before the target and excludes only the named directory' do
    Dir.mktmpdir do |dir|
      %w[vendor vendor-extra].each do |subdir|
        Dir.mkdir(File.join(dir, subdir))
        File.write(File.join(dir, subdir, 'plugin.vim'), "vim9script\nvar count = 0\n")
      end
      report = nil
      allow(subject).to receive(:puts) { |line| report = JSON.parse(line) }
      expect(subject.run(['--format', 'json', '--exclude', 'vendor', dir])).to eq(1)
      expect(report.fetch('summary')).to eq('offense_count' => 1, 'target_file_count' => 1, 'inspected_file_count' => 1)
      expect(report.fetch('files').map { |file| file.fetch('path') }).to eq([File.join(dir, 'vendor-extra', 'plugin.vim')])
      offense = report['files'].first.fetch('offenses').first
      expect(offense).to include('severity' => 'convention', 'cop_name' => 'missing-type-annotation')
      expect(offense.fetch('location')).to include('line' => 2, 'column' => 1)
    end
  end
end
