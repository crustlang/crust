" Indent for CRust: the brackets lead. A line goes one step in for what the line before left open,
" one step out when it starts by closing, and a line that carries on (.name, ||, &&) sits one step in.
if exists('b:did_indent')
    finish
endif
let b:did_indent = 1

setlocal nocindent nosmartindent
setlocal indentexpr=GetCrustIndent(v:lnum)
setlocal indentkeys=0{,0},0),0],0.,0=\|\|,0=&&,!^F,o,O

let b:undo_indent = 'setlocal cindent< smartindent< indentexpr< indentkeys<'

if exists('*GetCrustIndent')
    finish
endif

" The line with its texts and notes taken out, so that a bracket inside them is not counted.
" Whether the line starts inside a text that began on a line above.
function! s:InText(lnum) abort
    return synIDattr(synID(a:lnum, 1, 0), 'name') =~# '^crust\%(String\|Escape\|Format\)$'
endfunction

function! s:Code(lnum) abort
    let l:code = getline(a:lnum)
    if s:InText(a:lnum)
        " the rest of a text from above goes, up to the mark that closes it (or the whole line)
        let l:code = l:code =~# '"' ? substitute(l:code, '^\%(\\.\|[^"\\]\)*"', '', '') : ''
    endif
    let l:code = substitute(l:code, '"\%(\\.\|[^"\\]\)*"', 'T', 'g')
    let l:code = substitute(l:code, "'\\%(\\\\.\\|[^'\\\\]\\)'", 'T', 'g')
    let l:code = substitute(l:code, '//.*$', '', '')
    " a text that opens here and runs on to the next line
    let l:code = substitute(l:code, '".*$', '', '')
    return l:code
endfunction

" The nearest line above that holds code (not empty, not only a note).
function! s:CodeAbove(lnum) abort
    let l:at = prevnonblank(a:lnum - 1)
    while l:at > 0 && s:Code(l:at) =~# '^\s*$'
        let l:at = prevnonblank(l:at - 1)
    endwhile
    return l:at
endfunction

" For a line that starts by closing: the line that opened what it closes. Otherwise the line itself.
function! s:Opener(lnum) abort
    let l:found = a:lnum
    if getline(a:lnum) =~# '^\s*[)}\]]'
        let l:view = winsaveview()
        call cursor(a:lnum, 1)
        call search('[)}\]]', 'cW', a:lnum)
        let l:mark = getline('.')[col('.') - 1]
        let l:open = {')': '(', '}': '{', ']': '\['}[l:mark]
        let l:close = {')': ')', '}': '}', ']': '\]'}[l:mark]
        let l:skip = 'synIDattr(synID(line("."), col("."), 0), "name") =~# "String\\|Comment\\|Char"'
        let l:line = searchpair(l:open, '', l:close, 'bnW', l:skip, max([1, a:lnum - 400]))
        call winrestview(l:view)
        if l:line > 0
            let l:found = l:line
        endif
    endif
    return l:found
endfunction

function! GetCrustIndent(lnum) abort
    let l:above = s:CodeAbove(a:lnum)
    if l:above == 0
        return 0
    endif

    " A line inside a text is the text's own business.
    if s:InText(a:lnum)
        return -1
    endif

    " When the line above ends a text of several lines, the line that began the text is the one to go by.
    let l:prev = s:Code(l:above)
    while l:above > 1 && s:InText(l:above)
        let l:above -= 1
        let l:prev = s:Code(l:above) . ' ' . l:prev
    endwhile

    let l:step = shiftwidth()
    let l:this = s:Code(a:lnum)
    let l:depth = indent(l:above)

    " What the line above left open or closed, apart from the closing marks it starts with.
    let l:body = substitute(l:prev, '^\s*[)}\]]*', '', '')
    let l:opened = strlen(substitute(l:body, '[^({\[]', '', 'g'))
    let l:closed = strlen(substitute(l:body, '[^)}\]]', '', 'g'))
    if l:opened > l:closed
        let l:depth += l:step
    elseif l:closed > l:opened
        let l:depth -= l:step
    endif

    if l:this =~# '^\s*[)}\]]'
        let l:depth -= l:step
    endif

    " A line that carries on (`.name(…)`, `|| b`, `&& c`) sits one step in from the line it carries on,
    " unless that line left a bracket open: then it is one step in already.
    let l:start = getline(s:Opener(l:above))
    let l:wasChain = getline(l:above) =~# '^\s*\%(||\|&&\)' || l:start =~# '^\s*[.?]'
    let l:isChain = l:this =~# '^\s*\%([.?]\|||\|&&\)'
    if l:isChain && l:wasChain == 0 && l:opened <= l:closed
        let l:depth += l:step
    elseif l:isChain == 0 && l:wasChain && l:prev =~# '[;,]\s*$' && l:closed <= l:opened
        " the statement is over, and it did not go back by closing a bracket
        let l:depth -= l:step
    endif

    return max([0, l:depth])
endfunction
