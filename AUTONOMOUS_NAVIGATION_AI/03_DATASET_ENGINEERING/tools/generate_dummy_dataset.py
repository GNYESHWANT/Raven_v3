#!/usr/bin/env python3
import argparse
import sys
from pathlib import Path

MODULE_ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(MODULE_ROOT))

from dataset_engineering.dataset_collector import DatasetCollector
from dataset_engineering.dataset_schema import DatasetRecord
from dataset_engineering.dataset_versioning import DatasetVersion


def main() -> int:
    parser = argparse.ArgumentParser(description="Generate a dummy dataset")
    parser.add_argument("--output", type=Path, default=Path("data/dummy"))
    args = parser.parse_args()

    records = [
        DatasetRecord(
            record_id=f"dummy_{index:03d}",
            timestamp_ns=1_700_000_000_000_000_000 + index,
            sequence_number=index,
            sensor_id="ultrasonic_01" if index % 2 == 0 else "ultrasonic_GY_11",
            sensor_type="ultrasonic",
            value=0.5 + index * 0.01,
            physical_units="m",
            coordinate_frame="robot/base",
            valid=True,
            label={"class": "clear" if index % 3 else "obstacle"},
            source="synthetic",
        )
        for index in range(100)
    ]

    collector = DatasetCollector(args.output)
    destination = collector.write_jsonl("dataset.jsonl", records)
    version = DatasetVersion.create("dummy-v1", "Synthetic dummy dataset", records)
    manifest = version.write_manifest(args.output / "manifest.json")
    print(f"Wrote {len(records)} records to {destination}")
    print(f"Wrote dataset manifest to {manifest}")
    print(f"Checksum: {version.checksum}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
