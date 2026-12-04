use color_eyre::eyre::{Ok, bail};
use std::{
    fs::{self, OpenOptions},
    io::ErrorKind,
    sync::{LazyLock, Mutex, MutexGuard},
};

use crate::domain::frequency::Frecuency;

const MIN_SUPPORTED_FREQUENCY_PATH: &'static str =
    "/sys/devices/system/cpu/cpu0/cpufreq/cpuinfo_min_freq";
const MAX_SUPPORTED_FREQUENCY_PATH: &'static str =
    "/sys/devices/system/cpu/cpu0/cpufreq/cpuinfo_max_freq";
const MIN_CURRENT_FREQUENCY_PATH: &'static str =
    "/sys/devices/system/cpu/cpu0/cpufreq/scaling_min_freq";
const MAX_CURRENT_FREQUENCY_PATH: &'static str =
    "/sys/devices/system/cpu/cpu0/cpufreq/scaling_max_freq";

#[derive(Default)]
pub(crate) struct CpuFrequencyManager {
    current_max_frequency: Frecuency,
    current_min_frequency: Frecuency,
    supported_max_frequency: Frecuency,
    supported_min_frequency: Frecuency,
}

impl CpuFrequencyManager {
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
        self.supported_max_frequency = read_freq_file(MAX_SUPPORTED_FREQUENCY_PATH)?;
        self.supported_min_frequency = read_freq_file(MIN_SUPPORTED_FREQUENCY_PATH)?;
        Ok(())
    }
}

/** Value in the cpu files are in KHz */
fn read_freq_file(file_path: &'static str) -> color_eyre::Result<Frecuency> {
    let raw = fs::read_to_string(file_path)?;
    let freq_in_khz = raw.trim().parse::<u32>()?;
    Ok(Frecuency::new(freq_in_khz))
}

/** Value in the cpu files are in KHz */
fn write_freq_file(file_path: &'static str, value: Frecuency) -> color_eyre::Result<()> {
    fs::write(file_path, value.to_khz().to_string())?;
    Ok(())
}

fn can_write(path: &str) -> bool {
    match OpenOptions::new().write(true).open(path) {
        std::result::Result::Ok(_) => true,
        Err(e) if e.kind() == ErrorKind::PermissionDenied => false,
        Err(_) => false,
    }
}

static CPU_FREQUENCY_MANAGER: LazyLock<Mutex<CpuFrequencyManager>> = LazyLock::new(|| {
    Mutex::new(CpuFrequencyManager::new().expect("failed to load CPU frequency manager"))
});

fn freq_manager() -> MutexGuard<'static, CpuFrequencyManager> {
    CPU_FREQUENCY_MANAGER.lock().expect("mutex poisoned")
}

pub fn get_min_supported_frequency() -> Frecuency {
    freq_manager().supported_min_frequency.clone()
}

pub fn get_max_supported_frequency() -> Frecuency {
    freq_manager().supported_max_frequency.clone()
}

pub fn get_current_min_frequency() -> Frecuency {
    freq_manager().current_min_frequency.clone()
}

pub fn get_current_max_frequency() -> Frecuency {
    freq_manager().current_max_frequency.clone()
}

pub fn set_current_min_frequency(value: Frecuency) -> color_eyre::Result<()> {
    let clamped = value
        .to_khz()
        .max(get_min_supported_frequency().to_khz())
        .min(get_max_supported_frequency().to_khz());
    write_freq_file(MIN_CURRENT_FREQUENCY_PATH, Frecuency::new(clamped))
}

pub fn set_current_max_frequency(value: Frecuency) -> color_eyre::Result<()> {
    let clamped = value
        .to_khz()
        .max(get_min_supported_frequency().to_khz())
        .min(get_max_supported_frequency().to_khz());
    write_freq_file(MAX_CURRENT_FREQUENCY_PATH, Frecuency::new(clamped))
}

pub fn reset_frecuencies() -> color_eyre::Result<()> {
    set_current_min_frequency(get_min_supported_frequency())?;
    set_current_max_frequency(get_max_supported_frequency())?;
    Ok(())
}
