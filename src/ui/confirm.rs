use std::path::Path;

use ratatui::Frame;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{List, ListItem, Paragraph, Wrap};

use super::theme::{self, Themed};
use super::{Button, header};
use crate::paths;
use crate::plan::{Action, Op};
use crate::reference::{Reference, Tools};

pub enum Choice {
    Accept,
    Back,
}

pub struct ConfirmScreen {
    pub ops: Vec<Op>,
    pub tools: Tools,
    pub reference: Reference,
    /// Settings saved to the reference on confirm.
    pub changes: Vec<String>,
}

impl ConfirmScreen {
    pub fn handle(&self, key: KeyCode) -> Option<Choice> {
        match key {
            KeyCode::Char('y') | KeyCode::Enter => Some(Choice::Accept),
            KeyCode::Char('n') | KeyCode::Esc => Some(Choice::Back),
            _ => None,
        }
    }

    pub fn render(&self, frame: &mut Frame) {
        let legend_lines = self.legend();
        let body = header(
            frame,
            "confirm",
            &[
                Button('y', "Confirm"),
                Button('n', "Back"),
                Button('q', "Quit without saving"),
            ],
        );
        let [warning, list, legend, tools] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Fill(1),
            Constraint::Length(legend_lines.len() as u16 + 1),
            Constraint::Length(self.changes.len().min(1) as u16 + 1),
        ])
        .areas(body);

        let mut warning_text = if self.ops.iter().any(|op| op.action.writes()) {
            vec![Line::from(
                "⚠️ Config for these tools will be overridden. Each existing file is backed up next to itself first."
                    .warning()
                    .bold(),
            )]
        } else {
            vec![Line::from(
                "Nothing to apply. Confirming only saves.".muted(),
            )]
        };
        if self.ops.iter().any(|op| op.action.manual()) {
            warning_text.push(Line::from(
                "⚠️ Shortcuts or theme were changed by hand. Confirming overrides those changes; a copy stays in the backup."
                    .error()
                    .bold(),
            ));
        }
        let managed = match &self.tools {
            Tools::All => "all".to_owned(),
            Tools::Only(list) if list.is_empty() => "none".to_owned(),
            Tools::Only(list) => list.join(", "),
        };

        frame.render_widget(
            Paragraph::new(warning_text).wrap(Wrap { trim: true }),
            warning,
        );
        frame.render_widget(self.list(), list);
        frame.render_widget(Paragraph::new(legend_lines), legend);
        let mut saved = vec![Line::from(vec![
            "Managed on later runs: ".muted(),
            managed.into(),
        ])];
        if !self.changes.is_empty() {
            let changes = self.changes.join(", ").warning();
            saved.push(Line::from(vec!["Config changes: ".muted(), changes]));
        }
        frame.render_widget(Paragraph::new(saved), tools);
    }

    /// One line per action present, in first-seen order.
    fn legend(&self) -> Vec<Line<'_>> {
        let mut seen = Vec::new();
        for op in &self.ops {
            let label = op.action.label();
            if !seen.iter().any(|(l, _)| *l == label) {
                seen.push((label, &op.action));
            }
        }
        seen.into_iter()
            .map(|(label, action)| {
                Line::from(vec![
                    Span::styled(format!("{label:12}"), style(action)),
                    Span::from(meaning(action)).muted(),
                ])
            })
            .collect()
    }

    fn list(&self) -> List<'_> {
        let width = self.ops.iter().map(|op| op.tool.len()).max().unwrap_or(0);
        List::new(self.ops.iter().map(|op| {
            let style = style(&op.action);
            let paths = op.action.paths();
            let mut spans = vec![
                Span::styled(format!("{:12}", op.action.label()), style),
                Span::from(format!("{:width$}  ", op.tool)),
            ];
            match paths.first() {
                Some(path) => spans.extend(file(&op.action, path)),
                None => spans.push(Span::from("not supported yet").muted()),
            }
            if op.action.manual() {
                let force = format!("  updated manually, force {}", op.action.label());
                spans.push(Span::from(force).error());
            }
            let rest = paths.iter().skip(1).map(|path| {
                let indent = Span::from(" ".repeat(12 + width + 2));
                Line::from(
                    std::iter::once(indent)
                        .chain(file(&op.action, path))
                        .collect::<Vec<_>>(),
                )
            });
            let lines: Vec<Line> = std::iter::once(Line::from(spans)).chain(rest).collect();
            ListItem::new(lines)
        }))
    }
}

/// A tool with some files existing applies as a whole; the missing ones are named.
fn file(action: &Action, path: &Path) -> Vec<Span<'static>> {
    let mut spans = vec![Span::from(paths::display(path)).muted()];
    let partial = matches!(action, Action::Apply { .. } | Action::Update { .. });
    if partial && !path.exists() {
        spans.push(Span::styled("  create", theme::fg(|t| t.success)));
    }
    spans
}

fn style(action: &Action) -> Style {
    match action {
        Action::Apply { .. } => theme::fg(|t| t.accent),
        Action::Create { .. } => theme::fg(|t| t.success),
        Action::Update { .. } => theme::fg(|t| t.warning),
        Action::Revert { .. } => theme::fg(|t| t.error),
        Action::Current { .. } | Action::Unsupported => theme::fg(|t| t.muted),
    }
}

fn meaning(action: &Action) -> &'static str {
    match action {
        Action::Apply { .. } => "first run for this tool; merges into its existing config",
        Action::Create { .. } => "first run for this tool; no config yet, writes a new one",
        Action::Update { .. } => {
            "applied before; port, reference or a hand-edited key changed since"
        }
        Action::Revert { .. } => "deselected; restores the config from before vimify",
        Action::Current { .. } => "applied before and unchanged; skipped",
        Action::Unsupported => "port has no editor or mappings yet; skipped",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::tests::draw;

    #[test]
    fn shows_what_confirming_saves() {
        let screen = ConfirmScreen {
            ops: Vec::new(),
            tools: Tools::All,
            reference: Reference::default(),
            changes: vec!["theme".into(), "down".into()],
        };
        let shown = draw(80, 20, |f| screen.render(f));
        assert!(shown.contains("Config changes: theme, down"), "{shown}");
        assert!(shown.contains("Nothing to apply"), "{shown}");
        assert!(shown.contains(" y  Confirm "), "{shown}");
    }
}
