import json
from pathlib import Path
from typing import Iterable

from .dataset_schema import DatasetRecord


class DatasetCollector:
    def __init__(self, output_directory: Path | str) -> None:
        self.output_directory = Path(output_directory)
        self.output_directory.mkdir(parents=True, exist_ok=True)

    def write_jsonl(self, filename: str, records: Iterable[DatasetRecord]) -> Path:
        destination = self.output_directory / filename
        with destination.open("w", encoding="utf-8") as handle:
            for record in records:
                handle.write(json.dumps(record.to_dict(), sort_keys=True) + "\n")
        return destination

    def read_jsonl(self, filename: str) -> list[DatasetRecord]:
        source = self.output_directory / filename
        records: list[DatasetRecord] = []
        with source.open("r", encoding="utf-8") as handle:
            for line in handle:
                if line.strip():
                    data = json.loads(line)
                    records.append(DatasetRecord(**data))
        return records
