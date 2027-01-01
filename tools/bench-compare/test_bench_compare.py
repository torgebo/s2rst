# SPDX-License-Identifier: Apache-2.0
# SPDX-FileCopyrightText: 2027 Torgeir Børresen <tb@starkad.no>
#
# Original tests for bench_compare.py. They run no benchmark: `cargo`, `gungraun-runner` and
# `valgrind` are stand-ins that come first on PATH, and the repository is a temporary one.
#
# In that repository a "benchmark file" is JSON: {"function": count, "function/id": count}, with
# the keys below for what can go wrong. The stand-in `cargo` turns it into a program that prints
# the counts in the harness's own form.
#
#   "!broken": does not compile          "!crash": exit status 1 after the counts
#   "!text": a line that is not JSON     "!twice": every benchmark is printed twice
#   "!nocount": a result without `Ir`

"""Tests of the instruction-count comparison (`make bench-compare-test`)."""

import contextlib
import io
import json
import os
import subprocess
import sys
import tempfile
import unittest
import unittest.mock
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import bench_compare as bc  # noqa: E402

CARGO = r'''#!@PYTHON@ -IS
import json, os, sys
from pathlib import Path
args = sys.argv[1:]
log = Path(os.environ["STANDIN_LOG"])
if args[0] == "install":
    root = Path(args[args.index("--root") + 1]) / "bin"
    root.mkdir(parents=True, exist_ok=True)
    version = args[args.index("--version") + 1].lstrip("=")
    (root / "gungraun-runner").write_text("#!/bin/sh\necho gungraun-runner " + version + "\n")
    (root / "gungraun-runner").chmod(0o755)
    log.open("a").write("install " + version + "\n")
    sys.exit(0)
assert args[0] == "bench" and "--no-run" in args, args
source = Path(args[args.index("--manifest-path") + 1]).parent
target = Path(os.environ["CARGO_TARGET_DIR"])
names = [args[i + 1] for i, a in enumerate(args) if a == "--bench"]
log.open("a").write("build %s %s in %s\n" % (source, " ".join(names), os.getcwd()))
say = lambda **kw: print(json.dumps(kw))
if (source / "core/src/lib.rs").read_text() == "broken":
    print("error: the library is broken", file=sys.stderr)
    sys.exit(101)
say(reason="compiler-artifact", target={"name": "s2rst", "kind": ["lib"]}, executable=None)
status = 0
for name in names:
    spec = json.loads((source / "core/benches" / (name + ".rs")).read_text())
    if "!broken" in spec:
        print("error: could not compile `s2rst` (bench \"" + name + "\")", file=sys.stderr)
        status = 101
        break
    program = target / "out" / name
    program.parent.mkdir(parents=True, exist_ok=True)
    program.write_text("""#!@PYTHON@ -IS
import json, os, shutil, sys
spec = json.loads(%r)
assert sys.argv[1:] == ["--bench", "--output-format=json"], sys.argv
# The library reads GUNGRAUN_RUNNER while it is compiled. A built program looks on PATH.
runner = %r or shutil.which("gungraun-runner")
assert os.environ["GUNGRAUN_HOME"] and runner, "Is gungraun-runner installed?"
open(os.environ["STANDIN_LOG"], "a").write("runner %%s of %%s\\n" %% (runner, sys.argv[0]))
open(os.environ["STANDIN_LOG"], "a").write("run %%s in %%s\\n" %% (sys.argv[0], os.getcwd()))
for key, count in spec.items():
    if key.startswith("!"): continue
    function, _, id = key.partition("/")
    ir = {} if "!nocount" in spec else {"Ir": {"values": {"new": count}}}
    data = {"parts": [{"metrics": ir}], "total": {"metrics": ir}}
    line = {"benchmark_file": "core/benches/%s.rs", "function_name": function, "group": "g",
            "profiles": [{"tool": "Callgrind", "data": data}]}
    if id: line["id"] = id
    for _ in range(2 if "!twice" in spec else 1): print(json.dumps(line))
if "!text" in spec: print("hello")
if "!crash" in spec:
    print("thread main panicked at somewhere", file=sys.stderr)
    sys.exit(1)
""" % (json.dumps(spec), os.environ.get("GUNGRAUN_RUNNER"), name))
    program.chmod(0o755)
    # What a shared build folder leads to (research R3): the first version's program is named.
    first = Path(os.environ["STANDIN_LOG"] + "." + name)
    if os.environ.get("STANDIN_MIXUP"):
        if first.exists(): program = first.read_text()
        else: first.write_text(str(program))
    say(reason="compiler-artifact", target={"name": name, "kind": ["bench"]}, executable=str(program))
sys.exit(status)
'''

LOCK = '[[package]]\nname = "gungraun-runner"\nversion = "%s"\n'


class Case(unittest.TestCase):
    """A temporary repository, with the stand-ins first on PATH."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory(prefix="bench-compare-")
        self.addCleanup(folder.cleanup)
        top = Path(folder.name).resolve()
        self.root, self.bin, self.log = top / "repo", top / "bin", top / "log"
        self.root.mkdir()
        self.bin.mkdir()
        self.log.write_text("")
        self.program("cargo", CARGO.replace("@PYTHON@", sys.executable))
        self.program("gungraun-runner", "#!/bin/sh\necho gungraun-runner 0.20.0\n")
        self.program("valgrind", "#!/bin/sh\necho valgrind-3.22.0\n")
        self.program("rustc", "#!/bin/sh\necho rustc 1.101.0\n")
        keep = {k: v for k, v in os.environ.items() if not k.startswith(("GIT_", "GITHUB_"))}
        keep.update(
            PATH=f"{self.bin}{os.pathsep}{os.environ['PATH']}",
            STANDIN_LOG=str(self.log),
            GIT_CONFIG_GLOBAL=os.devnull,
            GIT_CONFIG_SYSTEM=os.devnull,
            GIT_AUTHOR_NAME="t",
            GIT_AUTHOR_EMAIL="t@example.org",
            GIT_COMMITTER_NAME="t",
            GIT_COMMITTER_EMAIL="t@example.org",
        )
        patch = unittest.mock.patch.dict(os.environ, keep, clear=True)
        patch.start()
        self.addCleanup(patch.stop)
        self.git("init", "-q", "-b", "master")
        self.write(".gitignore", "target\n")
        self.write("Cargo.toml", "")
        self.write("Cargo.lock", LOCK % "0.20.0")
        self.write("core/src/lib.rs", "")
        self.write("core/benches/wall/wall_alpha.rs", "time")

    def program(self, name, text):
        (self.bin / name).write_text(text)
        (self.bin / name).chmod(0o755)

    def write(self, path, text):
        path = self.root / path
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)

    def bench(self, name, **counts):
        """Write a benchmark file. `__` stands for `/` and a leading `X` for `!`."""
        counts = {k.replace("__", "/").replace("X", "!"): v for k, v in counts.items()}
        self.write(f"core/benches/{name}.rs", json.dumps(counts))

    def git(self, *args):
        command = ["git", "--no-optional-locks", "-C", self.root, *args]
        run = subprocess.run(command, capture_output=True, text=True)
        self.assertEqual(run.returncode, 0, run.stderr)
        return run.stdout.strip()

    def commit(self, message="change"):
        self.git("add", "-A")
        self.git("commit", "-q", "--allow-empty", "-m", message)
        return self.git("rev-parse", "HEAD")

    def measured(self, base="HEAD~1", files=None):
        """Both versions measured: (base, head), each as in data-model.md."""
        with contextlib.redirect_stderr(io.StringIO()):
            both = bc.resolve(self.root, base)
            return bc.measure(self.root, *both, files or bc.all_files(*both))

    def tool(self, *arguments, **options):
        """Run the command line: (exit status, what it printed)."""
        arguments = list(arguments)
        for name, value in options.items():
            arguments += [f"--{name}", value]
        out, error = io.StringIO(), io.StringIO()
        before = os.getcwd()
        os.chdir(self.root)
        try:
            with contextlib.redirect_stdout(out), contextlib.redirect_stderr(error):
                status = bc.main(arguments)
        finally:
            os.chdir(before)
        self.assertNotIn("Traceback", error.getvalue())
        return status, out.getvalue() if status != 2 else error.getvalue()


class Names(Case):
    def parse(self, *lines):
        return bc.parse_counts("\n".join(lines))

    def line(self, function, count=1, **more):
        total = {"metrics": {"Ir": {"values": {"new": count}}}}
        profiles = [{"tool": "Callgrind", "data": {"total": total}}]
        row = {"benchmark_file": "core/benches/alpha.rs", "function_name": function}
        return json.dumps({**row, "group": "some_group", "profiles": profiles, **more})

    def test_name_is_file_function_and_id_without_the_group(self):
        counts = self.parse(self.line("f", 7), "", self.line("g", 8, id="n_10"))
        self.assertEqual(counts, {"alpha::f": 7, "alpha::g/n_10": 8})

    def test_two_benchmarks_with_one_name_are_an_error(self):
        with self.assertRaisesRegex(ValueError, "alpha::f.*twice"):
            self.parse(self.line("f"), self.line("f"))

    def test_a_line_that_is_not_json_is_an_error(self):
        with self.assertRaisesRegex(ValueError, "hello"):
            self.parse(self.line("f"), "hello")

    def test_other_json_is_an_error(self):
        for line in ("3", "[]", "{}", '{"benchmark_file": "a.rs"}'):
            with self.subTest(line), self.assertRaises(ValueError):
                self.parse(line)


class Measuring(Case):
    def one(self, **spec):
        """The change's entry for a file with this content, in a pair where the base is fine."""
        self.bench("alpha", f=100)
        self.commit()
        self.bench("alpha", **spec)
        self.commit()
        base, head = self.measured()
        self.assertEqual(base["files"]["alpha"]["status"], "ok")
        return head["files"]["alpha"]

    def test_counts_of_both_versions(self):
        self.bench("alpha", f=100, g__n_1=5)
        self.bench("beta", f=1)
        first = self.commit()
        self.bench("alpha", f=101)
        second = self.commit()
        base, head = self.measured()
        self.assertEqual(base["files"]["alpha"]["counts"], {"alpha::f": 100, "alpha::g/n_1": 5})
        self.assertEqual(head["files"]["alpha"]["counts"], {"alpha::f": 101})
        self.assertEqual(head["files"]["beta"]["counts"], {"beta::f": 1})
        self.assertEqual((base["commit"], head["commit"]), (first, second))
        self.assertEqual((base["role"], head["role"], head["dirty"]), ("base", "head", False))
        for version in (base, head):
            self.assertEqual(version["rustc"], "rustc 1.101.0")
            self.assertEqual(version["runner"], "0.20.0")
            self.assertEqual(version["valgrind"], "valgrind-3.22.0")
        self.assertNotIn("wall_alpha", base["files"])

    def test_a_crash_is_run_failed_and_its_counts_are_not_used(self):
        entry = self.one(f=100, Xcrash=1)
        self.assertEqual((entry["status"], entry["counts"]), ("run-failed", {}))
        self.assertIn("panicked at somewhere", entry["error"])

    def test_text_between_the_counts_is_run_failed(self):
        entry = self.one(f=100, Xtext=1)
        self.assertEqual((entry["status"], entry["counts"]), ("run-failed", {}))

    def test_a_name_used_twice_is_run_failed(self):
        self.assertEqual(self.one(f=100, Xtwice=1)["status"], "run-failed")

    def test_no_benchmark_or_no_count_is_no_count(self):
        self.assertEqual(self.one()["status"], "no-count")
        self.assertEqual(self.one(f=100, Xnocount=1)["status"], "no-count")

    def test_a_file_that_does_not_compile_is_the_only_one_reported(self):
        for name in "abcd":
            self.bench(name, f=1)
        self.commit()
        self.bench("b", Xbroken=1)
        self.commit()
        _, head = self.measured()
        status = {name: entry["status"] for name, entry in head["files"].items()}
        self.assertEqual(status, {"a": "ok", "b": "build-failed", "c": "ok", "d": "ok"})
        self.assertIn("could not compile", head["files"]["b"]["error"])

    def test_a_broken_library_fails_every_file_without_trying_each(self):
        for name in "abcd":
            self.bench(name, f=1)
        self.commit()
        self.write("core/src/lib.rs", "broken")
        self.commit()
        base, head = self.measured()
        self.assertEqual({e["status"] for e in base["files"].values()}, {"ok"})
        self.assertEqual({e["status"] for e in head["files"].values()}, {"build-failed"})
        self.assertIn("the library is broken", head["files"]["d"]["error"])
        self.assertEqual(self.log.read_text().count("build "), 2)

    def test_a_file_in_one_version_only_is_absent_in_the_other(self):
        self.bench("old", f=1)
        self.commit()
        (self.root / "core/benches/old.rs").unlink()
        self.bench("new", f=1)
        self.commit()
        base, head = self.measured()
        self.assertEqual({n: e["status"] for n, e in base["files"].items()}, {"old": "ok", "new": "absent"})
        self.assertEqual({n: e["status"] for n, e in head["files"].items()}, {"old": "absent", "new": "ok"})


class Folders(Case):
    def test_versions_are_apart_even_when_they_are_one_commit(self):
        self.bench("alpha", f=100)
        self.commit()
        self.bench("alpha", f=200)  # not committed
        base, head = self.measured("HEAD")
        self.assertEqual(base["commit"], head["commit"])
        self.assertNotEqual(base["programs"], head["programs"])
        self.assertTrue(head["dirty"])
        self.assertEqual(base["files"]["alpha"]["counts"], {"alpha::f": 100})
        self.assertEqual(head["files"]["alpha"]["counts"], {"alpha::f": 200})

    def test_a_program_of_the_other_version_is_refused(self):
        self.bench("alpha", f=100)
        self.commit()
        self.bench("alpha", f=900)
        self.commit()
        os.environ["STANDIN_MIXUP"] = "1"
        base, head = self.measured()
        self.assertEqual(base["files"]["alpha"]["status"], "ok")
        self.assertEqual(head["files"]["alpha"]["status"], "build-failed")
        self.assertIn("outside", head["files"]["alpha"]["error"])

    def test_both_are_built_from_the_root_and_run_in_their_own_core(self):
        self.bench("alpha", f=100)
        commit = self.commit()
        self.measured("HEAD")
        source = self.root / f"target/bench-compare/base-{commit}/src"
        log = self.log.read_text()
        self.assertEqual(log.count(f" in {self.root}\n"), 2)
        self.assertEqual(log.count(f" in {source / 'core'}\n"), 1)
        self.assertEqual(log.count(f" in {self.root / 'core'}\n"), 1)

    def test_both_programs_are_run_from_paths_of_one_length(self):
        # The path is on the program's stack: its length alone changes counts by up to 6 %.
        self.bench("alpha", f=100)
        self.bench("beta_longer", f=100)
        self.commit()
        self.measured("HEAD")
        lines = [line.split() for line in self.log.read_text().splitlines()]
        paths = [line[1] for line in lines if line[0] == "run"]
        for name in ("alpha", "beta_longer"):
            both = {path for path in paths if Path(path).name == name}
            self.assertEqual(len(both), 2)
            self.assertEqual(len({len(path) for path in both}), 1, both)

    def test_a_program_of_an_earlier_comparison_is_not_run(self):
        self.bench("alpha", f=100)
        self.commit()
        self.measured("HEAD")
        self.bench("alpha", f=200)
        self.commit()
        base, head = self.measured("HEAD")
        self.assertEqual(base["files"]["alpha"]["counts"], {"alpha::f": 200})
        self.assertEqual(head["files"]["alpha"]["counts"], {"alpha::f": 200})

    def test_the_users_checkout_is_not_touched(self):
        self.bench("alpha", f=100)
        self.commit()
        self.commit()
        self.bench("alpha", f=150)
        self.git("add", "-A")
        self.bench("alpha", f=200)
        self.write("untracked", "x")

        def state():
            index = (self.root / ".git/index").read_bytes()
            refs = self.git("for-each-ref"), self.git("worktree", "list"), self.git("stash", "list")
            return index, refs, self.git("status", "--porcelain")

        before = state()
        self.measured()
        self.assertEqual(state(), before)

    def test_an_interrupted_unpacking_is_not_used(self):
        self.bench("alpha", f=100)
        commit = self.commit()
        half = self.root / f"target/bench-compare/base-{commit}/src.part/core"
        half.mkdir(parents=True)
        base, _ = self.measured("HEAD")
        self.assertEqual(base["files"]["alpha"]["status"], "ok")
        self.assertFalse(half.exists())


class Tools(Case):
    def runners(self):
        """Which runner the last program of each version has found."""
        lines = [line.split() for line in self.log.read_text().splitlines()]
        return {Path(line[3]).parent.name: line[1] for line in lines if line[0] == "runner"}

    def test_another_runner_version_is_installed_below_target(self):
        self.bench("alpha", f=100)
        self.commit()
        self.write("Cargo.lock", LOCK % "0.21.0")
        self.commit()
        base, head = self.measured()
        self.assertEqual((base["runner"], head["runner"]), ("0.20.0", "0.21.0"))
        self.assertTrue((self.root / "target/bench-compare/runner-0.21.0/bin/gungraun-runner").exists())
        # Each version's program finds the runner of its own version.
        self.assertEqual(
            self.runners(),
            {
                "base": str(self.bin / "gungraun-runner"),
                "head": str(self.root / "target/bench-compare/runner-0.21.0/bin/gungraun-runner"),
            },
        )
        self.measured()
        self.assertEqual(self.log.read_text().count("install 0.21.0"), 1)

    def test_without_a_runner_it_is_installed(self):
        (self.bin / "gungraun-runner").unlink()
        os.environ["PATH"] = f"{self.bin}{os.pathsep}/usr/bin{os.pathsep}/bin"
        self.bench("alpha", f=100)
        self.commit()
        base, head = self.measured("HEAD")
        self.assertEqual(self.log.read_text().count("install 0.20.0"), 1)
        for version in (base, head):
            self.assertEqual(version["files"]["alpha"]["status"], "ok")
        ours = str(self.root / "target/bench-compare/runner-0.20.0/bin/gungraun-runner")
        self.assertEqual(self.runners(), {"base": ours, "head": ours})

    def test_the_users_own_runner_setting_is_not_built_in(self):
        os.environ["GUNGRAUN_RUNNER"] = "/somewhere/else"
        self.bench("alpha", f=100)
        self.commit()
        self.measured("HEAD")
        self.assertEqual(set(self.runners().values()), {str(self.bin / "gungraun-runner")})

    def test_missing_valgrind_says_what_to_install(self):
        self.bench("alpha", f=100)
        self.commit()
        self.program("valgrind", "#!/bin/sh\nexit 127\n")
        with self.assertRaisesRegex(bc.WrongUse, "(?i)install valgrind"):
            self.measured("HEAD")


class States(unittest.TestCase):
    def test_the_limits_exactly(self):
        for base, head, state in [
            (1_000, 1_030, "listed"),  # exactly 3 %
            (1_000, 1_031, "over"),
            (8, 18, "listed"),  # exactly 10 instructions
            (8, 19, "over"),
            (100_000, 101_000, "unchanged"),  # exactly 1 %
            (100_000, 101_001, "listed"),
            (100_000, 99_000, "unchanged"),
            (100_000, 98_999, "listed"),
            (100_000, 10, "listed"),  # much cheaper is never over
            (10**15, 103 * 10**13, "listed"),  # large numbers are not rounded
            (10**15, 103 * 10**13 + 1, "over"),
            (0, 0, "unchanged"),
            (0, 10, "listed"),
            (0, 11, "over"),
        ]:
            with self.subTest(base=base, head=head):
                self.assertEqual(bc.state_of(base, head), state)


class Comparing(Case):
    def states(self, base="HEAD~1"):
        base, head = self.measured(base)
        return {row.name: row.state for row in bc.compare(base["files"], head["files"])}

    def test_each_state(self):
        self.bench("alpha", same=100, dearer=1_000, slower=1_000, gone=5)
        self.bench("beta", f=1, g=2)
        self.bench("old", f=1)
        self.commit()
        self.bench("alpha", same=100, dearer=1_020, slower=2_000, fresh=5)
        self.bench("beta", f=1, g=2, Xcrash=1)
        self.bench("new", f=1)
        (self.root / "core/benches/old.rs").unlink()
        self.commit()
        self.assertEqual(
            self.states(),
            {
                "alpha::same": "unchanged",
                "alpha::dearer": "listed",
                "alpha::slower": "over",
                "alpha::gone": "removed",
                "alpha::fresh": "new",
                "beta": "failed",
                "old::f": "removed",
                "new::f": "new",
            },
        )


class Parts(Case):
    """Measuring in parts, and putting the parts together."""

    def setUp(self):
        super().setUp()
        for name in ("a", "b", "c", "d", "e"):
            self.bench(name, f=100)
        self.base = self.commit()
        self.bench("f", f=100)
        self.head = self.commit()

    def parts(self):
        return sorted((self.root / "target/bench-compare/parts").glob("*.json"))

    def measure(self, shard, **more):
        status, _ = self.tool("measure", base="HEAD~1", shard=shard, **more)
        self.assertEqual(status, 0)

    def edit(self, number, change):
        """Change one part as if another machine had written it."""
        path = self.parts()[number]
        part = json.loads(path.read_text())
        change(part)
        path.write_text(json.dumps(part))

    def report(self, **more):
        return self.tool("report", base="HEAD~1", **more)

    def test_the_parts_are_all_files_each_once(self):
        for count in range(0, 12):
            files = [f"file{i}" for i in range(count)]
            for n in range(1, 6):
                shards = [bc.shard_of(files, i, n) for i in range(1, n + 1)]
                self.assertEqual(sorted(sum(shards, [])), sorted(files))
                self.assertLessEqual(max(map(len, shards)) - min(map(len, shards)), 1)

    def test_parts_together_give_one_report(self):
        for shard in ("2/3", "1/3", "3/3"):
            self.measure(shard)
        self.assertEqual(len(self.parts()), 3)
        status, text = self.report()
        self.assertEqual(status, 0, text)
        self.assertIn("5 benchmarks", text)

    def test_a_missing_part_fails(self):
        self.measure("1/3")
        self.measure("3/3")
        status, text = self.report()
        self.assertEqual(status, 1)
        self.assertIn("part 2 of 3", text)

    def test_no_part_at_all_fails(self):
        status, text = self.report()
        self.assertEqual(status, 1)
        self.assertIn("FAIL", text)

    def test_a_file_that_no_part_has_fails(self):
        self.measure("1/1")
        self.edit(0, lambda part: [part[role]["files"].pop("c") for role in ("base", "head")])
        status, text = self.report()
        self.assertEqual(status, 1)
        self.assertRegex(text, r"\bc\b.*not measured")

    def test_a_file_that_two_parts_have_fails(self):
        self.measure("1/2")
        self.measure("2/2")
        first = json.loads(self.parts()[0].read_text())
        for role in ("base", "head"):
            self.edit(1, lambda part, r=role: part[r]["files"].update(a=first[r]["files"]["a"]))
        status, text = self.report()
        self.assertEqual(status, 1)
        self.assertRegex(text, r"\ba\b.*more than once")

    def test_other_versions_fail(self):
        self.measure("1/2")
        self.measure("2/2")
        for role in ("base", "head"):
            with self.subTest(role):
                self.edit(1, lambda part, r=role: part[r].update(commit="0" * 40))
                status, text = self.report()
                self.assertEqual(status, 1)
                self.assertIn("another version", text)
                self.measure("2/2")

    def test_an_edit_after_the_measuring_fails(self):
        self.measure("1/1")
        self.bench("a", f=101)
        status, text = self.report()
        self.assertEqual(status, 1)
        self.assertIn("another version", text)

    def test_different_tools_fail(self):
        self.measure("1/1")
        for tool in ("rustc", "valgrind", "runner", "cpu"):
            with self.subTest(tool):
                saved = self.parts()[0].read_text()
                self.edit(0, lambda part, t=tool: part["head"].update({t: "other"}))
                status, text = self.report()
                self.assertEqual(status, 1)
                self.assertIn(tool, text)
                self.parts()[0].write_text(saved)

    def test_different_runners_pass_if_the_lock_files_differ(self):
        self.write("Cargo.lock", LOCK % "0.21.0")
        self.measure("1/1")
        status, text = self.report()
        self.assertEqual(status, 0, text)

    def test_damaged_parts_fail_without_a_stack_trace(self):
        self.measure("1/1")
        for text in ("", "[]", '{"shard": [1, 1]}'):
            with self.subTest(text):
                self.parts()[0].write_text(text)
                status, said = self.report()
                self.assertEqual(status, 1)
                self.assertIn("cannot be read", said)

    def test_parts_of_an_earlier_comparison_are_deleted(self):
        self.measure("1/2")
        self.measure("2/2")
        self.bench("a", f=100, g=1)  # same commit, other text
        self.measure("1/2")
        self.assertEqual(len(self.parts()), 1)
        self.measure("1/1")
        self.assertEqual(len(self.parts()), 1)

    def test_a_failed_benchmark_fails_the_report_and_not_the_measuring(self):
        self.bench("b", f=100, Xcrash=1)
        self.measure("1/1")
        status, text = self.report()
        self.assertEqual(status, 1)
        self.assertIn("panicked at somewhere", text)


class Report(Case):
    """What the report says."""

    def pair(self, old, new):
        """Measure and report two versions, each {file: counts}."""
        for files in (old, new):
            for path in (self.root / "core/benches").glob("*.rs"):
                path.unlink()
            for name, counts in files.items():
                self.bench(name, **counts)
            self.commit()
        self.assertEqual(self.tool("measure", base="HEAD~1")[0], 0)
        return self.tool("report", base="HEAD~1")

    def test_pass(self):
        status, text = self.pair({"a": {"f": 1000, "g": 5}}, {"a": {"f": 1001, "g": 5}})
        self.assertEqual(status, 0)
        first = text.strip().splitlines()[0]
        self.assertIn("PASS", first)
        self.assertIn("2 benchmarks", first)
        for absent in ("Over the limit", "Failed", "Dearer", "Cheaper", "New", "Removed"):
            self.assertNotIn(absent, text)
        self.assertIn("3 %", text)
        self.assertIn("10 instructions", text)
        self.assertIn("rustc 1.101.0", text)

    def test_the_sections_in_their_order(self):
        status, text = self.pair(
            {
                "a": {"over": 1000, "dearer": 1000, "cheaper": 1000, "gone": 1, "same": 1},
                "b": {"f": 1},
            },
            {
                "a": {"over": 2000, "dearer": 1020, "cheaper": 500, "fresh": 1, "same": 1},
                "b": {"f": 1, "Xcrash": 1},
            },
        )
        self.assertEqual(status, 1)
        heads = ["FAIL", "Over the limit", "Failed", "Dearer", "Cheaper", "New", "Removed"]
        places = [text.index(head) for head in heads]
        self.assertEqual(places, sorted(places))
        self.assertIn("4 benchmarks", text.strip().splitlines()[0])
        over = text[places[1] : places[2]]
        self.assertRegex(over, r"a::over\b.*1,000.*2,000.*\+100\.00 %")
        self.assertRegex(text[places[4] : places[5]], r"a::cheaper.*-50\.00 %")
        self.assertIn("panicked", text[places[2] : places[3]])
        self.assertNotIn("a::same", text)

    def test_the_largest_increase_is_first(self):
        _, text = self.pair(
            {"a": {"x": 1000, "y": 1000, "z": 10**6}}, {"a": {"x": 1100, "y": 1900, "z": 1500000}}
        )
        places = [text.index(name) for name in ("a::y", "a::z", "a::x")]
        self.assertEqual(places, sorted(places))

    def test_a_changed_benchmark_is_marked(self):
        _, text = self.pair({"a": {"f": 1000}}, {"a": {"f": 2000}})
        self.assertIn("benchmark changed", text)

    def test_a_long_list_is_cut_and_says_so(self):
        names = [f"n{i:03}" for i in range(60)]
        _, text = self.pair({"a": dict.fromkeys(names, 1000)}, {"a": dict.fromkeys(names, 1020)})
        self.assertEqual(text.count("a::n"), 50)
        self.assertIn("10 more", text)

    def test_nothing_to_compare_fails(self):
        status, text = self.pair({"a": {"f": 1}}, {"b": {"f": 1}})
        self.assertEqual(status, 1)
        self.assertIn("nothing", text)

    def test_the_summary_page_gets_the_same_report(self):
        page = self.root.parent / "summary.md"
        page.write_text("before\n")
        os.environ["GITHUB_STEP_SUMMARY"] = str(page)
        self.pair({"a": {"f": 1000}}, {"a": {"f": 2000}})
        text = page.read_text()
        self.assertTrue(text.startswith("before\n"))
        self.assertRegex(text, r"(?m)^\| `a::f` *\|.*\| *\+100\.00 %")

    def test_output_cannot_break_the_page(self):
        evil = "a|b <img src=x> ``` `c`"
        rows = [bc.Row(evil, "over", 1000, 2000), bc.Row("z", "failed", errors={"head": evil})]
        text = bc.render(bc.Result(rows=rows), markdown=True)
        row = next(line for line in text.splitlines() if line.startswith("|") and "2,000" in line)
        self.assertEqual(row.replace(r"\|", "").count("|"), 5)
        # A fence has to be longer than any in the text it holds.
        self.assertIn("````", text)


class Accepting(Case):
    """`Bench-Accept:` lines (contracts/acceptance-line.md)."""

    def setUp(self):
        super().setUp()
        counts = {"f": 1000, "g__n_1": 1000, "g__n_10": 1000, "calm": 1000}
        self.bench("alpha", **counts)
        self.bench("beta", h=1000)
        self.commit("Bench-Accept: alpha an old line, part of the base")
        self.git("branch", "old")
        self.bench("alpha", **{**dict.fromkeys(counts, 2000), "calm": 1000})
        self.bench("beta", h=2000)
        self.all = {"alpha::f", "alpha::g/n_1", "alpha::g/n_10", "beta::h"}

    def check(self, *messages, files=""):
        """Commit the change with these messages: (status, names still over, report)."""
        self.git("checkout", "-q", "--detach")
        self.git("add", "-A")
        for message in messages:
            self.commit(message)
        self.assertEqual(self.tool("measure", base="old", files=files)[0], 0)
        status, text = self.tool("report", base="old", files=files)
        counts = json.loads((self.root / "target/bench-compare/counts.json").read_text())
        over = {row["name"] for row in counts["benchmarks"] if row["state"] == "over"}
        return status, over, text

    def test_without_a_line_all_fail_and_lines_to_copy_are_shown(self):
        status, over, text = self.check("slower")
        self.assertEqual((status, over), (1, self.all))
        for name in self.all:
            self.assertRegex(text, rf"(?m)^ *Bench-Accept: {name} <reason>$")

    def test_the_line_shown_works_once_it_has_a_reason(self):
        _, _, text = self.check("slower")
        lines = [line.strip() for line in text.splitlines() if "Bench-Accept:" in line]
        status, over, text = self.check("slower\n\n" + "\n".join(lines))
        self.assertEqual((status, over), (1, self.all))
        self.assertIn("gives no reason", text)
        self.git("checkout", "-q", "old")
        self.bench("alpha", f=2000, g__n_1=2000, g__n_10=2000, calm=1000)
        self.bench("beta", h=2000)
        text = "\n".join(line.replace("<reason>", "upstream's way") for line in lines)
        status, over, text = self.check("slower\n\n" + text)
        self.assertEqual((status, over), (0, set()), text)
        self.assertIn("upstream's way", text)

    def test_a_target_covers_what_it_names_and_nothing_else(self):
        for target, covered in [
            ("alpha::f", {"alpha::f"}),
            ("alpha::g/n_1", {"alpha::g/n_1"}),  # not n_10
            ("alpha::g", {"alpha::g/n_1", "alpha::g/n_10"}),
            ("alpha", {"alpha::f", "alpha::g/n_1", "alpha::g/n_10"}),
            ("beta", {"beta::h"}),
        ]:
            with self.subTest(target):
                self.git("reset", "-q", "--soft", "old")
                status, over, text = self.check(f"slower\n\nBench-Accept: {target} because")
                self.assertEqual((status, over), (1, self.all - covered), text)
                self.assertIn("Accepted", text)

    def test_all_accepted_passes_and_is_still_listed(self):
        status, over, text = self.check(
            "slower\n\nBench-Accept: alpha exactness  before | speed", "Bench-Accept: beta::h too"
        )
        self.assertEqual((status, over), (0, set()), text)
        self.assertRegex(text, r"alpha::f.*1,000.*2,000.*\+100\.00 %.*exactness before \| speed")
        self.assertIn(self.git("rev-parse", "HEAD")[:10], text[text.index("Accepted") :])

    def test_where_the_line_may_stand(self):
        for message in (
            "Bench-Accept: alpha why",
            "title\n\nBench-Accept: alpha why\n\nlast paragraph",
            "title\n\ntext\nBench-Accept: alpha why\nmore text",
            "title\n\n* first commit\n\n  * Bench-Accept: alpha why\n* second",
            "title\n\n  - Bench-Accept: alpha why",
            "title\n\nBench-Accept:\talpha\twhy\r\n",
        ):
            with self.subTest(message):
                self.git("reset", "-q", "--soft", "old")
                _, over, text = self.check(message)
                self.assertEqual(over, {"beta::h"}, text)

    def test_what_is_not_such_a_line(self):
        for message in (
            "bench-accept: alpha why",
            "Bench-Accept alpha why",
            "We need Bench-Accept: alpha why",
            "> Bench-Accept: alpha why",
        ):
            with self.subTest(message):
                self.git("reset", "-q", "--soft", "old")
                _, over, text = self.check("title\n\n" + message)
                self.assertEqual(over, self.all)
                self.assertNotIn("not valid", text)

    def test_invalid_lines_fail_even_if_nothing_else_does(self):
        self.git("checkout", "-q", "-f", "old")
        for line, said in [
            ("Bench-Accept: alpha::f", "gives no reason"),
            ("Bench-Accept: alpha::f   ", "gives no reason"),
            ("Bench-Accept: alpha::f <reason>", "gives no reason"),
            ("Bench-Accept:", "names no benchmark"),
            ("Bench-Accept: alpha::ff why", "no benchmark is called alpha::ff.*alpha::f"),
            ("Bench-Accept: gamma why", "no benchmark is called gamma"),
            ("Bench-Accept: alpha::g/n why", "no benchmark is called alpha::g/n"),
            ("Bench-Accept: * why", r"no benchmark is called \*"),
            ("Bench-Accept: all of them", "no benchmark is called all"),
        ]:
            with self.subTest(line):
                self.git("reset", "-q", "--soft", "old")
                status, over, text = self.check("title\n\n" + line)
                self.assertEqual((status, over), (1, set()))
                self.assertRegex(text, said)
                self.assertIn(self.git("rev-parse", "HEAD")[:10], text)

    def test_a_line_without_effect_is_mentioned(self):
        status, _, text = self.check(
            "Bench-Accept: alpha why\n\nBench-Accept: beta why", "Bench-Accept: alpha::calm why"
        )
        self.assertEqual(status, 0, text)
        self.assertRegex(text, "alpha::calm.*not over the limit")

    def test_a_file_that_was_left_out_is_mentioned(self):
        message = "Bench-Accept: alpha why\n\nBench-Accept: beta::h why\nBench-Accept: beta::typo x"
        status, _, text = self.check(message, files="alpha")
        self.assertEqual(status, 0, text)
        self.assertRegex(text, "beta::h.*not measured")
        self.assertRegex(text, "beta::typo.*not measured")

    def test_a_benchmark_of_a_failed_file_is_not_called_unknown(self):
        self.bench("alpha", f=2000, Xcrash=1)
        status, _, text = self.check("Bench-Accept: alpha::newer why\n\nBench-Accept: beta why")
        self.assertEqual(status, 1)
        self.assertNotIn("no benchmark is called", text)

    def test_a_pull_requests_merge_and_a_push_read_the_same_lines(self):
        self.git("checkout", "-q", "-b", "work")
        self.commit("slower\n\nBench-Accept: alpha why")
        self.commit("more\n\nBench-Accept: beta why")
        self.git("checkout", "-q", "master")
        self.write("other", "x")
        before = self.commit("another change reached master")
        # What GitHub checks out for a pull request, and compares with origin/master.
        self.git("merge", "-q", "--no-ff", "-m", "Merge work into master", "work")
        self.git("branch", "origin/master", before)
        status, text = self.tool("compare", base="origin/master")
        self.assertEqual(status, 0, text)
        # Squashed, and pushed: compared with what master was before.
        self.git("reset", "-q", "--soft", before)
        lines = "* slower\n\n  Bench-Accept: alpha why\n\n* more\n\n  Bench-Accept: beta why"
        self.commit("Slower (#1)\n\n" + lines)
        status, text = self.tool("compare", base=before)
        self.assertEqual(status, 0, text)
        # Squashed without the lines, it fails.
        self.git("commit", "-q", "--amend", "-m", "Slower (#1)")
        self.assertEqual(self.tool("compare", base=before)[0], 1)

    def test_an_accepted_crash_still_fails(self):
        self.bench("alpha", f=2000, Xcrash=1)
        status, _, text = self.check("Bench-Accept: alpha why\n\nBench-Accept: beta why")
        self.assertEqual(status, 1, text)


class Locally(Case):
    """`make bench-compare`: both steps in one."""

    def setUp(self):
        super().setUp()
        self.bench("alpha", f=1000)
        self.bench("beta", f=1000)
        self.first = self.commit()

    def compare(self, base="master", **more):
        return self.tool("compare", base=base, **more)

    def test_it_measures_and_reports_uncommitted_edits(self):
        status, text = self.compare()
        self.assertEqual(status, 0, text)
        self.bench("alpha", f=2000)
        status, text = self.compare()
        self.assertEqual(status, 1)
        self.assertRegex(text, r"alpha::f.*1,000.*2,000")
        self.assertIn("uncommitted", text)

    def test_what_reached_the_base_later_has_no_effect(self):
        self.git("checkout", "-q", "-b", "work")
        self.bench("alpha", f=1001)
        self.commit()
        self.git("checkout", "-q", "master")
        self.bench("beta", f=10)  # much cheaper: against this, the branch would look dearer
        self.commit("Bench-Accept: nonsense line of another change")
        self.git("checkout", "-q", "work")
        status, text = self.compare()
        self.assertEqual(status, 0, text)
        self.assertIn(self.first[:10], text)
        self.assertNotIn("beta", text)

    def test_wrong_use_is_status_2_with_a_message(self):
        for options, said in [
            ({"base": "nowhere"}, "'nowhere' is not known"),
            ({"base": "--help"}, "'--help' is not known"),
            ({"base": ""}, "is not known"),
            ({"files": "alpa"}, "no core/benches/alpa.rs.*Did you mean 'alpha'"),
            ({"files": "alpha.rs"}, "Did you mean 'alpha'"),
            ({"files": "wall/wall_alpha"}, "no core/benches/wall"),
        ]:
            with self.subTest(options):
                arguments = ["compare"]
                arguments += [f"--{k}={v}" for k, v in {"base": "master", **options}.items()]
                status, text = self.tool(*arguments)
                self.assertEqual(status, 2)
                self.assertRegex(text, said)
        for shard in ("0/4", "5/4", "1", "a/b", "1/0", "-1/4"):
            with self.subTest(shard):
                status, text = self.tool("measure", "--base=master", f"--shard={shard}")
                self.assertEqual(status, 2)
                self.assertIn("SHARD=i/n", text)

    def test_only_the_named_files_are_built_and_run(self):
        self.bench("beta", f=9000)
        status, text = self.compare(files="alpha")
        self.assertEqual(status, 0, text)
        self.assertNotIn("beta", self.log.read_text())
        self.assertNotIn("beta", text)

    def test_the_base_is_unpacked_once_and_never_taken_for_another(self):
        self.compare()
        source = self.root / f"target/bench-compare/base-{self.first}/src"
        before = source.stat().st_ctime_ns
        self.compare()
        self.assertEqual(source.stat().st_ctime_ns, before)
        self.bench("alpha", f=5000)
        second = self.commit()
        self.bench("alpha", f=5001)
        status, text = self.compare()
        self.assertEqual(status, 0, text)
        self.assertIn(second[:10], text)
        self.assertEqual(self.report_row("alpha::f")["base"], 5000)

    def test_only_the_last_base_is_kept_on_disk(self):
        self.write("Cargo.lock", LOCK % "0.21.0")  # so that a runner is installed
        second = self.commit()
        for base in (self.first, second):
            self.compare(base=base)
        folders = {path.name for path in (self.root / "target/bench-compare").iterdir()}
        self.assertEqual(
            folders, {f"base-{second}", "head", "parts", "run", "counts.json", "runner-0.21.0"}
        )

    def test_parts_and_the_single_command_agree(self):
        self.bench("alpha", f=2000)
        self.compare()
        whole = self.counts()
        for shard in ("1/2", "2/2"):
            self.tool("measure", base="master", shard=shard)
        self.tool("report", base="master")
        self.assertEqual(self.counts(), whole)

    def counts(self):
        return json.loads((self.root / "target/bench-compare/counts.json").read_text())

    def report_row(self, name):
        return next(row for row in self.counts()["benchmarks"] if row["name"] == name)


class Kept(Case):
    def test_counts_json_has_everything_also_when_the_check_fails(self):
        self.bench("alpha", f=1000, same=7, gone=1)
        self.bench("beta", f=1)
        first = self.commit()
        self.bench("alpha", f=2000, same=7, fresh=2)
        self.bench("beta", f=1, Xcrash=1)
        second = self.commit("Bench-Accept: alpha::f exactness")
        status, _ = self.tool("compare", base="HEAD~1")
        self.assertEqual(status, 1)
        kept = json.loads((self.root / "target/bench-compare/counts.json").read_text())
        self.assertEqual((kept["verdict"], kept["base"], kept["head"]), ("fail", first, second))
        self.assertIn("rustc 1.101.0", kept["tools"][0])
        rows = {row.pop("name"): row for row in kept["benchmarks"]}
        self.assertEqual(
            rows,
            {
                "alpha::f": {
                    "state": "accepted",
                    "base": 1000,
                    "head": 2000,
                    "reason": "exactness",
                    "commit": second,
                },
                "alpha::same": {"state": "unchanged", "base": 7, "head": 7},
                "alpha::gone": {"state": "removed", "base": 1, "head": None},
                "alpha::fresh": {"state": "new", "base": None, "head": 2},
                "beta": {"state": "failed", "base": None, "head": None},
            },
        )


if __name__ == "__main__":
    unittest.main()
