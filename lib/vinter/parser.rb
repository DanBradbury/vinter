module Vinter
  class Parser
    def initialize(tokens, source_text = nil)
      @tokens = tokens
      @position = 0
      @errors = []
      @warnings = []
      @source_text = source_text
    end

    def parse
      result = parse_program
      {
        ast: result,
        errors: @errors,
        warnings: @warnings
      }
    end

    def parse_initializer
      { expression: parse_expression, errors: @errors }
    end

    private

    def current_token
      @tokens[@position]
    end

    def peek_token(offset = 1)
      @tokens[@position + offset]
    end

    def advance
      token = current_token
      @position += 1 if @position < @tokens.length
      token
    end

    def expect(type)
      if current_token && current_token[:type] == type
        token = current_token
        advance
        return token
      else
        expected = type
        found = current_token ? current_token[:type] : "end of input"
        line = current_token ? current_token[:line] : 0
        column = current_token ? current_token[:column] : 0

        # Get the full line content from the input if available
        line_content = nil
        if line > 0 && @tokens.length > 0
          # Find tokens on the same line
          same_line_tokens = @tokens.select { |t| t[:line] == line }
          if !same_line_tokens.empty?
            # Create a representation of the line with a marker at the error position
            line_representation = same_line_tokens.map { |t| t[:value] }.join('')
            line_content = "Line content: #{line_representation}"
          end
        end

        error = "Expected #{expected} but found #{found}"
        error += ", at line #{line}, column #{column}"
        error += "\n#{line_content}" if line_content

        @errors << {
          message: error,
          position: @position,
          line: line,
          column: column,
          line_content: line_content
        }
        nil
      end
    end

    # Helper method to add errors with consistent formatting
    def add_error(message, token = current_token)
      @errors << {
        message: message,
        position: @position,
        line: token ? token[:line] : 0,
        column: token ? token[:column] : 0
      }
    end

    # Helper method to expect a specific keyword value
    def expect_keyword(value)
      if current_token && current_token[:type] == :keyword && current_token[:value] == value
        advance
        true
      else
        add_error("Expected '#{value}' keyword")
        false
      end
    end

    # Helper method to parse a body of statements until one or more end keywords
    # Returns array of parsed statements
    def parse_body_until(*end_keywords)
      body = []
      while @position < @tokens.length
        # Check if we've reached an end keyword
        if current_token && current_token[:type] == :keyword &&
           end_keywords.include?(current_token[:value])
          break
        end

        stmt = parse_statement
        body << stmt if stmt
      end
      body
    end

    # Helper method to expect and consume an end keyword
    # Returns true if found, false and adds error if not
    def expect_end_keyword(*keywords)
      if current_token && current_token[:type] == :keyword &&
         keywords.include?(current_token[:value])
        advance
        true
      else
        # Only add error if we haven't reached end of file
        if @position < @tokens.length
          add_error("Expected #{keywords.join(' or ')} to close block")
        end
        false
      end
    end

    # Helper method to parse comma-separated loop variables
    # Used by for loops with brackets or parentheses
    def parse_loop_variables
      loop_vars = []

      loop do
        if current_token && (current_token[:type] == :identifier ||
                            current_token[:type] == :local_variable ||
                            current_token[:type] == :global_variable ||
                            current_token[:type] == :script_local)
          variable = advance
          if current_token&.dig(:type) == :colon
            advance
            variable = variable.merge(var_type: parse_type)
          end
          loop_vars << variable
        else
          add_error("Expected identifier in for loop variables")
          break
        end

        if current_token && current_token[:type] == :comma
          advance # Skip ','
        else
          break
        end
      end

      loop_vars
    end

    # Helper method to expect 'in' keyword in for loops
    def expect_in_keyword
      if !current_token || (current_token[:type] != :identifier || current_token[:value] != 'in')
        add_error("Expected 'in' after for loop variables")
      else
        advance # Skip 'in'
      end
    end

    def parse_program
      statements = []

      # Check for vim9script declaration
      if current_token && current_token[:type] == :keyword && current_token[:value] == 'vim9script'
        statements << { type: :vim9script_declaration }
        advance
      end

      while @position < @tokens.length
        stmt = parse_statement
        statements << stmt if stmt
      end

      { type: :program, body: statements }
    end

    def parse_mapping_statement
      token = current_token
      advance # Skip the mapping command
      line = token[:line]
      column = token[:column]
      mapping_command = token[:value]

      # Parse options (like <silent>, <buffer>, etc.)
      options = []
      while current_token &&
            (current_token[:type] == :identifier || current_token[:type] == :special_key) &&
            current_token[:value].start_with?('<') &&
            current_token[:value].end_with?('>')
        options << current_token[:value]
        advance
      end

      # Parse the key sequence
      key_sequence = nil
      if current_token
        if current_token[:type] == :special_key ||
           (current_token[:value].start_with?('<') && current_token[:value].end_with?('>'))
          key_sequence = current_token[:value]
          advance
        else
          key_sequence = current_token[:value]
          advance
        end
      end

      # Collect everything else until end of line as the mapping target
      # This is raw text and shouldn't be parsed as an expression
      target_tokens = []

      # Continue collecting tokens until we hit a newline or comment
      while current_token &&
            current_token[:type] != :comment &&
            (current_token[:type] != :whitespace || current_token[:value].strip != '')

        # If we hit a newline not preceded by a continuation character, we're done
        if current_token[:value] == "\n" &&
           (target_tokens.empty? || target_tokens.last[:value][-1] != '\\')
          break
        end

        target_tokens << current_token
        advance
      end

      # Join the target tokens to form the raw mapping target
      target = target_tokens.map { |t| t[:value] }.join('')

      {
        type: :mapping_statement,
        command: mapping_command,
        options: options,
        key_sequence: key_sequence,
        target: target,
        line: line,
        column: column
      }
    end

    def parse_statement
      if !current_token
        return nil
      end

      if current_token[:type] == :ex_command_line
        return advance
      end

      # Handle pipe as command separator
      if current_token[:type] == :operator && current_token[:value] == '|'
        advance # Skip the pipe
        return parse_statement
      end

      # Handle endif keyword outside normal if structure (likely from one-line if)
      if current_token[:type] == :keyword && current_token[:value] == 'endif'
        token = advance # Skip the endif
        return {
          type: :endif_marker,
          line: token[:line],
          column: token[:column]
        }
      end

      # Add special cases for other ending keywords too to be thorough
      if current_token[:type] == :keyword &&
         ['endwhile', 'endfor', 'endfunction', 'endfunc', 'enddef'].include?(current_token[:value])
        token = advance # Skip the keyword
        return {
          type: :"#{token[:value]}_marker",
          line: token[:line],
          column: token[:column]
        }
      end

      # Now, add specific handling for continue and break
      if current_token[:type] == :keyword && current_token[:value] == 'continue'
        token = advance # Skip 'continue'
        return {
          type: :continue_statement,
          line: token[:line],
          column: token[:column]
        }
      end

      if current_token[:type] == :keyword && current_token[:value] == 'break'
        token = advance # Skip 'break'
        return {
          type: :break_statement,
          line: token[:line],
          column: token[:column]
        }
      end

      # Handle try-catch
      if current_token[:type] == :keyword && current_token[:value] == 'try'
        return parse_try_statement
      end

      # Handle throw
      if current_token[:type] == :keyword && current_token[:value] == 'throw'
        return parse_throw_statement
      end

      # Skip standalone catch, finally, endtry keywords outside of try blocks
      if current_token[:type] == :keyword &&
         ['catch', 'finally', 'endtry'].include?(current_token[:value])
        token = advance # Skip these keywords
        return nil
      end

      if current_token[:type] == :terminal_mapping
        token = advance
        arguments = token[:arguments].lstrip
        options = []
        while (option = arguments.match(/\A<(?:buffer|nowait|silent|script|expr|unique|special)>[ \t]*/i))
          options << option[0].rstrip
          arguments = option.post_match
        end
        key, target = arguments.split(/[ \t]+/, 2)
        return { type: :mapping_statement, command: token[:value], options: options,
                 key_sequence: key, target: target.to_s, line: token[:line], column: token[:column] }
      end

      # Add case for mapping commands
      if current_token[:type] == :keyword &&
         ['nnoremap', 'nmap', 'inoremap', 'imap', 'vnoremap', 'vmap',
          'xnoremap', 'xmap', 'cnoremap', 'cmap', 'noremap', 'map'].include?(current_token[:value])
        parse_mapping_statement
      elsif current_token[:type] == :runtime_command
        parse_runtime_statement
      elsif current_token[:type] == :keyword && current_token[:value] == 'runtime'
        parse_runtime_statement
      elsif current_token[:type] == :keyword
        case current_token[:value]
        when 'if'
          parse_if_statement
        when 'command'
          if peek_token&.dig(:value) == '->'
            parse_expression_statement
          else
            parse_command_definition
          end
        when 'while'
          parse_while_statement
        when 'for'
          parse_for_statement
        when 'def'
          parse_def_function
        when 'function'
          # Only parse as function declaration if it looks like one
          # Function declarations are followed by ! or identifier (function name)
          if peek_token && (
            (peek_token[:type] == :operator && peek_token[:value] == '!') ||
            peek_token[:type] == :identifier ||
            peek_token[:type] == :script_local
          )
            parse_legacy_function
          else
            # Not a function declaration, parse as expression statement
            parse_expression_statement
          end
        when 'return'
          parse_return_statement
        when 'var', 'const', 'final'
          parse_variable_declaration
        when 'import'
          parse_import_statement
        when 'export'
          parse_export_statement
        when 'vim9script'
          token = advance # Skip 'vim9script'
          { type: :vim9script_declaration, line: token[:line], column: token[:column] }
        when 'scriptencoding'
          parse_scriptencoding
        when 'autocmd'
          parse_autocmd_statement
        when 'execute', 'exec'
          parse_execute_statement
        when 'let'
          parse_let_statement
        when 'unlet'
          parse_unlet_statement
        when 'echohl', 'echomsg', 'echoerr', 'echom'
          parse_echo_statement
        when 'augroup'
          parse_augroup_statement
        when 'silent'
          parse_silent_command
        when 'call'
          parse_call_statement
        when 'delete'
          if peek_token && peek_token[:type] == :paren_open
            token = advance
            parse_function_call(token[:value], token[:line], token[:column])
          else
            parse_delete_command
          end
        when 'set', 'setlocal'
          parse_set_command
        when 'syntax'
          parse_syntax_command
        when 'highlight', 'hi'
          parse_highlight_command
        when 'sleep'
          parse_sleep_command
        when 'source'
          parse_source_command
        when 'elseif'
          advance
        when 'else'
          advance
        when 'class'
          parse_class_definition
        else
          @warnings << {
            message: "Unexpected keyword: #{current_token[:value]}",
            position: @position,
            line: current_token[:line],
            column: current_token[:column]
          }
          advance
          nil
        end
      elsif current_token[:type] == :identifier
        if current_token[:value] == 'type' && peek_token&.dig(:type) == :identifier
          parse_type_alias
        elsif %w[lcd chdir cd tcd setl redraw quit cunmap abclear wincmd].include?(current_token[:value]) && peek_token&.dig(:type) != :paren_open
          parse_command_line_call
        elsif current_token[:value] == 'syn' && peek_token&.dig(:type) == :identifier
          parse_syntax_command
        elsif %w[hi highlight].include?(current_token[:value])
          parse_highlight_command
        elsif current_token[:value] == "echo"
          parse_echo_statement
        elsif current_token[:value] == "augroup"
          parse_augroup_statement
        elsif current_token[:value] == "au" || current_token[:value] == "autocmd"
          parse_autocmd_statement
        elsif current_token[:value] == "filter" || current_token[:value] == "filt"
          parse_filter_command
        else
          parse_expression_statement
        end
      elsif current_token[:type] == :comment
        parse_comment
      elsif current_token[:type] == :string && current_token[:value].start_with?('"')
        parse_comment
      elsif current_token[:type] == :silent_bang
        parse_silent_command
      elsif current_token[:type] == :identifier && current_token[:value] == 'delete'
        parse_delete_command
      elsif current_token[:type] == :percentage
        parse_range_command
      elsif current_token[:type] == :global_variable
        parse_global_variable
      elsif current_token[:type] == :buffer_local
        parse_buffer_var
      elsif current_token[:type] == :vimfuncs
        advance
        parse_function_call(current_token[:value], current_token[:line], current_token[:column])
      elsif current_token[:type] == :builtin_funcs
        parse_builtin_function_call
      elsif current_token[:type] == :compound_operator
        advance
        parse_expression
      elsif current_token[:type] == :string
        parse_string
      elsif current_token[:type] == :comma
        advance
      elsif current_token[:type] == :colon
        parse_command_line_call
      elsif current_token[:type] == :number
        advance
      elsif current_token[:type] == :paren_open
        parse_expression_statement
      elsif current_token[:type] == :paren_close
        advance
      elsif current_token[:type] == :brace_close
        advance
      elsif current_token[:type] == :interpolated_string
        advance
      elsif current_token[:type] == :heredoc
        # TODO: parse_herdoc
        advance # move past =<<
        while ["trim", "eval"].include?(current_token[:value])
          advance
        end
        stop_token = advance
        while current_token && current_token[:value] != stop_token
          advance
        end
      elsif [:bracket_open, :bracket_close, :operator, :question_mark].include?(current_token[:type])
        advance
      elsif current_token[:type] == :mode_command
        advance
      elsif current_token[:type] == :exec_command
        advance
      else
        @warnings << {
          message: "Unexpected token type: #{current_token[:type]}",
          position: @position,
          line: current_token[:line],
          column: current_token[:column]
        }
        advance
        nil
      end
    end

    def parse_command_line_call
      token = advance # Skip the ':'
      line = token[:line]
      column = token[:column]

      # Extract the command or range
      command = token[:value].delete_prefix(':')
      command = advance[:value] if command.empty? && current_token && current_token[:line] == line

      # Check if the command is a range (e.g., `:2`, `:$`)
      if command.match?(/^\d+$/) || command == '$'
        return {
          type: :range_command,
          range: command,
          line: line,
          column: column
        }
      end

      # Otherwise, it's a regular command (e.g., `:exe`)
      args = []
      argument_line = line
      escaped = false
      while current_token
        if current_token[:line] != argument_line
          break unless [:line_continuation, :backslash].include?(current_token[:type])
          argument_line = current_token[:line]
          advance
          escaped = false
          next
        end
        break if current_token[:value] == '|' && !escaped
        escaped = current_token[:type] == :backslash && !escaped
        args << advance[:value]
      end

      {
        type: :command_line_call,
        command: command,
        arguments: args,
        line: line,
        column: column
      }
    end

    def parse_buffer_var
      token = current_token
      line = token[:line]
      column = token[:column]
      name = token[:value]
      advance

      # Handle property access (e.g., b:foo.bar)
      target = {
        type: :buffer_variable,
        name: name,
        line: line,
        column: column
      }

      # Property access (dot notation)
      # shared with global (TODO)
      # would almost just take an overly simple check to the = operator and call everything after b: name
      if current_token && current_token[:type] == :operator && current_token[:value] == '.'
        dot_token = advance
        if current_token && (current_token[:type] == :identifier || current_token[:type] == :keyword)
          property_token = advance
          target = {
            type: :property_access,
            object: target,
            property: property_token[:value],
            line: dot_token[:line],
            column: dot_token[:column]
          }
        else
          add_error("Expected property name after '.' in variable")
        end
      end

      # Indexed access (e.g., b:foo[bar])
      while current_token && current_token[:type] == :bracket_open
        bracket_token = advance
        index_expr = parse_expression
        expect(:bracket_close)
        target = {
          type: :indexed_access,
          object: target,
          index: index_expr,
          line: bracket_token[:line],
          column: bracket_token[:column]
        }
      end

      # Assignment operator (= or compound)
      operator = nil
      if current_token && (
          (current_token[:type] == :operator && current_token[:value] == '=') ||
          current_token[:type] == :compound_operator)
        operator = current_token[:value]
        advance
      else
        add_error("Expected assignment operator after global variable")
      end

      # Value expression
      value = parse_expression

      {
        type: :buffer_variable_assignment,
        target: target,
        operator: operator,
        value: value,
        line: line,
        column: column
      }
    end

    def parse_global_variable
      token = current_token
      line = token[:line]
      column = token[:column]
      name = token[:value]
      advance # Skip the global variable token

      # handle vars that include #
      while current_token && (current_token[:type] == :comment || current_token[:type] == :identifier)
        name += current_token[:value]
        advance
      end

      # Handle property access (e.g., g:foo.bar)
      target = {
        type: :global_variable,
        name: name,
        line: line,
        column: column
      }

      loop do
        if current_token && current_token[:type] == :bracket_open
          bracket = advance
          index = parse_expression
          expect(:bracket_close)
          target = { type: :indexed_access, object: target, index: index, line: bracket[:line], column: bracket[:column] }
        elsif current_token && current_token[:value] == '.'
          dot = advance
          unless current_token && [:identifier, :keyword].include?(current_token[:type])
            add_error("Expected property name after '.' in global variable")
            break
          end
          target = { type: :property_access, object: target, property: advance[:value], line: dot[:line], column: dot[:column] }
        else
          break
        end
      end

      if current_token && (current_token[:value] == '->' ||
          (current_token[:type] == :paren_open && current_token[:line] == @tokens[@position - 1][:line]))
        expression = parse_postfix_expression(target)
        return { type: :expression_statement, expression: expression, line: line, column: column }
      end

      # Assignment operator (= or compound)
      operator = nil
      if current_token && (
          (current_token[:type] == :operator && current_token[:value] == '=') ||
          current_token[:type] == :compound_operator)
        operator = current_token[:value]
        advance
      else
        add_error("Expected assignment operator after global variable: #{current_token[:type]}")
      end

      # Value expression
      value = parse_expression

      {
        type: :global_variable_assignment,
        target: target,
        operator: operator,
        value: value,
        line: line,
        column: column
      }
    end

    def parse_range_command
      token = advance # Skip '%'
      line = token[:line]
      column = token[:column]

      # Parse the command that follows the range
      command = parse_statement

      {
        type: :range_command,
        range: '%',
        command: command,
        line: line,
        column: column
      }
    end

    def parse_runtime_statement
      token = advance # Skip 'runtime' or 'runtime!'
      line = token[:line]
      column = token[:column]

      is_bang = token[:type] == :runtime_command ||
               (token[:value] == 'runtime' && current_token && current_token[:type] == :operator && current_token[:value] == '!')

      # Skip the '!' if it's separate token
      if token[:type] != :runtime_command && is_bang
        advance # Skip '!'
      end

      # Collect the pattern argument
      pattern_parts = []
      while @position < @tokens.length &&
            !(current_token[:type] == :keyword || current_token[:value] == "\n")
        pattern_parts << current_token[:value]
        advance
      end

      pattern = pattern_parts.join('').strip

      {
        type: :runtime_statement,
        bang: is_bang,
        pattern: pattern,
        line: line,
        column: column
      }
    end

    def parse_filter_command
      token = advance # Skip 'execute'
      line = token[:line]
      column = token[:column]
      # lets count the parens that are created as we parse through the filter command
      expect(:paren_open)
      open_parens = 1
      while open_parens > 0
        advance
        if current_token[:type] == :paren_open
          open_parens += 1
        elsif current_token[:type] == :paren_close
          open_parens -= 1
        end
      end
      advance

      # Parse arguments - typically string expressions with concatenation
      # Just accept any tokens until we hit a statement terminator or another command
      #expressions = []
      #expr = parse_expression
      #expr = parse_string
      #expressions << expr if expr

      # Return the execute statement
      {
        type: :filter_command,
        #expressions: expressions,
        line: line,
        column: column
      }
    end



    def parse_augroup_statement
      token = advance # Skip 'augroup'
      line = token[:line]
      column = token[:column]

      # Get the augroup name
      name = nil
      if current_token && current_token[:type] == :identifier
        name = current_token[:value]
        advance
      else
        add_error("Expected augroup name")
      end

      # Check for augroup END
      if name && name.upcase == "END"
        return {
          type: :augroup_end,
          line: line,
          column: column
        }
      end

      # Parse statements within the augroup until we find 'augroup END'
      body = []
      while @position < @tokens.length
        # Check for 'augroup END'
        if (current_token[:type] == :keyword && current_token[:value] == 'augroup') ||
           (current_token[:type] == :identifier && current_token[:value] == 'augroup')
          # Look ahead for END
          if peek_token &&
             ((peek_token[:type] == :identifier && peek_token[:value].upcase == 'END') ||
              (peek_token[:type] == :keyword && peek_token[:value].upcase == 'END'))
            advance # Skip 'augroup'
            advance # Skip 'END'
            break
          end
        end

        stmt = parse_statement
        body << stmt if stmt
      end

      {
        type: :augroup_statement,
        name: name,
        body: body,
        line: line,
        column: column
      }
    end

    def parse_execute_statement
      token = advance # Skip 'execute'
      line = token[:line]
      column = token[:column]

      # Parse arguments - typically string expressions with concatenation
      # Just accept any tokens until we hit a statement terminator or another command
      expressions = []
      expr = parse_expression
      #expr = parse_string
      expressions << expr if expr

      # Return the execute statement
      {
        type: :execute_statement,
        expressions: expressions,
        line: line,
        column: column
      }
    end

    def parse_let_statement
      token = advance # Skip 'let'
      line = token[:line]
      column = token[:column]

      # Parse the target variable
      target = nil
      if current_token
        case current_token[:type]
        when :identifier, :global_variable, :script_local, :buffer_local, :window_local, :tab_local, :arg_variable, :option_variable, :special_variable, :local_variable
          target = {
            type: current_token[:type],
            name: current_token[:value],
            line: current_token[:line],
            column: current_token[:column]
          }
          advance

          # Check for property access with dot notation (e.g., person.job)
          if current_token && current_token[:type] == :operator && current_token[:value] == '.'
            dot_token = advance # Skip '.'

            # Next token should be an identifier (property name)
            if current_token && (current_token[:type] == :identifier || current_token[:type] == :keyword)
              property_token = advance # Get the property name

              # Update the target to be a property access
              target = {
                type: :property_access,
                object: target,
                property: property_token[:value],
                line: dot_token[:line],
                column: dot_token[:column]
              }
            else
              add_error("Expected property name after '.'")
            end
          end

          # Check for chained indexed access (dictionary key lookup)
          while current_token && current_token[:type] == :bracket_open
            bracket_token = advance # Skip '['
            index_expr = parse_expression
            expect(:bracket_close) # Skip ']'

            # Update target to be an indexed access
            target = {
              type: :indexed_access,
              object: target,
              index: index_expr,
              line: bracket_token[:line],
              column: bracket_token[:column]
            }
          end
        when :register_access
          target = {
            type: :register_access,
            register: current_token[:value],
            line: current_token[:line],
            column: current_token[:column]
          }
          advance
        when :bracket_open
          # Handle array destructuring like: let [key, value] = split(header, ': ')
          bracket_token = advance # Skip '['

          # Parse the variable names inside the brackets
          destructuring_targets = []

          # Parse comma-separated list of variables
          while current_token && current_token[:type] != :bracket_close
            # Skip commas between variables
            if current_token[:type] == :comma
              advance
              next
            end

            # Parse the variable name
            if current_token && (
              current_token[:type] == :identifier ||
              current_token[:type] == :global_variable ||
              current_token[:type] == :script_local ||
              current_token[:type] == :arg_variable ||
              current_token[:type] == :option_variable ||
              current_token[:type] == :special_variable ||
              current_token[:type] == :local_variable
            )
              destructuring_targets << {
                type: current_token[:type],
                name: current_token[:value],
                line: current_token[:line],
                column: current_token[:column]
              }
              advance
            else
              add_error("Expected variable name in destructuring assignment")
              # Try to recover by advancing to next comma or closing bracket
              while current_token && current_token[:type] != :comma && current_token[:type] != :bracket_close
                advance
              end
            end
          end

          expect(:bracket_close) # Skip ']'

          target = {
            type: :destructuring_assignment,
            targets: destructuring_targets,
            line: bracket_token[:line],
            column: bracket_token[:column]
          }
        else
          add_error("Expected variable name after let")
        end
      end

      # Skip the '=' or other assignment operator
      operator = nil
      if current_token && (
          (current_token[:type] == :operator && current_token[:value] == '=') ||
          current_token[:type] == :compound_operator)
        operator = current_token[:value]
        advance
      else
        add_error("Expected assignment operator after variable in let statement")
      end

      value = parse_expression

      {
        type: :let_statement,
        target: target,
        operator: operator,
        value: value,
        line: line,
        column: column
      }
    end

    def parse_unlet_statement
      token = advance # Skip 'unlet'
      line = token[:line]
      column = token[:column]

      advance if current_token && current_token[:value] == '!'
      # Parse the variable to unlet
      target = nil
      if current_token
        case current_token[:type]
        when :identifier, :global_variable, :script_local, :buffer_local, :window_local, :tab_local, :arg_variable, :option_variable, :special_variable, :local_variable
          target = {
            type: current_token[:type],
            name: current_token[:value],
            line: current_token[:line],
            column: current_token[:column]
          }
          advance

          # Check for chained indexed access (like variable[key])
          while current_token && current_token[:type] == :bracket_open
            bracket_token = advance # Skip '['
            index_expr = parse_expression
            expect(:bracket_close) # Skip ']'

            # Update target to be an indexed access
            target = {
              type: :indexed_access,
              object: target,
              index: index_expr,
              line: bracket_token[:line],
              column: bracket_token[:column]
            }
          end
        else
          @errors << {
            message: "Expected variable name after 'unlet'",
            position: @position,
            line: current_token ? current_token[:line] : 0,
            column: current_token ? current_token[:column] : 0
          }
        end
      end

      {
        type: :unlet_statement,
        target: target,
        line: line,
        column: column
      }
    end

    def parse_autocmd_statement
      token = advance # Skip 'autocmd'
      line = token[:line]
      column = token[:column]

      # Parse event name (like BufNewFile or VimEnter)
      event = nil
      if current_token && current_token[:type] == :identifier
        event = advance[:value]
      elsif current_token[:type] == :operator && current_token[:value] == "!"
        advance
      else
        @errors << {
          message: "Expected event name after 'autocmd' | #{current_token[:type]}",
          position: @position,
          line: current_token ? current_token[:line] : 0,
          column: current_token ? current_token[:column] : 0
        }
      end

      # Parse pattern (like *.match or *)
      pattern = nil
      if current_token
        pattern = current_token[:value]
        advance
      end

      # Parse everything after as the command - collect as raw tokens
      command_parts = []
      while @position < @tokens.length
        if !current_token || current_token[:type] == :comment ||
           (current_token[:value] == "\n" && !current_token[:value].start_with?("\\"))
          break
        end

        command_parts << current_token
        advance
      end

      return {
        type: :autocmd_statement,
        event: event,
        pattern: pattern,
        command_parts: command_parts,
        line: line,
        column: column
      }
    end

    def parse_echo_statement
      token = advance #Skip 'echo'
      line = token[:line]
      column = token[:column]

      expression = parse_expression

      {
        type: :echo_statement,
        expression: expression,
        line: line,
        column: column
      }
    end

    def parse_comment
      original_token = current_token
      line = original_token[:line]
      column = original_token[:column]
      comment = original_token[:value]

      # puts "INSIDE PARSE COMMENT"
      # puts "Current token: #{current_token.inspect}"
      # puts "Peek token: #{peek_token.inspect}"

      # Check if the comment contains a newline
      if comment.include?("\n")
        # Split the comment at the newline
        parts = comment.split("\n", 2)
        comment = parts[0] # Only use the part before newline

        # Create a new token for the content after the newline
        remainder = parts[1].strip

        if !remainder.empty?
          # Position correctly - we'll advance past the current token
          # But should process the remainder separately later

          # For debugging only, you can print what's being processed
          # puts "Found comment with newline. Using: '#{comment}', Remainder: '#{remainder}'"

          # Don't call advance() - we'll modify the current token instead
          @tokens[@position] = {
            type: :string,  # Keep original type
            value: comment, # Use only the part before newline
            line: line,
            column: column
          }

          # Insert the remainder as a new token after the current one
          @tokens.insert(@position + 1, {
            type: :comment,  # Same type for consistency
            value: remainder, # Preserve as a string token
            line: line + 1, # Increment line number for the part after newline
            column: 0 # Approximate column based on indentation
          })
        end
      end

      # Now advance past the (potentially modified) current token
      advance
      { type: :comment, value: comment, line: line, column: column }
    end

    def parse_if_statement
      token = advance # Skip 'if'
      line = token[:line]
      column = token[:column]

      condition = parse_expression

      then_branch = []
      else_branch = []

      # Check if this might be a one-line if (look ahead for pipe character)
      one_line_if = false

      if current_token && current_token[:type] == :operator && current_token[:value] == '|'
        one_line_if = true
        advance # Skip the pipe

        # Parse the then statement
        stmt = parse_statement
        then_branch << stmt if stmt

        # Check for the closing pipe and endif
        if current_token && current_token[:type] == :operator && current_token[:value] == '|'
          advance # Skip the pipe

          # Expect endif
          unless expect_keyword('endif')
            add_error("Expected 'endif' after '|' in one-line if statement")
          end
        end
      else
        # Parse multi-line if statement
        # Parse statements until 'else', 'elseif', or 'endif'
        then_branch = parse_body_until('else', 'elseif', 'endif')

        # Check for else/elseif
        if current_token && current_token[:type] == :keyword
          if current_token[:value] == 'else'
            advance # Skip 'else'

            # Parse statements until 'endif'
            else_branch = parse_body_until('endif')
          elsif current_token[:value] == 'elseif'
            elseif_stmt = parse_if_statement
            else_branch << elseif_stmt if elseif_stmt

            return {
              type: :if_statement,
              condition: condition,
              then_branch: then_branch,
              else_branch: else_branch,
              line: line,
              column: column
            }
          end
        end

        # Expect endif
        expect_end_keyword('endif')
      end

      {
        type: :if_statement,
        condition: condition,
        then_branch: then_branch,
        else_branch: else_branch,
        one_line: one_line_if,
        line: line,
        column: column
      }
    end

    def parse_while_statement
      token = advance # Skip 'while'
      line = token[:line]
      column = token[:column]
      condition = parse_expression

      # Parse statements until 'endwhile'
      body = parse_body_until('endwhile')

      # Expect endwhile
      expect_end_keyword('endwhile')

      {
        type: :while_statement,
        condition: condition,
        body: body,
        line: line,
        column: column
      }
    end

    def parse_for_statement
      token = advance # Skip 'for'
      line = token[:line]
      column = token[:column]

      # Determine the type of for loop and parse variables accordingly
      loop_var = nil
      loop_vars = nil

      if current_token && current_token[:type] == :bracket_open
        # Handle destructuring with brackets: for [key, val] in dict
        advance # Skip '['
        loop_vars = parse_loop_variables
        expect(:bracket_close)
        expect_in_keyword
      elsif current_token && current_token[:type] == :paren_open
        # Handle multiple variables with parentheses: for (var1, var2) in list
        advance # Skip '('
        loop_vars = parse_loop_variables
        expect(:paren_close)
        expect_in_keyword
      else
        # Handle single variable: for var in list
        if current_token && (current_token[:type] == :identifier ||
                            current_token[:type] == :local_variable ||
                            current_token[:type] == :global_variable ||
                            current_token[:type] == :script_local ||
                            current_token[:type] == :builtin_funcs)
          loop_var = advance
          if current_token&.dig(:type) == :colon
            advance
            loop_var = loop_var.merge(var_type: parse_type)
          end
        else
          add_error("Expected identifier as for loop variable")
        end
        expect_in_keyword
      end

      # Parse the iterable expression
      iterable = parse_expression

      # Parse the body until 'endfor'
      body = parse_body_until('endfor')

      # Expect endfor
      expect_end_keyword('endfor')

      # Build result hash based on whether we have single or multiple vars
      result = {
        type: :for_statement,
        iterable: iterable,
        body: body,
        line: line,
        column: column
      }

      if loop_vars
        result[:loop_vars] = loop_vars
      else
        result[:loop_var] = loop_var
      end

      result
    end

    def parse_def_function
      token = advance # Skip 'def'
      line = token[:line]
      column = token[:column]

      if current_token && current_token[:value] == "!"
        advance
      end

      if current_token && [:identifier, :global_variable, :type].include?(current_token[:type])
        name = advance
      end
      #name = expect(:identifier)

      # Parse parameter list
      expect(:paren_open)
      params = parse_parameter_list

      # Parse optional return type
      return_type = nil
      if current_token && current_token[:type] == :colon && current_token[:line] == line
        advance # Skip ':'
        return_type = parse_type
      end
      # Parse the body within its own bounds. Recovery inside a statement
      # must not consume enddef or a following top-level declaration.
      start = @position
      depth = 1
      while current_token
        break if current_token[:type] == :keyword && current_token[:value] == 'enddef' && depth == 1
        if current_token[:type] == :keyword
          previous = @tokens[@position - 1]
          highlight_modifier = previous && previous[:line] == current_token[:line] && %w[hi highlight].include?(previous[:value])
          depth += 1 if current_token[:value] == 'def' && !highlight_modifier
          depth -= 1 if current_token[:value] == 'enddef'
        end
        advance
      end
      result = self.class.new(@tokens[start...@position], @source_text).parse
      body = result[:ast][:body]
      [result[:errors], result[:warnings]].each do |diagnostics|
        diagnostics.each { |issue| issue[:position] += start if issue[:position] }
      end
      @errors.concat(result[:errors])
      @warnings.concat(result[:warnings])
      if current_token
        advance
      else
        add_error("Expected enddef to close block", token)
      end

      {
        type: :def_function,
        name: name ? name[:value] : nil,
        params: params,
        return_type: return_type,
        body: body,
        line: line,
        column: column
      }
    end

    def parse_parameter_list
      params = []

      until current_token.nil? || current_token[:type] == :paren_close
        name = advance
        annotation = nil
        if current_token && current_token[:type] == :colon
          advance
          annotation = parse_type
        end
        params << { type: :parameter, name: name[:value], param_type: annotation,
                    line: name[:line], column: name[:column] }

        # Defaults may contain nested calls, lists, and dictionaries.
        depth = 0
        while current_token
          kind = current_token[:type]
          break if depth.zero? && [:comma, :paren_close].include?(kind)
          depth += 1 if [:paren_open, :bracket_open, :brace_open].include?(kind) || (kind == :builtin_funcs && current_token[:value].end_with?('('))
          depth -= 1 if [:paren_close, :bracket_close, :brace_close].include?(kind)
          advance
        end
        advance if current_token && current_token[:type] == :comma
      end
      expect(:paren_close)
      params
    end

    def parse_type_alias
      token = advance
      name = expect(:identifier)
      if current_token&.dig(:value) == '='
        advance
        value = parse_type
      else
        add_error("Expected = after type alias name", token)
      end
      { type: :type_alias, name: name&.dig(:value), value: value, line: token[:line], column: token[:column] }
    end

    def parse_type
      if current_token&.dig(:type) == :ellipsis
        advance
        return { type: :variadic_type, element_type: parse_type }
      end
      if current_token && [:identifier, :keyword, :type].include?(current_token[:type])
        type_name = advance

        if current_token&.dig(:value) == '.' && peek_token&.dig(:type) == :identifier
          advance
          return "#{type_name[:value]}.#{advance[:value]}"
        end

        # Handle generic types like list<string>
        if current_token && current_token[:type] == :operator && current_token[:value] == '<'
          advance # Skip '<'
          inner_type = parse_type
          types = [inner_type]
          while type_name[:value] == 'tuple' && current_token&.dig(:type) == :comma
            advance
            types << parse_type
          end
          if current_token&.dig(:value) == '>'
            advance
          else
            add_error("Expected > after generic type")
          end

          return {
            type: :generic_type,
            base_type: type_name[:value],
            inner_type: type_name[:value] == 'tuple' ? types : inner_type,
            line: type_name[:line],
            column: type_name[:column]
          }
        end

        if type_name[:value] == 'func' && current_token&.dig(:type) == :paren_open
          advance
          parameters = []
          until !current_token || current_token[:type] == :paren_close
            parameters << parse_type
            break unless current_token&.dig(:type) == :comma
            advance
          end
          expect(:paren_close)
          if current_token&.dig(:type) == :colon
            advance
            return_type = parse_type
          end
          return { type: :function_type, parameters: parameters, return_type: return_type }
        end

        return type_name[:value]
      else
        add_error("Expected type identifier")
        advance
        return "unknown"
      end
    end

    def parse_variable_declaration
      var_type_token = advance # Skip 'var', 'const', or 'final'
      var_type = var_type_token[:value]
      line = var_type_token[:line]
      column = var_type_token[:column]

      # TODO: also handle the variable declration with [a,b]
      if current_token[:type] == :bracket_open
        advance
        name = "[#{current_token[:value]}"
        while current_token && current_token[:type] != :bracket_close
          advance
          name += current_token[:value]
        end
      elsif !current_token || current_token[:type] != :identifier
        add_error("Expected variable name: #{current_token[:type]}")
        return nil
      else
        name_token = advance
        name = name_token[:value]
      end

      # Parse optional type annotation
      var_type_annotation = nil
      if current_token && current_token[:type] == :colon
        advance # Skip ':'
        var_type_annotation = parse_type
      end

      # Parse initializer if present
      initializer = nil
      if current_token && (current_token[:type] == :operator && current_token[:value] == '=')
        advance # Skip '='
        start = @position
        depth = 0
        while current_token
          token = advance
          kind = token[:type]
          depth += 1 if [:paren_open, :bracket_open, :brace_open].include?(kind) || (kind == :builtin_funcs && token[:value].end_with?('('))
          depth -= 1 if [:paren_close, :bracket_close, :brace_close].include?(kind)
          break unless current_token
          next if current_token[:line] == token[:line] || depth > 0
          break unless Lexer::CONTINUATION_OPERATORS.include?(current_token[:value]) ||
                       Lexer::CONTINUATION_OPERATORS.include?(token[:value])
        end
        # Parse supported initializer forms within the declaration boundary.
        # A following statement must never become part of its expression.
        expression_tokens = @tokens[start...@position]
        if expression_tokens.first && [:number, :string, :bracket_open, :paren_open].include?(expression_tokens.first[:type])
          result = self.class.new(expression_tokens).parse_initializer
          initializer = result[:expression]
          @errors.concat(result[:errors])
        end
      end

      {
        type: :variable_declaration,
        var_type: var_type,
        name: name,
        var_type_annotation: var_type_annotation,
        initializer: initializer,
        line: line,
        column: column
      }
    end

    def parse_return_statement
      token = advance # Skip 'return'
      line = token[:line]
      column = token[:column]

      value = nil
      # Check if we've reached the end of the file, end of line, or a semicolon
      if @position < @tokens.length &&
         current_token &&
         current_token[:line] == line && current_token[:value] != '|' &&
         current_token[:type] != :semicolon &&
         !(current_token[:type] == :keyword &&
           ['endif', 'endwhile', 'endfor', 'endfunction', 'endfunc'].include?(current_token[:value]))
        value = parse_expression
      end

      {
        type: :return_statement,
        value: value,
        line: line,
        column: column
      }
    end

    def parse_expression_statement
      # Check if this is an assignment using a compound operator
      if current_token && current_token[:type] == :identifier
        variable_name = current_token[:value]
        variable_token = current_token
        advance  # Move past the identifier

        if current_token && current_token[:type] == :compound_operator
          operator = current_token[:value]
          operator_token = current_token
          advance  # Move past the operator

          right = parse_expression

          return {
            type: :compound_assignment,
            operator: operator,
            target: {
              type: :identifier,
              name: variable_name,
              line: variable_token[:line],
              column: variable_token[:column]
            },
            value: right,
            line: operator_token[:line],
            column: operator_token[:column]
          }
        end

        # If it wasn't a compound assignment, backtrack
        @position -= 1
      end

      # Regular expression statement handling
      expr = parse_expression
      {
        type: :expression_statement,
        expression: expr,
        line: expr ? expr[:line] : 0,
        column: expr ? expr[:column] : 0
      }
    end

    def parse_expression
      # Special case for empty return statements or standalone keywords that shouldn't be expressions
      if current_token && current_token[:type] == :keyword &&
         ['return', 'endif', 'endwhile', 'endfor', 'endfunction', 'endfunc'].include?(current_token[:value])
        return nil
      end

      if current_token && current_token[:type] == :string
        string_value = current_token[:value]
        while current_token && peek_token && [:line_continuation, :identifier].include?(peek_token[:type])
          # Handle strings with line continuation
          if ["'", '"'].include? current_token[:value][-1]
            token_line = current_token[:line]
            token_column = current_token[:column]
            advance # Consume the string token
            return {
              type: :literal,
              value: string_value,
              token_type: :string,
              line: token_line,
              column: token_column
            }
          else
            advance
            string_value += current_token[:value]
          end
        end
      end

      # Parse the condition expression
      expr = parse_binary_expression

      # Check if this is a ternary expression
      if current_token && (current_token[:type] == :question_mark && peek_token&.dig(:type) != :question_mark || (current_token[:type] == :operator && current_token[:value] == '?'))
        question_token = advance # Skip '?'
        while current_token && current_token[:value] != ':'
          advance
        end
        advance # skip :

        parse_expression
      end

      return expr
    end

    def parse_binary_expression(precedence = 0)
      left = parse_unary_expression

      # Handle multi-line expressions where operators may appear at line beginnings
      loop do
        if current_token&.dig(:type) == :comment
          following = @position
          following += 1 while @tokens[following]&.dig(:type) == :comment
          @position = following if @tokens[following]&.dig(:type) == :operator
        end
        break unless current_token && (current_token[:type] == :operator ||
          (current_token[:type] == :whitespace && peek_token&.dig(:type) == :operator))

        break if current_token[:value] == '|'

        # Skip any whitespace before the operator if it's at the beginning of a line
        if current_token[:type] == :whitespace
          advance
        end

        if current_token && current_token[:type] == :operator && current_token[:value] == '.' &&
          operator_precedence(current_token[:value]) >= precedence
         op_token = advance # Skip the operator

         # Check if we're dealing with a command placeholder on either side
         if (left && left[:type] == :command_arg_placeholder) ||
            (peek_token && peek_token[:type] == :command_arg_placeholder)
           # Handle command-specific concatenation
           right = parse_binary_expression(operator_precedence('.') + 1)

           left = {
             type: :command_concat_expression,  # Special type for command concatenation
             operator: '.',
             left: left,
             right: right,
             line: op_token[:line],
             column: op_token[:column]
           }
         else
           # Normal expression concatenation
           right = parse_binary_expression(operator_precedence('.') + 1)

           left = {
             type: :binary_expression,
             operator: '.',
             left: left,
             right: right,
             line: op_token[:line],
             column: op_token[:column]
           }
         end
        elsif current_token && current_token[:type] == :operator &&
          ['<', '>', '=', '!'].include?(current_token[:value]) &&
          peek_token && peek_token[:type] == :operator && peek_token[:value] == '='

          # Combine the two operators into one token
          op_token = current_token
          op = current_token[:value] + peek_token[:value]
          advance # Skip the first operator
          advance # Skip the second operator

          # Now process the combined operator
          op_precedence = operator_precedence(op)

          if op_precedence >= precedence
            right = parse_binary_expression(op_precedence + 1)

            left = {
              type: :binary_expression,
              operator: op,
              left: left,
              right: right,
              line: op_token[:line],
              column: op_token[:column]
            }
          end
        # Now we should be at the operator
        elsif current_token && current_token[:type] == :operator &&
          operator_precedence(current_token[:value]) >= precedence
          op_token = advance
          op = op_token[:value]
          op_precedence = operator_precedence(op)

          right = parse_binary_expression(op_precedence + 1)

          left = {
            type: :binary_expression,
            operator: op,
            left: left,
            right: right,
            line: op_token[:line],
            column: op_token[:column]
          }
        else
          break
        end
      end

      return left
    end

    def operator_precedence(op)
      case op
      when '..'  # String concatenation
        1
      when '||'  # Logical OR
        2
      when '&&'  # Logical AND
        3
      when /\A(?:==|!=|>=?|<=?|=~|!~)[#?]?\z/  # Comparison
        4
      when '+', '-'  # Addition, subtraction
        5
      when '*', '/', '%'  # Multiplication, division, modulo
        6
      when '.'
        7
      when '!'
        8
      else
        0
      end
    end

    def parse_primary_expression
      return nil unless current_token

      token = current_token
      line = token[:line]
      column = token[:column]

      # First parse the basic expression
      expr = nil

      case token[:type]
      # Add handling for command arg placeholders
      when :command_arg_placeholder
        advance
        expr = {
          type: :command_arg_placeholder,
          value: token[:value],
          line: line,
          column: column
        }
      # Add special handling for keywords that might appear in expressions
      when :keyword
        # Special handling for map-related keywords when they appear in expressions
        if ['map', 'nmap', 'imap', 'vmap', 'xmap', 'noremap', 'nnoremap', 'inoremap', 'vnoremap', 'xnoremap', 'cnoremap', 'cmap'].include?(token[:value])
          if peek_token[:type] == :paren_open
            parse_builtin_function_call
          else
            # Treat map commands as identifiers when inside expressions
            advance
            return {
              type: :identifier,
              name: token[:value],
              line: line,
              column: column
            }
          end
        elsif token[:value] == 'type' && current_token && (current_token[:type] == :paren_open || peek_token && peek_token[:type] == :paren_open)
          # This is the type() function call
          return parse_builtin_function_call
        elsif token[:value] == 'function'
          advance
          if current_token && current_token[:type] == :paren_open
            expr = parse_function_reference(token)
          else
            expr = { type: :identifier, name: token[:value], line: line, column: column }
          end
        elsif token[:value] == 'call' && peek_token&.dig(:type) == :paren_open
          advance
          expr = parse_function_call('call', line, column)
        elsif %w[source command call].include?(token[:value])
          advance
          expr = { type: :identifier, name: token[:value], line: line, column: column }
        elsif token[:value] == 'return'
          advance
        elsif token[:value] == 'elseif'
          advance
        else
          @errors << {
            message: "Unexpected keyword in expression: #{token[:value]}",
            position: @position,
            line: line,
            column: column
          }
          advance
          return nil
        end
      when :number
        advance
        expr = {
          type: :literal,
          value: token[:value],
          token_type: :number,
          line: line,
          column: column
        }
      when :string
        advance
        expr = { type: :literal, value: token[:value], raw_value: token[:value],
                 token_type: :string, line: line, column: column }
      when :option_variable
        # Handle Vim option variables (like &compatible)
        advance
        expr = {
          type: :option_variable,
          name: token[:value],
          line: line,
          column: column
        }
      when :scoped_option_variable
        advance
        expr = {
          type: :scoped_option_variable,
          name: token[:value],
          line: line,
          column: column
        }
      when :special_variable
        # Handle Vim special variables (like v:version)
        advance
        expr = {
          type: :special_variable,
          name: token[:value],
          line: line,
          column: column
        }
      when :script_local
        # Handle script-local variables/functions (like s:var)
        advance

        # Check if this is a function call
        if current_token && current_token[:type] == :paren_open
          return parse_function_call(token[:value], line, column)
        end

        expr = {
          type: :script_local,
          name: token[:value],
          line: line,
          column: column
        }
      when :buffer_local, :window_local, :tab_local
        advance

        # Check if this is a function call
        if current_token && current_token[:type] == :paren_open
          return parse_function_call(token[:value], line, column)
        end

        expr = {
          type: token[:type],
          name: token[:value],
          line: line,
          column: column
        }
      when :global_variable, :environment_variable
        # Handle global variables (like g:var)
        advance
        expr = {
          type: token[:type],
          name: token[:value],
          line: line,
          column: column
        }
      when :arg_variable
        # Handle function argument variables (like a:var)
        advance
        expr = {
          type: :arg_variable,
          name: token[:value],
          line: line,
          column: column
        }
      when :local_variable
        # Handle local variables (like l:var)
        advance
        expr = {
          type: :local_variable,
          name: token[:value],
          line: line,
          column: column
        }
      when :identifier
        # Special handling for Vim built-in functions
        if ['has', 'exists', 'empty', 'get', 'type', 'map', 'copy'].include?(token[:value])
          expr = parse_builtin_function_call
        else
          advance

          # Check if this is a function call
          if current_token && current_token[:type] == :paren_open
            expr = parse_function_call(token[:value], line, column)
          else
            # Special handling for execute command
            if token[:value] == 'execute'
              # Parse the string expressions for execute
              # For now we'll just treat it as a normal identifier
              expr = {
                type: :identifier,
                name: token[:value],
                line: line,
                column: column
              }
            else
              expr = {
                type: :identifier,
                name: token[:value],
                line: line,
                column: column
              }
            end
          end
        end
      when :vimfuncs
        advance
        if current_token[:type] == :paren_open
          expr = parse_function_call(token[:value], line, column)
        else
          expr = {
            type: :vimfuncs,
            name: token[:value],
            line: line,
            column: column
          }
        end
      when :namespace_prefix
        advance
        expr = {
          type: :namespace_prefix,
          name: token[:value],
          line: line,
          column: column
        }
      when :paren_open
        if is_lambda_expression
          return parse_lambda_expression(line, column)
        else
          advance
          expr = parse_expression
          if current_token&.dig(:type) == :comma
            elements = [expr]
            while current_token&.dig(:type) == :comma
              advance
              break if current_token&.dig(:type) == :paren_close
              elements << parse_expression
            end
            expr = { type: :tuple_literal, elements: elements, line: line, column: column }
          end
          expect(:paren_close)
        end
      when :bracket_open
        expr = parse_list_literal(line, column)
      when :brace_open
        expr = parse_vim_lambda_or_dict(line, column)
      when :backslash
        # Handle line continuation with backslash
        advance
        expr = parse_expression
      when :register_access
        advance
        expr = {
          type: :register_access,
          register: token[:value][1..-1], # Remove the @ symbol
          line: line,
          column: column
        }
      when :line_continuation
        advance
        expr = parse_expression
      when :interpolated_string
        token = advance
        value = token[:value]
        expr = {
          type: :interpolated_string,
          value: token[:value],
        }
      when :builtin_funcs
        expr = parse_builtin_function_call
      when :type
        advance
        expr = { type: :identifier, name: token[:value], line: line, column: column }
      when :colon
        advance
      when :operator
        advance
      when :silent_bang
        advance
      when :question_mark
        advance
      when :comment, :compound_operator, :bracket_close
        advance
      else
        @errors << {
          message: "Unexpected token in expression: #{token[:type]} | #{token[:value]}",
          position: @position,
          line: line,
          column: column
        }
        advance
        return nil
      end

      parse_postfix_expression(expr)
    end

    def parse_postfix_expression(expr)
      return expr unless expr

      # Now handle any chained property access or method calls
      while current_token
        # Check for property access with dot
        if current_token[:type] == :operator && current_token[:value] == '.'
          # Look ahead to determine if this is property access or concatenation
          next_token = peek_token
          is_property_access = next_token && (next_token[:type] == :identifier || next_token[:type] == :keyword)

          # Check if this is a property access (only when right side is identifier/keyword)
          if is_property_access && (expr[:type] == :identifier || expr[:type] == :global_variable ||
            expr[:type] == :script_local || expr[:type] == :namespace_prefix ||
            expr[:type] == :arg_variable || expr[:type] == :buffer_local ||
            expr[:type] == :window_local || expr[:type] == :tab_local ||
            expr[:type] == :local_variable || expr[:type] == :property_access ||
            expr[:type] == :indexed_access || expr[:type] == :cast_expression ||
            expr[:type] == :call_expression || expr[:type] == :method_call)

            dot_token = advance # Skip '.'
            # Next token should be an identifier (property name)
            if !current_token || (current_token[:type] != :identifier &&
              current_token[:type] != :keyword)
                @errors << {
                  message: "Expected property name after '.'",
                  position: @position,
                  line: current_token ? current_token[:line] : 0,
                  column: current_token ? current_token[:column] : 0
                }
                break
            end
            property_token = advance

            expr = {
              type: :property_access,
              object: expr,
              property: property_token[:value],
              line: dot_token[:line],
              column: dot_token[:column]
            }
          else
            # This is concatenation or other binary operation, break to let binary expression parser handle it
            break
          end

        # Check for method call with arrow ->
        elsif current_token[:type] == :operator && current_token[:value] == '->'
          arrow_token = advance # Skip '->'
          advance if current_token && current_token[:type] == :line_continuation

          # Next token should be an identifier (method name)
          if current_token && current_token[:type] == :builtin_funcs
            method_name = parse_builtin_function_call[:name].delete_suffix('(')
          elsif current_token && ([:identifier, :type].include?(current_token[:type]) ||
                 (current_token[:type] == :keyword && peek_token&.dig(:type) == :paren_open))
            method_name = advance[:value]
            if current_token && current_token[:type] == :paren_open
              advance
              consume_call_arguments
            end
          else
            add_error("Expected method name after '->'")
            break
          end

          expr = {
            type: :method_call,
            object: expr,
            method: method_name,
            arguments: [],
            line: arrow_token[:line],
            column: arrow_token[:column]
          }
        # Check for indexing with brackets
        elsif current_token[:type] == :bracket_open
          bracket_token = advance # Skip '['
          index_expr = parse_expression unless current_token&.dig(:type) == :colon

          # Add support for list slicing with colon
          end_index = nil
          if current_token && current_token[:type] == :colon
            advance # Skip ':'
            # handle omitted end index case like [6:]
            if current_token && current_token[:type] == :bracket_close
              end_index = {
                type: :implicit_end_index,
                value: nil,
                line: current_token[:line],
                column: current_token[:column]
              }
            else
              end_index = parse_expression
            end
          # handles array assignment [a,b] = split(thing)
          elsif current_token && current_token[:type] == :comma
            while current_token && current_token[:type] == :comma
              advance
              parse_expression
            end
          end

          expect(:bracket_close) # Skip ']'

          if end_index
            # This is a slice operation
            expr = {
              type: :slice_access,
              object: expr,
              start_index: index_expr,
              end_index: end_index,
              line: bracket_token[:line],
              column: bracket_token[:column]
            }
          else
            # Regular indexed access
            expr = {
              type: :indexed_access,
              object: expr,
              index: index_expr,
              line: bracket_token[:line],
              column: bracket_token[:column]
            }
          end
        # Check for function call directly on an expression
        elsif current_token[:type] == :paren_open && current_token[:line] == @tokens[@position - 1][:line]
          paren_token = advance # Skip '('

          args = []

          # Parse arguments if any
          unless current_token && current_token[:type] == :paren_close
            loop do
              arg = parse_expression
              args << arg if arg

              if current_token && current_token[:type] == :comma
                advance # Skip comma
                break if current_token&.dig(:type) == :paren_close
              else
                break
              end
            end
          end

          expect(:paren_close) # Skip ')'

          expr = {
            type: :call_expression,
            callee: expr,
            arguments: args,
            line: paren_token[:line],
            column: paren_token[:column]
          }
        else
          # No more chaining
          break
        end
      end

      return expr
    end

    def parse_function_reference(token)
      advance # Opening parenthesis
      reference = { type: :function_reference, line: token[:line], column: token[:column] }
      case current_token && current_token[:type]
      when :brace_open
        reference[:function_body] = parse_vim_lambda(token[:line], token[:column])
      when :option_variable
        reference[:function_body] = advance[:value]
      when nil, :paren_close, :comma
        add_error("Expected function name in function()")
      else
        name = parse_expression
        reference[:function_name] = if name && name[:token_type] == :string
                                      name[:value]
                                    else
                                      name
                                    end
        reference[:arguments] = []
      end
      while current_token && current_token[:type] == :comma
        advance
        (reference[:arguments] ||= []) << parse_expression
      end
      expect(:paren_close)
      reference
    end

    def parse_builtin_function_call
      token = advance # Consume the `builtin_funcs` token
      line = token[:line]
      column = token[:column]
      name = token[:value]

      if name.end_with?('(')
        consume_call_arguments
      elsif current_token && current_token[:type] == :paren_open
        advance
        consume_call_arguments
      end

      {
        type: name == 'filter(' ? :filter_command : :builtin_function_call,
        name: name,
        #arguments: args,
        line: line,
        column: column
      }
    end

    def is_lambda_expression
      # Inspect the signature without changing the expression parser's position.
      index = @position + 1
      depth = 1
      while (token = @tokens[index])
        depth += 1 if token[:type] == :paren_open || (token[:type] == :builtin_funcs && token[:value].end_with?('('))
        depth -= 1 if token[:type] == :paren_close
        index += 1
        break if depth.zero?
      end
      return false unless depth.zero?
      return true if @tokens[index]&.dig(:value) == '=>'
      return false unless @tokens[index]&.dig(:type) == :colon

      # A typed lambda has a return type between the closing paren and arrow.
      index += 1
      return false unless [:identifier, :type].include?(@tokens[index]&.dig(:type))
      index += 1
      if @tokens[index]&.dig(:value) == '<'
        nesting = 0
        while (part = @tokens[index])
          nesting += 1 if part[:value] == '<'
          nesting -= 1 if part[:value] == '>'
          index += 1
          break if nesting.zero?
        end
      end
      @tokens[index]&.dig(:value) == '=>'
    end

    def parse_vim_lambda(line, column)
      advance # Skip opening brace

      # Parse parameters
      params = []

      # Check if this is a no-parameter lambda (starts with ->)
      if current_token && current_token[:type] == :operator && current_token[:value] == '->'
        # No parameters, skip to arrow parsing
      else
        # Parse parameter(s)
        if current_token && (current_token[:type] == :identifier ||
                            current_token[:type] == :local_variable ||
                            current_token[:type] == :global_variable)
          param_name = current_token[:value]
          param_line = current_token[:line]
          param_column = current_token[:column]
          advance

          params << {
            type: :parameter,
            name: param_name,
            line: param_line,
            column: param_column
          }

          # Handle multiple parameters (comma-separated)
          while current_token && current_token[:type] == :comma
            advance # Skip comma

            if current_token && (current_token[:type] == :identifier ||
                                current_token[:type] == :local_variable ||
                                current_token[:type] == :global_variable)
              param_name = current_token[:value]
              param_line = current_token[:line]
              param_column = current_token[:column]
              advance

              params << {
                type: :parameter,
                name: param_name,
                line: param_line,
                column: param_column
              }
            else
              @errors << {
                message: "Expected parameter name after comma in lambda function",
                position: @position,
                line: current_token ? current_token[:line] : 0,
                column: current_token ? current_token[:column] : 0
              }
              break
            end
          end
        else
          # For no-parameter lambdas, this is not an error
          if !(current_token && current_token[:type] == :operator && current_token[:value] == '->')
            @errors << {
              message: "Expected parameter name or '->' in lambda function",
              position: @position,
              line: current_token ? current_token[:line] : 0,
              column: current_token ? current_token[:column] : 0
            }
          end
        end
      end

      # Expect the arrow token
      if current_token && current_token[:type] == :operator && current_token[:value] == '->'
        advance # Skip ->
      else
        @errors << {
          message: "Expected '->' in lambda function",
          position: @position,
          line: current_token ? current_token[:line] : 0,
          column: current_token ? current_token[:column] : 0
        }
      end

      # Parse the lambda body expression (everything until the closing brace)
      body = parse_expression

      # Expect closing brace
      if current_token && current_token[:type] == :brace_close
        advance # Skip }
      else
        @errors << {
          message: "Expected closing brace for lambda function",
          position: @position,
          line: current_token ? current_token[:line] : 0,
          column: current_token ? current_token[:column] : 0
        }
      end

      return {
        type: :vim_lambda,
        params: params,
        body: body,
        line: line,
        column: column
      }
    end

    def parse_lambda_expression(line, column)
      expect(:paren_open)  # Skip '('

      params = []

      # Parse parameters
      unless current_token && current_token[:type] == :paren_close
        loop do
          if current_token && current_token[:type] == :identifier
            param_name = current_token[:value]
            param_token = current_token
            advance

            # Check for type annotation
            param_type = nil
            if current_token && current_token[:type] == :colon
              advance  # Skip ':'
              param_type = parse_type
            end

            param = {
              type: :parameter,
              name: param_name,
              param_type: param_type,
              line: param_token[:line],
              column: param_token[:column]
            }
            if current_token&.dig(:type) == :operator && current_token[:value] == '='
              advance
              param[:default] = parse_expression
            end
            params << param
          else
            @errors << {
              message: "Expected parameter name in lambda expression",
              position: @position,
              line: current_token ? current_token[:line] : 0,
              column: current_token ? current_token[:column] : 0
            }
            break
          end

          if current_token && current_token[:type] == :comma
            advance  # Skip comma
          else
            break
          end
        end
      end

      expect(:paren_close)  # Skip ')'

      # Check for return type annotation
      return_type = nil
      if current_token && current_token[:type] == :colon
        advance  # Skip ':'
        return_type = parse_type
      end

      # Expect the arrow '=>'
      arrow_found = false
      if current_token && current_token[:type] == :operator && current_token[:value] == '=>'
        arrow_found = true
        advance  # Skip '=>'
      else
        @errors << {
          message: "Expected '=>' in lambda expression",
          position: @position,
          line: current_token ? current_token[:line] : 0,
          column: current_token ? current_token[:column] : 0
        }
      end

      # Parse the lambda body - check if it's a block or an expression
      if arrow_found
        if current_token && current_token[:type] == :brace_open
          # Parse block body
          advance  # Skip '{'

          block_body = []
          brace_count = 1  # Track nested braces

          while @position < @tokens.length && brace_count > 0
            if current_token[:type] == :brace_open
              brace_count += 1
            elsif current_token[:type] == :brace_close
              brace_count -= 1

              # Skip the final closing brace, but don't process it as a statement
              if brace_count == 0
                advance
                break
              end
            end

            stmt = parse_statement
            block_body << stmt if stmt

            # Break if we've reached the end or found the matching closing brace
            if brace_count == 0 || @position >= @tokens.length
              break
            end
          end

          body = {
            type: :block_expression,
            statements: block_body,
            line: line,
            column: column
          }
        else
          # Simple expression body
          body = parse_expression
        end
      else
        body = nil
      end

      return {
        type: :lambda_expression,
        params: params,
        return_type: return_type,
        body: body,
        line: line,
        column: column
      }
    end

    def parse_dict_literal(line, column)
      advance  # Skip '{'
      entries = []

      # Handle whitespace after opening brace
      while current_token && current_token[:type] == :whitespace
        advance
      end

      # Empty dictionary
      if current_token && current_token[:type] == :brace_close
        advance  # Skip '}'
        return {
          type: :dict_literal,
          entries: entries,
          line: line,
          column: column
        }
      end

      # Parse dictionary entries
      while current_token && current_token[:type] != :brace_close
        # Skip any backslash line continuation markers and whitespace
        while current_token && [:backslash, :whitespace, :line_continuation, :comment].include?(current_token[:type])
          advance
        end

        # Break if we reached the end or found closing brace
        if !current_token || current_token[:type] == :brace_close
          break
        end

        # Parse key (string or identifier)
        key = nil
        inline_colon = current_token[:type] == :namespace_prefix
        if inline_colon
          key = advance[:value].delete_suffix(':')
        elsif [:string, :identifier, :keyword, :type].include?(current_token[:type])
          key = current_token[:value]
          advance  # Skip key
        else
          @errors << {
            message: "Expected string or identifier as dictionary key #{current_token}",
            position: @position,
            line: current_token ? current_token[:line] : 0,
            column: current_token ? current_token[:column] : 0
          }
          # Try to recover by advancing until we find a colon or closing brace
          while current_token && current_token[:type] != :colon && current_token[:type] != :brace_close
            advance
          end
          if !current_token || current_token[:type] == :brace_close
            break
          end
        end

        # Skip whitespace after key
        while current_token && current_token[:type] == :whitespace
          advance
        end

        # Expect colon
        if current_token && current_token[:type] == :colon
          advance  # Skip colon
        elsif !inline_colon
          @errors << {
            message: "Expected colon after dictionary key",
            position: @position,
            line: current_token ? current_token[:line] : 0,
            column: current_token ? current_token[:column] : 0
          }
        end

        # Skip whitespace after colon
        while current_token && current_token[:type] == :whitespace
          advance
        end

        # Parse value
        if current_token && current_token[:type] == :brace_open
          lambda_or_dict = parse_vim_lambda_or_dict(line, column)
          value = lambda_or_dict
        else
          value = parse_expression
        end

        entries << {
          key: key,
          value: value
        }

        # After parsing an entry, skip whitespace and look for comma or closing brace
        while current_token && current_token[:type] == :whitespace
          advance
        end

        # Check for comma (indicates more entries follow)
        if current_token && current_token[:type] == :comma
          advance # Skip comma
          # Skip any line continuations and whitespace after comma
          while current_token && (current_token[:type] == :whitespace ||
                                 current_token[:type] == :backslash ||
                                 current_token[:type] == :line_continuation || current_token[:type] == :comment)
            advance
          end
        else
          # No comma - skip any line continuations before checking for closing brace
          while current_token && (current_token[:type] == :backslash ||
                                 current_token[:type] == :line_continuation ||
                                 current_token[:type] == :whitespace)
            advance
          end

          # After skipping continuations, we should find the closing brace
          if current_token && current_token[:type] == :brace_close
            # This is fine - last entry without trailing comma
            break
          elsif current_token && current_token[:type] != :brace_close
            @errors << {
              message: "Expected comma or closing brace after dictionary entry",
              position: @position,
              line: current_token ? current_token[:line] : 0,
              column: current_token ? current_token[:column] : 0
            }
            break
          end
        end
      end

      # Make sure we have a closing brace
      if current_token && current_token[:type] == :brace_close
        advance  # Skip '}'
      else
        @errors << {
          message: "Expected closing brace for dictionary",
          position: @position,
          line: current_token ? current_token[:line] : 0,
          column: current_token ? current_token[:column] : 0
        }
      end

      {
        type: :dict_literal,
        entries: entries,
        line: line,
        column: column
      }
    end

    def parse_list_literal(line, column)
      advance  # Skip '['
      elements = []

      # Empty list
      if current_token && current_token[:type] == :bracket_close
        advance  # Skip ']'
        return {
          type: :list_literal,
          elements: elements,
          line: line,
          column: column
        }
      end

      # Parse list elements
      while @position < @tokens.length
        # Handle line continuation characters (backslash)
        if current_token && [:backslash, :line_continuation, :comment].include?(current_token[:type])
          # Skip the backslash token
          advance

          # Skip any whitespace that might follow the backslash
          while current_token && current_token[:type] == :whitespace
            advance
          end

          # Don't add a comma - just continue to parse the next element
          next
        end

        # Check if we've reached the end of the list
        if current_token && current_token[:type] == :bracket_close
          advance  # Skip ']'
          break
        end

        element = parse_expression
        elements << element if element

        # Continue if there's a comma
        if current_token && current_token[:type] == :comma
          advance  # Skip comma
        # Or if the next token is a backslash (line continuation)
        else
          # binding.pry
          # If no comma and not a closing bracket or backslash, then it's an error
          # if current_token && current_token[:type] != :bracket_close
          #   @errors << {
          #     message: "Expected comma, backslash, or closing bracket after list element",
          #     position: @position,
          #     line: current_token[:line],
          #     column: current_token[:column]
          #   }
          # end

          # We still want to skip the closing bracket if it's there
          if current_token && current_token[:type] == :bracket_close
            advance
            break
          end
          advance
          #next
        end
      end

      # Check if we have a second list immediately following this one (Vim's special syntax)
      if current_token && current_token[:type] == :bracket_open
        next_list = parse_list_literal(current_token[:line], current_token[:column])

        return {
          type: :list_concat_expression,
          left: {
            type: :list_literal,
            elements: elements,
            line: line,
            column: column
          },
          right: next_list,
          line: line,
          column: column
        }
      end

      return {
        type: :list_literal,
        elements: elements,
        line: line,
        column: column
      }
    end

    def parse_unary_expression
      if current_token&.dig(:value) == '<' && [:type, :identifier].include?(peek_token&.dig(:type))
        opening = advance
        cast_type = parse_type
        if current_token&.dig(:value) == '>'
          advance
        else
          add_error("Expected > after cast type", opening)
        end
        return { type: :cast_expression, cast_type: cast_type, operand: parse_unary_expression,
                 line: opening[:line], column: opening[:column] }
      end

      # Check for unary operators (!, -, +)
      if current_token && current_token[:type] == :operator &&
         ['!', '-', '+'].include?(current_token[:value])

        op_token = advance # Skip the operator
        operand = parse_unary_expression  # Recursively parse the operand

        return {
          type: :unary_expression,
          operator: op_token[:value],
          operand: operand,
          line: op_token[:line],
          column: op_token[:column]
        }
      end

      # If no unary operator, parse a primary expression
      return parse_primary_expression
    end

    def consume_call_arguments
      depth = 1
      while current_token && depth.positive?
        token = advance
        if token[:type] == :paren_open || (token[:type] == :builtin_funcs && token[:value].end_with?('('))
          depth += 1
        elsif token[:type] == :paren_close
          depth -= 1
        end
      end
    end

    def parse_function_call(name, line, column)
      expect(:paren_open)

      consume_call_arguments

      {
        type: :function_call,
        name: name,
        arguments: [],
        line: line,
        column: column
      }
    end

    def parse_vim_lambda_or_dict(line, column)
      # Save current position to peek ahead
      start_position = @position

      advance # Skip opening brace

      # Check if this is a lambda by looking for parameter names followed by arrow
      is_lambda = false
      param_names = []

      # Check for immediate arrow (no parameters lambda)
      if current_token && current_token[:type] == :operator && current_token[:value] == '->'
        is_lambda = true
      else
        # Parse until closing brace or arrow
        while @position < @tokens.length && current_token[:type] != :brace_close
          if current_token[:type] == :identifier
            param_names << current_token[:value]
            advance

            # Skip comma between parameters
            if current_token && current_token[:type] == :comma
              advance
              next
            end
          elsif current_token[:type] == :operator && current_token[:value] == '->'
            is_lambda = true
            break
          else
            # If we see a colon, this is likely a nested dictionary
            if current_token && current_token[:type] == :colon
              break
            end
            advance
          end
        end
      end

      # Reset position
      @position = start_position

      if is_lambda
        return parse_vim_lambda(line, column)
      else
        return parse_dict_literal(line, column)
      end
    end

    def parse_import_statement
      token = advance # Skip 'import'
      line = token[:line]
      column = token[:column]

      is_autoload = current_token&.dig(:value) == 'autoload'
      module_name = advance[:value] if is_autoload
      path = nil

      if !current_token || current_token[:line] != line ||
         current_token[:type] == :comment || current_token[:value] == 'as'
        add_error("Expected import path expression", token)
      else
        expression = parse_expression
        if expression && expression[:token_type] == :string
          path = expression[:value]
          module_name ||= File.basename(path[1...-1]).split('.').first
        else
          path = expression
        end
      end

      # Handle 'as name'
      as_name = nil
      if current_token && current_token[:value] == 'as'
        advance # Skip 'as'

        if current_token && [:identifier, :keyword].include?(current_token[:type])
          as_name = advance[:value]
        else
          @errors << {
            message: "Expected identifier after 'as'",
            position: @position,
            line: current_token ? current_token[:line] : 0,
            column: current_token ? current_token[:column] : 0
          }
        end
      end

      {
        type: :import_statement,
        module: module_name,
        path: path,
        is_autoload: is_autoload,
        as_name: as_name,
        line: line,
        column: column
      }
    end

    def parse_scriptencoding
      token = advance
      advance
      { type: :scriptencoding, encoding: current_token[:value] }
    end

    def parse_export_statement
      token = advance # Skip 'export'
      line = token[:line]
      column = token[:column]

      # Export can be followed by var/const/def/function declarations
      if !current_token
        @errors << {
          message: "Expected declaration after export",
          position: @position,
          line: line,
          column: column
        }
        return nil
      end

      exported_item = nil

      if current_token[:type] == :keyword || current_token[:type] == :identifier
        case current_token[:value]
        when 'type'
          exported_item = parse_type_alias
        when 'def'
          exported_item = parse_def_function
        when 'function'
          exported_item = parse_legacy_function
        when 'var', 'const', 'final'
          exported_item = parse_variable_declaration
        when 'class'
          exported_item = parse_class_definition
        when 'interface'
          exported_item = parse_interface_definition
        when 'enum'
          exported_item = parse_enum_definition
        when 'abstract'
          advance
        else
          @errors << {
            message: "Unexpected keyword after export: #{current_token[:value]}",
            position: @position,
            line: current_token[:line],
            column: current_token[:column]
          }
          advance
          return nil
        end
      else
        @errors << {
          message: "Expected declaration after export",
          position: @position,
          line: current_token[:line],
          column: current_token[:column]
        }
        advance
        return nil
      end

      {
        type: :export_statement,
        export: exported_item,
        line: line,
        column: column
      }
    end

    def parse_enum_definition
      while current_token && current_token[:value] != "endenum"
        advance
      end
      {
        type: :enum_definition,
      }
    end

    def parse_interface_definition
      while current_token && current_token[:value] != "endinterface"
        advance
      end
      {
        type: :interface_definition,
      }
    end

    def parse_class_definition
      # TODO: do this properly.. for now we will just look for endclass
      while current_token && current_token[:value] != "endclass"
        advance
      end
      {
        type: :class_definition,
      }
    end

    def parse_command_definition
      token = advance # Skip 'command' or 'command!'
      line = token[:line]
      column = token[:column]

      # Check if the command has a bang (!)
      has_bang = false
      if current_token && current_token[:type] == :operator && current_token[:value] == '!'
        has_bang = true
        advance # Skip '!'
      end

      # Parse command options/attributes (starting with hyphen)
      attributes = []
      while current_token && (
        (current_token[:type] == :operator && current_token[:value] == '-') ||
        (current_token[:type] == :identifier && current_token[:value].start_with?('-'))
      )
        # Handle option as a single attribute if it's already combined
        if current_token[:type] == :identifier && current_token[:value].start_with?('-')
          attributes << current_token[:value]
          advance
        else
          # Otherwise combine the hyphen with the following identifier
          advance # Skip the hyphen
          if current_token && current_token[:type] == :identifier
            attributes << "-#{current_token[:value]}"
            advance
          end
        end

        # If there's an = followed by a value, include it in the attribute
        if current_token && current_token[:type] == :operator && current_token[:value] == '='
          attribute = attributes.pop # Take the last attribute we added
          advance # Skip the '='

          if current_token && current_token[:line] == line
            value = advance
            attribute += "=#{value[:value]}"
            while current_token && current_token[:line] == line &&
                  current_token[:column] == value[:column] + value[:value].length
              value = advance
              attribute += value[:value]
            end
            attributes << attribute
          end
        end
      end

      # Parse the command name
      command_name = nil
      advance if current_token && [:line_continuation, :backslash].include?(current_token[:type])
      if current_token && current_token[:type] == :identifier
        command_name = current_token[:value]
        advance
      else
        @errors << {
          message: "Expected command name",
          position: @position,
          line: current_token ? current_token[:line] : 0,
          column: current_token ? current_token[:column] : 0
        }
      end

      # Parse the command implementation - collect all remaining tokens as raw parts
      implementation_parts = []
      body_line = current_token ? @tokens[@position - 1][:line] : line
      block_body = current_token&.dig(:type) == :brace_open && current_token[:line] == body_line
      depth = 0
      while current_token
        if !block_body
          break if current_token[:type] == :comment
          if current_token[:line] != body_line
            break unless [:line_continuation, :backslash].include?(current_token[:type])
            body_line = current_token[:line]
          end
        end
        part = advance
        implementation_parts << part
        if block_body
          depth += 1 if part[:type] == :brace_open
          depth -= 1 if part[:type] == :brace_close
          break if depth.zero?
        end
      end
      add_error("Expected } after command body", token) if block_body && depth.positive?

      {
        type: :command_definition,
        name: command_name,
        has_bang: has_bang,
        attributes: attributes,
        implementation: implementation_parts,
        line: line,
        column: column
      }
    end

    def parse_legacy_function
      token = advance # Skip 'function'
      line = token[:line]
      column = token[:column]

      # Check for bang (!) in function definition
      has_bang = false
      if current_token && current_token[:type] == :operator && current_token[:value] == '!'
        has_bang = true
        advance # Skip '!'
      end

      # For script-local functions or other scoped functions
      is_script_local = false
      function_scope = nil

      # Check if we have a script-local function (s:)
      if current_token && current_token[:type] == :script_local
        is_script_local = true
        function_scope = current_token[:value]
        advance # Skip s: prefix
      elsif current_token && current_token[:type] == :identifier && current_token[:value].include?(':')
        # Handle other scoped functions like g: or b:
        parts = current_token[:value].split(':')
        if parts.length == 2
          function_scope = parts[0] + ':'
          advance
        end
      end

      # Now handle the function name, which might be separate from the scope
      name = nil
      if !is_script_local && function_scope.nil? && current_token && current_token[:type] == :identifier
        name = current_token
        advance
      elsif is_script_local || !function_scope.nil?
        if current_token && current_token[:type] == :identifier
          name = current_token
          advance
        end
      else
        name = expect(:identifier)
      end

      # Parse parameter list
      expect(:paren_open)
      params = parse_parameter_list_legacy
      expect(:paren_close)

      # Check for optional attributes (range, dict, abort, closure)
      attributes = []
      while current_token
        if current_token[:type] == :keyword && current_token[:value] == 'abort'
          attributes << advance[:value]
        elsif [:identifier, :type].include?(current_token[:type]) &&
              ['range', 'dict', 'closure'].include?(current_token[:value])
          attributes << advance[:value]
        else
          break
        end
      end

      # Parse function body until 'endfunction' or 'endfunc'
      body = parse_body_until('endfunction', 'endfunc')

      # Expect endfunction/endfunc
      expect_end_keyword('endfunction', 'endfunc')

      function_name = name ? name[:value] : nil
      if function_scope
        function_name = function_scope + function_name if function_name
      end

      {
        type: :legacy_function,
        name: function_name,
        is_script_local: is_script_local,
        scope: function_scope,
        params: params,
        has_bang: has_bang,
        attributes: attributes,
        body: body,
        line: line,
        column: column
      }
    end

    # Legacy function parameters are different - they can use a:name syntax
    def parse_parameter_list_legacy
      params = []

      # Empty parameter list
      if current_token && current_token[:type] == :paren_close
        return params
      end

      # Handle special case: varargs at the start of the parameter list
      if current_token && (
        (current_token[:type] == :ellipsis) ||
        (current_token[:type] == :operator && current_token[:value] == '.')
      )
        if current_token[:type] == :ellipsis
          token = advance
          params << {
            type: :var_args_legacy,
            name: '...',
            line: token[:line],
            column: token[:column]
          }
          return params
        else
          # Count consecutive dots
          dot_count = 0
          first_dot_token = current_token

          # Store the line and column before we advance
          dot_line = first_dot_token[:line]
          dot_column = first_dot_token[:column]

          while current_token && current_token[:type] == :operator && current_token[:value] == '.'
            dot_count += 1
            advance
          end

          if dot_count == 3
            params << {
              type: :var_args_legacy,
              name: '...',
              line: dot_line,
              column: dot_column
            }
            return params
          end
        end
      end

      # Regular parameter parsing (existing logic)
      loop do
        if current_token && [:identifier, :type].include?(current_token[:type])
          param_name = advance

          # Check for default value
          default_value = nil
          if current_token && current_token[:type] == :operator && current_token[:value] == '='
            advance # Skip '='
            default_value = parse_expression
          end

          params << {
            type: :parameter,
            name: param_name[:value],
            default_value: default_value,
            optional: default_value != nil,
            line: param_name[:line],
            column: param_name[:column]
          }
        elsif current_token && current_token[:type] == :arg_variable
          param_name = advance
          name_without_prefix = param_name[:value].sub(/^a:/, '')

          # Check for default value
          default_value = nil
          if current_token && current_token[:type] == :operator && current_token[:value] == '='
            advance # Skip '='
            default_value = parse_expression
          end

          params << {
            type: :parameter,
            name: name_without_prefix,
            default_value: default_value,
            optional: default_value != nil,
            line: param_name[:line],
            column: param_name[:column],
            is_arg_prefixed: true
          }
        else
          # We might be at varargs after other parameters
          if current_token && (
            (current_token[:type] == :ellipsis) ||
            (current_token[:type] == :operator && current_token[:value] == '.')
          )
            # Add debug
            #puts "Found potential varargs token: #{current_token[:type]} #{current_token[:value]}"

            if current_token[:type] == :ellipsis
              token = current_token  # STORE the token before advancing
              advance
              params << {
                type: :var_args_legacy,
                name: '...',
                line: token[:line],   # Use stored token
                column: token[:column]
              }
            else
              dot_count = 0
              first_dot_token = current_token

              # Store line/column BEFORE advancing
              dot_line = first_dot_token[:line]
              dot_column = first_dot_token[:column]

              #puts "Starting dot sequence at line #{dot_line}, column #{dot_column}"

              while current_token && current_token[:type] == :operator && current_token[:value] == '.'
                dot_count += 1
                #puts "Found dot #{dot_count}"
                advance
              end

              if dot_count == 3
                #puts "Complete varargs found (3 dots)"
                params << {
                  type: :var_args_legacy,
                  name: '...',
                  line: dot_line,     # Use stored values
                  column: dot_column
                }
              else
                #puts "Incomplete varargs: only #{dot_count} dots found"
              end
            end
            break
          else
            # Add debug to see what unexpected token we're encountering
            #puts "Unexpected token in parameter list: #{current_token ? current_token[:type] : 'nil'} #{current_token ? current_token[:value] : ''}"

            # Not a valid parameter or varargs
            @errors << {
              message: "Expected parameter name",
              position: @position,
              line: current_token ? current_token[:line] : 0,
              column: current_token ? current_token[:column] : 0
            }
            break
          end
        end
        if current_token && current_token[:type] == :comma
          advance
        else
          break
        end
      end

      params
    end

    def parse_try_statement
      token = advance # Skip 'try'
      line = token[:line]
      column = token[:column]

      # Parse the try body until catch/finally/endtry
      body = parse_body_until('catch', 'finally', 'endtry')

      catch_clauses = []
      finally_clause = nil

      # Parse catch clauses
      while @position < @tokens.length &&
            current_token && current_token[:type] == :keyword &&
            current_token[:value] == 'catch'
        catch_token = advance # Skip 'catch'
        catch_line = catch_token[:line]
        catch_column = catch_token[:column]

        # Parse the pattern (anything until the next statement)
        pattern = ''
        pattern_tokens = []

        while current_token && current_token[:line] == catch_line && current_token[:type] != :comment && current_token[:value] != '|'
          pattern_tokens << current_token
          pattern += current_token[:value]
          advance
        end

        # Parse the catch body until next catch/finally/endtry
        catch_body = parse_body_until('catch', 'finally', 'endtry')

        catch_clauses << {
          type: :catch_clause,
          pattern: pattern.strip,
          body: catch_body,
          line: catch_line,
          column: catch_column
        }
      end

      # Parse finally clause if present
      if @position < @tokens.length &&
         current_token && current_token[:type] == :keyword &&
         current_token[:value] == 'finally'
        finally_token = advance # Skip 'finally'
        finally_line = finally_token[:line]
        finally_column = finally_token[:column]

        # Parse the finally body until 'endtry'
        finally_body = parse_body_until('endtry')

        finally_clause = {
          type: :finally_clause,
          body: finally_body,
          line: finally_line,
          column: finally_column
        }
      end

      # Expect endtry
      expect_end_keyword('endtry')

      return {
        type: :try_statement,
        body: body,
        catch_clauses: catch_clauses,
        finally_clause: finally_clause,
        line: line,
        column: column
      }
    end

    # Also add a method to parse throw statements:

    def parse_throw_statement
      token = advance # Skip 'throw'
      line = token[:line]
      column = token[:column]

      # Parse the expression to throw
      expression = parse_expression

      return {
        type: :throw_statement,
        expression: expression,
        line: line,
        column: column
      }
    end

    def parse_call_statement
      token = advance # Skip 'call'
      line = token[:line]
      column = token[:column]

      if current_token && current_token[:type] == :paren_open && current_token[:column] == column + token[:value].length
        return parse_function_call('call', line, column)
      end

      # Parse the function call expression that follows 'call'
      func_expr = nil

      if current_token && current_token[:type] == :script_local
        # Handle script-local function call (s:func_name)
        func_name = current_token[:value]
        func_line = current_token[:line]
        func_column = current_token[:column]
        advance

        # Parse arguments
        args = []
        if current_token && current_token[:type] == :paren_open
          expect(:paren_open) # Skip '('

          # Parse arguments if any
          unless current_token && current_token[:type] == :paren_close
            loop do
              arg = parse_expression
              args << arg if arg

              if current_token && current_token[:type] == :comma
                advance # Skip comma
              else
                break
              end
            end
          end

          expect(:paren_close) # Skip ')'
        end

        func_expr = {
          type: :script_local_call,
          name: func_name,
          arguments: args,
          line: func_line,
          column: func_column
        }
      else
        # For other function calls
        func_expr = parse_expression
      end

      {
        type: :call_statement,
        expression: func_expr,
        line: line,
        column: column
      }
    end

    def parse_string
      # Start with the first string or expression
      left = parse_primary_term

      # Continue as long as we see the '.' or '..' string concatenation operator
      while current_token && current_token[:type] == :operator &&
            (current_token[:value] == '.' || current_token[:value] == '..')

        # Store the operator token
        op_token = advance # Skip the operator
        op = op_token[:value]

        # If this is the dot operator, check if it's actually part of '..'
        if op == '.' && peek_token && peek_token[:type] == :operator && peek_token[:value] == '.'
          advance # Skip the second dot
          op = '..'
        end

        # Parse the right side of the concatenation
        right = parse_primary_term

        # Create a string concatenation expression
        left = {
          type: :string_concatenation,
          operator: op,
          left: left,
          right: right,
          line: op_token[:line],
          column: op_token[:column]
        }
      end

      return left
    end

    # Helper function to parse a primary term in string expressions
    def parse_primary_term
      if !current_token
        return nil
      end

      token = current_token
      line = token[:line]
      column = token[:column]

      case token[:type]
      when :string
        # Handle string literal
        advance
        return {
          type: :literal,
          value: token[:value],
          token_type: :string,
          line: line,
          column: column
        }
      when :identifier, :global_variable, :script_local, :arg_variable,
           :local_variable, :buffer_local, :window_local, :tab_local
        # Handle variable references
        advance
        return {
          type: token[:type],
          name: token[:value],
          line: line,
          column: column
        }
      when :paren_open
        # Handle parenthesized expressions
        advance # Skip '('
        expr = parse_expression
        expect(:paren_close) # Skip ')'
        return expr
      when :function
        # Handle function calls
        return parse_function_call(token[:value], line, column)
      else
        # For anything else, use the standard expression parser
        return parse_expression
      end
    end

    def parse_silent_command
      token = advance # Skip 'silent'
      line = token[:line]
      column = token[:column]

      # Check for ! after silent
      has_bang = false
      if current_token && current_token[:type] == :operator && current_token[:value] == '!'
        has_bang = true
        advance # Skip '!'
      end

      # Now parse the command that follows silent
      # It could be a standard command or a command with a range
      command = nil

      # Check if the next token is a range operator (% in this case)
      if current_token && current_token[:type] == :operator && current_token[:value] == '%'
        range_token = advance # Skip '%'

        # Now we expect a command (like 'delete')
        if current_token &&
           (current_token[:type] == :keyword || current_token[:type] == :identifier)
          cmd_token = advance # Skip the command name
          cmd_name = cmd_token[:value]

          # Parse any arguments to the command
          args = []
          while current_token &&
                current_token[:type] != :comment &&
                (current_token[:value] != "\n" ||
                 (current_token[:value] == "\n" &&
                  !current_token[:value].start_with?("\\")))

            # Add the token as an argument
            args << current_token
            advance
          end

          command = {
            type: :range_command,
            range: '%',
            command: {
              type: :command,
              name: cmd_name,
              args: args,
              line: cmd_token[:line],
              column: cmd_token[:column]
            },
            line: range_token[:line],
            column: range_token[:column]
          }
        else
          @errors << {
            message: "Expected command after range operator '%'",
            position: @position,
            line: current_token ? current_token[:line] : range_token[:line],
            column: current_token ? current_token[:column] : range_token[:column] + 1
          }
        end
      else
        # Parse a regular command
        command = parse_statement
      end

      return {
        type: :silent_command,
        has_bang: has_bang,
        command: command,
        line: line,
        column: column
      }
    end

    def parse_delete_command
      token = advance # Skip 'delete'
      line = token[:line]
      column = token[:column]

      # Check for register argument (could be an underscore '_')
      register = nil
      if current_token
        if current_token[:type] == :identifier && current_token[:value] == '_'
          register = current_token[:value]
          advance
        elsif current_token[:type] == :operator && current_token[:value] == '_'
          # Handle underscore as an operator (some lexers might classify it this way)
          register = current_token[:value]
          advance
        end
      end

      return {
        type: :delete_command,
        register: register,
        line: line,
        column: column
      }
    end

    def parse_brace_sequence_value
      # Handle special brace sequences like {{{,}}} for foldmarker
      value_parts = []

      while current_token && (current_token[:type] == :brace_open ||
                             current_token[:type] == :brace_close ||
                             current_token[:type] == :comma)
        value_parts << current_token[:value]
        advance
      end

      return {
        type: :brace_sequence,
        value: value_parts.join(''),
        line: current_token ? current_token[:line] : 0,
        column: current_token ? current_token[:column] : 0
      }
    end

    def parse_comma_separated_value
      # Handle comma-separated option values like menu,menuone,noinsert,noselect
      values = []

      # Parse first value
      if current_token && current_token[:type] == :identifier
        values << current_token[:value]
        advance
      else
        return parse_expression  # Fall back to regular expression parsing
      end

      # Parse additional comma-separated values
      while current_token && current_token[:type] == :comma
        advance # Skip comma
        if current_token && current_token[:type] == :identifier
          values << current_token[:value]
          advance
        else
          break
        end
      end

      return {
        type: :comma_separated_value,
        values: values,
        line: current_token ? current_token[:line] : 0,
        column: current_token ? current_token[:column] : 0
      }
    end

    def parse_set_command
      if peek_token && [:line_continuation, :backslash].include?(peek_token[:type]) &&
         peek_token[:line] != current_token[:line]
        return parse_command_line_call
      end
      token = advance # Skip 'set'
      line = token[:line]
      column = token[:column]

      # Parse option name
      option_name = nil
      if current_token && [:identifier, :type].include?(current_token[:type])
        option_name = current_token[:value]
        advance
      elsif current_token && current_token[:type] == :option_variable
        # Handle option variable directly (like &option)
        option_name = current_token[:value].sub(/^&/, '')
        advance
      else
        @errors << {
          message: "Expected option name after 'set'",
          position: @position,
          line: current_token ? current_token[:line] : line,
          column: current_token ? current_token[:column] : column + 3
        }
        return {
          type: :set_command,
          option: nil,
          value: nil,
          reset_to_vim_default: false,
          line: line,
          column: column
        }
      end

      # Check for &vim suffix (reset to Vim default)
      reset_to_vim_default = false
      if current_token && current_token[:type] == :option_variable &&
         (current_token[:value] == '&vim' || current_token[:value] == '&')
        reset_to_vim_default = true
        advance
      end

      # Check for equals sign and value
      value = nil
      if current_token && current_token[:type] == :operator && current_token[:value] == '='
        advance # Skip '='

        # Special handling for foldmarker and similar options that use brace notation
        if !current_token || current_token[:line] != line || current_token[:value] == '|'
          value = ''
        elsif option_name == 'foldmarker' && current_token && current_token[:type] == :brace_open
          # Parse as special brace sequence value (e.g., {{{,}}})
          value = parse_brace_sequence_value
        # Special handling for comma-separated option values
        elsif ['completeopt', 'formatoptions', 'guioptions', 'wildoptions'].include?(option_name)
          value = parse_comma_separated_value
        else
          value = parse_expression
        end
      elsif current_token && current_token[:type] == :operator && current_token[:value] == '-'
        # Handle syntaxes like 'set option-=value'
        op = current_token[:value]
        advance # Skip the operator

        if current_token && current_token[:type] == :operator &&
           ['+', '=', '^'].include?(current_token[:value])
          op += current_token[:value]
          advance # Skip the second part of the operator
        end

        value = {
          type: :option_operation,
          operator: op,
          value: parse_expression,
          line: line,
          column: column
        }
      elsif current_token && current_token[:type] == :operator && current_token[:value] == '+'
        # Handle syntaxes like 'set option+=value'
        op = current_token[:value]
        advance # Skip the operator

        if current_token && current_token[:type] == :operator && current_token[:value] == '='
          op += current_token[:value]
          advance # Skip the '=' part
        end

        value = {
          type: :option_operation,
          operator: op,
          value: parse_expression,
          line: line,
          column: column
        }
      end

      return {
        type: :set_command,
        option: option_name,
        value: value,
        reset_to_vim_default: reset_to_vim_default,
        line: line,
        column: column
      }
    end

    def parse_syntax_command
      token = advance # Skip 'syntax'
      line = token[:line]
      column = token[:column]

      # Parse syntax subcommand (match, region, keyword, etc.)
      subcommand = nil
      if current_token && current_token[:line] == line && current_token[:type] == :identifier
        subcommand = current_token[:value]
        advance
      end

      # Parse syntax group name
      group_name = nil
      if current_token && current_token[:line] == line && current_token[:type] == :identifier
        group_name = current_token[:value]
        advance
      end

      # Parse pattern (regex or other pattern)
      pattern = nil
      if current_token && current_token[:line] == line && current_token[:type] == :regex
        pattern = current_token[:value]
        advance
      end

      # Parse any remaining arguments as raw text until end of line
      args = []
      argument_line = line
      while current_token && current_token[:type] != :comment && current_token[:value] != '|'
        if current_token[:line] != argument_line
          break unless [:line_continuation, :backslash].include?(current_token[:type])
          argument_line = current_token[:line]
        end
        args << current_token[:value]
        advance
      end

      {
        type: :syntax_command,
        subcommand: subcommand,
        group_name: group_name,
        pattern: pattern,
        args: args.join(' ').strip,
        line: line,
        column: column
      }
    end

    def parse_highlight_command
      token = advance # Skip 'highlight'
      line = token[:line]
      column = token[:column]

      advance if current_token && current_token[:line] == line && %w[def default].include?(current_token[:value])
      advance if current_token && current_token[:line] == line && current_token[:value] == 'link'

      # Parse highlight group name
      group_name = nil
      if current_token && current_token[:line] == line && current_token[:type] == :identifier
        group_name = current_token[:value]
        advance
      end

      # Parse highlight attributes as key=value pairs
      attributes = {}
      while current_token && current_token[:line] == line && current_token[:type] != :comment && current_token[:value] != '|'
        # Parse attribute name
        if current_token && current_token[:type] == :identifier
          attr_name = current_token[:value]
          advance

          # Parse = sign
          if current_token && current_token[:type] == :operator && current_token[:value] == '='
            advance

            # Parse attribute value (can be identifier, number, or hex color)
            if current_token && (current_token[:type] == :identifier ||
                                current_token[:type] == :number ||
                                current_token[:type] == :hex_color)
              attributes[attr_name] = current_token[:value]
              advance
            end
          end
        else
          advance
        end
      end

      {
        type: :highlight_command,
        group_name: group_name,
        attributes: attributes,
        line: line,
        column: column
      }
    end

    def parse_sleep_command
      token = advance # Skip 'sleep'
      line = token[:line]
      column = token[:column]

      # Parse duration (number with optional suffix)
      duration = nil
      if current_token && current_token[:type] == :number
        duration = current_token[:value]
        advance
      else
        @errors << {
          message: "Expected duration after 'sleep'",
          position: @position,
          line: current_token ? current_token[:line] : line,
          column: current_token ? current_token[:column] : column + 5
        }
      end

      {
        type: :sleep_command,
        duration: duration,
        line: line,
        column: column
      }
    end

    def parse_source_command
      token = advance # Skip 'source'
      line = token[:line]
      column = token[:column]

      # Parse file path - collect all tokens until end of line/comment
      path_parts = []
      while current_token && current_token[:type] != :comment
        path_parts << current_token[:value]
        advance
      end

      file_path = path_parts.join('')

      {
        type: :source_command,
        file_path: file_path,
        line: line,
        column: column
      }
    end
  end
end
