from dataclasses import dataclass
from typing import Mapping


@dataclass(frozen=True)
class ProjectConfiguration:
    system: Mapping[str, object]
    cameras: Mapping[str, object]
    imu: Mapping[str, object]
    potentiometers: Mapping[str, object]
    vcu: Mapping[str, object]
    ultrasonic: Mapping[str, object]
    navigation: Mapping[str, object]
    rl: Mapping[str, object]
    communication: Mapping[str, object]
    development_pc: Mapping[str, object]
    raspberry_pi_5: Mapping[str, object]
