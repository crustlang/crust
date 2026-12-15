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
