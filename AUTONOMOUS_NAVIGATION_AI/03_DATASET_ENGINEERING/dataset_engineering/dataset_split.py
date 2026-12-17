import hashlib
from collections.abc import Iterable
from typing import TypeVar


T = TypeVar("T")


def deterministic_split(
    items: Iterable[T],
    key_getter,
    train_ratio: float = 0.70,
    validation_ratio: float = 0.15,
    seed: str = "raven_v3",
) -> dict[str, list[T]]:
    if not 0 < train_ratio < 1:
        raise ValueError("train_ratio must be between zero and one")
    if not 0 <= validation_ratio < 1:
        raise ValueError("validation_ratio must be between zero and one")
    if train_ratio + validation_ratio >= 1:
        raise ValueError("train_ratio plus validation_ratio must be below one")

    train: list[T] = []
    validation: list[T] = []
    test: list[T] = []
    for item in items:
        key = str(key_getter(item))
        digest = hashlib.sha256(f"{seed}:{key}".encode("utf-8")).digest()
        bucket = int.from_bytes(digest[:8], "big") / (1 << 64)
        if bucket < train_ratio:
            train.append(item)
        elif bucket < train_ratio + validation_ratio:
            validation.append(item)
        else:
            test.append(item)
    return {"train": train, "validation": validation, "test": test}
