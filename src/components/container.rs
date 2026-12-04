use crossterm::event::KeyEvent;
use ratatui::{prelude::*, widgets::*};
use tokio::sync::mpsc::UnboundedSender;

use super::Component;
use crate::{action::Action, config::Config};

const MAX_CHILDREN: u8 = 8;

#[derive(Default)]
pub struct Container {
    command_tx: Option<UnboundedSender<Action>>,
    config: Config,
    children: Vec<Box<dyn Component>>,
}

impl Container {
    pub fn new(children: Vec<Box<dyn Component>>) -> Self {
        Self {
            children,
            ..Default::default()
        }
    }
}

impl Component for Container {
    fn register_action_handler(&mut self, tx: UnboundedSender<Action>) -> color_eyre::Result<()> {
        self.command_tx = Some(tx.clone());
        for child in &mut self.children {
            child.register_action_handler(tx.clone())?;
        }
        Ok(())
    }

    fn register_config_handler(&mut self, config: Config) -> color_eyre::Result<()> {
        for child in &mut self.children {
            child.register_config_handler(config.clone())?;
        }
        self.config = config;
        Ok(())
    }

    fn init(&mut self, area: Size) -> color_eyre::Result<()> {
        for child in &mut self.children {
            child.init(area)?;
        }
        Ok(())
    }

    fn update(&mut self, action: Action) -> color_eyre::Result<Option<Action>> {
        for child in &mut self.children {
            if let Some(action) = child.update(action.clone())? {
                if let Some(tx) = &self.command_tx {
                    tx.send(action)?;
                }
            }
        }
        Ok(None)
    }

    fn handle_key_event(&mut self, key: KeyEvent) -> color_eyre::Result<Option<Action>> {
        match key.code {
            _ => {}
        }

        for child in &mut self.children {
            child.handle_key_event(key.clone())?;
        }

        Ok(None)
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect) -> color_eyre::Result<()> {
        let outer_block = Block::bordered()
            .title("CPU-FREQ-SLIDER")
            .title_alignment(Alignment::Center)
            .style(Style::default());

        let outer_area = area;
        let inner_area = outer_block.inner(outer_area);

        let length = self.children.len().min(MAX_CHILDREN.into());
        let constraints = vec![Constraint::Ratio(1, length as u32); length];
        let divisions = Layout::vertical(constraints).split(inner_area);

        frame.render_widget(outer_block, outer_area);
        for (child, area) in self.children.iter_mut().zip(divisions.iter()) {
            child.draw(frame, *area)?;
        }

        Ok(())
    }
}
