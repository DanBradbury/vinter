require 'spec_helper'

RSpec.describe Vinter::Parser do
  let(:parse) do
    lambda do |input|
      lexer = Vinter::Lexer.new(input)
      tokens = lexer.tokenize
      parser = described_class.new(tokens)
      parser.parse
    end
  end

  describe '#parse' do
    context 'Vim9 script syntax' do
      describe 'computed function references' do
        {
          "name" => :identifier,
          "'prefix' .. item.name .. '#Start'" => :binary_expression,
          "$'<SNR>{sid}_{name}'" => :interpolated_string
        }.each do |source, type|
          it "calls a function named by #{source}" do
            result = parse.call("return function(#{source})(arg)")
            expect(result[:errors]).to be_empty
            call = result[:ast][:body].first.fetch(:value)
            expect(call[:type]).to eq(:call_expression)
            expect(call[:callee][:function_name][:type]).to eq(type)
            expect(call[:arguments].first[:name]).to eq('arg')
          end
        end

        it 'preserves a double-quoted literal function name' do
          result = parse.call('return function("toupper")')
          expect(result[:ast][:body].first[:value][:function_name]).to eq('"toupper"')
        end

        it 'reports an empty function reference' do
          expect(parse.call("return function()")[:errors]).not_to be_empty
        end
      end

      describe 'plugin expression regressions' do
        it 'parses imported exec members inside call arguments' do
          result = parse.call("vim9script\necho trim(exec.ArgsStr())")
          expect(result[:errors]).to be_empty
        end

        it 'reads one-letter declaration names followed by a type annotation' do
          result = parse.call("vim9script\nvar t: string = 'title'\nvar w: number = 3")
          expect(result[:errors]).to be_empty
          expect(result[:ast][:body].drop(1).map { |n| n.values_at(:name, :var_type_annotation) })
            .to eq([%w[t string], %w[w number]])
        end

        it 'keeps keyword-valued options inside a multi-option setlocal' do
          result = parse.call("setlocal buftype=nofile bufhidden=delete nolist | echo 1")
          expect(result[:errors]).to be_empty
          command, following = result[:ast][:body]
          expect(command[:options].map { |o| o[:option] }).to eq(%w[buftype bufhidden nolist])
          expect(command[:options][1][:value]).to eq('delete')
          expect(following[:type]).to eq(:echo_statement)
        end

        it 'starts a new list expression on the line following a method call' do
          result = parse.call("vim9script\npath->bufadd()\n[]->writefile(path)")
          expect(result[:errors]).to be_empty
          expect(result[:ast][:body].drop(1).size).to eq(2)
        end

        it 'recognizes a scoped legacy func with varargs inside Vim9script' do
          result = parse.call("vim9script\nfunc g:Wait(assert, ...)\n  return 1\nendfunc")
          expect(result[:errors]).to be_empty
          fn = result[:ast][:body].last
          expect(fn).to include(type: :legacy_function, name: 'g:Wait')
          expect(fn[:params].last[:type]).to eq(:var_args_legacy)
        end

        it 'reads window- and tab-local dictionary members in expressions' do
          result = parse.call("vim9script\nif w:tabs.nr == t:tabs.nr\nendif")
          expect(result[:errors]).to be_empty
          expr = result[:ast][:body].last.fetch(:condition)
          expect(expr[:left]).to include(property: 'nr', object: include(type: :window_local, name: 'w:tabs'))
          expect(expr[:right]).to include(property: 'nr', object: include(type: :tab_local, name: 't:tabs'))
        end

        it 'parses defaults on inferred and typed lambda parameters' do
          result = parse.call("vim9script\nvar Fn = (x = [1, 2], flag: bool = false) => x")
          expect(result[:errors]).to be_empty
          fn = result[:ast][:body].last.fetch(:initializer)
          first, second = fn.fetch(:params)
          expect(first[:default].fetch(:elements).map { |item| item[:value] }).to eq(%w[1 2])
          expect(second).to include(name: 'flag', param_type: 'bool', default: include(name: 'false'))
          expect(fn[:body]).to include(name: 'x')
        end

        it 'preserves terminal mapping text and parses the following statement' do
          rhs = '<c-w>:<c-u>call fzy#Stop()<cr>'
          result = parse.call("vim9script\ntnoremap <silent> <buffer> <c-c> #{rhs}\nvar after = 1")
          expect(result[:errors]).to be_empty
          mapping, following = result[:ast][:body].drop(1)
          expect(mapping).to include(type: :mapping_statement, command: 'tnoremap',
                                     options: %w[<silent> <buffer>], key_sequence: '<c-c>', target: rhs)
          expect(following).to include(type: :variable_declaration, name: 'after')
        end

        it 'keeps adjacent calls on cast objects as distinct statements' do
          result = parse.call("(<PW.View>g:state.view).Open()\n(<PW.View>g:state.view).Close()")
          expect(result.values_at(:errors, :warnings)).to eq([[], []])
          calls = result[:ast][:body].map { |node| node.fetch(:expression) }
          expect(calls.map { |call| call[:callee][:property] }).to eq(%w[Open Close])
          expect(calls.first[:callee][:object]).to include(type: :cast_expression, cast_type: 'PW.View')
        end

        it 'distinguishes calls on globals from global assignments' do
          result = parse.call("g:state.items->sort()\ng:state.Callback()\ng:state.items = []")
          expect(result[:errors]).to be_empty
          method_call, callback, assignment = result[:ast][:body]
          expect(method_call[:expression]).to include(type: :method_call, method: 'sort')
          expect(callback[:expression][:callee][:property]).to eq('Callback')
          expect(assignment[:type]).to eq(:global_variable_assignment)
        end

        it 'distinguishes a receiver named command from an Ex command definition' do
          result = parse.call("var command = []\ncommand->add('url')\ncommand! Example echo 1")
          expect(result[:errors]).to be_empty
          _, invocation, definition = result[:ast][:body]
          expect(invocation[:expression]).to include(type: :method_call, method: 'add', object: include(name: 'command'))
          expect(definition).to include(type: :command_definition, name: 'Example')
        end

        it 'accepts delete as a method name' do
          result = parse.call("return path->delete('rf')")
          expect(result[:errors]).to be_empty
          expect(result[:ast][:body].first[:value]).to include(type: :method_call, method: 'delete')
        end

        it 'binds case-qualified comparisons before logical operators' do
          result = parse.call('return folded && prefix <? key || prefix <# key')
          expect(result[:errors]).to be_empty
          value = result[:ast][:body].first[:value]
          expect(value).to include(operator: '||', right: include(operator: '<#'))
          expect(value[:left]).to include(operator: '&&', right: include(operator: '<?'))
        end

        it 'parses command-like names in parameter, dictionary and expression contexts' do
          source = "def Read(exe: string, call: dict<any>): dict<any>\nwincmd =\nvar n = 1\nreturn {number: n, value: call.vars}\nenddef"
          result = parse.call(source)
          expect(result[:errors]).to be_empty
          function = result[:ast][:body].first
          expect(function[:params].map { |p| p[:name] }).to eq(%w[exe call])
          expect(function[:body].last[:value][:entries].map { |e| e[:key] }).to eq(%w[number value])
        end

        it 'keeps placeholders inside a multiline user-command body' do
          result = parse.call("command! Demo {\n Show(<q-args>, <q-mods>)\n}\nvar after = 1")
          expect(result[:errors]).to be_empty
          cmd, following = result[:ast][:body]
          expect(cmd[:implementation].last[:type]).to eq(:brace_close)
          expect(following[:name]).to eq('after')
        end

        it 'accepts a typed loop pair followed by a range substitution' do
          result = parse.call("for [i: number, line: string] in lines->items()\nendfor\n:1,$ substitute/x/y/\nvar after = 1")
          expect(result[:errors]).to be_empty
          expect(result[:ast][:body].first[:loop_vars].map { |v| v[:var_type] }).to eq(%w[number string])
          expect(result[:ast][:body].last[:name]).to eq('after')
        end

        it 'keeps continued syntax region patterns together' do
          result = parse.call("vim9script\nsyntax region Box\n  \\ start=/│/\n  \\ end=/┘|┐/\nvar after = 2")
          expect(result.values_at(:errors, :warnings)).to eq([[], []])
          region, following = result[:ast][:body].drop(1)
          expect(region[:args]).to include('start=/│/', 'end=/┘|┐/')
          expect(following[:name]).to eq('after')
        end

        it 'parses typed loops and a condition continued after a comment' do
          source = "for lang: string in ['vim']\nif (lang == 'vim'\n# second alternative\n|| lang == 'vi')\nbreak\nendif\nendfor"
          result = parse.call(source)
          expect(result.values_at(:errors, :warnings)).to eq([[], []])
          expect(result[:ast][:body].first[:loop_var][:var_type]).to eq('string')
        end

        %w[syn syntax].each do |command|
          it "parses Unicode match patterns and preserves commands following #{command}" do
            result = parse.call("vim9script\n#{command} match Border /│|─/ contained | echo 1\nvar after = 2")
            expect(result.values_at(:errors, :warnings)).to eq([[], []])
            match, echo, declaration = result[:ast][:body].drop(1)
            expect(match).to include(type: :syntax_command, subcommand: 'match', group_name: 'Border',
                                     pattern: '/│|─/', args: 'contained')
            expect(echo[:type]).to eq(:echo_statement)
            expect(declaration[:name]).to eq('after')
          end
        end

        it 'retains consecutive exported type aliases' do
          result = parse.call("export type Row = list<string>\nexport type Grid = list<Row>")
          expect(result[:errors]).to be_empty
          aliases = result[:ast][:body].map { |statement| statement.fetch(:export) }
          expect(aliases.map { |item| item[:name] }).to eq(%w[Row Grid])
          expect(aliases.last[:value]).to include(base_type: 'list', inner_type: 'Row')
        end

        it 'retains list entries after comments and accepts trailing call commas' do
          result = parse.call("return ui.Show([\n# first item\n{ok: true},\n],\n)")
          expect(result[:errors]).to be_empty
          items = result[:ast][:body].first[:value][:arguments].first[:elements]
          expect(items.first[:entries].first[:key]).to eq('ok')
        end

        it 'keeps qualified command completion and the following declaration' do
          result = parse.call("command! -complete=custom,ii.Complete\n  \\ II echo 1\nvar after = 1")
          expect(result[:errors]).to be_empty
          command, after = result[:ast][:body]
          expect(command).to include(name: 'II', attributes: ['-complete=custom,ii.Complete'])
          expect(after[:name]).to eq('after')
        end

        it 'stops Ex command arguments at statement boundaries' do
          result = parse.call("if enabled\nredraw! | silent! cunmap <left>\nendif\nreturn 1")
          expect(result[:errors]).to be_empty
          branch, ret = result[:ast][:body]
          expect(branch[:then_branch].map { |node| node[:type] }).to eq(%i[command_line_call silent_command])
          expect(ret[:type]).to eq(:return_statement)
        end

        it 'accepts command names as constants and type names as methods' do
          result = parse.call("const source = 'client'\nreturn source->string()")
          expect(result[:errors]).to be_empty
          declaration, ret = result[:ast][:body]
          expect(declaration[:name]).to eq('source')
          expect(ret[:value]).to include(type: :method_call, method: 'string')
        end

        it 'parses computed autoload paths and keeps their aliases' do
          result = parse.call(<<~VIM)
            import autoload Rlib('util/log.vim') as Log
            import autoload config.Rlib('util/lists.vim') as Lists
            var after = 1
          VIM
          expect(result[:errors]).to be_empty
          log, lists, following = result[:ast][:body]
          expect(log).to include(is_autoload: true, as_name: 'Log', path: include(type: :function_call, name: 'Rlib'))
          expect(lists).to include(is_autoload: true, as_name: 'Lists', path: include(type: :call_expression))
          expect(following).to include(type: :variable_declaration, name: 'after')
        end

        it 'reports a missing autoload path without consuming the next statement' do
          result = parse.call("import autoload\nvar after = 1")
          expect(result[:errors]).to include(include(message: 'Expected import path expression'))
          expect(result[:ast][:body].last).to include(name: 'after')
        end

        it 'parses an enum string method with its declared return type' do
          result = parse.call("enum Item\n One\n def string(): string\n return this.name\n enddef\nendenum")
          expect(result[:errors]).to be_empty
          expect(result[:ast][:body]).to include(include(type: :def_function, name: 'string', return_type: 'string'))
        end

        it 'parses falsy fallback inside an open-start slice' do
          result = parse.call('return items[ : (limit ?? 3)]')
          expect(result[:errors]).to be_empty
          slice = result[:ast][:body].first[:value]
          expect(slice).to include(type: :slice_access, start_index: nil)
          expect(slice[:end_index]).to include(type: :binary_expression, operator: '??')
        end

        it 'parses a typed lambda and a variadic tuple return type' do
          result = parse.call("def Pair(): tuple<string, ...list<string>>\nreturn ('x', 'y')\nenddef\nreturn (e: dict<any>): string => e.name")
          expect(result[:errors]).to be_empty
          definition, ret = result[:ast][:body]
          expect(definition[:body].first[:value][:type]).to eq(:tuple_literal)
          expect(ret[:value]).to include(type: :lambda_expression, return_type: 'string')
        end

        it 'preserves the statements following empty Ex arguments and catch patterns' do
          result = parse.call("set t_ve=\ntry\nexe 'lcd' b:dir_cwd\ncatch\nreturn\nfinally\nlcd -\nendtry\nreturn 1")
          expect(result[:errors]).to be_empty
          expect(result[:ast][:body].map { |n| n[:type] }).to eq(%i[set_command try_statement return_statement])
        end

        it 'accepts an optional command argument and a declared function type' do
          result = parse.call("var Format: func(dict<any>): string\ncommand! -nargs=? Dir echo <q-args>")
          expect(result[:errors]).to be_empty
          expect(result[:ast][:body].first[:var_type_annotation]).to include(type: :function_type, return_type: 'string')
        end

        it 'distinguishes dictionary keys from namespace values' do
          result = parse.call('return {t: t:, g: g:}')
          expect(result[:errors]).to be_empty
          entries = result[:ast][:body].first[:value][:entries]
          expect(entries.map { |entry| entry[:key] }).to eq(%w[t g])
          expect(entries.map { |entry| entry[:value][:type] }).to eq([:namespace_prefix] * 2)
        end

        it 'keeps highlight defaults inside the enclosing function' do
          result = parse.call("def Paint()\nhi def link Item Comment\nreturn 1\nenddef")
          expect(result[:errors]).to be_empty
          expect(result[:ast][:body].first[:body].map { |node| node[:type] }).to eq(%i[highlight_command return_statement])
        end

        it 'parses an indexed global assignment from an environment variable' do
          result = parse.call('g:cache[0].prompt = $PROMPT')
          expect(result[:errors]).to be_empty
          assignment = result[:ast][:body].first
          expect(assignment[:target]).to include(type: :property_access, property: 'prompt')
          expect(assignment[:target][:object][:type]).to eq(:indexed_access)
          expect(assignment[:value]).to include(type: :environment_variable, name: '$PROMPT')
        end

        it 'keeps slices after execute() and chained method calls' do
          result = parse.call("return execute('colo')[1 :]->split('x')")
          expect(result[:errors]).to be_empty
          value = result[:ast][:body].first[:value]
          expect(value).to include(type: :method_call, method: 'split')
          expect(value[:object][:type]).to eq(:slice_access)
        end

        it 'keeps the next statement after nested calls' do
          result = parse.call("call(Action, split(trim(text)))\nreturn () => 1")
          expect(result[:errors]).to be_empty
          call, ret = result[:ast][:body]
          expect(call).to include(type: :function_call, name: 'call')
          expect(ret[:value]).to include(type: :lambda_expression, params: [])
        end

        it 'ends a condition at a command separator' do
          result = parse.call('if cur == dir | break | endif')
          expect(result[:errors]).to be_empty
          expect(result[:ast][:body].first[:then_branch].first[:type]).to eq(:break_statement)
        end
      end

      describe 'declarations' do
        it 'parses vim9script declaration' do
          result = parse.call("vim9script")

          expect(result[:ast][:type]).to eq(:program)
          expect(result[:ast][:body].size).to eq(1)
          expect(result[:ast][:body][0][:type]).to eq(:vim9script_declaration)
        end
      end

      describe 'variable declarations' do
        it 'keeps continued ternary branches inside their variable declaration' do
          result = parse.call(<<~VIM)
            vim9script
            var executable = exists('g:items')
                && type(g:items) == v:t_list ?
                g:items :
                []
            var fallback = g:defaults
          VIM

          expect(result[:errors]).to be_empty
          declarations = result[:ast][:body].drop(1)
          expect(declarations.map { |node| node[:name] }).to eq(%w[executable fallback])
        end

        it 'parses var declarations without type annotations' do
          result = parse.call("var x = 10")

          expect(result[:ast][:type]).to eq(:program)
          expect(result[:ast][:body].size).to eq(1)
          expect(result[:ast][:body][0][:type]).to eq(:variable_declaration)
          expect(result[:ast][:body][0][:var_type]).to eq("var")
          expect(result[:ast][:body][0][:name]).to eq("x")
          expect(result[:ast][:body][0][:initializer][:type]).to eq(:literal)
          expect(result[:ast][:body][0][:initializer][:value]).to eq("10")
        end

        it 'parses var declarations with type annotations' do
          result = parse.call("var x: number = 10")

          expect(result[:ast][:body][0][:var_type_annotation]).to eq("number")
        end

        it 'parses const declarations' do
          result = parse.call("const myList = [1, 2, 3]")

          expect(result[:ast][:body][0][:type]).to eq(:variable_declaration)
          expect(result[:ast][:body][0][:var_type]).to eq("const")
          expect(result[:ast][:body][0][:name]).to eq("myList")
          expect(result[:ast][:body][0][:initializer][:type]).to eq(:list_literal)
          expect(result[:ast][:body][0][:initializer][:elements].size).to eq(3)
          expect(result[:ast][:body][0][:initializer][:elements][0][:value]).to eq("1")
        end
      end

      describe 'function definitions' do
        it 'parses def functions with type annotations' do
          result = parse.call("def Add(x: number, y: number): number\n  return x + y\nenddef")

          expect(result[:ast][:body][0][:type]).to eq(:def_function)
          expect(result[:ast][:body][0][:name]).to eq("Add")
          expect(result[:ast][:body][0][:params].size).to eq(2)
          expect(result[:ast][:body][0][:params][0][:name]).to eq("x")
          expect(result[:ast][:body][0][:params][0][:param_type]).to eq("number")
          expect(result[:ast][:body][0][:return_type]).to eq("number")
          expect(result[:ast][:body][0][:body].size).to eq(1)
          expect(result[:ast][:body][0][:body][0][:type]).to eq(:return_statement)
        end
      end

      describe 'import and export statements' do
        it 'parses import statements' do
          result = parse.call("import autoload '../autoload/foo.vim'")

          expect(result[:ast][:body][0][:type]).to eq(:import_statement)
          expect(result[:ast][:body][0][:module]).to eq("autoload")
          expect(result[:ast][:body][0][:path]).to eq("'../autoload/foo.vim'")
        end

        it 'parses export statements with def functions' do
          result = parse.call("export def Greet(name: string): string\n  return 'Hello, ' .. name\nenddef")

          expect(result[:ast][:body][0][:type]).to eq(:export_statement)
          expect(result[:ast][:body][0][:export][:type]).to eq(:def_function)
          expect(result[:ast][:body][0][:export][:name]).to eq("Greet")
        end
      end
    end

    context 'control flow structures' do
      describe 'conditionals' do
        it 'parses if statements without else' do
          input = <<-VIM
            if empty(getcwd())
                call nerdtree#echoWarning('current directory does not exist')
                return
            endif
          VIM
          result = parse.call(input)

          expect(result[:ast][:type]).to eq(:program)
          expect(result[:ast][:body].size).to eq(1)
          expect(result[:ast][:body][0][:type]).to eq(:if_statement)
        end

        it 'parses if statements with else branches' do
          result = parse.call("if x > 10\n  echo 'greater'\nelse\n  echo 'less or equal'\nendif")

          expect(result[:ast][:body][0][:type]).to eq(:if_statement)
          expect(result[:ast][:body][0][:then_branch].size).to eq(1)
          expect(result[:ast][:body][0][:else_branch].size).to eq(1)
        end
      end

      describe 'loops' do
        it 'parses while loops' do
          input = """
          while l:line <= len(l:changelog)
              let l:line += 1
          endwhile
          """
          result = parse.call(input)

          expect(result[:ast][:type]).to eq(:program)
          expect(result[:ast][:body].size).to eq(1)
          expect(result[:ast][:body][0][:type]).to eq(:while_statement)
        end
      end
    end

    context 'data structures' do
      describe 'lists' do
        it 'parses non-empty list literals' do
          result = parse.call("const myList = [1, 2, 3]")

          expect(result[:ast][:body][0][:type]).to eq(:variable_declaration)
          expect(result[:ast][:body][0][:var_type]).to eq("const")
          expect(result[:ast][:body][0][:name]).to eq("myList")
          expect(result[:ast][:body][0][:initializer][:type]).to eq(:list_literal)
          expect(result[:ast][:body][0][:initializer][:elements].size).to eq(3)
          expect(result[:ast][:body][0][:initializer][:elements][0][:value]).to eq("1")
        end

        it 'parses empty list literals' do
          result = parse.call("var emptyList = []")

          expect(result[:ast][:body][0][:initializer][:type]).to eq(:list_literal)
          expect(result[:ast][:body][0][:initializer][:elements]).to be_empty
        end
      end

      describe 'lambda expressions' do
        it 'parses lambda expressions with single parameter' do
          result = parse.call("var Lambda = (arg) => expression")

          expect(result[:ast][:body][0][:type]).to eq(:variable_declaration)
          expect(result[:ast][:body][0][:initializer][:type]).to eq(:lambda_expression)
          expect(result[:ast][:body][0][:initializer][:params].size).to eq(1)
          expect(result[:ast][:body][0][:initializer][:params][0][:name]).to eq("arg")
        end

        it 'parses lambda expressions with multiple parameters' do
          result = parse.call("filter(list, (k, v) => v > 0)")

          expect(result[:ast][:body][0][:type]).to eq(:filter_command)
        end
      end

      describe 'filter commands' do
        it 'parses filter commands with lambda expressions' do
          result = parse.call("filter(list, (k, v) => v > 0)")

          expect(result[:ast][:body][0][:type]).to eq(:filter_command)
        end
      end
    end

    context 'error handling' do
      it 'detects syntax errors in incomplete def functions' do
        result = parse.call("def MissingEnddef()")

        expect(result[:errors].size).to be > 0
      end
    end
  end
end
