# Stack

| Concern     | Choice                          |
| ----------- | ------------------------------- |
| Language    | Rust (edition 2024)             |
| Toolchain   | mise, pinned in `mise.toml`     |
| UI          | ratatui + crossterm             |
| Own config  | TOML                            |

## Tool config editing

Edits must preserve comments, ordering and quoting of everything vimify does
not own.

| Format             | Approach                                           |
| ------------------ | -------------------------------------------------- |
| TOML               | `toml_edit`                                        |
| YAML               | `yaml-edit` (rowan CST)                            |
| JSON / JSONC       | `jsonc-parser`, `cst` feature                      |
| `key = value`      | Own line editor, values verbatim                   |
| RON                | Own field editor, values verbatim                  |
| Line-based (`txt`) | Owned block between `# >>> vimify >>>` markers     |

Settings are edited in place, not loaded through `include`/`import`/`source` of
a vimify-owned file: most tools cannot, and every tool should behave the same. An
upstream theme file is the exception: it is copied, or included where the tool
loads one. So is sofka's `conf.d/vimify.toml`: sofka refuses a `config.toml` beside a
user's `config.yaml`, and reads every drop-in without an include.

> **Weak point:** `yaml-edit` is a single-maintainer crate with little adoption.
> It passed preservation tests on lazygit-style configs (nested set, key insert,
> flow maps, comments), but it should be replaced once a mature
> format-preserving YAML crate exists. Keep it behind an internal
> `set(path, value)` interface so the swap stays local.

## Why ratatui

Prompt crates (dialoguer, inquire) would cover a progress bar and a
multi-select, but the tool list needs:

- `select all` / `select none` rows that drive the other rows.
- Per-tool status (applied, not applied, modified since apply).
- hjkl navigation. A tool named vimify cannot ship without it.

All three fight a prompt crate's fixed widget. ratatui keeps the UI one custom
widget plus a progress gauge.

## Dev commands

```sh
mise install     # pinned rust + clippy + rustfmt
mise run build   # release build
mise run run     # run vimify
mise run test
mise run screenshots  # regenerate docs/img
mise run lint    # fmt --check + clippy -D warnings
mise run fmt
mise run sandbox # fresh Debian container with vimify + target tools
mise run e2e     # real vimify and tools in that container, through tmux
```

The sandbox installs release binaries pinned by sha256 in `docker/tools.lock`
(apt for distro-packaged tools). Add a tool there when adding its port. The host
Docker socket is mounted when present, for lazydocker. `mise run sandbox` also
starts a kind cluster for k9s and a seeded RustFS S3 server for stu, and leaves
both running; `sandbox:cluster:delete` and `sandbox:s3:delete` remove them. Demo data comes from `docker/seed.sh`; `~` is itself a git repo, so
`lazygit` in `~` shows what vimify changed.

## Interface

```
$ vimify

 Scanning  ███████████░░░░░░░  6/11  ~/.cargo/bin

   Reset config to defaults   › Apply config

 config
   theme   catppuccin-frappe
   left    h
   down    n *

 tools
   ( ) apply everywhere
   (•) select manually

   [ ] select none
   ─────────────────
   [x] lazygit
   [ ] lazysql
   [x] yazi
```

- Progress is per scanned directory, not per file.
- Scan directories: a built-in list (`/usr/bin`, `/usr/local/bin`,
  `/opt/homebrew/bin`, `/home/linuxbrew/.linuxbrew/bin`, `~/.local/bin`,
  `~/.cargo/bin`, mise shims, ..., and under WSL Windows install dirs
  such as scoop shims) plus user entries from `scan.extra_paths`.
- A tool is detected when its binary name from the mapping DB is found.
- Unknown binaries are never listed.

## Files

| Path                                | Content                                        |
| ----------------------------------- | ---------------------------------------------- |
| `~/.config/vimify/config.toml`      | Reference config, extra scan paths, tools      |

`tools` lives in the config, not in a state dir, so a dotfiles checkout carries
the selection to new machines. It lists what to manage rather than what to skip,
so a tool the user never chose is not written there.

## Releasing

Run the *Prepare release* workflow with a bump (patch by default) or an exact
version. It tags `master` once CI is
green, and the release workflow builds the archives and updates the Homebrew
formula in `ike-forge/homebrew-tap`. That last step needs a `HOMEBREW_TAP_TOKEN`
secret with push access to the tap.
