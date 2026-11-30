" With a colorscheme active, setting 'background' reloads it.
unlet! g:colors_name
let s:base = '#303446'
let s:luma = 299 * str2nr(s:base[1:2], 16) + 587 * str2nr(s:base[3:4], 16) + 114 * str2nr(s:base[5:6], 16)
let &background = s:luma > 127500 ? 'light' : 'dark'
set termguicolors
hi clear
let g:colors_name = 'vimify'

hi Normal guifg=#c6d0f5 guibg=#303446 gui=NONE
hi NormalFloat guifg=#c6d0f5 guibg=#292c3c gui=NONE
hi FloatBorder guifg=#8caaee guibg=#292c3c gui=NONE
hi FloatTitle guifg=#8caaee guibg=#292c3c gui=bold
hi Pmenu guifg=#c6d0f5 guibg=#292c3c gui=NONE
hi PmenuSel guifg=#c6d0f5 guibg=#414559 gui=bold
hi PmenuSbar guifg=NONE guibg=#292c3c gui=NONE
hi PmenuThumb guifg=NONE guibg=#51576d gui=NONE
hi Cursor guifg=#303446 guibg=#c6d0f5 gui=NONE
hi CursorLine guifg=NONE guibg=#292c3c gui=NONE
hi CursorColumn guifg=NONE guibg=#292c3c gui=NONE
hi ColorColumn guifg=NONE guibg=#292c3c gui=NONE
hi LineNr guifg=#737994 guibg=NONE gui=NONE
hi CursorLineNr guifg=#8caaee guibg=NONE gui=bold
hi SignColumn guifg=#737994 guibg=NONE gui=NONE
hi FoldColumn guifg=#737994 guibg=NONE gui=NONE
hi Folded guifg=#737994 guibg=#292c3c gui=NONE
hi Visual guifg=NONE guibg=#414559 gui=NONE
hi Search guifg=#303446 guibg=#e5c890 gui=NONE
hi CurSearch guifg=#303446 guibg=#8caaee gui=NONE
hi IncSearch guifg=#303446 guibg=#8caaee gui=NONE
hi MatchParen guifg=#8caaee guibg=#414559 gui=bold
hi StatusLine guifg=#c6d0f5 guibg=#292c3c gui=NONE
hi StatusLineNC guifg=#737994 guibg=#292c3c gui=NONE
hi TabLine guifg=#737994 guibg=#292c3c gui=NONE
hi TabLineSel guifg=#c6d0f5 guibg=#414559 gui=bold
hi TabLineFill guifg=NONE guibg=#292c3c gui=NONE
hi WinSeparator guifg=#51576d guibg=NONE gui=NONE
hi WinBar guifg=#c6d0f5 guibg=NONE gui=bold
hi WinBarNC guifg=#737994 guibg=NONE gui=NONE
hi NonText guifg=#51576d guibg=NONE gui=NONE
hi Whitespace guifg=#51576d guibg=NONE gui=NONE
hi EndOfBuffer guifg=#51576d guibg=NONE gui=NONE
hi SpecialKey guifg=#737994 guibg=NONE gui=NONE
hi Conceal guifg=#737994 guibg=NONE gui=NONE
hi Directory guifg=#8caaee guibg=NONE gui=NONE
hi Title guifg=#8caaee guibg=NONE gui=bold
hi QuickFixLine guifg=NONE guibg=#414559 gui=NONE
hi ErrorMsg guifg=#e78284 guibg=NONE gui=NONE
hi WarningMsg guifg=#e5c890 guibg=NONE gui=NONE
hi ModeMsg guifg=#c6d0f5 guibg=NONE gui=bold
hi MoreMsg guifg=#81c8be guibg=NONE gui=NONE
hi Question guifg=#81c8be guibg=NONE gui=NONE
hi Comment guifg=#737994 guibg=NONE gui=italic
hi Constant guifg=#e5c890 guibg=NONE gui=NONE
hi String guifg=#a6d189 guibg=NONE gui=NONE
hi Identifier guifg=#c6d0f5 guibg=NONE gui=NONE
hi Function guifg=#8caaee guibg=NONE gui=NONE
hi Statement guifg=#ca9ee6 guibg=NONE gui=NONE
hi Operator guifg=#81c8be guibg=NONE gui=NONE
hi PreProc guifg=#ca9ee6 guibg=NONE gui=NONE
hi Type guifg=#e5c890 guibg=NONE gui=NONE
hi Special guifg=#81c8be guibg=NONE gui=NONE
hi Delimiter guifg=#c6d0f5 guibg=NONE gui=NONE
hi Underlined guifg=#8caaee guibg=NONE gui=underline
hi Error guifg=#e78284 guibg=NONE gui=NONE
hi Todo guifg=#303446 guibg=#e5c890 gui=bold
hi Added guifg=#a6d189 guibg=NONE gui=NONE
hi Changed guifg=#e5c890 guibg=NONE gui=NONE
hi Removed guifg=#e78284 guibg=NONE gui=NONE
hi DiffAdd guifg=#a6d189 guibg=#292c3c gui=NONE
hi DiffChange guifg=NONE guibg=#292c3c gui=NONE
hi DiffDelete guifg=#e78284 guibg=#292c3c gui=NONE
hi DiffText guifg=#e5c890 guibg=#414559 gui=NONE
hi DiagnosticError guifg=#e78284 guibg=NONE gui=NONE
hi DiagnosticWarn guifg=#e5c890 guibg=NONE gui=NONE
hi DiagnosticInfo guifg=#81c8be guibg=NONE gui=NONE
hi DiagnosticHint guifg=#8caaee guibg=NONE gui=NONE
hi DiagnosticOk guifg=#a6d189 guibg=NONE gui=NONE
hi DiagnosticUnderlineError guisp=#e78284 gui=undercurl
hi DiagnosticUnderlineWarn guisp=#e5c890 gui=undercurl
hi DiagnosticUnderlineInfo guisp=#81c8be gui=undercurl
hi DiagnosticUnderlineHint guisp=#8caaee gui=undercurl
hi DiagnosticUnderlineOk guisp=#a6d189 gui=undercurl
hi SpellBad guifg=NONE guibg=NONE guisp=#e78284 gui=undercurl
hi SpellCap guifg=NONE guibg=NONE guisp=#e5c890 gui=undercurl
hi SpellLocal guifg=NONE guibg=NONE guisp=#81c8be gui=undercurl
hi SpellRare guifg=NONE guibg=NONE guisp=#ca9ee6 gui=undercurl
hi! link @variable Identifier
let g:terminal_color_0 = '#51576d'
let g:terminal_color_1 = '#e78284'
let g:terminal_color_2 = '#a6d189'
let g:terminal_color_3 = '#e5c890'
let g:terminal_color_4 = '#8caaee'
let g:terminal_color_5 = '#ca9ee6'
let g:terminal_color_6 = '#81c8be'
let g:terminal_color_7 = '#c6d0f5'
let g:terminal_color_8 = '#737994'
let g:terminal_color_9 = '#e78284'
let g:terminal_color_10 = '#a6d189'
let g:terminal_color_11 = '#e5c890'
let g:terminal_color_12 = '#8caaee'
let g:terminal_color_13 = '#ca9ee6'
let g:terminal_color_14 = '#81c8be'
let g:terminal_color_15 = '#c6d0f5'
