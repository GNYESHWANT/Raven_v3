from dataclasses import asdict, dataclass, field
from typing import Mapping


@dataclass(frozen=True)
class DatasetRecord:
    record_id: str
    timestamp_ns: int
    sequence_number: int
    sensor_id: str
    sensor_type: str
    value: float
    physical_units: str
    coordinate_frame: str
    valid: bool
    label: Mapping[str, object] | None = None
    source: str = "synthetic"
    metadata: Mapping[str, object] = field(default_factory=dict)

    def to_dict(self) -> dict[str, object]:
        return asdict(self)
