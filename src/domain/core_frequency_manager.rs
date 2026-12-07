use color_eyre::eyre::{Ok, bail};
use std::{
    fs::{self, OpenOptions},
    io::ErrorKind,
    sync::{Mutex, MutexGuard, OnceLock},
};

use crate::domain::frequency::{Frecuency, FrecuencyValue};

const MIN_SUPPORTED_FREQUENCY_PATH: &'static str =
    "/sys/devices/system/cpu/cpu0/cpufreq/cpuinfo_min_freq";
const MAX_SUPPORTED_FREQUENCY_PATH: &'static str =
    "/sys/devices/system/cpu/cpu0/cpufreq/cpuinfo_max_freq";
const MIN_CURRENT_FREQUENCY_PATH: &'static str =
    "/sys/devices/system/cpu/cpu0/cpufreq/scaling_min_freq";
const MAX_CURRENT_FREQUENCY_PATH: &'static str =
    "/sys/devices/system/cpu/cpu0/cpufreq/scaling_max_freq";

#[derive(Default)]
pub(crate) struct CoreFrequencyManager {
    dry_run: bool,
    current_max_frequency: Frecuency,
    current_min_frequency: Frecuency,
    initial_max_frequency: Frecuency,
    initial_min_frequency: Frecuency,
    supported_max_frequency: Frecuency,
    supported_min_frequency: Frecuency,
}

impl CoreFrequencyManager {
    fn new(dry_run: bool) -> color_eyre::Result<Self> {
        let mut me = Self {
            dry_run,
            ..Default::default()
        };
        me.load()?;
        if !dry_run && !can_write(MIN_CURRENT_FREQUENCY_PATH) {
            bail!("Cannot write to needed files, run as sudo");
        }
        Ok(me)
    }

    fn load(&mut self) -> color_eyre::Result<()> {
        self.current_max_frequency = read_freq_file(MAX_CURRENT_FREQUENCY_PATH)?;
        self.current_min_frequency = read_freq_file(MIN_CURRENT_FREQUENCY_PATH)?;

        self.initial_max_frequency = read_freq_file(MAX_CURRENT_FREQUENCY_PATH)?;
        self.initial_min_frequency = read_freq_file(MIN_CURRENT_FREQUENCY_PATH)?;

        self.supported_max_frequency = read_freq_file(MAX_SUPPORTED_FREQUENCY_PATH)?;
        self.supported_min_frequency = read_freq_file(MIN_SUPPORTED_FREQUENCY_PATH)?;
        Ok(())
    }

    fn clamp(&self, frequency: Frecuency) -> Frecuency {
        Frecuency::new(
            frequency
                .get_khz()
                .max(self.supported_min_frequency.get_khz())
                .min(self.supported_max_frequency.get_khz()),
        )
    }

    fn set_min(&mut self, frequency: Frecuency) -> color_eyre::Result<()> {
        let clamped_frequency = self.clamp(frequency);

        self.write(MIN_CURRENT_FREQUENCY_PATH, clamped_frequency)?;
        self.current_min_frequency = clamped_frequency;
        Ok(())
    }

    fn set_max(&mut self, frequency: Frecuency) -> color_eyre::Result<()> {
        let clamped_frequency = self.clamp(frequency);

        self.write(MAX_CURRENT_FREQUENCY_PATH, clamped_frequency)?;
        self.current_max_frequency = clamped_frequency;
        Ok(())
    }

    fn reset(&mut self) -> color_eyre::Result<()> {
        self.set_min(self.initial_min_frequency)?;
        self.set_max(self.initial_max_frequency)?;
        Ok(())
    }

    fn write(&self, file_path: &'static str, value: Frecuency) -> color_eyre::Result<()> {
        if self.dry_run {
            return Ok(());
        }
        write_freq_file(file_path, value)
    }
}

/** Value in the cpu files are in KHz */
fn read_freq_file(file_path: &'static str) -> color_eyre::Result<Frecuency> {
    let raw = fs::read_to_string(file_path)?;
    let freq_in_khz: FrecuencyValue = raw.trim().parse::<FrecuencyValue>()?;
    Ok(Frecuency::new(freq_in_khz))
}

/** Value in the cpu files are in KHz */
fn write_freq_file(file_path: &'static str, value: Frecuency) -> color_eyre::Result<()> {
    fs::write(file_path, value.to_display_khz())?;
    Ok(())
}

fn can_write(path: &str) -> bool {
    match OpenOptions::new().write(true).open(path) {
        std::result::Result::Ok(_) => true,
        Err(e) if e.kind() == ErrorKind::PermissionDenied => false,
        Err(_) => false,
    }
}

static CPU_FREQUENCY_MANAGER: OnceLock<Mutex<CoreFrequencyManager>> = OnceLock::new();

pub fn init(dry_run: bool) -> color_eyre::Result<()> {
    CPU_FREQUENCY_MANAGER
        .set(Mutex::new(CoreFrequencyManager::new(dry_run)?))
        .map_err(|_| color_eyre::eyre::eyre!("CPU frequency manager already initialized"))?;
    Ok(())
}

fn freq_manager() -> MutexGuard<'static, CoreFrequencyManager> {
    CPU_FREQUENCY_MANAGER
        .get()
        .expect("cpu frequency manager not initialized")
        .lock()
        .expect("mutex poisoned")
}

pub fn is_dry_run() -> bool {
    freq_manager().dry_run
}

pub fn get_min_supported_frequency() -> Frecuency {
    freq_manager().supported_min_frequency
}

pub fn get_max_supported_frequency() -> Frecuency {
    freq_manager().supported_max_frequency
}

pub fn get_current_min_frequency() -> Frecuency {
    freq_manager().current_min_frequency
}

pub fn get_current_max_frequency() -> Frecuency {
    freq_manager().current_max_frequency
}

pub fn set_current_min_frequency(frequency: Frecuency) -> color_eyre::Result<()> {
    freq_manager().set_min(frequency)
}

pub fn set_current_max_frequency(frequency: Frecuency) -> color_eyre::Result<()> {
    freq_manager().set_max(frequency)
}

pub fn reset_frecuencies() -> color_eyre::Result<()> {
    freq_manager().reset()
}
