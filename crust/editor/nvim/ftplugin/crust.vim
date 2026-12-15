" CRust buffers: comments, widths, and Crust as the builder.
if exists('b:did_ftplugin')
    finish
endif
let b:did_ftplugin = 1

setlocal commentstring=//\ %s
setlocal comments=s1:/*,mb:*,ex:*/,:///,://
setlocal formatoptions-=t formatoptions+=croql
setlocal shiftwidth=4 softtabstop=4 expandtab
setlocal textwidth=110
setlocal suffixesadd=.crs
setlocal matchpairs+=<:>

" :make runs `Crust check`; the places it names land in the quickfix list (:cnext, :copen).
compiler crust

let b:undo_ftplugin = 'setlocal commentstring< comments< formatoptions< shiftwidth< softtabstop< expandtab< textwidth< suffixesadd< matchpairs<'
