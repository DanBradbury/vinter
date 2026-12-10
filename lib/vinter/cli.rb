module Vinter
  class CLI
    USAGE = "Usage: vinter [file.vim|directory] [--exclude=dir1,dir2] [--stdio] [--format=json]"

    def initialize
      @linter = Linter.new
    end

    def run(args)
      target_path = nil
      excludes = []
      stdio = false
      json = false
      options = args.dup

      until options.empty?
        arg = options.shift
        name, value = arg.split('=', 2)
        case name
        when '--format', '--exclude'
          value ||= options.shift
          unless value
            puts USAGE
            return 1
          end
          if name == '--format'
            json = value.downcase == 'json'
          else
            excludes = value.split(',').map(&:strip).reject(&:empty?)
          end
        when '--stdio'
          stdio = true
        else
          target_path ||= arg unless arg.start_with?('-')
        end
      end

      if stdio
        input = STDIN.read
        if input.empty?
          puts "No input received on stdin"
          return 0
        end
        paths = ['stdin']
      else
        unless target_path
          puts USAGE
          return 1
        end
        unless File.exist?(target_path)
          puts "Error: File or directory not found: #{target_path}"
          return 1
        end
        paths = vim_files(target_path, excludes)
        if paths.empty?
          puts "No .vim files found in #{target_path}"
          return 0
        end
      end

      total = 0
      files = []
      paths.each do |path|
        issues = @linter.lint(stdio ? input : File.read(path))
        total += issues.size
        if json
          files << { path: path, offenses: issues.map { |issue| offense(issue) } }
        else
          print_issues(path, issues, paths.size)
        end
      end
      print_json(files, total) if json
      total.zero? ? 0 : 1
    end

    private

    def vim_files(target, excludes)
      directory = File.directory?(target)
      paths = directory ? Dir.glob(File.join(target, '**', '*.vim')).sort : [target]
      return paths if excludes.empty?

      base = directory ? target : File.dirname(target)
      prefixes = excludes.map do |exclude|
        File.expand_path(exclude, base).chomp(File::SEPARATOR) + File::SEPARATOR
      end
      paths.reject { |path| File.expand_path(path).start_with?(*prefixes) }
    end

    def print_issues(path, issues, count)
      if issues.empty?
        puts "No issues found in #{path}" if count == 1
        return
      end
      puts "Found #{issues.size} issues in #{path}:" if count > 1
      issues.each do |issue|
        label = case issue[:type]
                when :error then 'ERROR'
                when :warning then 'WARNING'
                when :rule then "RULE(#{issue[:rule]})"
                else 'UNKNOWN'
                end
        puts "#{path}:#{issue[:line] || 1}:#{issue[:column] || 1}: #{label}: #{issue[:message]}"
      end
    end

    def offense(issue)
      line = issue[:line] || 1
      column = issue[:column] || 1
      severity = case issue[:type]
                 when :error then 'fatal'
                 when :warning then 'warning'
                 else 'convention'
                 end
      {
        severity: severity, message: issue[:message], cop_name: issue[:rule],
        corrected: false, correctable: false,
        location: { start_line: line, start_column: column, last_line: line,
                    last_column: column, length: 0, line: line, column: column }
      }
    end

    def print_json(files, total)
      require 'json'
      metadata = {
        rubocop_version: defined?(Vinter::VERSION) ? Vinter::VERSION : nil,
        ruby_engine: defined?(RUBY_ENGINE) ? RUBY_ENGINE : RUBY_PLATFORM,
        ruby_version: RUBY_VERSION, ruby_patchlevel: RUBY_PATCHLEVEL.to_s,
        ruby_platform: RUBY_PLATFORM
      }
      summary = { offense_count: total, target_file_count: files.size, inspected_file_count: files.size }
      puts JSON.generate(metadata: metadata, files: files, summary: summary)
    end
  end
end
