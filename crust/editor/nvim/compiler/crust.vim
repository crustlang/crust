" :make for a CRust crate: `Crust check`, read into the quickfix list.
if exists('current_compiler')
    finish
endif
let current_compiler = 'crust'

if exists(':CompilerSet') != 2
    command -nargs=* CompilerSet setlocal <args>
endif

" Crust is called from the folder of the file, and goes up to the crate's folder by itself.
CompilerSet makeprg=cd\ %:p:h:S\ &&\ Crust\ check\ $*

" 1) what the translator turns down:   src/a.crs:12:5: words
" 2) what rustc says, over several lines:
"        error[E0308]: mismatched types
"          --> src/a.crs:56
CompilerSet errorformat=
            \%Dcrust:\ Entering\ directory\ '%f',
            \%Ecrust:\ %m,
            \%f:%l:%c:\ %m,
            \%-Gerror:\ could\ not\ compile%.%#,
            \%-Gwarning:\ %.%#\ generated\ %.%#,
            \%Eerror:\ %m,
            \%Eerror[E%n]:\ %m,
            \%Wwarning:\ %m,
            \%C\ %#-->\ %f:%l:%c,
            \%C\ %#-->\ %f:%l,
            \%-G%.%#
