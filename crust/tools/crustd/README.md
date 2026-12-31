# crustd

The language server of CRust: what an editor asks about a `.crs` file, crustd answers. The name goes with clangd, which
does the same for C.

It has no parser and no type check of its own. It calls our compiler, so it never says anything else than a build does.

- **crustd** (src/) talks to the editor. It has the formatter of the compiler in it (crustfmt).
- **crustd-rustc** (driver/) is the compiler with two things on top: it reads the unsaved text of the editor in the
  place of the file, and after the type check it writes down every name and its place. The unsaved text goes to it
  through a pipe, never to the disk.

## What it answers

- Errors and warnings, on opening, on saving and a quarter of a second after the last key; the compiler's proposals as
  fixes; the layout of a file (what `Crust fmt` does).
- Go to definition (into the standard library too), hover (the type of a variable, the signature of a function and the
  words above it), uses, the outline of a file, items of the project by name. These come from the last check that got
  through the grammar. While a file is broken, the lines that were not touched keep their answers.
- Completion in a function: the names that can be seen, the fields and methods after a dot, what is in a type or a module
  after `::`. The compiler is asked anew each time, with the unfinished statement closed in a copy of the text. When
  another place in the file does not get through the grammar, nothing is offered.
- Not there: rename.

## Build

    bash crust/tools/crustd/build.sh

Run it again after `crust/promote.sh`: the driver works only with the one compiler it was built for. Until then crustd
says so once, and checks a file when it is saved, not while you type.

## Neovim (0.11 or newer)

One line at the end of `~/.config/nvim/init.lua`:

    dofile(vim.fn.expand('~/Works/CRust/rustc/crust/editor/nvim/crustd.lua'))

## What it takes for a project

1. **A cargo crate**: `cargo check` runs when a file is opened or saved, in a folder of our own
   (`~/.cache/crust/crustd`), so it does not get in the way of your builds. In between, only the crate you type in is
   checked, with the flags cargo gave for it.
2. **A folder with a `crust_flags.txt`**: a line for each root file, with the flags rustc gets for it. Paths start at
   that folder. `src/kernel.crs --edition 2024 --extern net=build/libnet.rlib -L dependency=build`
3. **A file on its own**: its root is found by going up the `mod` lines. Crates in a `build/` folder beside it or above
   it (`build/libnet.rlib`) are found too, so a step of the OS needs nothing once it was built.
4. **The compiler's own sources**: only the grammar is checked. x.py alone can build them.

## Tests

    node crust/tools/crustd/test/run.mjs     speaks the protocol to the server
    bash crust/tools/crustd/test/nvim.sh     the same through Neovim, without a screen
