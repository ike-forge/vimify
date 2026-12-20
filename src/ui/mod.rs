mod config;
mod confirm;
mod main_screen;
mod picker;
mod rollback;
mod scan;
mod select;
mod theme;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use anyhow::Result;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{HighlightSpacing, List, ListItem};
use ratatui::{DefaultTerminal, Frame};

use crate::plan::{self, Op, Selection};
use crate::port::Port;
use crate::reference::{Reference, Tools};
use crate::state::State;
use config::ConfigSection;
use confirm::{Choice, ConfirmScreen};
use main_screen::MainScreen;
use rollback::RollbackScreen;
use scan::ScanScreen;
use select::SelectSection;
use theme::Themed;
pub use theme::set as set_theme;

/// What the user accepted on the confirm screen.
pub struct Outcome {
    pub ops: Vec<Op>,
    pub tools: Tools,
    /// With the config edits, unsaved.
    pub reference: Reference,
    /// The port each detected tool resolved to.
    pub ports: Vec<Port>,
}

/// A scan that finishes within this window never shows its progress screen.
const SCAN_SCREEN_DELAY: Duration = Duration::from_millis(400);

/// The picker before confirm: `back` restores it with the user's edits.
enum Picker {
    Main(Box<MainScreen>),
    Rollback(RollbackScreen),
}

impl Picker {
    fn render(&self, frame: &mut Frame) {
        match self {
            Picker::Main(m) => m.render(frame),
            Picker::Rollback(r) => r.render(frame),
        }
    }

    fn captures_input(&self) -> bool {
        matches!(self, Picker::Main(m) if m.captures_input())
    }

    fn handle(&mut self, key: KeyCode) -> bool {
        match self {
            Picker::Main(m) => m.handle(key),
            Picker::Rollback(r) => r.handle(key),
        }
    }

    fn ports(&self) -> Vec<Port> {
        match self {
            Picker::Main(m) => m.tools.ports(),
            Picker::Rollback(_) => Vec::new(),
        }
    }
}

enum Screen {
    Scan(ScanScreen),
    Pick(Picker),
    Confirm(Picker, ConfirmScreen),
}

/// `None` if the user quit.
pub fn apply(
    dirs: Vec<PathBuf>,
    ports: Vec<Port>,
    reference: &Reference,
    state: &State,
) -> Result<Option<Outcome>> {
    let rx = crate::scan::spawn(dirs.clone(), ports.clone());
    let started = Instant::now();
    let screen = Screen::Scan(ScanScreen::new(dirs.len()));
    with_terminal(|terminal| {
        run(
            terminal,
            screen,
            |screen| {
                if let Screen::Scan(scan) = screen {
                    while let Ok(ev) = rx.try_recv() {
                        scan.update(ev);
                    }
                    if scan.finished() {
                        let found = scan.found().to_vec();
                        let main = MainScreen::new(
                            ConfigSection::new(reference.clone()),
                            SelectSection::new(found, &ports, reference.tools.as_ref()),
                        );
                        *screen = Screen::Pick(Picker::Main(Box::new(main)));
                    }
                }
                started.elapsed() >= SCAN_SCREEN_DELAY
            },
            |picker| match picker {
                Picker::Main(m) => {
                    let selection = m.tools.selection();
                    let edited = m.config.reference();
                    Ok(ConfirmScreen {
                        ops: plan::plan(&selection, &m.tools.ports(), state, &edited.hash()?),
                        tools: if m.tools.everywhere() {
                            Tools::All
                        } else {
                            Tools::Only(plan::listed(reference.tools.as_ref(), &selection))
                        },
                        reference: edited,
                        changes: m.config.changes(),
                    })
                }
                Picker::Rollback(_) => unreachable!("apply never shows the rollback picker"),
            },
        )
    })
}

/// `None` if the user quit or no tool is applied.
pub fn rollback(state: &State, reference: &Reference) -> Result<Option<Outcome>> {
    let tools = reference.tools.as_ref();
    let screen = Screen::Pick(Picker::Rollback(RollbackScreen::new(state)));
    with_terminal(|terminal| {
        run(
            terminal,
            screen,
            |_| true,
            |picker| {
                let checked = match picker {
                    Picker::Rollback(r) => r.checked(),
                    Picker::Main(_) => unreachable!("rollback never shows the main screen"),
                };
                let reverted = Selection {
                    selected: Vec::new(),
                    excluded: checked.clone(),
                };
                // Applied tools that stay: what `All` narrows to, as rollback never scans.
                let kept = state
                    .tools
                    .keys()
                    .filter(|t| !checked.contains(t))
                    .cloned()
                    .collect();
                let listed = Selection {
                    selected: kept,
                    excluded: checked,
                };
                Ok(ConfirmScreen {
                    ops: plan::plan(&reverted, &[], state, ""),
                    tools: match tools {
                        Some(Tools::All) if listed.excluded.is_empty() => Tools::All,
                        _ => Tools::Only(plan::listed(tools, &listed)),
                    },
                    reference: reference.clone(),
                    changes: Vec::new(),
                })
            },
        )
    })
}

fn with_terminal<T>(body: impl FnOnce(&mut DefaultTerminal) -> Result<T>) -> Result<T> {
    let mut terminal = ratatui::init();
    let result = body(&mut terminal);
    ratatui::restore();
    result
}

/// `tick` advances the scan and says whether to draw it yet; `confirm` plans the
/// picker's choice.
fn run(
    terminal: &mut DefaultTerminal,
    mut screen: Screen,
    mut tick: impl FnMut(&mut Screen) -> bool,
    confirm: impl Fn(&Picker) -> Result<ConfirmScreen>,
) -> Result<Option<Outcome>> {
    loop {
        let show_scan = tick(&mut screen);
        terminal.draw(|f| {
            theme::background(f);
            match &screen {
                Screen::Scan(s) => {
                    if show_scan {
                        s.render(f);
                    }
                }
                Screen::Pick(p) => p.render(f),
                Screen::Confirm(_, c) => c.render(f),
            }
        })?;
        let Some(key) = next_key()? else {
            continue;
        };
        let esc_quits = !matches!(screen, Screen::Confirm(..));
        // `q` and Esc close the modal first.
        let modal = matches!(&screen, Screen::Pick(p) if p.captures_input());
        let quit = key.code == KeyCode::Char('q') || (esc_quits && key.code == KeyCode::Esc);
        if is_ctrl_c(&key) || (quit && !modal) {
            return Ok(None);
        }
        screen = match screen {
            Screen::Pick(mut p) => {
                let confirmed = p.handle(key.code);
                if let Picker::Main(m) = &p
                    && let Some(palette) = m.config.palette()
                {
                    theme::set(&palette);
                }
                if confirmed {
                    let c = confirm(&p)?;
                    Screen::Confirm(p, c)
                } else {
                    Screen::Pick(p)
                }
            }
            Screen::Confirm(p, c) => match c.handle(key.code) {
                Some(Choice::Accept) => {
                    return Ok(Some(Outcome {
                        ops: c.ops,
                        tools: c.tools,
                        reference: c.reference,
                        ports: p.ports(),
                    }));
                }
                Some(Choice::Back) => Screen::Pick(p),
                None => Screen::Confirm(p, c),
            },
            scan @ Screen::Scan(_) => scan,
        };
    }
}

/// A key press, or `None` when none arrived within the redraw interval.
fn next_key() -> Result<Option<KeyEvent>> {
    if !event::poll(Duration::from_millis(50))? {
        return Ok(None);
    }
    match event::read()? {
        Event::Key(key) if key.kind == KeyEventKind::Press => Ok(Some(key)),
        _ => Ok(None),
    }
}

fn is_ctrl_c(key: &KeyEvent) -> bool {
    key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL)
}

/// A screen's action, run by its key from anywhere on the screen.
struct Button(char, &'static str);

/// The title, then the screen's buttons; returns the area below them.
fn header(frame: &mut Frame, screen: &str, buttons: &[Button]) -> Rect {
    let [title, bar, body] = Layout::vertical([
        Constraint::Length(2),
        Constraint::Length(2),
        Constraint::Fill(1),
    ])
    .margin(1)
    .areas(frame.area());
    let mut name = vec!["vimify".bold()];
    if !screen.is_empty() {
        name.push(format!(" {screen}").into());
    }
    frame.render_widget(Line::from(name), title);
    let spans = buttons
        .iter()
        .enumerate()
        .flat_map(|(i, Button(key, label))| {
            let gap = (i > 0).then(|| Span::from("  "));
            gap.into_iter().chain([
                format!(" {key} ").button().bold(),
                format!(" {label} ").raised(),
            ])
        });
    frame.render_widget(Line::from(spans.collect::<Vec<_>>()), bar);
    body
}

/// A muted line of navigation keys at the bottom of `area`; returns the area above it.
fn hint(frame: &mut Frame, area: Rect, text: &str) -> Rect {
    let [body, footer] = Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(area);
    frame.render_widget(Line::from(text.to_owned()).muted(), footer);
    body
}

fn cursor_list(items: Vec<ListItem<'static>>) -> List<'static> {
    List::new(items)
        .highlight_spacing(HighlightSpacing::Always)
        .highlight_symbol("› ")
        .highlight_style(Style::new().bold())
}

fn row(checked: bool, label: Vec<Span<'static>>) -> ListItem<'static> {
    let checkbox = if checked {
        "[x] ".accent()
    } else {
        "[ ] ".muted()
    };
    ListItem::new(Line::from([vec![checkbox], label].concat()))
}

#[cfg(test)]
pub(crate) mod tests {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    use super::*;

    pub fn draw(width: u16, height: u16, render: impl FnOnce(&mut Frame)) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(render).unwrap();
        let buffer = terminal.backend().buffer();
        buffer
            .content()
            .chunks(buffer.area.width as usize)
            .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>() + "\n")
            .collect()
    }
}
