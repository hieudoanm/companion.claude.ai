#!/usr/bin/env python3
"""Convert packages/data/open-models*.csv into the Rust-embedded JSON in
crates/claude-companion-core/src/.

- open-models.csv -> open_models.json (the model list)
- open-models-bench.csv -> open_models_bench.json (SWE-bench Verified
  % resolved, keyed by Ollama tag; best score across harnesses wins)

Usage: python3 packages/data/open-models-csv-to-json.py
Stdlib only.
"""

import csv
import json
from pathlib import Path

DATA_DIR = Path(__file__).resolve().parent
ROOT = DATA_DIR.parent.parent
SRC_DIR = ROOT / "crates" / "claude-companion-core" / "src"
MODELS_CSV = DATA_DIR / "open-models.csv"
BENCH_CSV = DATA_DIR / "open-models-bench.csv"
MODELS_JSON = SRC_DIR / "open_models.json"
MODELS_JSON_BACKUP = DATA_DIR / "open-models.json"
BENCH_JSON = SRC_DIR / "open_models_bench.json"
BENCH_JSON_BACKUP = DATA_DIR / "open-models-bench.json"

FIELDS = ["id", "name", "params_b", "min_ram_gb", "context"]
INT_FIELDS = {"params_b", "min_ram_gb", "context"}

# HuggingFace id (open-models-bench.csv `open_model_id`) -> Ollama tag in
# open-models.csv. Only unambiguous matches; everything else stays unscored.
HF_TO_OLLAMA = {
    "Qwen/Qwen3-Coder-30B-A3B-Instruct": "qwen3-coder:30b",
    "mistralai/Devstral-Small-2-24B-Instruct-2512": "devstral:24b",
    "Qwen/Qwen2.5-Coder-32B-Instruct": "qwen2.5-coder:32b",
    "openai/gpt-oss-120b": "gpt-oss:120b",
}


def convert_models() -> None:
    rows = []
    with MODELS_CSV.open(newline="") as f:
        for row in csv.DictReader(f):
            entry = {k: row[k] for k in FIELDS}
            for k in INT_FIELDS:
                entry[k] = int(entry[k])
            rows.append(entry)

    rows.sort(key=lambda m: (m["min_ram_gb"], m["id"]))
    for path in (MODELS_JSON, MODELS_JSON_BACKUP):
        path.write_text(json.dumps(rows, indent=2) + "\n")
        print(f"wrote {len(rows)} model(s) -> {path}")


def convert_bench() -> None:
    scores = {}
    with BENCH_CSV.open(newline="") as f:
        for row in csv.DictReader(f):
            ollama_id = HF_TO_OLLAMA.get((row.get("open_model_id") or "").strip())
            pct = (row.get("resolved_pct") or "").strip()
            if not ollama_id or not pct:
                continue
            scores[ollama_id] = max(scores.get(ollama_id, 0.0), float(pct))

    bench = dict(sorted(scores.items()))
    for path in (BENCH_JSON, BENCH_JSON_BACKUP):
        path.write_text(json.dumps(bench, indent=2) + "\n")
        print(f"wrote {len(bench)} bench score(s) -> {path}")


def main() -> None:
    convert_models()
    convert_bench()


if __name__ == "__main__":
    main()
