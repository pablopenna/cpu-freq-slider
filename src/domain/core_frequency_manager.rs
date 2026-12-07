use color_eyre::eyre::{Ok, bail};
use std::{
    fs::{self, OpenOptions},
    io::ErrorKind,
    sync::{LazyLock, Mutex, MutexGuard},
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
    current_max_frequency: Frecuency,
    current_min_frequency: Frecuency,
    initial_max_frequency: Frecuency,
    initial_min_frequency: Frecuency,
    supported_max_frequency: Frecuency,
    supported_min_frequency: Frecuency,
}

impl CoreFrequencyManager {
    fn new() -> color_eyre::Result<Self> {
        let mut me = Self {
            ..Default::default()
        };
        me.load()?;
        if !can_write(MIN_CURRENT_FREQUENCY_PATH) {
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

static CPU_FREQUENCY_MANAGER: LazyLock<Mutex<CoreFrequencyManager>> = LazyLock::new(|| {
    Mutex::new(CoreFrequencyManager::new().expect("failed to load CPU frequency manager"))
});

fn freq_manager() -> MutexGuard<'static, CoreFrequencyManager> {
    CPU_FREQUENCY_MANAGER.lock().expect("mutex poisoned")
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
    let clamped_value = frequency
        .get_khz()
        .max(get_min_supported_frequency().get_khz())
        .min(get_max_supported_frequency().get_khz());
    let clamped_frequency = Frecuency::new(clamped_value);

    write_freq_file(MIN_CURRENT_FREQUENCY_PATH, clamped_frequency)?;
    freq_manager().current_min_frequency = clamped_frequency;
    Ok(())
}

pub fn set_current_max_frequency(frequency: Frecuency) -> color_eyre::Result<()> {
    let clamped_value = frequency
        .get_khz()
        .max(get_min_supported_frequency().get_khz())
        .min(get_max_supported_frequency().get_khz());
    let clamped_frequency = Frecuency::new(clamped_value);

    write_freq_file(MAX_CURRENT_FREQUENCY_PATH, clamped_frequency)?;
    freq_manager().current_max_frequency = clamped_frequency;
    Ok(())
}

pub fn reset_frecuencies() -> color_eyre::Result<()> {
    let initial_min = freq_manager().initial_min_frequency;
    set_current_min_frequency(initial_min)?;

    let initial_max = freq_manager().initial_max_frequency;
    set_current_max_frequency(initial_max)?;
    Ok(())
}
