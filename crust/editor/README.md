# 편집기 파일

Neovim과 Vim이 `.crs` 파일을 알아보게 합니다: 색, 들여쓰기, `:make`(= `Crust check`, 에러 자리로 이동).

```sh
for kind in ftdetect syntax indent ftplugin compiler; do
    mkdir -p ~/.config/nvim/"$kind"
    ln -sf "$PWD/nvim/$kind/crust.vim" ~/.config/nvim/"$kind"/crust.vim
done
```

Vim은 같은 파일을 `~/.vim/` 아래에 같은 식으로 겁니다.

`nvim/lua/plugins/crust.lua`는 LazyVim에서 무지개 괄호(`luochen1990/rainbow`)를 `.crs`에만 켭니다.
플러그인을 `~/.vim/plugged/rainbow`에서 찾으니, 다른 곳에 있으면 그 줄을 고칩니다.

## crustd: 입력하는 동안 에러 보기 (Neovim 0.11 이상)

언어 서버 [crustd](../tools/crustd/README.md)를 쓰면 입력하는 동안 에러와 경고가 뜨고, 컴파일러가 제안한 수정을 바로 적용하고,
파일을 다시 배치할 수 있습니다. 먼저 한 번 빌드합니다. 컴파일러를 새로 올린(promote) 뒤에도 다시 빌드합니다.

```sh
bash crust/tools/crustd/build.sh
```

그리고 `~/.config/nvim/init.lua` 끝에 한 줄을 넣습니다.

```lua
dofile(vim.fn.expand('~/Works/CRust/rustc/crust/editor/nvim/crustd.lua'))
```

키는 Neovim 기본 그대로입니다: `]d` `[d` 다음/이전 에러, `CTRL-W d` 에러 글 보기, `gra` 수정 적용,
`CTRL-]` 정의로 이동(표준 라이브러리 안까지), `CTRL-T` 되돌아오기, `K` 타입과 설명 보기, `grr` 쓰인 곳, `gO` 파일의 목차.
자동 완성은 `CTRL-X CTRL-O`이고, blink.cmp 같은 플러그인이 있으면 입력하는 동안 저절로 뜹니다. 이름 바꾸기(rename)는 없습니다.
파일 배치는 `:lua vim.lsp.buf.format()`(LazyVim은 `<leader>cf`)이고, 저장할 때 저절로 하지는 않습니다.
