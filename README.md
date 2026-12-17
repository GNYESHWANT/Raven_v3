# Raven_v3

This repository is the implementation workspace for the ROS-free autonomous
campus navigation system described in the master project prompt.

The project is implemented modularly under
`AUTONOMOUS_NAVIGATION_AI/`. Module 00, Project Configuration, is complete.

## Module status

| Module | Status |
|---|---|
| 00 — Project Configuration | Implemented and tested |
| 01–19 | Pending |

## Run Module 00 validation

```bash
cd AUTONOMOUS_NAVIGATION_AI/00_PROJECT_CONFIGURATION
python3 tools/validate_config.py
python3 -m unittest discover -s tests -v
```

See [Module 00 documentation](AUTONOMOUS_NAVIGATION_AI/00_PROJECT_CONFIGURATION/README.md)
for configuration details and unresolved hardware confirmations.
