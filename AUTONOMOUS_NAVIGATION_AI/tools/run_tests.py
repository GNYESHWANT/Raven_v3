#!/usr/bin/env python3
"""Run tests for each currently implemented autonomous navigation module."""

import argparse
import shutil
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path


PROJECT_ROOT = Path(__file__).resolve().parents[1]
MODULES = (
    (
        "00_PROJECT_CONFIGURATION",
        [
            [sys.executable, "tools/validate_config.py"],
            [sys.executable, "-m", "unittest", "discover", "-s", "tests", "-v"],
        ],
    ),
    (
        "01_SENSOR_ACQUISITION",
        [["cargo", "test", "--all-targets"]],
    ),
    (
        "02_DATA_PREPROCESSING",
        [["cargo", "test", "--all-targets"]],
    ),
    (
        "03_DATASET_ENGINEERING",
        [[sys.executable, "-m", "unittest", "discover", "-s", "tests", "-v"]],
    ),
)


def resolve_cargo() -> str | None:
    cargo = shutil.which("cargo")
    if cargo:
        return cargo

    user_cargo = Path.home() / ".cargo" / "bin" / "cargo"
    return str(user_cargo) if user_cargo.is_file() else None


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--output",
        type=Path,
        default=PROJECT_ROOT / "test-results.txt",
        help="Text file for the complete test log (default: test-results.txt)",
    )
    args = parser.parse_args()

    output_path = args.output.resolve()
    output_path.parent.mkdir(parents=True, exist_ok=True)
    log_lines = [
        "Raven_v3 module test report",
        f"Started: {datetime.now(timezone.utc).isoformat()}",
        f"Repository: {PROJECT_ROOT.parent}",
        "",
    ]

    cargo = resolve_cargo()
    if cargo is None:
        message = (
            "Rust tests require Cargo. Install the stable Rust toolchain "
            "and ensure cargo is on PATH."
        )
        print(message, file=sys.stderr)
        log_lines.extend([message, "Result: FAILED (Cargo unavailable)", ""])
        output_path.write_text("\n".join(log_lines), encoding="utf-8")
        print(f"Test log saved to {output_path}")
        return 2

    failed: list[str] = []
    for module_name, commands in MODULES:
        module_dir = PROJECT_ROOT / module_name
        section = f"\n=== {module_name} ==="
        print(section, flush=True)
        log_lines.extend([section, ""])
        if not module_dir.is_dir():
            message = f"Module directory does not exist: {module_dir}"
            print(message, file=sys.stderr)
            log_lines.extend([message, ""])
            failed.append(module_name)
            continue

        for command in commands:
            resolved_command = [cargo if part == "cargo" else part for part in command]
            command_line = f"$ {' '.join(resolved_command)}"
            print(command_line, flush=True)
            log_lines.extend([command_line, ""])
            result = subprocess.run(
                resolved_command,
                cwd=module_dir,
                stdout=subprocess.PIPE,
                stderr=subprocess.STDOUT,
                text=True,
                check=False,
            )
            if result.stdout:
                print(result.stdout, end="" if result.stdout.endswith("\n") else "\n")
                log_lines.append(result.stdout.rstrip("\n"))
            if result.returncode != 0:
                failure = f"Command exited with status {result.returncode}"
                print(failure, file=sys.stderr)
                log_lines.extend([failure, ""])
                failed.append(f"{module_name} ({' '.join(command)})")
                break

    print("\n=== Test summary ===")
    log_lines.extend(["", "=== Test summary ==="])
    if failed:
        print("Failed:")
        log_lines.append("Failed:")
        for item in failed:
            print(f"- {item}")
            log_lines.append(f"- {item}")
        result_code = 1
        log_lines.append("Result: FAILED")
    else:
        message = "All implemented module tests passed."
        note = (
            "Note: these are module tests; trained vision or RL model inference "
            "tests are not available until those models are implemented."
        )
        print(message)
        print(note)
        log_lines.extend([message, note, "Result: PASSED"])
        result_code = 0

    log_lines.extend(
        [
            f"Finished: {datetime.now(timezone.utc).isoformat()}",
            "",
        ]
    )
    output_path.write_text("\n".join(log_lines), encoding="utf-8")
    print(f"Test log saved to {output_path}")
    return result_code


if __name__ == "__main__":
    raise SystemExit(main())
