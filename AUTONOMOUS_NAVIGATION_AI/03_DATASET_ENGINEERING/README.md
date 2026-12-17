# Module 03 - Dataset Engineering

## Purpose

Creates, validates, labels, augments, splits, stores, and versions sensor
datasets. It does not collect physical sensors directly; it consumes validated
records from Module 02 or synthetic Module 14 data.

## Folder structure

```text
03_DATASET_ENGINEERING/
├── README.md
├── pyproject.toml
├── dataset_engineering/
│   ├── __init__.py
│   ├── dataset_collector.py
│   ├── dataset_schema.py
│   ├── labeling.py
│   ├── augmentation.py
│   ├── data_validation.py
│   ├── dataset_split.py
│   └── dataset_versioning.py
├── tools/
│   ├── generate_dummy_dataset.py
│   └── validate_dataset.py
├── tests/
│   └── test_dataset_engineering.py
└── [component README directories]
```

## Installation

```bash
cd AUTONOMOUS_NAVIGATION_AI/03_DATASET_ENGINEERING
python3 -m venv .venv
source .venv/bin/activate
python -m pip install -e .
```

Windows:

```powershell
cd AUTONOMOUS_NAVIGATION_AI\03_DATASET_ENGINEERING
py -m venv .venv
.venv\Scripts\Activate.ps1
py -m pip install -e .
```

## Execution

```bash
python tools/generate_dummy_dataset.py --output data/dummy
python tools/validate_dataset.py --input data/dummy/dataset.jsonl
python -m unittest discover -s tests -v
```

## Integration contract

- Inputs: Module 02 normalized/validated sensor readings or Module 14
  synthetic episode readings.
- Outputs: JSONL datasets and SHA-256 dataset manifests.
- Module 04 uses the collected records and camera labels for visual ML.
- Module 07 and 15 consume scenario and observation datasets without Python
  acting as an RL training backend.
