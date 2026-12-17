import copy
import random
from typing import Iterable

from .dataset_schema import DatasetRecord


def augment_gaussian_noise(
    records: Iterable[DatasetRecord],
    sigma: float,
    seed: int,
) -> list[DatasetRecord]:
    if sigma < 0:
        raise ValueError("sigma must be non-negative")
    rng = random.Random(seed)
    augmented: list[DatasetRecord] = []
    for record in records:
        noisy = copy.deepcopy(record)
        noisy_value = record.value + rng.gauss(0.0, sigma)
        metadata = dict(record.metadata)
        metadata["augmentation"] = "gaussian_noise"
        metadata["augmentation_seed"] = seed
        augmented.append(
            DatasetRecord(
                record_id=f"{record.record_id}_aug",
                timestamp_ns=record.timestamp_ns,
                sequence_number=record.sequence_number,
                sensor_id=record.sensor_id,
                sensor_type=record.sensor_type,
                value=noisy_value,
                physical_units=record.physical_units,
                coordinate_frame=record.coordinate_frame,
                valid=record.valid,
                label=record.label,
                source=record.source,
                metadata=metadata,
            )
        )
    return augmented
