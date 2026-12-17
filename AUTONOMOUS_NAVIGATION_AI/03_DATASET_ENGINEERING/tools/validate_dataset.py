#!/usr/bin/env python3
import argparse
import sys
from pathlib import Path

MODULE_ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(MODULE_ROOT))

from dataset_engineering.data_validation import DatasetValidationError, DatasetValidator
from dataset_engineering.dataset_collector import DatasetCollector


def main() -> int:
    parser = argparse.ArgumentParser(description="Validate a JSONL dataset")
    parser.add_argument("--input", type=Path, required=True)
    args = parser.parse_args()

    directory = args.input.parent
    collector = DatasetCollector(directory)
    records = collector.read_jsonl(args.input.name)
    try:
        DatasetValidator().require_valid(records)
    except DatasetValidationError as error:
        print(f"Dataset invalid: {error}", file=sys.stderr)
        return 1
    print(f"Dataset valid: {len(records)} records")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
