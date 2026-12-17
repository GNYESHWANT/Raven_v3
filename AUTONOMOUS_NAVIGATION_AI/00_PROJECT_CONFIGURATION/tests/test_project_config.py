import json
import sys
import tempfile
import unittest
from pathlib import Path

MODULE_ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(MODULE_ROOT / "python"))

from project_config.loader import load_project_configuration, validate_project_configuration


class ProjectConfigurationTests(unittest.TestCase):
    def test_default_configuration_loads(self) -> None:
        configuration = load_project_configuration(MODULE_ROOT)

        self.assertEqual(configuration.system["schema_version"], 1)
        self.assertEqual(configuration.system["active_sensor_profile"], "12")
        self.assertEqual(configuration.navigation["modes"], [
            "destination",
            "free_roaming",
            "predefined_route",
        ])
        self.assertEqual(configuration.rl["algorithm"], "PPO")

    def test_both_ultrasonic_profiles_remain_available(self) -> None:
        documents = validate_project_configuration(MODULE_ROOT)
        profiles = documents["ultrasonic"]["profiles"]

        self.assertEqual(profiles["12"]["sensor_count"], 12)
        self.assertEqual(profiles["16"]["sensor_count"], 16)
        self.assertEqual(profiles["16"]["front_count"], 5)
        self.assertEqual(profiles["16"]["rear_count"], 3)
        self.assertEqual(profiles["16"]["right_count"], 4)
        self.assertEqual(profiles["16"]["left_count"], 4)

    def test_missing_configuration_is_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as temporary_directory:
            with self.assertRaises(FileNotFoundError):
                validate_project_configuration(Path(temporary_directory))

    def test_invalid_active_profile_is_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as temporary_directory:
            root = Path(temporary_directory)
            for relative_path in (
                "config/system.json",
                "hardware/cameras.json",
                "hardware/imu.json",
                "hardware/potentiometers.json",
                "hardware/vcu.json",
                "sensors/ultrasonic.json",
                "navigation/modes.json",
                "rl/ppo.json",
                "communication/protocol.json",
                "deployment/development_pc.json",
                "deployment/raspberry_pi_5.json",
            ):
                source = MODULE_ROOT / relative_path
                destination = root / relative_path
                destination.parent.mkdir(parents=True, exist_ok=True)
                destination.write_text(source.read_text(encoding="utf-8"), encoding="utf-8")

            system_path = root / "config/system.json"
            system = json.loads(system_path.read_text(encoding="utf-8"))
            system["active_sensor_profile"] = "24"
            system_path.write_text(json.dumps(system), encoding="utf-8")

            with self.assertRaises(ValueError):
                validate_project_configuration(root)


if __name__ == "__main__":
    unittest.main()
