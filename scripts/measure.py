"""Compare six samples after warm-up. Reverse the run order in the second block."""

import statistics
import subprocess
import sys
from pathlib import Path


def measure(workload, programs):
    samples = {name: [] for name in programs}
    checks = set()
    for order in (list(programs), list(reversed(programs))):
        for name in order:
            output = subprocess.check_output([programs[name], workload, "4"], text=True)
            rows = [tuple(map(int, row.split())) for row in output.splitlines()]
            if len(rows) != 4:
                raise SystemExit(f"{name} returned {len(rows)} samples for {workload}")
            checks.update(checksum for _, checksum in rows)
            samples[name].extend(ns for ns, _ in rows[1:])
    if len(checks) != 1:
        raise SystemExit(f"Different checksums for {workload} {checks}")
    times = [statistics.median(group) / 1e6 for group in samples.values()]
    print(workload, *(f"{ms:.4f}" for ms in times), checks.pop(), sep="\t", flush=True)


if __name__ == "__main__":
    root = Path(sys.argv[1])
    binaries = {"Rust_ms": root / "target/release/benchmark"}
    if (root / "old").exists():
        binaries["Previous_ms"] = root / "old"
    binaries["Blood_ms"] = root / "current"
    print("Workload", *binaries, "Checksum", sep="\t", flush=True)
    for case in ("parse", "pair", "battle", "ivs", "fantasy1", "fantasy", "full"):
        measure(case, binaries)
