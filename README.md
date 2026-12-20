# vimify

> **Status:** under active development.

Same vim-style keybindings and same theme across your CLI and TUI tools,
configured from one file.

![lazygit, k9s, lazydocker and lfk sharing one theme](docs/img/themed.png)

## What it does

- Detects the tools vimify supports on your machine.
- Lets you pick which ones to manage (all, or a manual selection).
- Writes only keybindings and theme into each tool's config. Your other settings
  are left alone.
- Backs up every file before changing it (`config.yaml` → `config.yaml.bak`).
- Remembers your selection in `tools`: `"all"` (apply everywhere, including
  tools you install later) or the tools you picked manually.

## Install

```sh
brew install ike-forge/tap/vimify
```

Or the shell installer from the latest release. Planned: apt and other package
managers.

## Usage

```sh
vimify            # edit theme and keys, select tools, apply
vimify apply -y   # no prompts: apply to the detected tools in `tools`
vimify rollback   # take vimify's keys back out of selected tools
```

![The config and tool list after the scan](docs/img/select.png)

Config edits are saved only when you confirm applying; quitting discards them.
Each screen's actions are buttons run by their key (`a` apply, `y` confirm);
j/k move through the list and Tab jumps between the config and the tools.

From the tool list you can install or revert vimify's config per tool, or for
all supported tools at once, now and later (recommended). `rollback` lists only
applied tools.

![The confirm screen lists every file before anything is written](docs/img/confirm.png)

> **Warning:** applying vimify overrides keybinding and theme settings in the
> selected tools' configs. Backups are created, but review the list before
> confirming.

## Configuration

One reference config drives every tool:

`~/.config/vimify/config.toml`:

```toml
theme = "catppuccin-frappe"
# Optional, Catppuccin only: rosewater, flamingo, pink, mauve, red, maroon, peach,
# yellow, green, teal, sky, sapphire, blue (default), lavender.
accent = "mauve"

[keys]
left = "h"
down = "j"
up = "k"
right = "l"
yank = "y"
delete = "d"
quit = "q"
top = "g"
bottom = "G"
page_up = "<C-u>"
page_down = "<C-d>"
search = "/"
help = "?"

[scan]
extra_paths = ["~/tools/bin"]

# For a tool run with --config, single-file tools only. Every file listed is written;
# the default location is not, unless listed.
[paths]
lazysql = ["~/.config/lazysql/config.toml", "~/work/lazysql.toml"]
```

Themes: `catppuccin-latte`, `catppuccin-frappe`, `catppuccin-macchiato`,
`catppuccin-mocha`, `solarized-light`, `solarized-dark`. A Catppuccin theme is the
tool's own where it ships one, else the official Catppuccin port, copied into vimify
under its MIT licence. Other themes, and tools without either, get vimify's palette.
vimify takes the theme over: edits to a tool's theme are replaced.

Commit it to your dotfiles. Committing the generated tool configs is only useful
if you also edit them outside vimify.

## Supported tools

lazygit, yazi, gitui, lfk, sofka, lazysql, less, stu, seeek, lazydocker, btop, alacritty
(also Alacritty on Windows, from WSL), kitty, ghostty, bat, k9s, lazydb, wingmux and nvim, from
most to least covered. Coverage varies with what each tool lets you configure: see
[support.md](support.md).

See [vision.md](vision.md) for the longer-term direction.

## Development

Requires [mise](https://mise.jdx.dev).

```sh
mise install
mise run run
```

See [stack.md](stack.md) for the full task list.

`mise run screenshots` regenerates `docs/img` from the real tools under a throwaway
`HOME`. It needs tmux, Pillow and the sandbox kind cluster.
