use ratatui::{layout::Flex, prelude::*, widgets::*};
use tokio::sync::mpsc::UnboundedSender;
use tui_slider::{Slider, SliderOrientation, SliderState};

use crate::components::Component;
use crate::components::cpu_sliders::step_size_manager::StepSizeManager;
use crate::domain::core_frequency_manager::{
    get_current_max_frequency, get_current_min_frequency, get_max_supported_frequency,
    get_min_supported_frequency, reset_frecuencies, set_current_max_frequency,
    set_current_min_frequency,
};
use crate::domain::frequency::Frecuency;
use crate::{action::Action, app::Mode, config::Config};

#[derive(Default, PartialEq, Clone, Copy)]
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

    max_slider_state: SliderState,
    min_slider_state: SliderState,

    max_supported_freq: Frecuency,
    min_supported_freq: Frecuency,
    max_current_freq: Frecuency,
    min_current_freq: Frecuency,

    step_size_manager: StepSizeManager,
}

impl CpuSliders {
    pub fn new() -> Self {
        let mut instance = Self {
            ..Default::default()
        };
        instance.update_sliders_step_size();
        let _ = instance.load_data_from_manager();
        instance
    }

    fn update_sliders_step_size(&mut self) {
        self.max_slider_state
            .set_step(self.step_size_manager.get_step_size().into());
        self.min_slider_state
            .set_step(self.step_size_manager.get_step_size().into());
    }

    fn load_data_from_manager(&mut self) -> color_eyre::Result<()> {
        self.max_current_freq = get_current_max_frequency();
        self.min_current_freq = get_current_min_frequency();
        self.max_supported_freq = get_max_supported_frequency();
        self.min_supported_freq = get_min_supported_frequency();

        self.max_slider_state
            .set_max(self.max_supported_freq.get_khz().into());
        self.max_slider_state
            .set_min(self.min_supported_freq.get_khz().into());
        self.max_slider_state
            .set_value(self.max_current_freq.get_khz().into());

        self.min_slider_state
            .set_max(self.max_supported_freq.get_khz().into());
        self.min_slider_state
            .set_min(self.min_supported_freq.get_khz().into());
        self.min_slider_state
            .set_value(self.min_current_freq.get_khz().into());

        Ok(())
    }

    fn on_toggle_sliders(&mut self) {
        if self.focused_slider == FocusedSlider::Max {
            self.focused_slider = FocusedSlider::Min
        } else {
            self.focused_slider = FocusedSlider::Max
        }
    }

    fn _get_active_slider(&self) -> &SliderState {
        if self.focused_slider == FocusedSlider::Max {
            &self.max_slider_state
        } else {
            &self.min_slider_state
        }
    }

    fn get_active_slider_mut(&mut self) -> &mut SliderState {
        if self.focused_slider == FocusedSlider::Max {
            &mut self.max_slider_state
        } else {
            &mut self.min_slider_state
        }
    }

    fn on_increase_slider(&mut self) -> color_eyre::Result<()> {
        let focus = self.focused_slider;
        let slider = self.get_active_slider_mut();
        slider.step_up();
        let new_frequency = Frecuency::new(slider.value() as u32);

        if focus == FocusedSlider::Max {
            set_current_max_frequency(new_frequency)?;
            return Ok(());
        }

        if focus == FocusedSlider::Min
            && new_frequency.get_khz() <= get_current_max_frequency().get_khz()
        {
            set_current_min_frequency(new_frequency)?;
        } else {
            set_current_min_frequency(get_current_max_frequency())?;
        }

        Ok(())
    }

    fn on_decrease_slider(&mut self) -> color_eyre::Result<()> {
        let focus = self.focused_slider;
        let slider = self.get_active_slider_mut();
        slider.step_down();
        let new_frequency = Frecuency::new(slider.value() as u32);

        if focus == FocusedSlider::Min {
            set_current_min_frequency(new_frequency)?;
            return Ok(());
        }

        if focus == FocusedSlider::Max
            && new_frequency.get_khz() >= get_current_min_frequency().get_khz()
        {
            set_current_max_frequency(new_frequency)?;
        } else {
            set_current_max_frequency(get_current_min_frequency())?;
        }

        Ok(())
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
                self.on_toggle_sliders();
            }
            Action::IncreaseSlider => {
                self.on_increase_slider()?;
            }
            Action::DecreaseSlider => {
                self.on_decrease_slider()?;
            }
            Action::Reset => {
                reset_frecuencies()?;
                self.load_data_from_manager()?;
            }
            Action::CycleStepSize => {
                self.step_size_manager.on_cycle_step_size();
                self.update_sliders_step_size();
            }
            _ => {}
        }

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

        let max_slider = Slider::from_state(&self.max_slider_state)
            .orientation(SliderOrientation::Horizontal)
            .label("Max")
            .show_value(true)
            .style(if self.focused_slider == FocusedSlider::Max {
                &focused_style
            } else {
                &unfocused_style
            });

        let min_slider = Slider::from_state(&self.min_slider_state)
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
