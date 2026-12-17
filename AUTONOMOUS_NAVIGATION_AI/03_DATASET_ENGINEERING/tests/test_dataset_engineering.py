import sys
import tempfile
import unittest
from pathlib import Path

MODULE_ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(MODULE_ROOT))

from dataset_engineering.augmentation import augment_gaussian_noise
from dataset_engineering.data_validation import DatasetValidationError, DatasetValidator
from dataset_engineering.dataset_collector import DatasetCollector
from dataset_engineering.dataset_schema import DatasetRecord
from dataset_engineering.dataset_split import deterministic_split
from dataset_engineering.dataset_versioning import DatasetVersion
from dataset_engineering.labeling import attach_label


def record(record_id: str, value: float = 1.0) -> DatasetRecord:
    return DatasetRecord(
        record_id=record_id,
        timestamp_ns=1_700_000_000_000_000_000,
        sequence_number=1,
        sensor_id="ultrasonic_GY_11",
        sensor_type="ultrasonic",
        value=value,
        physical_units="m",
        coordinate_frame="robot/base",
        valid=True,
    )


class DatasetEngineeringTests(unittest.TestCase):
    def test_schema_and_validation(self) -> None:
        DatasetValidator().require_valid([record("one")])
        invalid = [record(""), record("bad", float("nan"))]
        with self.assertRaises(DatasetValidationError):
            DatasetValidator().require_valid(invalid)

    def test_jsonl_round_trip(self) -> None:
        with tempfile.TemporaryDirectory() as temporary_directory:
            collector = DatasetCollector(temporary_directory)
            collector.write_jsonl("dataset.jsonl", [record("one")])
            loaded = collector.read_jsonl("dataset.jsonl")
            self.assertEqual(loaded, [record("one")])

    def test_deterministic_split_is_reproducible(self) -> None:
        records = [record(f"record_{index}") for index in range(100)]
        first = deterministic_split(records, lambda item: item.record_id)
        second = deterministic_split(records, lambda item: item.record_id)
        self.assertEqual(first, second)
        self.assertEqual(
            len(first["train"]) + len(first["validation"]) + len(first["test"]),
            100,
        )

    def test_labeling_and_seeded_augmentation(self) -> None:
        labeled = attach_label([record("one")], "class", "clear")
        self.assertEqual(labeled[0].label, {"class": "clear"})
        augmented = augment_gaussian_noise(labeled, sigma=0.1, seed=42)
        repeated = augment_gaussian_noise(labeled, sigma=0.1, seed=42)
        self.assertEqual(augmented, repeated)

    def test_duplicate_record_ids_are_rejected(self) -> None:
        errors = DatasetValidator().validate([record("same"), record("same")])
        self.assertTrue(any("duplicate record_id" in error for error in errors))

    def test_dataset_version_manifest(self) -> None:
        records = [record("one"), record("two")]
        version = DatasetVersion.create("v1", "test", records)
        self.assertEqual(version.record_count, 2)
        self.assertEqual(len(version.checksum), 64)
        with tempfile.TemporaryDirectory() as temporary_directory:
            manifest = version.write_manifest(Path(temporary_directory) / "manifest.json")
            self.assertTrue(manifest.is_file())


if __name__ == "__main__":
    unittest.main()
