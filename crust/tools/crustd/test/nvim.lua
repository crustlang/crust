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

-- MORE --

vim.cmd('silent write')
vim.cmd(failed and 'cquit 1' or 'quitall!')
