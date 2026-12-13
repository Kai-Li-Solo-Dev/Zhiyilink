# AGENTS.md — zhiyilink

- This repository follows Zhiyi engineering discipline: all `units/<unit>/` modules must go through `check-prep` -> `architect` -> `check-design` -> `audit` -> `build-unit` -> `build`. Never hand-write unit implementation files.
- Check environment & progress with `zhiyi doctor` and `zhiyi status <path to this repository>`.
- CI (`.github/workflows/ci.yml`) runs on every PR: `python scripts/run_cases.py` (every unit's cases against the shipped modules), undefined-name check, `python scripts/complexity_ratchet.py` (new code stays at CC <= 10; after simplifying a listed function run it with `--update` and commit the baseline), Markdown link check, and a wheel install that runs `zhiyilink scan/check/guide` on this repository. Run the first two locally before pushing.
