use ratatui::Frame;
use ratatui::crossterm::event::KeyCode;
use ratatui::text::{Line, Span};
use ratatui::widgets::{ListItem, ListState};

use super::theme::Themed;
use super::{Button, cursor_list, header, hint, row};
use crate::paths;
use crate::state::State;

/// Rows above the tools: `select all`, `select none`.
const ACTIONS: usize = 2;

struct Tool {
    name: String,
    path: String,
    checked: bool,
}

/// Applied tools, all unchecked: a check marks a tool for revert.
pub struct RollbackScreen {
    tools: Vec<Tool>,
    cursor: usize,
}

impl RollbackScreen {
    pub fn new(state: &State) -> Self {
        let tools = state
            .tools
            .iter()
            .map(|(name, applied)| Tool {
                name: name.clone(),
                path: applied
                    .files
                    .first()
                    .map(|f| paths::display(&f.path))
                    .unwrap_or_default(),
                checked: false,
            })
            .collect();
        Self { tools, cursor: 0 }
    }

    pub fn checked(&self) -> Vec<String> {
        self.tools
            .iter()
            .filter(|t| t.checked)
            .map(|t| t.name.clone())
            .collect()
    }

    /// Returns true on confirm.
    pub fn handle(&mut self, key: KeyCode) -> bool {
        let last = ACTIONS + self.tools.len() - 1;
        match key {
            KeyCode::Char('r') => return true,
            KeyCode::Char('j') | KeyCode::Down => self.cursor = (self.cursor + 1).min(last),
            KeyCode::Char('k') | KeyCode::Up => self.cursor = self.cursor.saturating_sub(1),
            KeyCode::Char('g') | KeyCode::Home => self.cursor = 0,
            KeyCode::Char('G') | KeyCode::End => self.cursor = last,
            KeyCode::Char(' ') | KeyCode::Enter => match self.cursor {
                0 => self.set_all(true),
                1 => self.set_all(false),
                i => self.tools[i - ACTIONS].checked ^= true,
            },
            _ => {}
        }
        false
    }

    fn set_all(&mut self, checked: bool) {
        for tool in &mut self.tools {
            tool.checked = checked;
        }
    }

    pub fn render(&self, frame: &mut Frame) {
        let body = header(
            frame,
            "rollback",
            &[Button('r', "Revert marked"), Button('q', "Quit")],
        );
        let list = hint(frame, body, "j/k move  space mark for revert");

        let width = self.tools.iter().map(|t| t.name.len()).max().unwrap_or(0);
        let all = self.tools.iter().all(|t| t.checked);
        let none = !self.tools.iter().any(|t| t.checked);
        let items = [
            row(all, vec!["select all".into()]),
            row(none, vec!["select none".into()]),
            ListItem::new(Line::from("─".repeat(width.max("select none".len()) + 4)).muted()),
        ]
        .into_iter()
        .chain(self.tools.iter().map(|tool| {
            row(
                tool.checked,
                vec![
                    Span::from(format!("{:width$}  ", tool.name)),
                    Span::from(tool.path.clone()).muted(),
                ],
            )
        }));
        // The separator occupies a list index but is not selectable.
        let index = if self.cursor < ACTIONS {
            self.cursor
        } else {
            self.cursor + 1
        };
        let mut state = ListState::default().with_selected(Some(index));
        frame.render_stateful_widget(cursor_list(items.collect()), list, &mut state);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::Applied;
    use crate::ui::tests::draw;

    fn screen(names: &[&str]) -> RollbackScreen {
        let mut state = State::default();
        for name in names {
            state.tools.insert(
                name.to_string(),
                Applied {
                    port_version: "1".into(),
                    reference_hash: String::new(),
                    files: Vec::new(),
                },
            );
        }
        RollbackScreen::new(&state)
    }

    fn press(s: &mut RollbackScreen, keys: &str) {
        for c in keys.chars() {
            s.handle(KeyCode::Char(c));
        }
    }

    #[test]
    fn tools_start_unchecked() {
        let s = screen(&["a", "b"]);
        assert!(s.checked().is_empty());
    }

    #[test]
    fn space_marks_a_tool() {
        let mut s = screen(&["a", "b"]);
        press(&mut s, "G ");
        assert_eq!(s.checked(), ["b"]);
    }

    #[test]
    fn select_all_then_none() {
        let mut s = screen(&["a", "b"]);
        press(&mut s, " ");
        assert_eq!(s.checked(), ["a", "b"]);
        press(&mut s, "j ");
        assert!(s.checked().is_empty());
    }

    #[test]
    fn r_confirms_and_enter_toggles() {
        let mut s = screen(&["a"]);
        press(&mut s, "G");
        assert!(!s.handle(KeyCode::Enter));
        assert_eq!(s.checked(), ["a"]);
        assert!(s.handle(KeyCode::Char('r')));
    }

    #[test]
    fn lists_applied_tools() {
        let s = screen(&["lazygit", "yazi"]);
        let shown = draw(60, 12, |f| s.render(f));
        assert!(shown.contains("[ ] lazygit"), "{shown}");
        assert!(shown.contains("[ ] yazi"), "{shown}");
    }
}
