import hashlib
import json
from dataclasses import asdict, dataclass
from pathlib import Path
from typing import Iterable

from .dataset_schema import DatasetRecord


@dataclass(frozen=True)
class DatasetVersion:
    version: str
    description: str
    checksum: str
    record_count: int

    @classmethod
    def create(
        cls,
        version: str,
        description: str,
        records: Iterable[DatasetRecord],
    ) -> "DatasetVersion":
        digest = hashlib.sha256()
        count = 0
        for record in records:
            digest.update(
                json.dumps(asdict(record), sort_keys=True).encode("utf-8")
            )
            digest.update(b"\n")
            count += 1
        return cls(
            version=version,
            description=description,
            checksum=digest.hexdigest(),
            record_count=count,
        )

    def write_manifest(self, path: Path | str) -> Path:
        destination = Path(path)
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_text(
            json.dumps(asdict(self), indent=2, sort_keys=True) + "\n",
            encoding="utf-8",
        )
        return destination
