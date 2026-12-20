use ratatui::Frame;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::Rect;
use ratatui::style::Stylize;
use ratatui::widgets::{ListItem, ListState};

use super::config::{self, ConfigSection};
use super::select::SelectSection;
use super::{Button, cursor_list, header, hint};

/// Cursor rows: the config, then the tools.
const CONFIG: usize = 0;
const TOOLS: usize = CONFIG + config::ROWS;

/// List items around the sections: the config heading, then a blank line and the tools
/// heading.
const CONFIG_ITEM: usize = 1;
const TOOLS_ITEM: usize = CONFIG_ITEM + config::ROWS + 2;

const BUTTONS: [Button; 3] = [
    Button('a', "Apply config"),
    Button('r', "Reset config to defaults"),
    Button('q', "Quit without saving"),
];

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
            cursor: CONFIG,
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
        match key {
            KeyCode::Char('a') => return true,
            KeyCode::Char('r') => self.config.reset(),
            KeyCode::Char('j') | KeyCode::Down => self.cursor = (self.cursor + 1).min(last),
            KeyCode::Char('k') | KeyCode::Up => self.cursor = self.cursor.saturating_sub(1),
            KeyCode::Tab => self.cursor = if self.cursor < TOOLS { TOOLS } else { CONFIG },
            KeyCode::Char('g') | KeyCode::Home => self.cursor = CONFIG,
            KeyCode::Char('G') | KeyCode::End => self.cursor = last,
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

    fn item_index(&self) -> usize {
        match self.cursor {
            c if c < TOOLS => CONFIG_ITEM + c - CONFIG,
            c => TOOLS_ITEM + SelectSection::item_index(c - TOOLS),
        }
    }

    pub fn render(&self, frame: &mut Frame) {
        let body = header(frame, "", &BUTTONS);
        let list = hint(frame, body, self.hint());

        let items = [
            vec![ListItem::new("config".bold())],
            self.config.items(),
            vec![ListItem::new(""), ListItem::new("tools".bold())],
            self.tools.items(),
        ]
        .concat();
        let index = self.item_index();
        let mut state = ListState::default().with_selected(Some(index));
        frame.render_stateful_widget(cursor_list(items).scroll_padding(2), list, &mut state);

        let y = list.y + index.saturating_sub(state.offset()) as u16;
        let row = Rect { y, ..list };
        self.config.render_modal(frame, row);
        self.tools.render_modal(frame, row);
    }

    fn hint(&self) -> &'static str {
        if self.config.editing() {
            return "enter accept  esc cancel";
        }
        if self.cursor < TOOLS {
            "j/k move  enter edit  tab tools"
        } else {
            "j/k move  space toggle  i details  tab config"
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
    fn a_confirms_from_any_row_and_enter_never_does() {
        let mut s = screen(&["a"]);
        assert!(press(&mut s, "a"));
        assert!(!press(&mut s, "\tG\n"));
        assert!(press(&mut s, "a"));
    }

    #[test]
    fn buttons_show_their_keys_above_the_config() {
        let s = screen(&["a"]);
        let shown = draw(100, 30, |f| s.render(f));
        assert!(
            shown.contains(
                " a  Apply config    r  Reset config to defaults    q  Quit without saving "
            ),
            "{shown}"
        );
        assert!(shown.find("Apply config").unwrap() < shown.find("theme").unwrap());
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
        for want in [TOOLS, CONFIG] {
            press(&mut s, "\t");
            assert_eq!(s.cursor, want);
        }
    }

    #[test]
    fn cursor_stays_in_bounds() {
        let mut s = screen(&["a"]);
        press(&mut s, "kkk");
        assert_eq!(s.cursor, CONFIG);
        press(&mut s, "Gjj");
        assert_eq!(s.cursor, TOOLS + 3);
    }

    #[test]
    fn the_cursor_line_matches_every_row() {
        let mut s = screen(&["a", "b"]);
        for want in ["theme", "left", "down"] {
            let shown = draw(80, 60, |f| s.render(f));
            assert!(shown.contains(&format!("› {want}")), "{shown}");
            press(&mut s, "j");
        }
        press(&mut s, "g\t");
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
        press(&mut s, "j\njj qar");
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
        assert!(!press(&mut s, "r"));
        assert_eq!(s.config.changes(), ["theme"]);
        assert!(s.tools.everywhere());
    }

    #[test]
    fn the_theme_picker_lists_every_theme() {
        let mut s = screen(&["a"]);
        press(&mut s, "\n");
        let shown = draw(80, 24, |f| s.render(f));
        for name in palette::names() {
            assert!(shown.contains(name), "{name} missing from\n{shown}");
        }
    }

    #[test]
    fn info_opens_on_a_tool_and_any_key_closes_it() {
        let mut s = screen(&["a"]);
        press(&mut s, "i\ti");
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
