#[allow(unused_imports)]
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Style, Stylize},
    text::Span,
    widgets::Paragraph,
};

use crate::config::Config;

use super::Component;

#[derive(Default)]
pub struct DebugInfo {
    config: Config,
}

impl Component for DebugInfo {
    fn register_config_handler(&mut self, config: Config) -> color_eyre::Result<()> {
        self.config = config;
        Ok(())
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect) -> color_eyre::Result<()> {
        let [top, _] = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(area);
        let message = format!("DryRun: {}", self.config.is_dry_run,);
        let span = Span::styled(message, Style::new().dim());
        let paragraph = Paragraph::new(span).left_aligned();
        frame.render_widget(paragraph, top);
        Ok(())
    }
}
