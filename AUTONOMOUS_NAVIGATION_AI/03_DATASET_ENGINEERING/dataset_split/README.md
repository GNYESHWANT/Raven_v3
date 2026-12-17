# Dataset split

Splits use deterministic SHA-256 record-key buckets, preventing random split
differences across runs. Scenario grouping remains to be supplied in later
modules to prevent data leakage.
