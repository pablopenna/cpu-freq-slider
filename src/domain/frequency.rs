type FrecuencyValue = u32;
type GigaFrecuencyValue = f32;

#[derive(Default, Clone)]
pub(crate) struct Frecuency {
    khz: FrecuencyValue,
}

impl Frecuency {
    pub(crate) fn new(khz: FrecuencyValue) -> Self {
        Self { khz }
    }

    pub(crate) fn to_khz(&self) -> FrecuencyValue {
        self.khz
    }

    pub(crate) fn to_mhz(&self) -> FrecuencyValue {
        self.khz / 1_000
    }

    pub(crate) fn to_ghz(&self) -> GigaFrecuencyValue {
        self.khz as GigaFrecuencyValue / 1_000_000.0
    }

    pub(crate) fn from_mhz(&mut self, value: FrecuencyValue) {
        self.khz = value * 1_000
    }

    pub(crate) fn from_ghz(&mut self, value: GigaFrecuencyValue) {
        self.khz = value as FrecuencyValue * 1_000_000
    }

    pub(crate) fn from_khz(&mut self, value: FrecuencyValue) {
        self.khz = value
    }
}
