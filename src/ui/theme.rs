use std::sync::RwLock;

use ratatui::Frame;
use ratatui::style::{Color, Style, Stylize};
use ratatui::widgets::Block;

use crate::palette::Palette;

#[derive(Clone, Copy)]
pub struct Theme {
    pub accent: Color,
    pub text: Color,
    pub muted: Color,
    pub success: Color,
    pub warning: Color,
    pub error: Color,
    pub base: Color,
    pub surface: Color,
}

/// Terminal colours until a palette is set, as in tests.
const TERMINAL: Theme = Theme {
    accent: Color::Blue,
    text: Color::Reset,
    muted: Color::DarkGray,
    success: Color::Green,
    warning: Color::Yellow,
    error: Color::Red,
    base: Color::Reset,
    surface: Color::Reset,
};

static THEME: RwLock<Theme> = RwLock::new(TERMINAL);

/// Global so the main screen can repaint as the theme is edited without threading
/// the palette through every screen.
pub fn set(palette: &Palette) {
    let color = |role| {
        palette
            .role(role)
            .and_then(|hex| hex.parse().ok())
            .unwrap_or(Color::Reset)
    };
    let theme = Theme {
        accent: color("accent"),
        text: color("text"),
        muted: color("muted"),
        success: color("success"),
        warning: color("warning"),
        error: color("error"),
        base: color("base"),
        surface: color("surface"),
    };
    *THEME.write().unwrap_or_else(|e| e.into_inner()) = theme;
}

fn current() -> Theme {
    *THEME.read().unwrap_or_else(|e| e.into_inner())
}

/// Paints the whole frame, so the palette's colours sit on its own background
/// whatever the terminal's is.
pub fn background(frame: &mut Frame) {
    let t = current();
    frame.render_widget(
        Block::new().style(Style::new().fg(t.text).bg(t.base)),
        frame.area(),
    );
}

/// A modal's background, after `Clear` reset it to the terminal's.
pub fn modal() -> Block<'static> {
    let t = current();
    Block::bordered()
        .style(Style::new().fg(t.text).bg(t.surface))
        .border_style(Style::new().fg(t.accent))
}

/// Palette roles as `Stylize`-style methods.
pub trait Themed<'a, T>: Stylize<'a, T> + Sized {
    fn accent(self) -> T {
        self.fg(current().accent)
    }
    fn muted(self) -> T {
        self.fg(current().muted)
    }
    fn success(self) -> T {
        self.fg(current().success)
    }
    fn warning(self) -> T {
        self.fg(current().warning)
    }
    fn error(self) -> T {
        self.fg(current().error)
    }
    /// A button's label, beside its key: text on surface.
    fn raised(self) -> T
    where
        T: Stylize<'a, T>,
    {
        let t = current();
        self.fg(t.text).bg(t.surface)
    }
    /// A button's key or cursor block: base on accent.
    fn button(self) -> T
    where
        T: Stylize<'a, T>,
    {
        let t = current();
        self.fg(t.base).bg(t.accent)
    }
}

impl<'a, T, U: Stylize<'a, T>> Themed<'a, T> for U {}

/// For `Style`, which has its own colour methods and no `Stylize`.
pub fn fg(pick: fn(&Theme) -> Color) -> Style {
    Style::new().fg(pick(&current()))
}
