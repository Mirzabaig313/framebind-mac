"""python3 -m unittest, in this folder. The tests of the counters need a Mac."""

import json
import os
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path
from unittest import mock

import runner
from runner import App, Case

HERE = Path(__file__).resolve().parent
CASE = Case(1_000, "virtual", "rest")
MB = 1e6
on_a_mac = unittest.skipUnless(sys.platform == "darwin", "needs a Mac")


def app(name, *words):
    return App(name, Path(sys.executable), HERE, [str(HERE / "fake_app.py"), *words])


def row(name, number, status="ok", **values):
    return dict(CASE._asdict(), app=name, round=number, status=status, note="why", **values)


class Order(unittest.TestCase):
    def test_apps_take_turns_and_each_goes_first(self):
        apps = [app(name) for name in "abc"]
        cases = [CASE, Case(1_000, "all", "rest")]
        steps = list(runner.schedule(apps, cases, 3))
        self.assertEqual([(s[0], s[2].name) for s in steps[:3]], [(0, "a"), (0, "b"), (0, "c")])
        for case in cases:
            order = "".join(s[2].name for s in steps[3:] if s[3] == case)
            turns = [order[i : i + 3] for i in (0, 3, 6)]
            self.assertEqual(sorted(turns), ["abc", "bca", "cab"])

    def test_the_matrix_is_the_one_of_the_description(self):
        self.assertEqual(len(runner.CASES), 17)
        self.assertEqual(len(set(runner.CASES)), 17)
        long = [case.run for case in runner.CASES if case.rows == 1_000_000]
        self.assertEqual(long, ["rest", "scroll"])


class Files(unittest.TestCase):
    def test_a_link_is_not_followed_and_a_file_counts_once(self):
        with tempfile.TemporaryDirectory() as folder:
            bundle = Path(folder)
            (bundle / "in").mkdir()
            (bundle / "in" / "file").write_bytes(b"x" * 1000)
            os.link(bundle / "in" / "file", bundle / "again")
            (bundle / "link").symlink_to("in/file")
            self.assertEqual(runner.bundle_bytes(bundle), 1000 + len("in/file"))

    def test_a_wrong_list_of_apps_is_refused(self):
        with tempfile.TemporaryDirectory() as folder:
            apps = Path(folder, "apps.json")
            good = {"name": "a", "program": "apps.json", "bundle": "apps.json"}
            apps.write_text(json.dumps([good]))
            self.assertEqual(runner.read_apps(apps)[0].arguments, runner.ARGUMENTS)
            for wrong in ([good, good], [dict(good, program="none")], [dict(good, fast=True)]):
                apps.write_text(json.dumps(wrong))
                with self.assertRaises(SystemExit):
                    runner.read_apps(apps)


class Summary(unittest.TestCase):
    def test_medians_and_every_odd_run_are_shown(self):
        rows = [row("a", 1, cpu_s=1.0), row("a", 2, "disturbed", cpu_s=9.0), row("a", 3, cpu_s=2.0)]
        rows += [row("b", 0, cpu_s=7.0), row("b", 1, "failed", cpu_s=5.0)]
        text = runner.summary([app("a"), app("b")], {"a": 2_500_000, "b": 1}, rows, ["A Mac"])
        self.assertIn("| a | 2.50 |", text)
        self.assertIn("| a | 3 of 3 | - | 2.00 (1.00 to 9.00) |", text)
        self.assertIn("| b | 0 of 1 | - | - |", text)
        self.assertIn("- a, rest, 1,000 rows, virtual, round 2: disturbed, why", text)
        self.assertIn("- b, rest, 1,000 rows, virtual, round 1: failed, why", text)


@on_a_mac
class Counters(unittest.TestCase):
    def setUp(self):
        import counters

        self.counters = counters
        # Whatever else the machine does, only one test is about it.
        calm = mock.patch.object(runner, "DISTURBED_CORES", 1_000.0)
        calm.start()
        self.addCleanup(calm.stop)

    def measure(self, one, limit=20):
        with tempfile.TemporaryFile("w") as errors:
            return runner.measure(self.counters, one, CASE, limit, errors)

    def test_processor_time_and_memory_are_those_of_the_app(self):
        found = self.measure(app("a", "work", "200"))
        self.assertEqual((found["status"], found["exit_code"]), ("ok", 0), found)
        self.assertTrue(300 < found["start_ms"] < 2_000, found)
        self.assertTrue(0.4 <= found["cpu_s"] < 0.9, found)
        self.assertTrue(200 * MB < found["peak_bytes"] < 300 * MB, found)
        self.assertLess(found["end_bytes"], 100 * MB, "the memory was given back")
        self.assertTrue(0.6 < found["work_s"] < 1.5, found)

    def test_children_and_helpers_are_counted(self):
        for behaviour in ("child", "helper"):
            found = self.measure(app("a", behaviour, "100"))
            self.assertEqual(found["status"], "ok", found)
            self.assertGreaterEqual(found["processes"], 2, found)
            self.assertGreaterEqual(found["cpu_s"], 0.4, found)
            self.assertGreater(found["end_bytes"], 100 * MB, found)

    def test_the_helpers_of_a_web_view_are_counted(self):
        with tempfile.TemporaryDirectory() as folder:
            program = Path(folder, "web")
            subprocess.run(["swiftc", str(HERE / "web_view.swift"), "-o", str(program)], check=True)
            found = self.measure(App("web", program, program, []), limit=60)
        self.assertEqual(found["status"], "ok", found)
        self.assertGreaterEqual(found["processes"], 3, found)
        self.assertGreaterEqual(found["cpu_s"], 0.9, found)
        self.assertGreater(found["end_bytes"], 30 * MB, found)

    def test_what_goes_wrong_is_said_and_the_app_is_stopped(self):
        with mock.patch.object(runner, "EXIT_LIMIT_S", 1.0):
            for behaviour, note in [
                ("crash", "it ended before first-frame"),
                ("hang", "stopped: no first-frame within 2 s"),
                ("wrong-order", "end came instead of begin"),
                ("code", "it ended with code 3"),
                ("stay", "stopped: it still ran 1 s after end"),
                ("quick", "it was gone before its memory at end could be read"),
            ]:
                before = time.monotonic()
                found = self.measure(app("a", behaviour), limit=2)
                self.assertEqual((found["status"], found["note"]), ("failed", note))
                self.assertLess(time.monotonic() - before, 10)
            missing = App("a", Path("/no/program"), HERE, [])
            self.assertIn("did not start", self.measure(missing)["note"])

    def test_a_busy_machine_is_noticed(self):
        with mock.patch.object(runner, "DISTURBED_CORES", -1.0):
            self.assertEqual(self.measure(app("a", "work"))["status"], "disturbed")

    def test_the_whole_program(self):
        with tempfile.TemporaryDirectory() as folder:
            apps, results = [app("a", "work"), app("b", "code")], Path(folder, "results")
            with mock.patch("sys.stderr"):
                rows = runner.run_all(self.counters, apps, [CASE], 2, 20, results, ["A Mac"], 0)
            self.assertEqual([r["status"] for r in rows].count("failed"), 3)
            self.assertEqual(len((results / "raw.tsv").read_text().splitlines()), 1 + 2 + 4)
            self.assertIn("| a | 2 of 2 |", (results / "summary.md").read_text())


if __name__ == "__main__":
    unittest.main()
