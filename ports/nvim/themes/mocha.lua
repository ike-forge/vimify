-- require, not :colorscheme: lazy.nvim does not load a plugin from inside a colorscheme.
local ok, catppuccin = pcall(require, "catppuccin")
if not (ok and pcall(catppuccin.load, "mocha")) then
  vim.cmd.runtime("colors/vimify-palette.vim")
end
