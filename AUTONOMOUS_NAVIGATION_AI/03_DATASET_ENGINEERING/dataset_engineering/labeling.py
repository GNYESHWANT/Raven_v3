from typing import Iterable

from .dataset_schema import DatasetRecord


def attach_label(
    records: Iterable[DatasetRecord],
    label_name: str,
    label_value: object,
) -> list[DatasetRecord]:
    return [
        DatasetRecord(
            record_id=record.record_id,
            timestamp_ns=record.timestamp_ns,
            sequence_number=record.sequence_number,
            sensor_id=record.sensor_id,
            sensor_type=record.sensor_type,
            value=record.value,
            physical_units=record.physical_units,
            coordinate_frame=record.coordinate_frame,
            valid=record.valid,
            label={label_name: label_value},
            source=record.source,
            metadata=record.metadata,
        )
        for record in records
    ]
