-- CRust in Neovim (0.11 or newer) by its own LSP client: errors while you type, fixes, formatting, go to definition,
-- hover, uses, outline and completion, all told by crustd (crust/tools/crustd). Nothing else is needed. One line at
-- the end of ~/.config/nvim/init.lua turns it on:
--
--     dofile(vim.fn.expand('~/Works/CRust/rustc/crust/editor/nvim/crustd.lua'))
--
-- The keys are Neovim's own: K hover, grr uses, gra fixes, gO outline, CTRL-] definition, [d and ]d from error to
-- error, CTRL-X CTRL-O completion.
local here = vim.fs.dirname(vim.fs.normalize(debug.getinfo(1, 'S').source:sub(2)))
local server = vim.fs.normalize(here .. '/../../tools/crustd/target/release/crustd')

if vim.fn.executable(server) == 0 then
    vim.notify('crustd is not built yet: run crust/tools/crustd/build.sh', vim.log.levels.WARN)
    return
end

vim.lsp.config('crustd', { cmd = { server }, filetypes = { 'crust' } })
vim.lsp.enable('crustd')

-- LazyVim lays a file out on every save once a server can do it. For CRust it waits until it is asked
-- (<leader>cf, or :lua vim.lsp.buf.format()). Take this out to have it on every save.
vim.api.nvim_create_autocmd('FileType', {
    pattern = 'crust',
    callback = function(event)
        vim.b[event.buf].autoformat = false
    end,
})
