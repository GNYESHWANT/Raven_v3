import math
from collections.abc import Iterable

from .dataset_schema import DatasetRecord


class DatasetValidationError(ValueError):
    pass


class DatasetValidator:
    def validate(self, records: Iterable[DatasetRecord]) -> list[str]:
        errors: list[str] = []
        record_ids: set[str] = set()
        for record in records:
            if not record.record_id:
                errors.append("empty record_id")
            elif record.record_id in record_ids:
                errors.append(f"duplicate record_id: {record.record_id}")
            record_ids.add(record.record_id)

            if record.timestamp_ns < 0:
                errors.append(f"{record.record_id}: negative timestamp")
            if record.sequence_number < 0:
                errors.append(f"{record.record_id}: negative sequence_number")
            if not record.valid:
                errors.append(f"{record.record_id}: invalid source reading")
            if not math.isfinite(record.value):
                errors.append(f"{record.record_id}: non-finite value")
            if not record.sensor_id:
                errors.append(f"{record.record_id}: empty sensor_id")
            if not record.sensor_type:
                errors.append(f"{record.record_id}: empty sensor_type")
            if not record.physical_units:
                errors.append(f"{record.record_id}: missing physical_units")
            if not record.coordinate_frame:
                errors.append(f"{record.record_id}: missing coordinate_frame")
        return errors

    def require_valid(self, records: Iterable[DatasetRecord]) -> None:
        errors = self.validate(records)
        if errors:
            raise DatasetValidationError("; ".join(errors))
