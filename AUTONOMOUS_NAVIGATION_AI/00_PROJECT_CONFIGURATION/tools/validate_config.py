#!/usr/bin/env python3
import argparse
import json
import sys
from pathlib import Path

MODULE_ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(MODULE_ROOT / "python"))

from project_config.loader import validate_project_configuration


def main() -> int:
    parser = argparse.ArgumentParser(description="Validate Module 00 configuration")
    parser.add_argument(
        "--root",
        type=Path,
        default=MODULE_ROOT,
        help="Module 00 root directory",
    )
    args = parser.parse_args()

    try:
        documents = validate_project_configuration(args.root)
        active_profile = documents["system"]["active_sensor_profile"]
        print(
            f"Configuration valid: active ultrasonic profile={active_profile}; "
            f"loaded {len(documents)} configuration documents."
        )
        return 0
    except (FileNotFoundError, ValueError, json.JSONDecodeError) as exc:
        print(f"Configuration invalid: {exc}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
