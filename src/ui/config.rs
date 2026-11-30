use ratatui::Frame;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::ListItem;

use super::picker::{Picked, Picker};
use super::theme::Themed;
use crate::actions;
use crate::palette::{self, Palette};
use crate::reference::Reference;

/// The theme, then one row per action.
pub const ROWS: usize = actions::DEFAULTS.len() + 1;

const LABEL_WIDTH: usize = 10;

struct Input {
    row: usize,
    text: String,
    error: Option<&'static str>,
}

/// The config rows of the main screen. Edits are unsaved until the confirm screen.
pub struct ConfigSection {
    original: Reference,
    reference: Reference,
    input: Option<Input>,
    theme: Option<Picker>,
}

impl ConfigSection {
    pub fn new(reference: Reference) -> Self {
        Self {
            original: reference.clone(),
            reference,
            input: None,
            theme: None,
        }
    }

    /// The reference to save. An accent the picked theme lacks is dropped here, not on
    /// pick, so it survives switching back.
    pub fn reference(&self) -> Reference {
        let mut reference = self.reference.clone();
        if reference.palette().is_err() {
            reference.accent = None;
        }
        reference
    }

    /// What saving would change, as `theme`, `accent` and action names.
    pub fn changes(&self) -> Vec<String> {
        let reference = self.reference();
        let mut changes: Vec<String> = (0..ROWS)
            .filter(|&row| value(&reference, row) != value(&self.original, row))
            .map(|row| name(row).to_owned())
            .collect();
        if reference.accent != self.original.accent {
            changes.push("accent (removed, not in this theme)".to_owned());
        }
        changes
    }

    /// A text input or the theme picker takes every key, `q` and Esc included.
    pub fn editing(&self) -> bool {
        self.input.is_some() || self.theme.is_some()
    }

    /// The palette to paint with, previewing the picker's highlighted theme. An accent
    /// that theme lacks gives way to its own.
    pub fn palette(&self) -> Option<Palette> {
        let picked = self.theme.as_ref().and_then(Picker::highlighted);
        let palette = palette::load(picked.unwrap_or(&self.reference.theme)).ok()?;
        let accent = self.reference.accent.as_deref();
        Some(palette.clone().with_accent(accent).unwrap_or(palette))
    }

    pub fn reset(&mut self) {
        let defaults = Reference::default();
        self.reference.theme = defaults.theme;
        self.reference.keys = defaults.keys;
    }

    pub fn edit(&mut self, row: usize) {
        if row == 0 {
            let themes = palette::names().into_iter().map(str::to_owned).collect();
            self.theme = Some(Picker::new("theme", themes, &self.reference.theme));
        } else {
            self.input = Some(Input {
                row,
                text: value(&self.reference, row).to_owned(),
                error: None,
            });
        }
    }

    /// Keys while `editing`.
    pub fn handle(&mut self, key: KeyCode) {
        if let Some(picker) = &mut self.theme {
            match picker.handle(key) {
                Some(Picked::Choice(theme)) => {
                    self.reference.theme = theme;
                    self.theme = None;
                }
                Some(Picked::Cancel) => self.theme = None,
                None => {}
            }
            return;
        }
        let Some(input) = &mut self.input else {
            return;
        };
        match key {
            KeyCode::Char(c) => input.text.push(c),
            KeyCode::Backspace => {
                input.text.pop();
            }
            KeyCode::Enter => self.commit(),
            KeyCode::Esc => self.input = None,
            _ => {}
        }
    }

    /// An invalid value keeps the input open with the error beside it.
    fn commit(&mut self) {
        let Some(input) = &mut self.input else {
            return;
        };
        let text = input.text.trim();
        if actions::is_key(text) {
            let action = name(input.row).to_owned();
            self.reference.keys.insert(action, text.to_owned());
            self.input = None;
        } else {
            input.error = Some("One character, or <C-u> style.");
        }
    }

    pub fn items(&self) -> Vec<ListItem<'static>> {
        (0..ROWS).map(|row| ListItem::new(self.line(row))).collect()
    }

    fn line(&self, row: usize) -> Line<'static> {
        let label = format!("{:LABEL_WIDTH$}", name(row)).muted();
        if let Some(input) = self.input.as_ref().filter(|i| i.row == row) {
            let mut spans = vec![label, input.text.clone().into(), " ".button()];
            spans.extend(input.error.map(|e| format!("  {e}").error()));
            return Line::from(spans);
        }
        let shown = value(&self.reference, row);
        let value = if shown == value(&self.original, row) {
            Span::from(shown.to_owned())
        } else {
            format!("{shown} *").warning()
        };
        Line::from(vec![label, value])
    }

    /// The theme picker, over the theme's value. `row` is the theme's line.
    pub fn render_modal(&self, frame: &mut Frame, row: Rect) {
        if let Some(picker) = &self.theme {
            // Past the cursor symbol and the label.
            let x = row.x + 2 + LABEL_WIDTH as u16;
            picker.render(frame, Rect { x, ..row });
        }
    }
}

fn name(row: usize) -> &'static str {
    match row {
        0 => "theme",
        i => actions::DEFAULTS[i - 1].0,
    }
}

fn value(reference: &Reference, row: usize) -> &str {
    match row {
        0 => &reference.theme,
        i => reference
            .keys
            .get(actions::DEFAULTS[i - 1].0)
            .map_or("", String::as_str),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn section() -> ConfigSection {
        ConfigSection::new(Reference::default())
    }

    fn press(s: &mut ConfigSection, keys: &str) {
        for c in keys.chars() {
            s.handle(KeyCode::Char(c));
        }
    }

    fn pick_theme(s: &mut ConfigSection, query: &str) {
        s.edit(0);
        press(s, &format!("/{query}"));
        s.handle(KeyCode::Enter);
    }

    fn type_value(s: &mut ConfigSection, row: usize, value: &str) {
        s.edit(row);
        for _ in 0..30 {
            s.handle(KeyCode::Backspace);
        }
        press(s, value);
        s.handle(KeyCode::Enter);
    }

    #[test]
    fn edits_a_key() {
        let mut s = section();
        type_value(&mut s, 2, "<C-n>");
        assert!(!s.editing());
        assert_eq!(s.reference().keys["down"], "<C-n>");
        assert_eq!(s.changes(), ["down"]);
    }

    #[test]
    fn picks_the_theme_by_search() {
        let mut s = section();
        pick_theme(&mut s, "sol");
        assert!(!s.editing());
        assert_eq!(s.reference().theme, "solarized-dark");
        assert!(s.line(0).to_string().contains("solarized-dark *"));
    }

    #[test]
    fn the_palette_previews_the_highlighted_theme() {
        let mut s = section();
        s.edit(0);
        press(&mut s, "/sol");
        let preview = s.palette().unwrap();
        assert_eq!(
            preview.role("base"),
            palette::load("solarized-dark").unwrap().role("base")
        );
        assert_eq!(s.reference().theme, Reference::default().theme);
    }

    #[test]
    fn q_closes_the_theme_picker_unchanged() {
        let mut s = section();
        s.edit(0);
        press(&mut s, "jq");
        assert!(!s.editing());
        assert!(s.changes().is_empty());
    }

    #[test]
    fn invalid_key_keeps_the_input_open() {
        let mut s = section();
        type_value(&mut s, 1, "ab");
        assert!(s.editing());
        assert!(s.line(1).to_string().contains("One character"));
        assert_eq!(s.reference().keys["left"], "h");
    }

    #[test]
    fn esc_discards_the_input() {
        let mut s = section();
        s.edit(2);
        press(&mut s, "q");
        s.handle(KeyCode::Esc);
        assert!(!s.editing());
        assert!(s.changes().is_empty());
    }

    #[test]
    fn reset_restores_defaults() {
        let mut edited = Reference {
            theme: "solarized-dark".into(),
            ..Reference::default()
        };
        edited.keys.insert("down".into(), "n".into());
        let mut s = ConfigSection::new(edited);
        s.reset();
        assert_eq!(s.reference().theme, Reference::default().theme);
        assert_eq!(s.reference().keys, Reference::default().keys);
        assert_eq!(s.changes(), ["theme", "down"]);
    }

    #[test]
    fn a_theme_without_the_accent_drops_it_until_switched_back() {
        let mut s = ConfigSection::new(Reference {
            accent: Some("mauve".into()),
            ..Reference::default()
        });
        pick_theme(&mut s, "sol");
        assert!(s.reference().palette().is_ok());
        assert_eq!(s.reference().accent, None);
        assert_eq!(s.changes().len(), 2);
        pick_theme(&mut s, "frappe");
        assert_eq!(s.reference().accent.as_deref(), Some("mauve"));
        assert!(s.changes().is_empty());
    }
}
