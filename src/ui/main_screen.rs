use ratatui::Frame;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::Stylize;
use ratatui::text::{Line, Span};
use ratatui::widgets::{ListItem, ListState};

use super::config::{self, ConfigSection};
use super::cursor_list;
use super::select::SelectSection;
use super::theme::Themed;

/// Cursor rows: the buttons, which share a line, then the config, then the tools.
const RESET: usize = 0;
const APPLY: usize = 1;
const CONFIG: usize = 2;
const TOOLS: usize = CONFIG + config::ROWS;

/// List items around the sections: the config heading, then a blank line and the tools
/// heading.
const CONFIG_ITEM: usize = 1;
const TOOLS_ITEM: usize = CONFIG_ITEM + config::ROWS + 2;

pub struct MainScreen {
    pub config: ConfigSection,
    pub tools: SelectSection,
    cursor: usize,
}

impl MainScreen {
    pub fn new(config: ConfigSection, tools: SelectSection) -> Self {
        Self {
            config,
            tools,
            cursor: APPLY,
        }
    }

    /// An input or modal takes every key, `q` and Esc included.
    pub fn captures_input(&self) -> bool {
        self.config.editing() || self.tools.captures_input()
    }

    /// Returns true on confirm.
    pub fn handle(&mut self, key: KeyCode) -> bool {
        if self.config.editing() {
            self.config.handle(key);
            return false;
        }
        if self.tools.captures_input() {
            self.tools.close_info();
            return false;
        }
        let last = TOOLS + self.tools.rows() - 1;
        let on_buttons = self.cursor < CONFIG;
        match key {
            KeyCode::Char('j') | KeyCode::Down if on_buttons => self.cursor = CONFIG,
            KeyCode::Char('j') | KeyCode::Down => self.cursor = (self.cursor + 1).min(last),
            KeyCode::Char('k') | KeyCode::Up if on_buttons => {}
            KeyCode::Char('k') | KeyCode::Up if self.cursor == CONFIG => self.cursor = APPLY,
            KeyCode::Char('k') | KeyCode::Up => self.cursor -= 1,
            KeyCode::Char('h') | KeyCode::Left if on_buttons => self.cursor = RESET,
            KeyCode::Char('l') | KeyCode::Right if on_buttons => self.cursor = APPLY,
            KeyCode::Tab => {
                self.cursor = match self.cursor {
                    RESET | APPLY => CONFIG,
                    c if c < TOOLS => TOOLS,
                    _ => APPLY,
                }
            }
            KeyCode::Char('g') | KeyCode::Home => self.cursor = APPLY,
            KeyCode::Char('G') | KeyCode::End => self.cursor = last,
            KeyCode::Enter if self.cursor == APPLY => return true,
            KeyCode::Enter if self.cursor == RESET => self.config.reset(),
            KeyCode::Enter if self.cursor < TOOLS => self.config.edit(self.cursor - CONFIG),
            KeyCode::Char(' ') | KeyCode::Enter if self.cursor >= TOOLS => {
                self.tools.toggle(self.cursor - TOOLS);
            }
            KeyCode::Char('i') if self.cursor >= TOOLS => {
                self.tools.show_info(self.cursor - TOOLS);
            }
            _ => {}
        }
        false
    }

    /// `None` on the buttons, which are outside the list.
    fn item_index(&self) -> Option<usize> {
        match self.cursor {
            RESET | APPLY => None,
            c if c < TOOLS => Some(CONFIG_ITEM + c - CONFIG),
            c => Some(TOOLS_ITEM + SelectSection::item_index(c - TOOLS)),
        }
    }

    pub fn render(&self, frame: &mut Frame) {
        let [title, buttons, list, footer] = Layout::vertical([
            Constraint::Length(2),
            Constraint::Length(2),
            Constraint::Fill(1),
            Constraint::Length(1),
        ])
        .margin(1)
        .areas(frame.area());

        let items = [
            vec![ListItem::new("config".bold())],
            self.config.items(),
            vec![ListItem::new(""), ListItem::new("tools".bold())],
            self.tools.items(),
        ]
        .concat();
        let index = self.item_index();
        let mut state = ListState::default().with_selected(index);
        let button_row = [
            self.button(RESET, "Reset config to defaults"),
            vec!["  ".into()],
            self.button(APPLY, "Apply config"),
        ]
        .concat();

        frame.render_widget("vimify".bold(), title);
        frame.render_widget(Line::from(button_row), buttons);
        frame.render_stateful_widget(cursor_list(items).scroll_padding(2), list, &mut state);
        frame.render_widget(Line::from(self.hint()).muted(), footer);

        let offset = state.offset();
        let y = list.y + index.unwrap_or(0).saturating_sub(offset) as u16;
        let row = Rect { y, ..list };
        self.config.render_modal(frame, row);
        self.tools.render_modal(frame, row);
    }

    fn button(&self, row: usize, label: &str) -> Vec<Span<'static>> {
        let label = format!(" {label} ").button();
        if self.cursor == row {
            vec!["› ".bold(), label.bold()]
        } else {
            vec!["  ".into(), label]
        }
    }

    fn hint(&self) -> &'static str {
        if self.config.editing() {
            return "enter accept  esc cancel";
        }
        match self.cursor {
            RESET | APPLY => "enter select  h/l switch  tab next section  q quit without saving",
            c if c < TOOLS => "enter edit  tab next section  q quit without saving",
            _ => "space toggle  i details  tab next section  q quit without saving",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette;
    use crate::port;
    use crate::reference::Reference;
    use crate::scan::Detection;
    use crate::ui::tests::draw;

    const PORT: &str = "schema = 1\nversion = \"1\"\nbinaries = []\n[[target]]\nformat = \"yaml\"\nstrategy = \"edit\"\nkey_notation = \"angle\"\npaths = [\"~/.config/c/config.yml\"]\n[target.keys]\na = \"down\"\n";

    fn screen(names: &[&str]) -> MainScreen {
        let ports: Vec<_> = names
            .iter()
            .map(|n| port::parse(n, PORT).unwrap())
            .collect();
        let found = names
            .iter()
            .map(|n| Detection {
                port: n.to_string(),
                path: format!("/bin/{n}").into(),
                version: None,
            })
            .collect();
        MainScreen::new(
            ConfigSection::new(Reference::default()),
            SelectSection::new(found, &ports, None),
        )
    }

    /// `\t` is Tab and `\n` is Enter. Returns whether the last key confirmed.
    fn press(s: &mut MainScreen, keys: &str) -> bool {
        keys.chars().fold(false, |_, c| {
            s.handle(match c {
                '\t' => KeyCode::Tab,
                '\n' => KeyCode::Enter,
                c => KeyCode::Char(c),
            })
        })
    }

    #[test]
    fn enter_confirms_only_on_apply() {
        let mut s = screen(&["a"]);
        assert!(press(&mut s, "\n"));
        assert!(!press(&mut s, "h\n"));
        assert!(!press(&mut s, "\t\t\n"));
        assert!(press(&mut s, "g\n"));
    }

    #[test]
    fn buttons_share_a_row_above_the_config() {
        let mut s = screen(&["a"]);
        let shown = draw(80, 30, |f| s.render(f));
        assert!(
            shown.contains("   Reset config to defaults   ›  Apply config "),
            "{shown}"
        );
        press(&mut s, "hj");
        assert_eq!(s.cursor, CONFIG);
        press(&mut s, "k");
        assert_eq!(s.cursor, APPLY);
    }

    #[test]
    fn the_config_is_above_the_tools() {
        let s = screen(&["a"]);
        let shown = draw(80, 40, |f| s.render(f));
        assert!(shown.find("theme").unwrap() < shown.find("apply everywhere").unwrap());
    }

    #[test]
    fn tab_cycles_the_sections() {
        let mut s = screen(&["a"]);
        for want in [CONFIG, TOOLS, APPLY] {
            press(&mut s, "\t");
            assert_eq!(s.cursor, want);
        }
    }

    #[test]
    fn cursor_stays_in_bounds() {
        let mut s = screen(&["a"]);
        press(&mut s, "kkk");
        assert_eq!(s.cursor, APPLY);
        press(&mut s, "Gjj");
        assert_eq!(s.cursor, TOOLS + 3);
    }

    #[test]
    fn the_cursor_line_matches_every_row() {
        let mut s = screen(&["a", "b"]);
        press(&mut s, "j");
        for want in ["theme", "left", "down"] {
            let shown = draw(80, 60, |f| s.render(f));
            assert!(shown.contains(&format!("› {want}")), "{shown}");
            press(&mut s, "j");
        }
        press(&mut s, "g\t\t");
        for want in [
            "(•) apply everywhere",
            "( ) select manually",
            "[ ] select none",
            "[x] a",
            "[x] b",
        ] {
            let shown = draw(80, 60, |f| s.render(f));
            assert!(shown.contains(&format!("› {want}")), "{shown}");
            press(&mut s, "j");
        }
    }

    #[test]
    fn scrolls_to_the_last_tool() {
        let mut s = screen(&["a", "b", "c"]);
        press(&mut s, "G");
        let shown = draw(80, 16, |f| s.render(f));
        assert!(shown.contains("› [x] c"), "{shown}");
        assert!(shown.contains("Apply config"), "{shown}");
    }

    #[test]
    fn typing_does_not_move_the_cursor_or_toggle() {
        let mut s = screen(&["a"]);
        press(&mut s, "jj\njj q");
        assert!(s.captures_input());
        assert_eq!(s.cursor, CONFIG + 1);
    }

    #[test]
    fn reset_is_an_edit_of_the_config_only() {
        let mut s = screen(&["a"]);
        s.config = ConfigSection::new(Reference {
            theme: "solarized-dark".into(),
            ..Reference::default()
        });
        assert!(!press(&mut s, "h\n"));
        assert_eq!(s.config.changes(), ["theme"]);
        assert!(s.tools.everywhere());
    }

    #[test]
    fn the_theme_picker_lists_every_theme() {
        let mut s = screen(&["a"]);
        press(&mut s, "j\n");
        let shown = draw(80, 24, |f| s.render(f));
        for name in palette::names() {
            assert!(shown.contains(name), "{name} missing from\n{shown}");
        }
    }

    #[test]
    fn info_opens_on_a_tool_and_any_key_closes_it() {
        let mut s = screen(&["a"]);
        press(&mut s, "i\ti\ti");
        assert!(!s.captures_input());
        press(&mut s, "Gi");
        let shown = draw(80, 16, |f| s.render(f));
        assert!(shown.contains("any key closes"), "{shown}");
        press(&mut s, " ");
        assert!(!s.captures_input());
        assert_eq!(s.tools.selection().selected, ["a"]);
    }

    #[test]
    fn config_is_shown_without_any_tool() {
        let mut s = screen(&[]);
        press(&mut s, "G ");
        let shown = draw(80, 40, |f| s.render(f));
        assert!(shown.contains("theme"), "{shown}");
    }
}
