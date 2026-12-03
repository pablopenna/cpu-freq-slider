use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{prelude::*, widgets::*};
use tui_slider::{Slider, SliderOrientation, SliderState};

use super::Component;
use crate::action::Action;

#[derive(Default)]
pub struct Counter {
    pub counter: u8,
    pub message: String,
}

impl Counter {
    pub fn new() -> Self {
        Self::default()
    }

    fn increment(&mut self) -> color_eyre::Result<()> {
        self.counter = self
            .counter
            .checked_add(1)
            .ok_or_else(|| color_eyre::eyre::eyre!("counter is at maximum"))?;
        Ok(())
    }

    fn decrement(&mut self) -> color_eyre::Result<()> {
        self.counter = self
            .counter
            .checked_sub(1)
            .ok_or_else(|| color_eyre::eyre::eyre!("counter is already at 0"))?;
        Ok(())
    }
}

impl Component for Counter {
    fn update(&mut self, action: Action) -> color_eyre::Result<Option<Action>> {
        match action {
            Action::Quit => {
                self.message = String::from("bye!");
            }
            _ => {}
        }
        Ok(None)
    }

    fn handle_key_event(&mut self, key: KeyEvent) -> color_eyre::Result<Option<Action>> {
        match key.code {
            KeyCode::Char('j') => {
                if let Err(error) = self.decrement() {
                    self.message = error.to_string();
                } else {
                    self.message.clear();
                }
            }
            KeyCode::Char('k') => {
                if let Err(error) = self.increment() {
                    self.message = error.to_string();
                } else {
                    self.message.clear();
                }
            }
            _ => {}
        }
        Ok(None)
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect) -> color_eyre::Result<()> {
        frame.render_widget(
            Paragraph::new(format!(
                "
                    Press `Esc`, `Ctrl-C` or `q` to stop running.\n\
                    Press `j` and `k` to decrement and increment the counter respectively.\n\
                    Counter: {}
                    {}
                ",
                self.counter, self.message,
            ))
            .block(
                Block::default()
                    .title("Counter")
                    .title_alignment(Alignment::Center)
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded),
            )
            .style(Style::default().fg(Color::Yellow))
            .alignment(Alignment::Center),
            //frame.area(),
            area,
        );

        let slider_state = SliderState::new(self.counter.into(), 0.0, 255.0);
        let slider = Slider::from_state(&slider_state)
            .orientation(SliderOrientation::Horizontal)
            .label("Volume")
            .show_value(true);
        frame.render_widget(slider, area);

        Ok(())
    }
}
