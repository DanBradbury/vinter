vim9script
scriptencoding utf-8

var command = '123'
command ..= '333'
echo command
normal! gv"xy

setreg('"', save_reg, save_regtype)
AppendMessage('```' .. command)

exec ':%s/^ ━\+/ ' .. repeat('━', width) .. '/ge'
