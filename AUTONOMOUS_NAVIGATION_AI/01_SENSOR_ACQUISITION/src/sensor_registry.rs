use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SensorType {
    Ultrasonic,
    Camera,
    Imu,
    Potentiometer,
}

#[derive(Debug, Clone)]
pub struct SensorProfile {
    pub name: String,
    pub sensor_count: usize,
    pub sensor_ids: Vec<String>,
    pub mounting_status: Option<String>,
    pub front_notation: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
struct SystemConfig {
    active_sensor_profile: String,
}

#[derive(Debug, Deserialize)]
struct UltrasonicConfig {
    measurement_units: String,
    profiles: HashMap<String, UltrasonicProfile>,
}

#[derive(Debug, Deserialize)]
struct UltrasonicProfile {
    sensor_count: usize,
    mounting_status: String,
    sensor_ids: Vec<String>,
    #[serde(default)]
    front_notation: Option<Vec<String>>,
}

#[derive(Debug, Clone)]
pub struct SensorRegistry {
    module_root: PathBuf,
    active_profile_name: String,
    active_profile: SensorProfile,
    measurement_units: String,
}

impl SensorRegistry {
    pub fn load(module_root: impl AsRef<Path>) -> Result<Self, String> {
        let module_root = module_root.as_ref();
        let configuration_root = module_root.join("..").join("00_PROJECT_CONFIGURATION");

        let system: SystemConfig = read_json(&configuration_root.join("config/system.json"))?;
        let ultrasonic: UltrasonicConfig =
            read_json(&configuration_root.join("sensors/ultrasonic.json"))?;

        let active_profile_name = system.active_sensor_profile;
        let profile = ultrasonic
            .profiles
            .get(&active_profile_name)
            .ok_or_else(|| {
                format!(
                    "active ultrasonic profile '{}' is not defined",
                    active_profile_name
                )
            })?;

        if profile.sensor_ids.len() != profile.sensor_count {
            return Err(format!(
                "ultrasonic profile '{}' declares {} sensors but provides {} IDs",
                active_profile_name,
                profile.sensor_count,
                profile.sensor_ids.len()
            ));
        }

        Ok(Self {
            module_root: module_root.to_path_buf(),
            active_profile_name: active_profile_name.clone(),
            active_profile: SensorProfile {
                name: active_profile_name,
                sensor_count: profile.sensor_count,
                sensor_ids: profile.sensor_ids.clone(),
                mounting_status: Some(profile.mounting_status.clone()),
                front_notation: profile.front_notation.clone(),
            },
            measurement_units: ultrasonic.measurement_units,
        })
    }

    pub fn active_profile(&self) -> &SensorProfile {
        &self.active_profile
    }

    pub fn active_profile_name(&self) -> &str {
        &self.active_profile_name
    }

    pub fn measurement_units(&self) -> &str {
        &self.measurement_units
    }

    pub fn module_root(&self) -> &Path {
        &self.module_root
    }
}

fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, String> {
    let contents = fs::read_to_string(path)
        .map_err(|error| format!("failed to read {}: {error}", path.display()))?;
    serde_json::from_str(&contents)
        .map_err(|error| format!("failed to parse {}: {error}", path.display()))
}
