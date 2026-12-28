#!/usr/bin/env python3
"""Runs the matrix of SPEC.md on finished apps and measures them from outside.

    python3 runner.py apps.json results/ [--runs 5] [--limit 60] [--only 100000]

README.md describes apps.json. Every app gets the same runs in the same way, and in each round
another app goes first.
"""

import argparse
import json
import os
import queue
import signal
import statistics
import subprocess
import sys
import threading
import time
from collections import namedtuple
from pathlib import Path

MARKS = ["first-frame", "begin", "end"]
SCENARIOS = ["rest", "scroll", "sort", "search", "live"]
ARGUMENTS = ["--rows", "{rows}", "--run", "{run}", "--table", "{table}"]
SAMPLE_EVERY_S = 0.1
PAUSE_S = 1.0
# How long an app may take to end by itself after `end`, where SPEC.md says one second.
EXIT_LIMIT_S = 10.0
# Other programs that use this many cores on average while an app works disturb the run.
DISTURBED_CORES = 1.0

App = namedtuple("App", "name program bundle arguments")
Case = namedtuple("Case", "rows table run")
COLUMNS = (
    "round place app rows table run status note start_ms cpu_s end_bytes peak_bytes "
    "peak_bytes_each work_s processes others_cpu_s exit_code"
).split()

CASES = (
    [Case(rows, "virtual", run) for rows in (1_000, 100_000) for run in SCENARIOS]
    + [Case(1_000, "all", run) for run in SCENARIOS]
    + [Case(1_000_000, "virtual", run) for run in ("rest", "scroll")]
)
WARM_UP = Case(1_000, "virtual", "sort")


def read_apps(path):
    folder = Path(path).resolve().parent
    apps = []
    for entry in json.loads(Path(path).read_text()):
        unknown = set(entry) - {"name", "program", "bundle", "arguments"}
        if unknown:
            raise SystemExit(f"{path}: unknown {', '.join(sorted(unknown))}")
        program, bundle = folder / entry["program"], folder / entry["bundle"]
        for needed in (program, bundle):
            if not needed.exists():
                raise SystemExit(f"{entry['name']}: there is no {needed}")
        apps.append(App(entry["name"], program, bundle, entry.get("arguments", ARGUMENTS)))
    if len({app.name for app in apps}) != len(apps):
        raise SystemExit(f"{path}: two apps have one name")
    return apps


def bundle_bytes(bundle):
    """The bytes of all files in the finished app. A link counts as a link."""
    files = [bundle] if bundle.is_file() else [p for p in bundle.rglob("*") if not p.is_dir()]
    seen = {(f.lstat().st_dev, f.lstat().st_ino): f.lstat().st_size for f in files}
    return sum(seen.values())


def schedule(apps, cases, runs):
    """(round, place, app, case) in the order they run. Round 0 is the warm-up."""
    for place, app in enumerate(apps, 1):
        yield 0, place, app, WARM_UP
    for number in range(1, runs + 1):
        for index, case in enumerate(cases):
            first = (number - 1 + index) % len(apps)
            for place, app in enumerate(apps[first:] + apps[:first], 1):
                yield number, place, app, case


class Meter:
    """Adds up what all the processes of one app use, also those that end on the way."""

    def __init__(self, counters, root):
        self.counters, self.root = counters, root
        self.cpu, self.peaks, self.before = {}, {}, {}
        self.footprint = self.peak = self.processes = 0

    def sample(self):
        found = {}
        for pid in self.counters.processes_of(self.root):
            usage = self.counters.usage(pid)
            if usage:
                # An id can be given again, so the start time belongs to the key.
                found[pid, usage.start] = usage
        for key, usage in found.items():
            self.cpu[key], self.peaks[key] = usage.cpu_s, usage.peak
        self.footprint = sum(usage.footprint for usage in found.values())
        self.peak = max(self.peak, self.footprint)
        self.processes = max(self.processes, len(found))

    def begin(self):
        self.sample()
        self.before = dict(self.cpu)

    def cpu_since_begin(self):
        return sum(cpu - self.before.get(key, 0.0) for key, cpu in self.cpu.items())


class Trouble(Exception):
    """Why a run failed."""


def read_marks(pipe, marks):
    """Notes the time of every line as it comes. None says that the output has ended."""
    with os.fdopen(pipe, "rb", buffering=0) as output:
        rest = b""
        while chunk := output.read(4096):
            now = time.monotonic()
            *lines, rest = (rest + chunk).split(b"\n")
            for line in lines:
                word = line.decode(errors="replace").strip()
                # Frameworks may write lines of their own.
                if word in MARKS:
                    marks.put((word, now))
    marks.put((None, time.monotonic()))


def wait_for(mark, marks, meter, limit):
    """The time of the mark. Samples the app while it waits."""
    end = time.monotonic() + limit
    while True:
        left = end - time.monotonic()
        if left <= 0:
            raise Trouble(f"stopped: no {mark} within {limit:g} s")
        try:
            word, when = marks.get(timeout=min(left, SAMPLE_EVERY_S))
        except queue.Empty:
            meter.sample()
            continue
        if word == mark:
            return when
        raise Trouble(f"{word} came instead of {mark}" if word else f"it ended before {mark}")


def wait_for_exit(pid, limit):
    """The exit code, negative for a signal. None when the app still runs."""
    end = time.monotonic() + limit
    while True:
        done, status = os.waitpid(pid, os.WNOHANG)
        if done:
            return os.waitstatus_to_exitcode(status)
        if time.monotonic() >= end:
            return None
        time.sleep(0.02)


def stop(counters, pid):
    """Ends the app and its helpers. `pid` was not waited for, so it is still the app's."""
    processes = counters.processes_of(pid) - {os.getpid()}
    for which in (signal.SIGTERM, signal.SIGKILL):
        for one in processes:
            try:
                os.kill(one, which)
            except ProcessLookupError:
                pass
        code = wait_for_exit(pid, 3.0)
        if code is not None:
            return code
    raise SystemExit(f"process {pid} cannot be stopped")


def measure(counters, app, case, limit, errors):
    """One run, as a row of the raw table without its place in the schedule."""
    values = case._asdict()
    arguments = [word.format(**values) for word in app.arguments]
    row = dict(values, app=app.name, status="ok", note="")
    marks = queue.Queue()
    pipe, output = os.pipe()
    started = time.monotonic()
    try:
        pid = counters.start(str(app.program), arguments, app.program.parent, output, errors.fileno())
    except OSError as problem:
        os.close(pipe)
        return dict(row, status="failed", note=f"it did not start: {problem.strerror}")
    finally:
        os.close(output)
    threading.Thread(target=read_marks, args=(pipe, marks), daemon=True).start()
    meter, code = Meter(counters, pid), None
    try:
        first = wait_for("first-frame", marks, meter, limit)
        row["start_ms"] = round((first - started) * 1000, 1)
        begin = wait_for("begin", marks, meter, limit)
        meter.begin()
        machine = counters.machine_cpu_s()
        end = wait_for("end", marks, meter, limit)
        meter.sample()
        if not meter.footprint:
            raise Trouble("it was gone before its memory at end could be read")
        others = max(0.0, counters.machine_cpu_s() - machine - meter.cpu_since_begin())
        row.update(
            cpu_s=round(meter.cpu_since_begin(), 4),
            end_bytes=meter.footprint,
            peak_bytes=meter.peak,
            peak_bytes_each=sum(meter.peaks.values()),
            work_s=round(end - begin, 3),
            processes=meter.processes,
            others_cpu_s=round(others, 2),
        )
        code = wait_for_exit(pid, EXIT_LIMIT_S)
        if code is None:
            raise Trouble(f"stopped: it still ran {EXIT_LIMIT_S:g} s after end")
        if code != 0:
            raise Trouble(f"it ended with code {code}")
        if others > DISTURBED_CORES * (end - begin):
            row.update(status="disturbed", note=f"other programs used {others:.1f} s")
    except Trouble as trouble:
        row.update(status="failed", note=str(trouble))
    finally:
        if code is None:
            # An app that has just ended by itself says more with its own code.
            code = wait_for_exit(pid, 0.5 if row["note"].startswith("it ended") else 0)
            code = stop(counters, pid) if code is None else code
    return dict(row, exit_code=code)


def middle(rows, column, scale=1.0, digits=0):
    """The median with the smallest and the largest value."""
    values = [row[column] / scale for row in rows if row.get(column) is not None]
    if not values:
        return "-"
    low, mid, high = (f"{v:,.{digits}f}" for v in (min(values), statistics.median(values), max(values)))
    return f"{mid} ({low} to {high})"


def table(head, lines):
    rule = ["---"] + ["---:"] * (len(head) - 1)
    return ["| " + " | ".join(map(str, line)) + " |" for line in [head, rule, *lines]]


def summary(apps, sizes, rows, about):
    text = ["# Results", "", *(f"- {line}" for line in about), ""]
    text += ["Every number is a median, with the smallest and the largest value in brackets. Failed "
             "runs have no part in it. Disturbed runs do, and both are listed at the end.", ""]
    text += ["## Size", ""]
    text += table(["App", "MB"], [[app.name, f"{sizes[app.name] / 1e6:,.2f}"] for app in apps])
    counted = [row for row in rows if row["round"] > 0]
    for case in dict.fromkeys(Case(row["rows"], row["table"], row["run"]) for row in counted):
        lines = []
        for app in apps:
            mine = [r for r in counted if (r["app"], r["rows"], r["table"], r["run"]) == (app.name, *case)]
            good = [row for row in mine if row["status"] != "failed"]
            lines.append([
                app.name,
                f"{len(good)} of {len(mine)}",
                middle(good, "start_ms"),
                middle(good, "cpu_s", digits=2),
                middle(good, "end_bytes", 1e6, 1),
                middle(good, "peak_bytes", 1e6, 1),
                middle(good, "work_s", digits=2),
                middle(good, "processes"),
            ])
        text += ["", f"## {case.run}, {case.rows:,} rows, {case.table}", ""]
        head = "App,Runs,Start ms,Processor s,Memory MB,Peak MB,Work s,Processes".split(",")
        text += table(head, lines)
    text += ["", "## Runs that failed or were disturbed", ""]
    odd = [row for row in rows if row["status"] != "ok"]
    text += [
        f"- {row['app']}, {row['run']}, {row['rows']:,} rows, {row['table']}, "
        f"{'round ' + str(row['round']) if row['round'] else 'warm-up'}: {row['status']}, {row['note']}"
        for row in odd
    ] or ["None."]
    return "\n".join(text) + "\n"


def about_machine(counters):
    """What the numbers depend on: the Mac, its GPU and its screen."""
    def ask(*command):
        return subprocess.run(command, capture_output=True, text=True).stdout.strip()

    model, chip, cores, memory = (
        ask("sysctl", "-n", name)
        for name in ("hw.model", "machdep.cpu.brand_string", "hw.ncpu", "hw.memsize")
    )
    displays = ask("system_profiler", "SPDisplaysDataType").splitlines()
    wanted = ("Chipset Model", "Metal", "Resolution", "UI Looks like")
    graphics = [line.strip() for line in displays if line.strip().startswith(wanted)]
    before = counters.machine_cpu_s()
    time.sleep(5)
    at_rest = (counters.machine_cpu_s() - before) / 5
    return [
        f"{model}, {chip}, {cores} cores, {int(memory) / 2**30:.0f} GB, macOS {ask('sw_vers', '-productVersion')}",
        "Graphics: " + ("; ".join(graphics) or "none found"),
        f"Before the first run, the machine used {at_rest:.2f} cores.",
    ]


def run_all(counters, apps, cases, runs, limit, folder, about, pause=PAUSE_S):
    folder.mkdir(parents=True, exist_ok=True)
    sizes = {app.name: bundle_bytes(app.bundle) for app in apps}
    rows, began = [], time.monotonic()
    with open(folder / "raw.tsv", "w") as raw, open(folder / "stderr.txt", "w") as errors:
        print(*COLUMNS, sep="\t", file=raw)
        for number, place, app, case in schedule(apps, cases, runs):
            print(f"== {app.name} {case} round {number}", file=errors, flush=True)
            row = dict(measure(counters, app, case, limit, errors), round=number, place=place)
            rows.append(row)
            print(*(row.get(column, "") for column in COLUMNS), sep="\t", file=raw, flush=True)
            print(f"{time.monotonic() - began:7.0f} s  round {number}  {app.name}  {case.run} "
                  f"{case.rows} {case.table}: {row['status']} {row['note']}", file=sys.stderr)
            time.sleep(pause)
    about = [*about, f"{runs} runs of each case took {(time.monotonic() - began) / 60:.1f} minutes."]
    (folder / "summary.md").write_text(summary(apps, sizes, rows, about))
    return rows


def main():
    parser = argparse.ArgumentParser(description="Measures finished apps as SPEC.md says.")
    parser.add_argument("apps", help="the JSON file with the list of apps")
    parser.add_argument("results", type=Path, help="the folder for raw.tsv and summary.md")
    parser.add_argument("--runs", type=int, default=5)
    parser.add_argument("--limit", type=float, default=60, help="seconds to wait for a mark")
    parser.add_argument("--only", type=int, help="only the cases with this many rows")
    options = parser.parse_args()
    if options.runs < 1:
        parser.error("--runs is 1 or more")
    apps = read_apps(options.apps)
    cases = [case for case in CASES if options.only in (None, case.rows)]
    if not apps or not cases:
        parser.error("there is nothing to run")
    import counters

    # Keeps the screen on, or apps would stop drawing. It ends with this program.
    subprocess.Popen(["caffeinate", "-dimu", "-w", str(os.getpid())])
    rows = run_all(counters, apps, cases, options.runs, options.limit, options.results,
                   about_machine(counters))
    print((options.results / "summary.md").read_text())
    return int(any(row["status"] == "failed" for row in rows))


if __name__ == "__main__":
    sys.exit(main())
