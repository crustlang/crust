-- Neovim without a screen does what a person does: opens a file, types an error in, repairs it, lays the file out.
-- test/nvim.sh runs it with an empty configuration of its own.
local room = vim.env.CRUSTD_ROOM
local tools = vim.fs.dirname(vim.fs.dirname(vim.fs.normalize(debug.getinfo(1, 'S').source:sub(2))))
local editor = vim.fs.normalize(tools .. '/../../editor/nvim')
local failed = false

local function check(name, ok, more)
    failed = failed or not ok
    io.stdout:write((ok and 'ok    ' or 'FAIL  ') .. 'nvim: ' .. name .. (ok and '' or ': ' .. vim.inspect(more)) .. '\n')
end

local function write(name, text)
    vim.fn.mkdir(vim.fs.dirname(room .. '/' .. name), 'p')
    vim.fn.writefile(vim.split(text, '\n'), room .. '/' .. name)
    return room .. '/' .. name
end

local function errors()
    return vim.diagnostic.get(0)
end

vim.opt.runtimepath:append(editor)
vim.cmd('filetype plugin indent on')
dofile(editor .. '/crustd.lua')

vim.cmd.edit(write('nvim.crs', table.concat({
    '/// Twice as much. 두 배.',
    'i32 twice(i32 n) {',
    '    return(n * 2);',
    '}',
    '',
    'void main() {',
    '    &str 이름 = "한글"; i32 count = twice(2);',
    '    println!("{이름} {count}");',
    '}',
}, '\n')))
check('the file is known as crust', vim.bo.filetype == 'crust', vim.bo.filetype)
check('crustd is attached', vim.wait(5000, function() return #vim.lsp.get_clients({ bufnr = 0, name = 'crustd' }) == 1 end))

-- An error, typed into the line with the Korean name. Nothing is saved.
vim.wait(500)
vim.api.nvim_buf_set_lines(0, 6, 7, false, { '    &str 이름 = "한글"; i32 count = twice("2");' })
check('an error shows while typing', vim.wait(5000, function() return #errors() > 0 end))
local column = ('    &str 이름 = "한글"; i32 count = twice('):len()
check('it stands at the right byte', errors()[1] and errors()[1].lnum == 6 and errors()[1].col == column, errors()[1])
vim.api.nvim_buf_set_lines(0, 6, 7, false, { '    &str 이름 = "한글"; i32 count = twice(2);' })
check('it goes away after the repair', vim.wait(5000, function() return #errors() == 0 end), errors())

-- A fix.
vim.api.nvim_buf_set_lines(0, 7, 7, false, { '    let more = 3;' })
vim.wait(5000, function() return #errors() > 0 end)
vim.api.nvim_win_set_cursor(0, { 8, 6 })
vim.lsp.buf.code_action({ apply = true })
check('a proposal is taken', vim.wait(5000, function() return vim.fn.getline(8) == '    auto more = 3;' end), vim.fn.getline(8))
vim.api.nvim_buf_set_lines(0, 7, 8, false, {})

-- Layout.
vim.api.nvim_buf_set_lines(0, 2, 3, false, { '  return(n * 2);' })
vim.lsp.buf.format({ async = false })
check('the file is laid out', vim.fn.getline(3) == '    return(n * 2);', vim.fn.getline(3))

-- Names. The answers come from the table of a check, so wait until the variable is known.
local function ask(method, line, column)
    vim.api.nvim_win_set_cursor(0, { line, column })
    local params = vim.lsp.util.make_position_params(0, 'utf-8')
    -- Outside of insert mode the cursor cannot stand behind the last letter.
    params.position.character = column
    params.context = { includeDeclaration = true }
    local answers = vim.lsp.buf_request_sync(0, method, params, 3000) or {}
    local _, one = next(answers)
    return one and one.result
end

-- The layout may have put the two statements on lines of their own: the places are looked up.
local function placeOf(letters)
    local line = vim.fn.search('\\V' .. letters, 'nw')
    return line, vim.fn.getline(line):find(letters, 1, true) - 1
end

local line, call = placeOf('twice(2)')
for _ = 1, 50 do
    if type(ask('textDocument/definition', line, call)) == 'table' then break end
    vim.wait(100)
end
vim.api.nvim_win_set_cursor(0, { line, call })
vim.lsp.buf.definition()
check('go to definition', vim.wait(3000, function() return vim.api.nvim_win_get_cursor(0)[1] == 2 end), vim.api.nvim_win_get_cursor(0))
local shown = ask('textDocument/hover', line, call)
check('hover shows the signature and the words above', shown and shown.contents.value:find('i32 twice(i32 n)', 1, true)
    and shown.contents.value:find('두 배', 1, true), shown)
-- The layout has moved the declaration to a line that only the next check knows.
vim.wait(1000)
local uses = ask('textDocument/references', placeOf('이름} '))
check('uses of a Korean name', uses and #uses == 2, uses)
local outline = ask('textDocument/documentSymbol', 1, 0)
check('the outline', outline and #outline == 2 and outline[2].name == 'main', outline)

-- Completion, the way CTRL-X CTRL-O asks for it. The line goes in above the last one, the } of main.
local count = vim.api.nvim_buf_line_count(0)
vim.api.nvim_buf_set_lines(0, count - 1, count - 1, false, { '    이름.' })
local offers = ask('textDocument/completion', count, #'    이름.')
local labels = vim.tbl_map(function(one) return one.label end, type(offers) == 'table' and offers.items or {})
check('completion after a dot', vim.tbl_contains(labels, 'len') and vim.tbl_contains(labels, 'trim'), offers)
vim.api.nvim_buf_set_lines(0, count - 1, count, false, {})

vim.cmd('silent write')
vim.cmd(failed and 'cquit 1' or 'quitall!')
