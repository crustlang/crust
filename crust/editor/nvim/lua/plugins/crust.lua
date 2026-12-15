-- Rainbow brackets for CRust (.crs) files, the same plugin Vim uses and from Vim's own folder,
-- so nothing is downloaded. Other file types are left alone: they are colored by Tree-sitter.
return {
    {
        "luochen1990/rainbow",
        dir = vim.fn.expand("~/.vim/plugged/rainbow"),
        lazy = false,
        init = function()
            vim.g.rainbow_active = 1
            vim.g.rainbow_conf = {
                separately = {
                    ["*"] = 0,
                    crust = vim.empty_dict(),
                },
            }
        end,
    },
}
