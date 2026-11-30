local spec = vim.empty_dict()
spec[1] = "LazyVim/LazyVim"
spec.optional = true
spec.opts = function(_, opts)
  opts.colorscheme = "vimify"
end
return spec
