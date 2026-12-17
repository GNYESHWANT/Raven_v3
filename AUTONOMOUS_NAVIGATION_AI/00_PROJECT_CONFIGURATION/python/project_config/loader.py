import json
from pathlib import Path
from typing import Mapping

from .models import ProjectConfiguration


CONFIG_FILES = {
    "system": "config/system.json",
    "cameras": "hardware/cameras.json",
    "imu": "hardware/imu.json",
    "potentiometers": "hardware/potentiometers.json",
    "vcu": "hardware/vcu.json",
    "ultrasonic": "sensors/ultrasonic.json",
    "navigation": "navigation/modes.json",
    "rl": "rl/ppo.json",
    "communication": "communication/protocol.json",
    "development_pc": "deployment/development_pc.json",
    "raspberry_pi_5": "deployment/raspberry_pi_5.json",
}


def _read_object(path: Path) -> Mapping[str, object]:
    if not path.is_file():
        raise FileNotFoundError(f"Missing configuration file: {path}")

    with path.open("r", encoding="utf-8") as handle:
        value = json.load(handle)

    if not isinstance(value, dict):
        raise ValueError(f"Configuration must contain a JSON object: {path}")
    return value


def _require(mapping: Mapping[str, object], key: str, context: str) -> object:
    if key not in mapping:
        raise ValueError(f"Missing required key '{key}' in {context}")
    return mapping[key]


def validate_project_configuration(root: Path) -> Mapping[str, Mapping[str, object]]:
    root = root.resolve()
    documents = {
        name: _read_object(root / relative_path)
        for name, relative_path in CONFIG_FILES.items()
    }

    system = documents["system"]
    ultrasonic = documents["ultrasonic"]
    vcu = documents["vcu"]

    if _require(system, "schema_version", "config/system.json") != 1:
        raise ValueError("Unsupported configuration schema_version")

    active_profile = _require(system, "active_sensor_profile", "config/system.json")
    profiles = _require(ultrasonic, "profiles", "sensors/ultrasonic.json")
    if not isinstance(profiles, dict) or active_profile not in profiles:
        raise ValueError(
            f"active_sensor_profile '{active_profile}' is not defined in ultrasonic profiles"
        )

    if not isinstance(vcu, dict):
        raise ValueError("VCU configuration must be an object")
    if _require(vcu, "status", "hardware/vcu.json") not in {
        "protocol_unconfirmed",
        "protocol_confirmed",
    }:
        raise ValueError("Invalid VCU protocol status")

    navigation = documents["navigation"]
    modes = _require(navigation, "modes", "navigation/modes.json")
    if not isinstance(modes, list) or set(modes) != {
        "destination",
        "free_roaming",
        "predefined_route",
    }:
        raise ValueError("Navigation modes must contain all three required modes")

    rl = documents["rl"]
    if _require(rl, "algorithm", "rl/ppo.json") != "PPO":
        raise ValueError("Module 00 requires PPO as the initial RL algorithm")

    return documents


def load_project_configuration(root: Path | str) -> ProjectConfiguration:
    documents = validate_project_configuration(Path(root))
    return ProjectConfiguration(
        system=documents["system"],
        cameras=documents["cameras"],
        imu=documents["imu"],
        potentiometers=documents["potentiometers"],
        vcu=documents["vcu"],
        ultrasonic=documents["ultrasonic"],
        navigation=documents["navigation"],
        rl=documents["rl"],
        communication=documents["communication"],
        development_pc=documents["development_pc"],
        raspberry_pi_5=documents["raspberry_pi_5"],
    )
