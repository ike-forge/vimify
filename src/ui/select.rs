use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Clear, ListItem, Paragraph, Wrap};

use super::row;
use super::theme::{self, Themed};
use crate::paths;
use crate::plan::Selection;
use crate::port::{self, Port};
use crate::reference::Tools;
use crate::scan::Detection;

/// Rows above the tools: `apply everywhere`, `select manually`, `select none`.
const ACTIONS: usize = 3;

struct Tool {
    detection: Detection,
    port: Option<Port>,
    /// Another major version than the port was written for.
    untested: bool,
    checked: bool,
}

impl Tool {
    fn supported(&self) -> bool {
        self.port.as_ref().is_some_and(Port::writable)
    }
}

/// The tool rows of the main screen.
pub struct SelectSection {
    tools: Vec<Tool>,
    /// Saves `tools = "all"`. The rows below it are greyed out and inert until
    /// `select manually`.
    everywhere: bool,
    /// Index into `tools` of the tool shown in the info modal.
    info: Option<usize>,
}

impl SelectSection {
    /// Supported tools first, so the greyed-out ones collect at the bottom.
    pub fn new(found: Vec<Detection>, ports: &[Port], tools: Option<&Tools>) -> Self {
        let everywhere = matches!(tools, None | Some(Tools::All));
        let listed = |name: &str| tools.is_some_and(|t| t.contains(name));
        let mut tools: Vec<Tool> = found
            .into_iter()
            .map(|detection| {
                let resolved = port::resolve(ports, &detection.port, detection.version.as_ref());
                let (port, untested) = resolved.unzip();
                let mut tool = Tool {
                    detection,
                    port,
                    untested: untested.unwrap_or(false),
                    checked: false,
                };
                tool.checked = tool.supported() && (everywhere || listed(&tool.detection.port));
                tool
            })
            .collect();
        tools.sort_by_key(|t| (!t.supported(), t.detection.port.clone()));
        Self {
            tools,
            everywhere,
            info: None,
        }
    }

    /// The port each tool resolved to.
    pub fn ports(&self) -> Vec<Port> {
        self.tools.iter().filter_map(|t| t.port.clone()).collect()
    }

    /// The modal takes every key, `q` and Esc included.
    pub fn captures_input(&self) -> bool {
        self.info.is_some()
    }

    pub fn close_info(&mut self) {
        self.info = None;
    }

    pub fn show_info(&mut self, row: usize) {
        self.info = row.checked_sub(ACTIONS);
    }

    pub fn rows(&self) -> usize {
        ACTIONS + self.tools.len()
    }

    /// Unsupported tools are in neither list: they are not the user's choice, and with
    /// `tools = "all"` must be applied once a port covers them.
    pub fn selection(&self) -> Selection {
        let (selected, excluded): (Vec<_>, Vec<_>) = self.supported().partition(|t| t.checked);
        let names = |tools: Vec<&Tool>| {
            tools
                .into_iter()
                .map(|t| t.detection.port.clone())
                .collect()
        };
        Selection {
            selected: names(selected),
            excluded: names(excluded),
        }
    }

    fn supported(&self) -> impl Iterator<Item = &Tool> {
        self.tools.iter().filter(|t| t.supported())
    }

    pub fn everywhere(&self) -> bool {
        self.everywhere
    }

    pub fn toggle(&mut self, row: usize) {
        match row {
            0 => {
                self.everywhere = true;
                self.set_all(true);
            }
            1 => self.everywhere = false,
            _ if self.everywhere => {}
            2 => self.set_all(false),
            i => {
                let tool = &mut self.tools[i - ACTIONS];
                tool.checked = tool.supported() && !tool.checked;
            }
        }
    }

    fn set_all(&mut self, checked: bool) {
        for tool in &mut self.tools {
            tool.checked = checked && tool.supported();
        }
    }

    fn none_checked(&self) -> bool {
        !self.tools.iter().any(|t| t.checked)
    }

    fn name_width(&self) -> usize {
        self.tools
            .iter()
            .map(|t| t.detection.port.len())
            .max()
            .unwrap_or(0)
    }

    pub fn items(&self) -> Vec<ListItem<'static>> {
        let width = self.name_width();
        let manual = |item: ListItem<'static>| {
            if self.everywhere {
                item.style(Style::new().dim())
            } else {
                item
            }
        };
        [
            radio(
                self.everywhere,
                vec![
                    "apply everywhere".into(),
                    "  every supported tool, also ones installed later".muted(),
                ],
            ),
            radio(!self.everywhere, vec!["select manually".into()]),
            ListItem::new(""),
            manual(row(self.none_checked(), vec!["select none".into()])),
            ListItem::new(Line::from("─".repeat(width.max("select manually".len()) + 4)).muted()),
        ]
        .into_iter()
        .chain(self.tools.iter().map(|tool| {
            let name = format!("{:width$}  ", tool.detection.port);
            let version = format!("{:9}", version_text(tool));
            if !tool.supported() {
                let text = format!("    {name}{version}not supported yet");
                return ListItem::new(Line::from(text).muted());
            }
            let status = if tool.untested {
                "untested ".warning()
            } else {
                "supported".success()
            };
            manual(row(
                tool.checked,
                vec![
                    Span::from(name),
                    Span::from(version).muted(),
                    status,
                    Span::from(format!("  {}", paths::display(&tool.detection.path))).muted(),
                ],
            ))
        }))
        .collect()
    }

    /// The index into `items` of a selectable row: the blank line and the separator
    /// are not.
    pub fn item_index(row: usize) -> usize {
        match row {
            0 | 1 => row,
            2 => row + 1,
            _ => row + 2,
        }
    }

    /// The info modal, beside the tool's line `row`.
    pub fn render_modal(&self, frame: &mut Frame, row: Rect) {
        if let Some(tool) = self.info.and_then(|i| self.tools.get(i)) {
            let row_width = self
                .tools
                .iter()
                .map(|t| paths::display(&t.detection.path).chars().count())
                .max()
                .unwrap_or(0)
                + self.name_width()
                + 2 * 3
                + 9
                + 9
                + 2;
            let x = row.x + row_width as u16 + 2;
            render_info(frame, tool, Rect { x, ..row });
        }
    }
}

fn radio(on: bool, label: Vec<Span<'static>>) -> ListItem<'static> {
    let button = if on {
        "(•) ".accent()
    } else {
        "( ) ".muted()
    };
    ListItem::new(Line::from([vec![button], label].concat()))
}

fn version_text(tool: &Tool) -> String {
    match &tool.detection.version {
        Some(version) => version.to_string(),
        None => "unknown".to_owned(),
    }
}

/// Placed beside the selected row at `anchor`; centered when it does not fit.
fn render_info(frame: &mut Frame, tool: &Tool, anchor: Rect) {
    let lines = info(tool);
    let screen = frame.area();
    let (width, height) = (60, lines.len() as u16 + 4);
    let fits = anchor.x + width <= screen.right();
    let area = if fits {
        let y = anchor.y.min(screen.bottom().saturating_sub(height));
        Rect::new(anchor.x, y, width, height.min(screen.height))
    } else {
        centered(screen, 76, height)
    };
    frame.render_widget(Clear, area);
    let block = theme::modal()
        .title(format!(" {} ", tool.detection.port))
        .title_bottom(" any key closes ");
    frame.render_widget(
        Paragraph::new(lines).wrap(Wrap { trim: true }).block(block),
        area,
    );
}

fn info(tool: &Tool) -> Vec<Line<'static>> {
    let field =
        |name: &str, value: String| Line::from(vec![format!("{name:<11}").bold(), value.into()]);
    let Some(port) = &tool.port else {
        return vec![Line::from("No port for this tool.")];
    };
    let mut lines = Vec::new();
    if let Some(reason) = port.unsupported_reason() {
        lines.push(Line::from(format!("Not supported: {reason}.")));
    }
    lines.push(field("Version", version_text(tool)));
    if tool.untested {
        lines.push(field("Port for", port.versions.to_string()));
    }
    for (path, _) in port.targets.iter().filter_map(|t| t.resolve()) {
        lines.push(field("Config", paths::display(&path)));
    }
    if port.writable() {
        let (bound, unbound) = port.action_coverage();
        let list = |actions: Vec<&str>| {
            if actions.is_empty() {
                "none".to_owned()
            } else {
                actions.join(", ")
            }
        };
        lines.push(field("Keys", list(bound)));
        lines.push(field("Not mapped", list(unbound)));
        lines.push(field("Theme", port.theme_summary()));
    }
    if let Some(notes) = &port.notes {
        lines.push(Line::default());
        lines.push(Line::from(notes.clone()));
    }
    lines
}

fn centered(area: Rect, width: u16, height: u16) -> Rect {
    let width = width.min(area.width);
    let height = height.min(area.height);
    Rect {
        x: area.x + (area.width - width) / 2,
        y: area.y + (area.height - height) / 2,
        width,
        height,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::port;

    const SUPPORTED: &str = "schema = 1\nversion = \"1\"\nbinaries = []\n[[target]]\nformat = \"yaml\"\nstrategy = \"edit\"\nkey_notation = \"angle\"\npaths = [\"~/.config/c/config.yml\"]\n[target.keys]\na = \"down\"\n[target.theme]\nb = \"{accent}\"\n";
    const UNSUPPORTED: &str = "schema = 1\nversion = \"1\"\nbinaries = []\n";

    fn mixed(supported: &[&str], unsupported: &[&str], tools: Option<Tools>) -> SelectSection {
        let ports: Vec<Port> = supported
            .iter()
            .map(|n| port::parse(n, SUPPORTED).unwrap())
            .chain(
                unsupported
                    .iter()
                    .map(|n| port::parse(n, UNSUPPORTED).unwrap()),
            )
            .collect();
        let found = ports
            .iter()
            .map(|p| Detection {
                port: p.name.clone(),
                path: format!("/bin/{}", p.name).into(),
                version: Some(semver::Version::new(1, 0, 0)),
            })
            .collect();
        SelectSection::new(found, &ports, tools.as_ref())
    }

    fn screen(names: &[&str]) -> SelectSection {
        mixed(names, &[], None)
    }

    fn text(tool: &Tool) -> String {
        info(tool)
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn selection(selected: &[&str], excluded: &[&str]) -> Selection {
        Selection {
            selected: selected.iter().map(|s| s.to_string()).collect(),
            excluded: excluded.iter().map(|s| s.to_string()).collect(),
        }
    }

    #[test]
    fn unlisted_tools_start_unchecked() {
        let listed = Tools::Only(vec!["a".into(), "c".into()]);
        let s = mixed(&["a", "b", "c"], &[], Some(listed));
        assert_eq!(s.selection(), selection(&["a", "c"], &["b"]));
    }

    #[test]
    fn first_run_and_all_start_everywhere() {
        assert!(screen(&["a"]).everywhere());
        assert!(mixed(&["a"], &[], Some(Tools::All)).everywhere());
        assert!(!mixed(&["a"], &[], Some(Tools::Only(vec![]))).everywhere());
    }

    #[test]
    fn select_none_then_everywhere() {
        let mut s = screen(&["a", "b"]);
        s.toggle(1);
        s.toggle(2);
        assert!(s.none_checked() && !s.everywhere());
        s.toggle(0);
        assert!(s.everywhere());
        assert_eq!(s.selection(), selection(&["a", "b"], &[]));
    }

    #[test]
    fn manual_keeps_the_checks() {
        let mut s = screen(&["a", "b"]);
        s.toggle(1);
        assert!(!s.everywhere());
        assert_eq!(s.selection(), selection(&["a", "b"], &[]));
    }

    #[test]
    fn everywhere_ignores_the_manual_rows() {
        let mut s = screen(&["a", "b"]);
        s.toggle(2);
        s.toggle(4);
        assert!(s.everywhere());
        assert_eq!(s.selection(), selection(&["a", "b"], &[]));
    }

    #[test]
    fn toggling_a_tool_updates_action_rows() {
        let mut s = screen(&["a", "b"]);
        s.toggle(1);
        s.toggle(3);
        assert_eq!(s.selection(), selection(&["b"], &["a"]));
        assert!(!s.everywhere() && !s.none_checked());
    }

    #[test]
    fn unsupported_tools_start_unchecked_and_in_neither_list() {
        let s = mixed(&["a"], &["b"], None);
        assert_eq!(s.selection(), selection(&["a"], &[]));
    }

    #[test]
    fn unsupported_tools_cannot_be_toggled() {
        let mut s = mixed(&[], &["a"], None);
        s.toggle(1);
        s.toggle(3);
        assert_eq!(s.selection(), selection(&[], &[]));
        assert!(!s.tools[0].checked);
    }

    #[test]
    fn everywhere_skips_unsupported_tools() {
        let mut s = mixed(&["a"], &["b"], None);
        s.toggle(1);
        s.toggle(2);
        assert!(s.none_checked());
        s.toggle(0);
        assert_eq!(s.selection(), selection(&["a"], &[]));
        assert!(!s.tools[1].checked);
    }

    #[test]
    fn supported_tools_sort_first() {
        let s = mixed(&["z"], &["a"], None);
        let names: Vec<_> = s.tools.iter().map(|t| t.detection.port.as_str()).collect();
        assert_eq!(names, ["z", "a"]);
    }

    #[test]
    fn info_lists_what_the_port_covers() {
        let s = screen(&["a"]);
        let out = text(&s.tools[0]);
        assert!(out.contains("c/config.yml"), "{out}");
        assert!(out.contains("Keys       down"), "{out}");
        assert!(
            out.contains("Not mapped left, up, right, yank, delete, quit"),
            "{out}"
        );
        assert!(out.contains("Theme      1 settings"), "{out}");
    }

    #[test]
    fn info_says_why_a_tool_is_unsupported() {
        let s = mixed(&[], &["a"], None);
        let out = text(&s.tools[0]);
        assert!(out.contains("Not supported:"), "{out}");
        assert!(!out.contains("Keys"), "{out}");
    }

    #[test]
    fn untested_is_shown_in_the_info_modal() {
        let mut port = port::parse("a", SUPPORTED).unwrap();
        port.versions = ">=1.0, <2.0".parse().unwrap();
        let found = vec![Detection {
            port: "a".into(),
            path: "/bin/a".into(),
            version: Some(semver::Version::new(2, 1, 0)),
        }];

        let s = SelectSection::new(found, &[port], None);

        assert!(s.tools[0].untested);
        assert!(s.tools[0].checked);
        let out = text(&s.tools[0]);
        assert!(out.contains("Version    2.1.0"), "{out}");
        assert!(out.contains("Port for   >=1.0, <2.0"), "{out}");
    }
}
