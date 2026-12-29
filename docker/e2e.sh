#!/usr/bin/env bash
# The real vimify and real tools, driven through tmux inside the sandbox image.
# Run with `mise run e2e`. Needs a clean ~ for each test, so never run it on a host.
set -u

export LANG=C.UTF-8

CFG=~/.config/lazygit/config.yml
STATE=~/.local/state/vimify/state.toml
REFERENCE=~/.config/vimify/config.toml
# #8caaee, #414559 and #51576d as tmux prints them.
ACCENT='38;2;140;170;238'
SELECTION='48;2;65;69;89'
BORDER='38;2;81;87;109'
ACCENT_BG='48;2;140;170;238'
# #303446.
BASE_BG='48;2;48;52;70'

LAZYSQL=~/.config/lazysql/config.toml
cp "$LAZYSQL" /tmp/lazysql.seed

ORIGINAL='# My lazygit setup
gui:
  # Needs a patched terminal font
  nerdFontsVersion: "3"
  theme:
    activeBorderColor:
      - red # mine
keybinding:
  universal:
    nextItem: n # my own binding
git:
  autoFetch: false # corporate proxy
'

failures=0
current=

fail() {
  failures=$((failures + 1))
  echo "  FAIL $current: $1"
}

screen() { tmux -u capture-pane -t app -p "$@"; }

wait_for() {
  local tries=75
  until screen | grep -q -- "$1"; do
    tries=$((tries - 1))
    if [ "$tries" = 0 ]; then
      fail "timed out waiting for '$1'"
      screen | sed 's/^/    | /'
      return 1
    fi
    sleep 0.2
  done
}

close() { tmux -u kill-server 2>/dev/null; }

reset() {
  close
  rm -rf ~/.config/lazygit ~/.config/lazydocker ~/.config/lfk ~/.config/lazysql \
    ~/.config/bat ~/.config/btop ~/.config/k9s ~/.config/yazi ~/.stu ~/.config/lesskey ~/.config/gitui \
    ~/.config/vimify ~/.local/state/vimify ~/.cache/vimify \
    ~/.config/kitty ~/.config/alacritty ~/.config/lazydb ~/.config/wingmux ~/.config/seeek ~/.config/sofka \
    ~/.config/nvim ~/.local/share/nvim ~/.cache/nvim
  mkdir -p ~/.config/lazysql
  cp /tmp/lazysql.seed "$LAZYSQL"
}

seed() {
  reset
  mkdir -p ~/.config/lazygit
  printf '%s' "$ORIGINAL" >"$CFG"
  cp "$CFG" /tmp/original
}

# Reaches the confirm screen. Arguments are keys for the main screen,
# where Tab Tab reaches the tools.
confirm() {
  close
  tmux -u new-session -d -s app -x 150 -y 60 'vimify 2>&1; echo EXIT=$?; sleep 60'
  wait_for 'apply everywhere' || return 1
  [ "$#" = 0 ] || tmux -u send-keys -t app "$@"
  # Enter only confirms on the `Apply config` button, where g goes.
  tmux -u send-keys -t app g Enter
  wait_for ' confirm'
}

# Accepts the confirm screen and waits for vimify to exit.
accept() {
  tmux -u send-keys -t app y
  wait_for 'EXIT=' && close_after_read
}

close_after_read() { OUTPUT=$(screen); close; }

apply() { confirm && accept; }
revert() { confirm Tab Tab j Space j Space && accept; }

on_screen() { screen | grep -q -- "$1" || fail "screen lacks '$1'"; }
off_screen() { ! screen | grep -q -- "$1" || fail "screen shows '$1'"; }
in_output() { printf '%s' "$OUTPUT" | grep -q -- "$1" || fail "output lacks '$1'"; }

in_file() { grep -q -- "$2" "$1" || fail "$1 lacks '$2'"; }
not_in_file() { ! grep -q -- "$2" "$1" || fail "$1 still has '$2'"; }

is_original() { cmp -s "$1" /tmp/original || fail "$1 differs from the original"; }

is_text() {
  local want
  want=$(printf '%s' "$1")
  [ "$(cat "$CFG")" = "$want" ] || {
    fail "unexpected config"
    diff <(printf '%s\n' "$want") "$CFG" | sed 's/^/    /'
  }
}

exists() { [ -e "$1" ] || fail "$1 is missing"; }
absent() { [ ! -e "$1" ] || fail "$1 exists"; }

test_apply_patches_only_owned_keys() {
  seed
  confirm
  on_screen 'apply .*lazygit'
  accept
  in_output 'EXIT=0'
  is_text "# My lazygit setup
gui:
  # Needs a patched terminal font
  nerdFontsVersion: \"3\"
  theme:
    activeBorderColor:
      - '#8caaee'
      - bold
    inactiveBorderColor:
      - '#a5adce'
    searchingActiveBorderColor:
      - '#e5c890'
    optionsTextColor:
      - '#8caaee'
    selectedLineBgColor:
      - '#414559'
    inactiveViewSelectedLineBgColor:
      - '#737994'
    cherryPickedCommitFgColor:
      - '#8caaee'
    cherryPickedCommitBgColor:
      - '#51576d'
    markedBaseCommitFgColor:
      - '#8caaee'
    markedBaseCommitBgColor:
      - '#e5c890'
    unstagedChangesColor:
      - '#e78284'
    defaultFgColor:
      - '#c6d0f5'
    authorColors:
      '*': '#babbf1'
keybinding:
  universal:
    nextItem: # my own binding
      - j
      - '<down>'
    nextBlock:
      - l
      - '<right>'
      - '<tab>'
    optionMenu: '?'
    prevBlock:
      - h
      - '<left>'
      - '<backtab>'
    prevItem:
      - k
      - '<up>'
    quit:
      - q
      - '<ctrl+c>'
    remove: d
    scrollDownMain:
      - '<c-d>'
      - '<pgdown>'
      - J
    scrollUpMain:
      - '<c-u>'
      - '<pgup>'
      - K
    startSearch: /
  commits:
    copyCommitAttributeToClipboard: y
  files:
    copyFileInfoToClipboard: y
git:
  autoFetch: false # corporate proxy"
  is_original "$CFG.bak"
  in_file "$STATE" "backup = \"$CFG.bak\""
}

test_rerun_is_current() {
  seed
  apply
  confirm
  on_screen 'Nothing to apply'
  on_screen 'current .*lazygit'
  absent "$CFG.bak.1"
}

test_rebinding_updates_without_a_new_backup() {
  seed
  apply
  mkdir -p ~/.config/vimify
  printf '[keys]\ndown = "m"\n' >>"$REFERENCE"
  confirm
  on_screen 'update .*lazygit'
  off_screen 'updated manually'
  accept
  in_file "$CFG" '^      - m$'
  absent "$CFG.bak.1"
  is_original "$CFG.bak"
  in_file "$STATE" "backup = \"$CFG.bak\""
}

test_missing_config_is_created() {
  reset
  confirm
  on_screen 'create .*lazygit'
  accept
  in_file "$CFG" '^      - j$'
  absent "$CFG.bak"
  not_in_file "$STATE" "$CFG.bak"
}

test_unusable_config_fails_without_touching_it() {
  seed
  printf -- '- not\n- a mapping\n' >"$CFG"
  cp "$CFG" /tmp/original
  apply
  in_output 'EXIT=1'
  in_output 'top level is not a mapping'
  is_original "$CFG"
  absent "$CFG.bak"
}

test_revert_of_an_untouched_file_is_byte_identical() {
  seed
  apply
  confirm Tab Tab j Space j Space
  on_screen 'revert .*lazygit'
  off_screen 'updated manually'
  accept
  is_original "$CFG"
  not_in_file "$STATE" 'lazygit'
  confirm
  on_screen 'Nothing to apply'
}

start() {
  close
  tmux -u new-session -d -s app -x 150 -y 40 "vimify $1 2>&1; echo EXIT=\$?; sleep 60"
}

test_rollback_restores_the_original() {
  seed
  apply
  in_file "$REFERENCE" 'tools = "all"'
  start rollback
  wait_for 'Revert changes' || return
  on_screen '\[ \] lazygit'
  # select all, then the button.
  tmux -u send-keys -t app j Space g Enter
  wait_for ' confirm' || return
  on_screen 'revert .*lazygit'
  accept
  in_output 'EXIT=0'
  is_original "$CFG"
  not_in_file "$STATE" 'lazygit'
  not_in_file "$REFERENCE" '"lazygit"'
}

test_rollback_with_nothing_applied_says_so() {
  reset
  start rollback
  wait_for 'EXIT=' && close_after_read
  in_output 'Nothing to roll back'
}

test_config_edits_apply_on_confirm() {
  seed
  apply
  # Row 3 of the config is down: clear j, type m.
  confirm Tab j j Enter BSpace m Enter
  on_screen 'Config changes: down'
  on_screen 'update .*lazygit'
  not_in_file "$REFERENCE" 'down = "m"'
  accept
  in_file "$REFERENCE" 'down = "m"'
  in_file "$CFG" '^      - m$'
}

test_quit_discards_config_edits() {
  seed
  apply
  confirm Tab j j Enter BSpace m Enter
  tmux -u send-keys -t app n q
  wait_for 'EXIT=' && close_after_read
  not_in_file "$REFERENCE" 'down = "m"'
  in_file "$CFG" '^      - j$'
}

test_unrelated_edits_are_not_manual_and_survive_revert() {
  seed
  apply
  sed -i 's/autoFetch: false # corporate proxy/autoFetch: true # by hand/' "$CFG"
  echo 'os: {editPreset: nvim} # by hand' >>"$CFG"
  confirm
  on_screen 'current .*lazygit'
  off_screen 'by hand'
  confirm Tab Tab j Space j Space
  off_screen 'updated manually'
  accept
  is_text "${ORIGINAL/autoFetch: false # corporate proxy/autoFetch: true # by hand}os: {editPreset: nvim} # by hand"
}

test_manual_theme_edit_warns_on_apply() {
  seed
  apply
  sed -i "s/'#8caaee'/'#ff0000'/" "$CFG"
  confirm
  on_screen 'changed by hand'
  on_screen 'updated manually, force update'
  # Back to the main screen, then quit: nothing is forced.
  tmux -u send-keys -t app n q
  wait_for 'EXIT='
  close_after_read
  in_file "$CFG" 'ff0000'
  confirm
  accept
  in_file "$CFG" '8caaee'
  not_in_file "$CFG" 'ff0000'
  confirm
  on_screen 'current .*lazygit'
}

test_manual_key_edit_warns_on_revert() {
  seed
  apply
  sed -i 's/^      - k$/      - i/' "$CFG"
  sed -i 's/autoFetch: false # corporate proxy/autoFetch: true # by hand/' "$CFG"
  confirm Tab Tab j Space j Space
  on_screen 'changed by hand'
  on_screen 'updated manually, force revert'
  accept
  is_text "${ORIGINAL/autoFetch: false # corporate proxy/autoFetch: true # by hand}"
  in_file "$CFG.bak.1" '^      - i$'
}

test_revert_of_an_untouched_created_file_removes_it() {
  reset
  apply
  revert
  absent "$CFG"
  absent "$CFG.bak"
}

test_lost_backup_refuses_to_revert() {
  seed
  apply
  rm "$CFG.bak"
  cp "$CFG" /tmp/original
  revert
  in_output 'EXIT=1'
  is_original "$CFG"
  in_file "$STATE" 'lazygit'
}

# The first row in $row_colour at or below $min_row.
min_row=1
selected_row() {
  screen -e | grep -an "$row_colour" | cut -d: -f1 | awk -v min="$min_row" '$1 >= min { print; exit }'
}

press() {
  tmux -u send-keys -t app "$1"
  sleep 0.5
  [ "$(selected_row)" = "$2" ] || fail "$1 left the selection on row $(selected_row), want $2"
}

# Keys lazygit does not bind by default, so a pass proves the config was read. The
# arrows prove vimify left the tool's own keys alone.
test_lazygit_honours_what_vimify_wrote() {
  reset
  mkdir -p ~/.config/vimify
  printf '[keys]\ndown = "m"\n' >"$REFERENCE"
  apply
  close
  cp "$CFG" /tmp/original
  tmux -u new-session -d -s app -x 150 -y 40 -c ~/git-repo 'lazygit; sleep 60'
  wait_for 'Local branches\|Commits' || return
  sleep 1
  # First run only.
  if screen | grep -q 'Press <enter>'; then
    tmux -u send-keys -t app Enter
    sleep 1
  fi
  screen -e | grep -aq "$ACCENT" || fail 'accent colour not on screen'
  row_colour=$SELECTION
  local start
  start=$(selected_row)
  [ -n "$start" ] || fail 'selection colour not on screen'
  local next=$((start + 1))
  press m "$next"
  press k "$start"
  press Down "$next"
  press Up "$start"
  press j "$start"
  # lazygit rewrites a config it finds outdated, which would read as a manual edit.
  is_original "$CFG"
}

test_info_modal_shows_what_a_port_covers() {
  reset
  tmux -u new-session -d -s app -x 150 -y 60 'vimify 2>&1; echo EXIT=$?; sleep 60'
  wait_for 'apply everywhere' || return
  # The tools sort as alacritty, bat, btop, gitui, k9s, kitty, lazydb, lazydocker.
  tmux -u send-keys -t app Tab Tab j j j j j j j j j j i
  wait_for 'any key closes' || return
  on_screen 'Keys *none'
  on_screen 'Theme *4 settings'
  on_screen 'no configurable keybindings'
  # Closes the modal, not vimify.
  tmux -u send-keys -t app q
  sleep 0.5
  off_screen 'any key closes'
  on_screen 'apply everywhere'
  off_screen 'EXIT='
  close
}

test_versions_are_detected_and_shown() {
  reset
  tmux -u new-session -d -s app -x 150 -y 60 'vimify 2>&1; sleep 60'
  wait_for 'apply everywhere' || return
  on_screen 'lazygit .*0\.69\.0 .*supported'
  on_screen 'lazysql .*0\.7\.0 .*supported'
  on_screen 'btop .*1\.3\.2 .*supported'
  on_screen 'gitui .*0\.28\.1 .*supported'
  on_screen 'stu .*0\.7\.6 .*supported'
  on_screen 'seeek .*0\.1\.1 .*supported'
  on_screen 'sofka .*0\.44\.1 .*supported'
  on_screen 'less .*supported'
  on_screen 'kitty .*0\.41\.1 .*supported'
  on_screen 'alacritty .*0\.15\.1 .*supported'
  close
}

test_lazysql_config_survives_apply_and_revert() {
  reset
  apply
  in_file "$LAZYSQL" "URL = '/home/dev/demo.db'"
  in_file "$LAZYSQL" 'keymap.Tree'
  revert
  cmp -s "$LAZYSQL" /tmp/lazysql.seed || fail 'not byte-identical after revert'
}

# lazysql refuses to start on a command or key name it does not know, so reaching the
# tree proves every mapping in the port is valid.
test_lazysql_honours_what_vimify_wrote() {
  reset
  mkdir -p ~/.config/vimify
  printf '[keys]\ndown = "m"\n' >"$REFERENCE"
  apply
  close
  tmux -u new-session -d -s app -x 150 -y 40 "$TRUECOLOR lazysql --no-telemetry; sleep 60"
  wait_for 'demo' || return
  tmux -u send-keys -t app Enter
  wait_for 'demo_db' || return
  tmux -u send-keys -t app Enter
  wait_for 'users' || return
  sleep 0.5
  screen -e | grep -aq "$BORDER" || fail 'border colour not on screen'
  row_colour=$ACCENT_BG
  local start
  start=$(selected_row)
  [ -n "$start" ] || fail 'accent colour not on the selected row'
  local next=$((start + 1))
  press m "$next"
  press k "$start"
  press Down "$next"
  press Up "$start"
  press j "$start"
}

# Both drop to 256 colours on tmux's own TERM, where #8caaee and lfk's default round
# to the same colour.
TRUECOLOR='TERM=xterm-256color'

# With no daemon in the image, lazydocker draws its panels but reopens an error popup
# on every retry, hiding the selection. Dismiss it until the selection shows.
test_lazydocker_shows_the_palette() {
  reset
  apply
  close
  tmux -u new-session -d -s app -x 150 -y 40 "$TRUECOLOR lazydocker; sleep 60"
  local tries=50
  until screen -e | grep -aq "$SELECTION"; do
    tries=$((tries - 1))
    if [ "$tries" = 0 ]; then
      fail 'selection colour not on screen'
      return
    fi
    if screen | grep -q 'y/enter: yes'; then
      tmux -u send-keys -t app y
    fi
    sleep 0.2
  done
  screen -e | grep -aq "$ACCENT" || fail 'accent colour not on screen'
  screen -e | grep -aq "$BORDER" || fail 'border colour not on screen'
}

test_lfk_shows_its_catppuccin_colorscheme() {
  reset
  apply
  close
  tmux -u new-session -d -s app -x 150 -y 40 "$TRUECOLOR lfk --demo; sleep 60"
  wait_for 'DEMO' || return
  sleep 2
  screen -e | grep -aq "$ACCENT" || fail 'accent colour not on screen'
  screen -e | grep -aq '48;2;140;170;238' || fail 'selected row not in the accent colour'
  # Its default, tokyonight.
  ! screen -e | grep -aq '122;162;247' || fail 'default theme still on screen'
}

test_lfk_honours_what_vimify_wrote() {
  reset
  mkdir -p ~/.config/vimify
  printf '[keys]\ndown = "m"\n' >"$REFERENCE"
  apply
  close
  in_file ~/.config/lfk/config.yaml 'diff: D'
  tmux -u new-session -d -s app -x 150 -y 40 "$TRUECOLOR lfk --demo; sleep 60"
  wait_for 'DEMO' || return
  sleep 2
  # The demo opens on a one-entry context list; l enters it.
  tmux -u send-keys -t app l
  wait_for 'Monitoring' || return
  sleep 1
  row_colour=$ACCENT_BG
  # Row 1 is lfk's title bar, also in the accent colour.
  min_row=2
  local start
  start=$(selected_row)
  [ -n "$start" ] || fail 'accent colour not on the selected row'
  local next=$((start + 1))
  press m "$next"
  press k "$start"
  press Down "$next"
  press Up "$start"
  press j "$start"
  min_row=1
}

# Bound to a key lazysql leaves free, so only the config can make it quit.
test_lazysql_quits_on_the_reference_key() {
  reset
  mkdir -p ~/.config/vimify
  printf '[keys]\nquit = "Q"\n' >"$REFERENCE"
  apply
  close
  tmux -u new-session -d -s app -x 150 -y 40 "lazysql --no-telemetry; echo EXIT=\$?; sleep 60"
  wait_for 'demo' || return
  tmux -u send-keys -t app q
  sleep 0.7
  off_screen 'Exit LazySQL'
  off_screen 'EXIT='
  tmux -u send-keys -t app Q
  sleep 0.7
  screen | grep -qE 'Exit LazySQL|EXIT=' || fail 'Q did not quit'
  close
}

test_every_file_of_a_tool_is_applied_and_reverted() {
  reset
  mkdir -p ~/.config/yazi
  printf '# mine\n[mgr]\nscrolloff = 5\n' >~/.config/yazi/theme.toml
  cp ~/.config/yazi/theme.toml /tmp/original
  confirm
  on_screen 'apply .*yazi'
  on_screen 'yazi/keymap.toml'
  on_screen 'yazi/theme.toml'
  accept
  in_file ~/.config/yazi/keymap.toml 'run = "arrow next"'
  in_file ~/.config/yazi/theme.toml '#8caaee'
  is_original ~/.config/yazi/theme.toml.bak
  absent ~/.config/yazi/keymap.toml.bak
  revert
  absent ~/.config/yazi/keymap.toml
  is_original ~/.config/yazi/theme.toml
}

test_yazi_honours_what_vimify_wrote() {
  reset
  mkdir -p ~/.config/vimify /tmp/yazi-demo/one /tmp/yazi-demo/two
  printf '[keys]\ndown = "m"\n' >"$REFERENCE"
  apply
  close
  tmux -u new-session -d -s app -x 150 -y 40 "$TRUECOLOR yazi /tmp/yazi-demo; sleep 60"
  wait_for 'two' || return
  sleep 1
  # Catppuccin's yazi theme marks the current row in the accent.
  local selected=$ACCENT_BG
  screen -e | grep -a "$selected" | grep -aq one || fail 'first row not in the selection colour'
  screen -e | grep -aq "$ACCENT" || fail 'accent colour not on screen'
  tmux -u send-keys -t app m
  sleep 0.5
  screen -e | grep -a "$selected" | grep -aq two || fail 'the rebound key did not move'
  # yazi's own key survives.
  tmux -u send-keys -t app k
  sleep 0.5
  tmux -u send-keys -t app j
  sleep 0.5
  screen -e | grep -a "$selected" | grep -aq two || fail "yazi's own j stopped working"
}

test_btop_shows_the_catppuccin_theme() {
  reset
  apply
  close
  in_file ~/.config/btop/btop.conf 'vim_keys = True'
  tmux -u new-session -d -s app -x 150 -y 40 "$TRUECOLOR btop; sleep 60"
  wait_for 'proc' || return
  sleep 2
  screen -e | grep -aq "$ACCENT" || fail 'accent colour not on screen'
  # The theme's cpu box, in mauve.
  screen -e | grep -aq '38;2;202;158;230' || fail 'cpu box colour not on screen'
  screen -e | grep -aq "$BASE_BG" || fail 'base background not on screen'
  # Vim mode: the process list follows j.
  tmux -u send-keys -t app j
  sleep 1
  # The theme's selection, surface1.
  screen -e | grep -aq '48;2;81;87;109' || fail 'selection colour not on screen'
  tmux -u send-keys -t app q
  sleep 1
  # btop rewrites its config on exit: that is not a manual edit.
  in_file ~/.config/btop/btop.conf 'color_theme = "vimify"'
  confirm
  on_screen 'current .*btop'
  close
}

test_bat_uses_the_catppuccin_theme() {
  reset
  mkdir -p ~/.config/bat
  printf -- '--theme=TwoDark\n--paging=never\n' >~/.config/bat/config
  cp ~/.config/bat/config /tmp/original
  apply
  in_file ~/.config/bat/config '--theme="vimify"'
  [ "$(grep -c -- --theme ~/.config/bat/config)" = 1 ] || fail 'the old --theme is still in the bat config'
  printf 'fn main() {}\n' >/tmp/demo.rs
  local out
  out=$(batcat --color=always --decorations=never /tmp/demo.rs 2>&1)
  # Frappe's mauve on the keyword.
  case "$out" in
    *'38;2;202;158;230mfn'*) ;;
    *) fail "bat does not colour with the vimify theme: $out" ;;
  esac
  revert
  is_original ~/.config/bat/config
  [ ! -e ~/.config/bat/themes/vimify.tmTheme ] || fail 'the vimify theme is still there'
  batcat --list-themes --color=never | grep -qx vimify && fail 'the bat cache still has the vimify theme'
  return 0
}

test_less_honours_what_vimify_wrote() {
  reset
  mkdir -p ~/.config/vimify
  # less binds K to back-line, so only the config can make it jump to the end.
  printf '[keys]\ndown = "m"\nbottom = "K"\n' >"$REFERENCE"
  apply
  in_file ~/.config/lesskey 'm forw-line'
  for i in $(seq -w 1 99); do printf 'line%s %0300d\n' "$i" 0; done >/tmp/long.txt
  # Chopped: on a wrapped long line, a line move stops mid-line.
  tmux -u new-session -d -s app -x 80 -y 10 'less -S /tmp/long.txt; echo EXIT=$?; sleep 60'
  wait_for '^line01' || return
  tmux -u send-keys -t app m
  wait_for '^line02' || return
  # less's own j survives.
  tmux -u send-keys -t app j
  wait_for '^line03' || return
  tmux -u send-keys -t app l
  wait_for '^0000' || return
  # h scrolls back instead of opening help.
  tmux -u send-keys -t app h
  wait_for '^line03' || return
  off_screen 'SUMMARY OF LESS COMMANDS'
  tmux -u send-keys -t app K
  wait_for '^line99' || return
  tmux -u send-keys -t app g
  wait_for '^line01' || return
  tmux -u send-keys -t app q
  wait_for 'EXIT=0'
  close
  revert
  absent ~/.config/lesskey
}

test_terminals_get_the_catppuccin_theme() {
  reset
  mkdir -p ~/.config/kitty ~/.config/alacritty
  printf 'font_size 12.0\n' >~/.config/kitty/kitty.conf
  printf '[font]\nsize = 12.0\n' >~/.config/alacritty/alacritty.toml
  cp ~/.config/kitty/kitty.conf /tmp/kitty.original
  cp ~/.config/alacritty/alacritty.toml /tmp/alacritty.original
  apply
  in_file ~/.config/kitty/kitty.conf 'background  *#303446'
  in_file ~/.config/kitty/kitty.conf 'color6  *#81c8be'
  in_file ~/.config/alacritty/alacritty.toml 'import = \["~/.config/alacritty/vimify.toml"\]'
  in_file ~/.config/alacritty/vimify.toml 'cyan = "#81c8be"'
  revert
  absent ~/.config/alacritty/vimify.toml
  cmp -s ~/.config/kitty/kitty.conf /tmp/kitty.original || fail 'kitty.conf not restored'
  cmp -s ~/.config/alacritty/alacritty.toml /tmp/alacritty.original ||
    fail 'alacritty.toml not restored'
}

test_gitui_honours_what_vimify_wrote() {
  reset
  mkdir -p ~/.config/vimify
  printf '[keys]\nquit = "Q"\n' >"$REFERENCE"
  apply
  close
  tmux -u new-session -d -s app -x 150 -y 40 -c ~/git-repo 'gitui; echo EXIT=$?; sleep 60'
  wait_for 'Unstaged Changes' || return
  # h is left, so help moved to ?.
  tmux -u send-keys -t app h
  sleep 0.7
  off_screen 'Help: all commands'
  tmux -u send-keys -t app '?'
  wait_for 'Help: all commands' || return
  tmux -u send-keys -t app Escape
  sleep 0.5
  # q no longer quits; the rebound Q does.
  tmux -u send-keys -t app q
  sleep 0.7
  off_screen 'EXIT='
  tmux -u send-keys -t app Q
  wait_for 'EXIT=0' || return
  close
  revert
  absent ~/.config/gitui/key_bindings.ron
}

test_gitui_discards_on_the_delete_key() {
  reset
  apply
  close
  tmux -u new-session -d -s app -x 150 -y 40 -c ~/git-repo 'gitui; sleep 60'
  wait_for 'Unstaged Changes' || return
  tmux -u send-keys -t app d
  wait_for 'confirm file reset' || return
  # Cancelled: the README change stays.
  tmux -u send-keys -t app Escape
  sleep 0.5
  off_screen 'confirm file reset'
  close
  grep -q 'Work in progress' ~/git-repo/README.md || fail 'README change lost'
}

# stu refuses to start on a key it cannot parse, and its help lists every binding.
test_stu_honours_what_vimify_wrote() {
  reset
  mkdir -p ~/.config/vimify
  printf '[keys]\ndown = "<C-n>"\n' >"$REFERENCE"
  apply
  in_file ~/.stu/keybindings.toml 'down = \["ctrl-n"\]'
  close
  python3 /usr/local/bin/sandbox-fake-s3 9555 &
  local s3=$!
  tmux -u new-session -d -s app -x 150 -y 40 \
    'stu --endpoint-url http://127.0.0.1:9555 --path-style always --no-sign-request; sleep 60'
  wait_for '1 / 2' || { kill "$s3"; return; }
  tmux -u send-keys -t app C-n
  wait_for '2 / 2'
  tmux -u send-keys -t app y
  wait_for 's3://beta/'
  tmux -u send-keys -t app Escape
  # stu's own help key survives.
  tmux -u send-keys -t app '?'
  wait_for 'Ctrl-n>: Select next item'
  on_screen '<y>: Open copy dialog'
  close
  kill "$s3"
  revert
  absent ~/.stu/keybindings.toml
}

# seeek notes a key it rejects and keeps its default, so the status bar proves the remap.
test_seeek_honours_what_vimify_wrote() {
  reset
  mkdir -p ~/.config/vimify
  printf '[keys]\nyank = "<C-y>"\n' >"$REFERENCE"
  apply
  in_file ~/.config/seeek/config.toml 'yank = "ctrl-y"'
  in_file ~/.config/seeek/config.toml 'theme = "catppuccin-frappe"'
  close
  python3 /usr/local/bin/sandbox-fake-s3 9556 &
  local s3=$!
  tmux -u new-session -d -s app -x 150 -y 40 \
    "$TRUECOLOR seeek --endpoint http://127.0.0.1:9556 --anonymous; sleep 60"
  wait_for '1/2' || { kill "$s3"; return; }
  on_screen 'ctrl-y copy URI'
  screen -e | grep -aq "$BASE_BG" || fail 'base background not on screen'
  # seeek's own keys survive.
  tmux -u send-keys -t app j
  wait_for '2/2'
  close
  kill "$s3"
  revert
  absent ~/.config/seeek/config.toml
}

# sofka keeps its default keymap when it rejects one, so help listing alt-d for delete
# proves it took vimify's keys. An unreachable context needs no cluster.
test_sofka_honours_what_vimify_wrote() {
  reset
  mkdir -p ~/.config/vimify
  printf '[keys]\ndown = "<C-n>"\n' >"$REFERENCE"
  apply
  local file=~/.config/sofka/conf.d/vimify.toml
  in_file "$file" 'down = \["ctrl-n", "down"\]'
  in_file "$file" 'name = "catppuccin-frappe"'
  close
  printf 'apiVersion: v1\nkind: Config\nclusters: [{name: off, cluster: {server: "https://127.0.0.1:9"}}]\ncontexts: [{name: off, context: {cluster: off, user: off}}]\ncurrent-context: off\nusers: [{name: off, user: {token: x}}]\n' >/tmp/off.kubeconfig
  tmux -u new-session -d -s app -x 150 -y 40 \
    "$TRUECOLOR sofka --kubeconfig /tmp/off.kubeconfig; sleep 60"
  wait_for 'cannot connect' || return
  tmux -u send-keys -t app Escape
  sleep 0.5
  tmux -u send-keys -t app '?'
  wait_for 'Help' || return
  on_screen 'alt-d .*delete'
  # sofka's own arrow key survives.
  on_screen 'ctrl-n / down .*down'
  close
  revert
  absent "$file"
}

test_k9s_loads_the_skin() {
  reset
  apply
  in_file ~/.config/k9s/config.yaml 'skin: vimify'
  exists ~/.config/k9s/skins/vimify.yaml
  close
  tmux -u new-session -d -s app -x 150 -y 40 "$TRUECOLOR k9s; sleep 60"
  sleep 3
  screen -e | grep -aq "$ACCENT" || {
    fail 'accent colour not on screen'
    screen | sed 's/^/    | /'
  }
}

test_lazydb_shows_its_catppuccin_theme() {
  reset
  apply
  close
  in_file ~/.config/lazydb/config.toml 'theme = "catppuccin-frappe"'
  tmux -u new-session -d -s app -x 150 -y 40 "$TRUECOLOR COLORTERM=truecolor lazydb; sleep 60"
  wait_for 'No connection' || return
  sleep 1
  screen -e | grep -aq "$BASE_BG" || fail 'base background not on screen'
}

# Catppuccin is built in; another theme is the palette, in a theme file of its own.
test_wingmux_takes_the_palette_theme_and_drops_it() {
  reset
  mkdir -p ~/.config/vimify /tmp/wing-demo
  git -C /tmp/wing-demo init -q
  printf 'theme = "solarized-dark"\n' >"$REFERENCE"
  apply
  close
  in_file ~/.config/wingmux/config.toml 'theme = "vimify"'
  tmux -u new-session -d -s app -x 150 -y 40 -c /tmp/wing-demo "$TRUECOLOR COLORTERM=truecolor wingmux; sleep 60"
  wait_for 'Repositories' || return
  sleep 1
  # #002b36.
  screen -e | grep -aq '48;2;0;43;54' || fail 'palette background not on screen'
  close
  printf 'theme = "catppuccin-frappe"\n' >"$REFERENCE"
  apply
  in_file ~/.config/wingmux/config.toml 'theme = "catppuccin-frappe"'
  absent ~/.config/wingmux/themes/vimify.toml
  confirm
  on_screen 'current .*wingmux'
  close
}

# Starts nvim on a Rust file under the given theme, after applying it.
nvim_with_theme() {
  mkdir -p ~/.config/vimify
  printf 'theme = "%s"\n' "$1" >"$REFERENCE"
  apply
  close
  printf 'fn main() {}\n' >/tmp/demo.rs
  tmux -u new-session -d -s app -x 150 -y 40 "$TRUECOLOR nvim /tmp/demo.rs; sleep 60"
  wait_for 'fn' || return
  sleep 1
}

test_nvim_loads_the_catppuccin_plugin_over_the_users_colorscheme() {
  reset
  mkdir -p ~/.config/nvim ~/.local/share/nvim/site/pack/e2e/start
  cp -R /opt/catppuccin-nvim ~/.local/share/nvim/site/pack/e2e/start/catppuccin
  printf 'vim.cmd.colorscheme("habamax")\n' >~/.config/nvim/init.lua
  cp ~/.config/nvim/init.lua /tmp/original
  nvim_with_theme catppuccin-frappe || return
  screen -e | grep -aq "$BASE_BG" || fail 'frappe background not on screen'
  tmux -u send-keys -t app ':echo g:colors_name' Enter
  wait_for '^catppuccin' || return
  nvim_with_theme catppuccin-latte || return
  # #eff1f5.
  screen -e | grep -aq '48;2;239;241;245' || fail 'latte background not on screen'
  close
  is_original ~/.config/nvim/init.lua
  revert
  is_original ~/.config/nvim/init.lua
  absent ~/.config/nvim/after/plugin/vimify-load.lua
  absent ~/.config/nvim/colors/vimify.lua
  absent ~/.config/nvim/colors/vimify-palette.vim
  absent ~/.config/nvim/lua/plugins/vimify-lazyvim.lua
}

test_nvim_takes_the_palette_without_the_plugin() {
  reset
  nvim_with_theme catppuccin-frappe || return
  screen -e | grep -aq "$BASE_BG" || fail 'frappe background not on screen'
  nvim_with_theme solarized-light || return
  # #fdf6e3.
  screen -e | grep -aq '48;2;253;246;227' || fail 'palette background not on screen'
  tmux -u send-keys -t app ':echo &background g:colors_name' Enter
  wait_for '^light vimify' || return
}

tests=$(declare -F | awk '{print $3}' | grep '^test_')
for test in $tests; do
  current=$test
  before=$failures
  "$test"
  [ "$failures" = "$before" ] && echo "ok $test"
done
close

echo "$(echo "$tests" | wc -l) tests, $failures failures"
[ "$failures" = 0 ]
