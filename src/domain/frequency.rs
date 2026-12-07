pub(crate) type FrecuencyValue = u32;

pub(crate) enum FrecuencyUnit {
    KHz,
    MHz,
    GHz,
}

#[derive(Default, Clone, Copy)]
pub(crate) struct Frecuency {
    khz: FrecuencyValue,
}

impl Frecuency {
    pub(crate) fn new(khz: FrecuencyValue) -> Self {
        Self { khz }
    }

    pub(crate) fn get_khz(&self) -> FrecuencyValue {
        self.khz
    }

    pub(crate) fn to_display_khz(&self) -> String {
        self.khz.to_string()
    }

    pub(crate) fn to_display_mhz(&self) -> String {
        (self.khz / 1_000).to_string()
    }

    pub(crate) fn to_display_ghz(&self) -> String {
        let ghz = self.khz as f32 / 1_000_000.0;
        format!("{ghz:.1}")
    }
}
