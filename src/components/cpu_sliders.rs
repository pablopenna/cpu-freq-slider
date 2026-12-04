use crossterm::event::KeyEvent;
use ratatui::{layout::Flex, prelude::*, widgets::*};
use tokio::sync::mpsc::UnboundedSender;
use tui_slider::{Slider, SliderOrientation, SliderState};

use super::Component;
use crate::{action::Action, app::Mode, config::Config};

#[derive(Default, PartialEq)]
enum FocusedSlider {
    Min,
    #[default]
    Max,
}

#[derive(Default)]
pub struct CpuSliders {
    command_tx: Option<UnboundedSender<Action>>,
    config: Config,
    focused_slider: FocusedSlider,
}

impl CpuSliders {
    pub fn new() -> Self {
        Self {
            ..Default::default()
        }
    }
}

impl Component for CpuSliders {
    fn register_action_handler(&mut self, tx: UnboundedSender<Action>) -> color_eyre::Result<()> {
        self.command_tx = Some(tx.clone());
        Ok(())
    }

    fn register_config_handler(&mut self, config: Config) -> color_eyre::Result<()> {
        self.config = config;
        Ok(())
    }

    fn update(&mut self, action: Action) -> color_eyre::Result<Option<Action>> {
        match action {
            Action::SwitchSlider => {
                if self.focused_slider == FocusedSlider::Max {
                    self.focused_slider = FocusedSlider::Min
                } else {
                    self.focused_slider = FocusedSlider::Max
                }
            }
            _ => {}
        }
        Ok(None)
    }

    fn handle_key_event(&mut self, key: KeyEvent) -> color_eyre::Result<Option<Action>> {
        Ok(None)
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect) -> color_eyre::Result<()> {
        let outer_block = Block::new().style(Style::default());
        let outer_block_inner_area = outer_block.inner(area);
        let [inner_block_area] = Layout::vertical(vec![Constraint::Fill(1); 1])
            .flex(layout::Flex::Center)
            .areas(outer_block_inner_area);

        let inner_block = Block::new().style(Style::default());
        let inner_block_inner_area = inner_block.inner(inner_block_area);

        let [sliders_area] = Layout::vertical([Constraint::Length(5)])
            .flex(Flex::Center)
            .areas(inner_block_inner_area);

        let [top, _space_between, bottom] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(3),
            Constraint::Length(1),
        ])
        .areas(sliders_area);

        let [rect_top_mark, rect_top_slider] =
            Layout::horizontal([Constraint::Length(4), Constraint::Percentage(80)])
                .flex(Flex::Center)
                .areas(top);

        let [rect_bottom_mark, rect_bottom_slider] =
            Layout::horizontal([Constraint::Length(4), Constraint::Percentage(80)])
                .flex(Flex::Center)
                .areas(bottom);

        let focused_style = self.config.slider_style(Mode::Home, true);
        let unfocused_style = self.config.slider_style(Mode::Home, false);

        let max_slider_state = SliderState::new(200.0, 0.0, 255.0);
        let max_slider = Slider::from_state(&max_slider_state)
            .orientation(SliderOrientation::Horizontal)
            .label("Max")
            .show_value(true)
            .style(if self.focused_slider == FocusedSlider::Max {
                &focused_style
            } else {
                &unfocused_style
            });

        let min_slider_state = SliderState::new(70.0, 0.0, 255.0);
        let min_slider = Slider::from_state(&min_slider_state)
            .orientation(SliderOrientation::Horizontal)
            .label("Min")
            .show_value(true)
            .style(if self.focused_slider == FocusedSlider::Min {
                &focused_style
            } else {
                &unfocused_style
            });

        frame.render_widget(outer_block, area);
        frame.render_widget(inner_block, inner_block_area);
        frame.render_widget(max_slider, rect_top_slider);
        frame.render_widget(min_slider, rect_bottom_slider);

        frame.render_widget(
            Paragraph::new(">"),
            if self.focused_slider == FocusedSlider::Max {
                rect_top_mark
            } else {
                rect_bottom_mark
            },
        );

        Ok(())
    }
}
