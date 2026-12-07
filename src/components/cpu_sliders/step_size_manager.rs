use crate::action::Action;

pub(crate) type StepSize = u32;

const AVAILABLE_STEP_SIZES: &[StepSize] = &[1, 1_000, 1_000_000];

#[derive(Default)]
pub(crate) struct StepSizeManager {
    current_idx: usize,
}

impl StepSizeManager {
    pub(crate) fn on_cycle_step_size(&mut self) {
        self.current_idx += 1;
        self.current_idx %= AVAILABLE_STEP_SIZES.len();
    }

    pub(crate) fn get_step_size(&self) -> StepSize {
        AVAILABLE_STEP_SIZES[self.current_idx]
    }

    pub(crate) fn to_display(&self) -> &'static str {
        match self.current_idx {
            0 => "KHz",
            1 => "MHz",
            2 => "GHz",
            _ => "",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_starts_at_first_step_size() {
        let mgr = StepSizeManager::default();
        assert_eq!(mgr.current_idx, 0);
        assert_eq!(mgr.get_step_size(), 1);
    }

    #[test]
    fn step_size_increases() {
        let mut mgr = StepSizeManager::default();
        assert_eq!(mgr.current_idx, 0);
        assert_eq!(mgr.get_step_size(), 1);

        mgr.on_cycle_step_size();

        assert_eq!(mgr.current_idx, 1);
        assert_eq!(mgr.get_step_size(), 1_000);
    }

    #[test]
    fn step_size_rotates() {
        let mut mgr = StepSizeManager::default();
        assert_eq!(mgr.current_idx, 0);
        assert_eq!(mgr.get_step_size(), 1);

        mgr.on_cycle_step_size();
        assert_eq!(mgr.current_idx, 1);
        assert_eq!(mgr.get_step_size(), 1_000);

        mgr.on_cycle_step_size();
        assert_eq!(mgr.current_idx, 2);
        assert_eq!(mgr.get_step_size(), 1_000_000);

        mgr.on_cycle_step_size();
        assert_eq!(mgr.current_idx, 0);
        assert_eq!(mgr.get_step_size(), 1);
    }
}
