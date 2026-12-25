#!/usr/bin/env python3
"""Times Go and Rust safety-web on the same inputs.

usage: run.py GO_DIR RUST_DIR VSCODE ANGULAR [--runs N] [--jobs N,N] [--out FILE]

Runs alternate between engines, output goes to /dev/null and the first round
is discarded, so files are in the page cache for everyone.
"""
import argparse
import json
import os
import re
import statistics
import subprocess
import sys
import time


def run(command):
    start = time.perf_counter()
    process = subprocess.Popen(command, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)
    stats = process.stderr.read()
    _, status, usage = os.wait4(process.pid, 0)
    wall = time.perf_counter() - start
    process.returncode = os.waitstatus_to_exitcode(status)
    counters = {k: float(v) for k, v in re.findall(r"(\w+)=([\d.]+)", stats)}
    # Both CLIs exit 2 for parse errors, including intentionally invalid fixtures.
    expected = 2 if counters.get("failed") else 1 if counters.get("findings") else 0
    if not counters.get("files") or process.returncode != expected:
        raise SystemExit(f"{command} exited {process.returncode}: {stats}")
    rss = usage.ru_maxrss if sys.platform == "darwin" else usage.ru_maxrss * 1024
    return dict(counters, wall=wall, cpu=usage.ru_utime + usage.ru_stime, rss=rss)


def main():
    p = argparse.ArgumentParser()
    p.add_argument("go")
    p.add_argument("rust")
    p.add_argument("vscode")
    p.add_argument("angular")
    p.add_argument("--runs", type=int, default=7)
    p.add_argument("--jobs", default="8")
    p.add_argument("--out")
    a = p.parse_args()
    v, n = a.vscode, a.angular
    syntax = {"vscode": [f"{v}/src", f"{v}/extensions"],
              "angular": [f"{n}/{d}" for d in ("packages", "adev", "devtools", "modules")]}
    typed = {"vscode": ["-project", f"{v}/src/tsconfig.json"], "angular": ["-project", f"{n}/packages/tsconfig.json"]}
    cases = []
    for corpus in syntax:
        cases.append((corpus, "parse+visit", ["tsqr", "-pattern", "__absent__($x)"] + syntax[corpus]))
        cases.append((corpus, "syntax", ["safety-web"] + syntax[corpus]))
        cases.append((corpus, "typed", ["safety-web"] + typed[corpus]))
    results = []
    for jobs in a.jobs.split(","):
        for corpus, mode, (tool, *args) in cases:
            samples = {"go": [], "rust": []}
            for i in range(a.runs + 1):
                for engine, folder in (("go", a.go), ("rust", a.rust)):
                    sample = run([f"{folder}/{tool}", "-stats", "-jobs", jobs, *args])
                    if i:
                        samples[engine].append(sample)
            line = f"{corpus:8} {mode:12} jobs={jobs}"
            for engine, s in samples.items():
                median = {k: statistics.median(x[k] for x in s) for k in s[0]}
                spread = [min(x["wall"] for x in s), max(x["wall"] for x in s)]
                results.append(dict(corpus=corpus, mode=mode, jobs=int(jobs), engine=engine, spread=spread, **median))
                line += (f" | {engine} {median['wall']:.3f}s [{spread[0]:.3f}-{spread[1]:.3f}] cpu {median['cpu']:.2f}s "
                         f"rss {median['rss'] / 2**20:.0f}MB load {median['load_ms']:.0f} scan {median['scan_ms']:.0f} n={median['findings']:.0f} "
                         f"failed={median['failed']:.0f} (automatic {median['automatic']:.0f}, suggested {median['suggested']:.0f}, manual {median['manual']:.0f})")
            print(line, flush=True)
    if a.out:
        with open(a.out, "w") as f:
            json.dump(results, f, indent=1)


if __name__ == "__main__":
    main()
