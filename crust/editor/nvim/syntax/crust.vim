" Colors for CRust (.crs): C-order syntax over Rust.
if exists('b:current_syntax')
    finish
endif

syn case match

" Words that steer the flow.
syn keyword crustFlow       if else while for in loop break continue return switch choose yield goto is try gen
" emit value; is a word only in that place: elsewhere emit may be a plain name.
syn match   crustFlow       "\<emit\ze\s\+[^=;,.)]"
syn keyword crustTake       require catch
" Words that say how a thing is kept or seen.
syn keyword crustStorage    auto mut const static typedef pub ref extern unsafe async await move dyn impl where as
syn keyword crustStructure  struct enum variant union trait mod use fn
" define name( … ), hygienic define, automatic trait: words only in front of what they belong to.
syn match   crustStructure  "\<define\ze\s\+\h"
syn match   crustStructure  "\<hygienic\ze\s\+define\>"
syn match   crustStructure  "\<automatic\ze\s\+trait\>"
syn keyword crustSelf       self Self super crate
syn keyword crustBoolean    true false
syn keyword crustConstant   None Some Ok Err

" Types: the built-in ones, and every name that starts with a capital letter.
syn keyword crustType       void noreturn bool char str u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize f32 f64
syn match   crustType       "\<\u\w*\l\w*\>"
syn match   crustType       "\<\u\>"
" A name in capitals all through is a constant.
syn match   crustConstant   "\<\u[A-Z0-9_]\+\>"

" name( … ) is a call or a function being written; name! is a macro.
syn match   crustFunction   "\<\l\w*\ze\s*("
syn match   crustFunction   "\<\l\w*\ze::<"
syn match   crustMacro      "\<\w\+!\ze\s*[({\[]"
syn match   crustMacro      "\<macro_rules!"
" with ( … ) is a word only in front of its bracket: elsewhere with may be a plain name. It stands after the
" rule for name( … ), since of two matches at one place Vim takes the later one.
syn match   crustFlow       "\<with\ze\s*("

" => picks one of several, -> flows on: (auto x) -> x + 1 is a closure, and its arrow is what tells it from a
" plain ( ) at a glance. ~in is in turned over.
syn match   crustArrow      "=>"
syn match   crustClosure    "->"
syn match   crustFlow       "\~\zein\>"
syn match   crustPath       "::"
syn match   crustLabel      "\(goto\s\+\)\@<=\l\w*"
syn match   crustLabel      "}\s*\zs\l\w*\ze:\s*$"
syn match   crustLifetime   "'\(\l\|_\)\w*\>'\@!"

syn match   crustNumber     "\<\d[0-9_]*\(\.\d[0-9_]*\)\?\([eE][+-]\?\d\+\)\?\(_\?[iuf]\(8\|16\|32\|64\|128\|size\)\)\?\>"
syn match   crustNumber     "\<0x[0-9a-fA-F_]\+\(_\?[iu]\(8\|16\|32\|64\|128\|size\)\)\?\>"
syn match   crustNumber     "\<0b[01_]\+\(_\?[iu]\(8\|16\|32\|64\|128\|size\)\)\?\>"
syn match   crustNumber     "\<0o[0-7_]\+\>"

syn match   crustEscape     contained "\\\(x\x\x\|u{\x\+}\|.\)"
syn match   crustFormat     contained "{[^{}]*}"
syn region  crustString     start=+b\?"+ skip=+\\\\\|\\"+ end=+"+ contains=crustEscape,crustFormat,@Spell
syn region  crustString     start=+b\?r\z(#*\)"+ end=+"\z1+ contains=@Spell
syn match   crustChar       "b\?'\([^'\\]\|\\\(x\x\x\|u{\x\+}\|.\)\)'"

syn region  crustAttribute  start="#!\?\[" end="\]" contains=crustString

syn keyword crustTodo       contained TODO FIXME XXX NOTE
syn match   crustGrammar    contained "(문법)"
syn region  crustComment    start="//" end="$" contains=crustTodo,crustGrammar,@Spell
syn region  crustComment    start="/\*" end="\*/" contains=crustTodo,crustGrammar,crustComment,@Spell

hi def link crustFlow       Conditional
hi def link crustTake       Exception
hi def link crustStorage    StorageClass
hi def link crustStructure  Structure
hi def link crustSelf       Identifier
hi def link crustBoolean    Boolean
hi def link crustConstant   Constant
hi def link crustType       Type
hi def link crustFunction   Function
hi def link crustMacro      Macro
hi def link crustArrow      Operator
hi def link crustClosure    Function
hi def link crustPath       Delimiter
hi def link crustLabel      Label
hi def link crustLifetime   Special
hi def link crustNumber     Number
hi def link crustEscape     SpecialChar
hi def link crustFormat     SpecialChar
hi def link crustString     String
hi def link crustChar       Character
hi def link crustAttribute  PreProc
hi def link crustTodo       Todo
hi def link crustGrammar    Todo
hi def link crustComment    Comment

" Neovim's version of a theme often paints Type the same blue as a function and leaves the key words
" thin, so a type and the call next to it run together. Vim's version gives Type a yellow and writes
" the key words in bold. Here Neovim is made to look like that: each group takes the color of a group
" the theme already has, in bold. It is worked out again when the theme changes.
function! s:Bold(group, from) abort
    let l:fg = synIDattr(synIDtrans(hlID(a:from)), 'fg#')

    if l:fg !=# ''
        execute 'hi! ' . a:group . ' guifg=' . l:fg . ' gui=bold cterm=bold'
    endif
endfunction

function! s:LikeVim() abort
    for l:group in ['crustType', 'crustStorage', 'crustStructure']
        call s:Bold(l:group, '@variable.parameter')
    endfor

    for l:group in ['crustFlow', 'crustTake', 'crustArrow', 'crustLabel']
        call s:Bold(l:group, 'Statement')
    endfor

    " The closure arrow takes the color of a function, in bold: a closure is a function written in place.
    call s:Bold('crustClosure', 'Function')
endfunction

if has('nvim') && hlexists('@variable.parameter')
    call s:LikeVim()

    augroup crustLikeVim
        autocmd!
        autocmd ColorScheme * call s:LikeVim()
    augroup END
endif

let b:current_syntax = 'crust'

" Rainbow brackets: in Neovim the plugin does not start by itself for this file type, so it is
" switched on here, after the colors above are set up. (lua/plugins/crust.lua brings the plugin in.)
if has('nvim') && get(g:, 'rainbow_active', 0)
    silent! call rainbow_main#load()
endif
