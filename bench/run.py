"""Runs every benchmark cell in fresh processes and appends one JSON line per process to
bench/results/<date>-<machine>.jsonl.

Usage: python bench/run.py --cache DIR

It first checks that scribal's output equals html2text's for every document of every workload,
and before each process it waits for the 1-minute load average to be at most 8. Any difference,
or a load that stays higher, stops the run.
"""

import argparse
import datetime
import json
import os
import platform
import re
import subprocess
import sys
import time
from pathlib import Path
from typing import Any, Dict, List, Tuple

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import contenders  # noqa: E402
import workloads  # noqa: E402

MAX_LOAD = 8.0
LOAD_WAIT = 900  # seconds to wait for the load to fall before giving up
REPS = 5  # fresh processes per cell; each cell reports their median
CONTENDERS = ("scribal", "html2text", "markdownify", "html-to-markdown")
HEADLINE = "wikipedia"
HEADLINE_THREADS = (1, 4, 16)


def command(*args: str) -> str:
    return subprocess.run(args, check=True, capture_output=True, text=True).stdout.strip()


def machine() -> Dict[str, Any]:
    system = platform.system()
    if system == "Darwin":
        cpu = command("sysctl", "-n", "machdep.cpu.brand_string")
        ram = int(command("sysctl", "-n", "hw.memsize"))
    elif system == "Linux":
        info = Path("/proc/cpuinfo").read_text()
        cpu = re.search(r"model name\s*:\s*(.*)", info).group(1)  # type: ignore[union-attr]
        ram = int(re.search(r"MemTotal:\s*(\d+)", Path("/proc/meminfo").read_text()).group(1)) * 1024  # type: ignore[union-attr]
    else:
        raise SystemExit(f"no machine probe for {system}")
    return {
        "machine": cpu,
        "cores": os.cpu_count(),
        "ramGB": round(ram / 2**30),
        "os": f"{system} {platform.release()} {platform.machine()}",
        "python": platform.python_version(),
    }


def check_load() -> float:
    """Waits (up to LOAD_WAIT seconds) for the 1-minute load to fall to MAX_LOAD; returns it."""
    deadline = time.monotonic() + LOAD_WAIT
    while True:
        load1 = os.getloadavg()[0]
        if load1 <= MAX_LOAD:
            return load1
        if time.monotonic() > deadline:
            raise SystemExit(f"1-minute load is {load1:.2f} (limit {MAX_LOAD}); not benchmarking")
        time.sleep(10)


def verify(cache: Path) -> None:
    ours, theirs = contenders.load("scribal"), contenders.load("html2text")
    for name in workloads.NAMES:
        work = workloads.load(name, cache)
        for i, doc in enumerate(work.docs):
            if ours.convert(doc, work.settings) != theirs.convert(doc, work.settings):
                raise SystemExit(f"scribal and html2text differ on {name} document {i}")
        print(f"verified: {name} ({len(work.docs)} documents) identical to html2text")


def cells() -> List[Tuple[str, str, int]]:
    out = []
    for name in workloads.NAMES:
        threads = HEADLINE_THREADS if name == HEADLINE else (1,)
        out += [(c, name, t) for t in threads for c in CONTENDERS]
    return out


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--cache", required=True, type=Path, help="where fetched pages are kept")
    args = parser.parse_args()
    check_load()
    verify(args.cache)
    info = machine()
    slug = re.sub(r"[^a-z0-9]+", "-", info["machine"].lower()).strip("-")
    out = HERE / "results" / f"{datetime.date.today().isoformat()}-{slug}.jsonl"
    with out.open("a", encoding="utf-8") as sink:
        for contender, name, threads in cells():
            for rep in range(1, REPS + 1):
                load1 = check_load()
                result = command(sys.executable, str(HERE / "cell.py"), "--contender", contender,
                                 "--workload", name, "--threads", str(threads),
                                 "--cache", str(args.cache))
                record = {**json.loads(result), "rep": rep, "load1": round(load1, 2), **info}
                sink.write(json.dumps(record) + "\n")
                sink.flush()
                print(f"{contender:>16} {name:>10} x{threads:<2} rep {rep}: "
                      f"{record['MBps']:.2f} MB/s, {record['msPerDoc']:.3f} ms/doc")
    print(f"wrote {out}")


if __name__ == "__main__":
    main()
