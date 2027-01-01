#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
# SPDX-FileCopyrightText: 2027 Torgeir Børresen <tb@starkad.no>
"""Compare the instruction counts of a change with those of the version it is based on.

Called through the Makefile (`make bench-compare`), by contributors and by CI alike. What it
promises is in specs/018-instruction-count-ci/contracts/, and why it is built like this in
research.md beside them. In short:

- both versions are built and run on the same machine, each with a build folder of its own;
- a benchmark that could not be measured is a failure, never something to leave out;
- measuring and deciding are separate steps, so that CI can measure on several machines.
"""

import argparse
import concurrent.futures
import difflib
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
import threading
from collections import deque
from dataclasses import dataclass, field
from pathlib import Path

# An increase is over the limit if it is more than LIMIT_PERCENT *and* more than
# LIMIT_INSTRUCTIONS. The only place that has these numbers.
LIMIT_PERCENT = 3
LIMIT_INSTRUCTIONS = 10
# A change of more than this is listed in the report without failing it.
LIST_PERCENT = 1
# A list in the report is cut after this many entries.
LIST_ENTRIES = 50

PACKAGE = "s2rst"
BENCHES = "core/benches"
# Everything is written below this folder of the repository.
WORK = "target/bench-compare"
# How much of a failed program's output is kept.
ERROR_LINES = 20


class WrongUse(Exception):
    """The comparison cannot start: wrong arguments, or a tool is missing. Exit status 2."""


def note(text):
    """Progress, for whoever is waiting."""
    print(text, file=sys.stderr, flush=True)


def tail(text):
    """The last lines of a program's output."""
    return "\n".join(line[:300] for line in text.strip().splitlines()[-ERROR_LINES:])


# ----- The two versions -----


@dataclass
class Version:
    """One of the two versions. `folder` holds everything built and written for it."""

    role: str  # "base" or "head"
    commit: str
    source: Path
    folder: Path
    files: dict  # benchmark file without `.rs` -> hash of its text
    runner: str  # version of gungraun-runner in its lock file, empty if it names none
    edits: str = ""  # hash of what is not committed, empty if nothing

    @property
    def build(self):
        return self.folder / "build"


def git(root, *args, text=True):
    """Run a Git command that changes nothing, not even the index's file times."""
    command = ["git", "--no-optional-locks", "-C", str(root), *args]
    return subprocess.run(command, capture_output=True, text=text)


def git_output(root, *args, text=True):
    run = git(root, *args, text=text)
    if run.returncode != 0:
        error = run.stderr if text else run.stderr.decode(errors="replace")
        raise WrongUse(f"git {args[0]} failed: {error.strip()}")
    return run.stdout


def uncommitted(root):
    """A hash of all changes that are not committed, or an empty string."""
    parts = [git_output(root, "diff", "HEAD", "--binary", "--no-ext-diff", text=False)]
    others = git_output(root, "ls-files", "-o", "-z", "--exclude-standard", text=False)
    for name in sorted(filter(None, others.split(b"\0"))):
        path = root / os.fsdecode(name)
        parts += [name, path.read_bytes() if path.is_file() else b""]
    if not any(parts):
        return ""
    digest = hashlib.sha256()
    for part in parts:
        digest.update(b"%d:" % len(part) + part)
    return digest.hexdigest()


def resolve(root, base):
    """The version that the change is based on, and the change: the working tree."""
    head = git_output(root, "rev-parse", "--verify", "HEAD").strip()
    run = git(root, "rev-parse", "--verify", "--quiet", "--end-of-options", base + "^{commit}")
    if run.returncode != 0:
        raise WrongUse(f"the version to compare with: '{base}' is not known here (BASE=<ref>)")
    run = git(root, "merge-base", run.stdout.strip(), head)
    if run.returncode != 0:
        raise WrongUse(f"'{base}' and the current version have no common history")
    commit = run.stdout.strip()

    base_files = {}
    for name in git_output(root, "ls-tree", "--name-only", commit, BENCHES + "/").splitlines():
        if name.endswith(".rs"):
            text = git_output(root, "show", f"{commit}:{name}", text=False)
            base_files[Path(name).stem] = hashlib.sha256(text).hexdigest()
    head_files = {
        path.stem: hashlib.sha256(path.read_bytes()).hexdigest()
        for path in (root / BENCHES).glob("*.rs")
    }
    base_lock = git(root, "show", f"{commit}:Cargo.lock").stdout
    lock = root / "Cargo.lock"
    head_lock = lock.read_text() if lock.exists() else ""
    # The role is part of the folder's name: with BASE=HEAD both are the same commit, and must
    # still be built apart (research R3).
    work = root / WORK
    folder = work / f"base-{commit}"
    return (
        Version("base", commit, folder / "src", folder, base_files, locked_runner(base_lock)),
        Version(
            "head",
            head,
            root,
            work / "head",
            head_files,
            locked_runner(head_lock),
            uncommitted(root),
        ),
    )


def locked_runner(lock):
    """The version of the harness's runner that a lock file names, or an empty string."""
    found = re.search(r'name = "gungraun-runner"\nversion = "([^"]+)"', lock)
    return found[1] if found else ""


def all_files(base, head):
    """The benchmark files of either version, in the order that divides them into parts."""
    return sorted(base.files.keys() | head.files.keys())


def unpack(root, version):
    """Put the base's source into its folder, without touching the user's checkout."""
    if version.source.exists():
        return
    # Each base takes about 700 MB once it is built. Only the last one is kept.
    for other in (root / WORK).glob("base-*"):
        if other != version.folder:
            shutil.rmtree(other, ignore_errors=True)
    part = version.folder / "src.part"
    shutil.rmtree(part, ignore_errors=True)
    part.mkdir(parents=True)
    command = ["git", "-C", str(root), "archive", "--format=tar", version.commit]
    with subprocess.Popen(command, stdout=subprocess.PIPE) as process:
        with tarfile.open(fileobj=process.stdout, mode="r|") as archive:
            archive.extractall(part)
    if process.returncode != 0:
        raise WrongUse(f"git archive of {version.commit} failed")
    part.rename(version.source)


# ----- Tools -----


def tool_version(*command, cwd=None):
    """What a tool says to `--version`, or None if it is missing or does not work."""
    try:
        run = subprocess.run([*command, "--version"], capture_output=True, text=True, cwd=cwd)
    except OSError:
        return None
    return run.stdout.strip() if run.returncode == 0 else None


def runner_for(root, version):
    """The harness's runner in the version that the lock file names, installed if need be.

    The harness refuses a runner of any other version.
    """
    wanted = version.runner
    if not wanted:
        raise WrongUse(f"Cargo.lock of the {version.role} version names no gungraun-runner")

    def is_wanted(program):
        return program and (tool_version(program) or "").split()[-1:] == [wanted]

    ours = root / WORK / f"runner-{wanted}"
    for program in (shutil.which("gungraun-runner"), str(ours / "bin" / "gungraun-runner")):
        if is_wanted(program):
            return program
    note(f"installing gungraun-runner {wanted} below {ours}")
    command = ["cargo", "install", "--locked", "--root", str(ours), "--version", f"={wanted}"]
    run = subprocess.run([*command, "gungraun-runner"], stdout=subprocess.DEVNULL, cwd=root)
    if run.returncode != 0 or not is_wanted(program):
        raise WrongUse(f"gungraun-runner {wanted} could not be installed")
    return program


def processor():
    """The processor's name: the system's maths functions depend on it."""
    try:
        found = re.search(r"^model name\s*:\s*(.+)$", Path("/proc/cpuinfo").read_text(), re.M)
    except OSError:
        found = None
    return found[1] if found else "unknown"


# ----- Building and running -----


def cargo_build(root, version, names):
    """Build benchmark files: (file -> program, whether the library was built, output)."""
    command = ["cargo", "bench", "--manifest-path", str(version.source / "Cargo.toml")]
    command += ["-p", PACKAGE, "--no-run", "--message-format=json-render-diagnostics"]
    for name in names:
        command += ["--bench", name]
    # Both are built from the root, so that one rust-toolchain.toml and one Cargo
    # configuration hold for both.
    env = {**os.environ, "CARGO_TARGET_DIR": str(version.build)}
    env.pop("GUNGRAUN_RUNNER", None)  # it would be compiled in, whatever its version
    programs, library, errors = {}, False, deque(maxlen=200)
    with subprocess.Popen(
        command, cwd=root, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE
    ) as process:

        def relay():
            for line in process.stderr:
                errors.append(line)
                sys.stderr.write(line)

        thread = threading.Thread(target=relay)
        thread.start()
        for line in process.stdout:
            message = json.loads(line) if line.startswith("{") else {}
            if message.get("reason") != "compiler-artifact":
                continue
            target = message["target"]
            if target["kind"] == ["bench"] and message.get("executable"):
                programs[target["name"]] = Path(message["executable"])
            elif target["name"] == PACKAGE:
                library = True
        thread.join()
    return programs, library, "".join(errors)


def build(root, version, names):
    """Build benchmark files: file -> (program, None) or (None, error)."""
    if not names:
        return {}
    note(f"building {len(names)} benchmark files of {version.role} {version.commit[:10]}")
    programs, library, output = cargo_build(root, version, names)
    errors = {}
    missing = [name for name in names if name not in programs]
    if missing and library and len(names) > 1:
        # After an error Cargo starts nothing new. Find out which files really are broken.
        for name in missing:
            found, _, errors[name] = cargo_build(root, version, [name])
            programs.update(found)
    result = {}
    folder = version.build.resolve()
    for name in names:
        if name not in programs:
            result[name] = None, tail(errors.get(name, output)) or "cargo built no program"
        elif not programs[name].resolve().is_relative_to(folder):
            # A program of the other version would make every comparison pass (research R3).
            result[name] = None, f"cargo names {programs[name]}, which is outside {folder}"
        else:
            result[name] = programs[name], None
    return result


def parse_counts(output):
    """The harness's JSON, one benchmark per line: name -> instructions.

    The count is None for a benchmark without one. ValueError if anything else is found.
    """
    counts = {}
    for line in output.splitlines():
        if not line.strip():
            continue
        try:
            row = json.loads(line)
            name = f"{Path(row['benchmark_file']).stem}::{row['function_name']}"
            if row.get("id"):
                name += f"/{row['id']}"
            totals = [profile["data"]["total"]["metrics"] for profile in row["profiles"]]
        except (ValueError, KeyError, TypeError):
            raise ValueError(f"not a benchmark's result: {line[:200]}") from None
        if name in counts:
            raise ValueError(f"the name {name} is used twice")
        found = [metrics["Ir"]["values"].get("new") for metrics in totals if "Ir" in metrics]
        counts[name] = found[0] if len(found) == 1 and isinstance(found[0], int) else None
    return counts


def entry(status, source, counts=None, error=""):
    """What is recorded for one benchmark file of one version (data-model.md)."""
    return {"status": status, "error": error, "counts": counts or {}, "source": source}


def place(root, version, name, program):
    """The program under a path that is as long for the base as for the change.

    The path is on the program's stack, so its length moves the addresses there. That alone
    changed counts of one and the same program by up to 6 % (research R11).
    """
    placed = root / WORK / "run" / version.role / name
    placed.parent.mkdir(parents=True, exist_ok=True)
    os.link(program, placed)
    return placed


def run_file(version, name, program, runner):
    """Run one benchmark file's program."""
    env = {k: v for k, v in os.environ.items() if not k.startswith("GUNGRAUN_")}
    # Not GUNGRAUN_RUNNER: the library reads that while it is compiled. A program looks on PATH.
    env["PATH"] = f"{Path(runner).absolute().parent}{os.pathsep}{env.get('PATH', os.defpath)}"
    env["GUNGRAUN_HOME"] = str(version.folder / "gungraun")
    command = [str(program), "--bench", "--output-format=json"]
    source = version.files[name]
    try:
        # `cargo bench` too runs them in the package's folder.
        run = subprocess.run(
            command, cwd=version.source / "core", env=env, capture_output=True, text=True
        )
    except OSError as error:
        return entry("run-failed", source, error=str(error))
    if run.returncode != 0:
        # The benchmarks after a crash have not run, so none of the counts are used.
        said = "\n".join(line for line in run.stdout.splitlines() if not line.startswith("{"))
        error = tail(said + "\n" + run.stderr)
        return entry("run-failed", source, error=f"exit status {run.returncode}\n{error}")
    try:
        counts = parse_counts(run.stdout)
    except ValueError as error:
        return entry("run-failed", source, error=str(error))
    without = [name for name, count in counts.items() if count is None]
    if without or not counts:
        error = "no count for " + ", ".join(without) if without else "no benchmark has run"
        return entry("no-count", source, error=error)
    return entry("ok", source, counts)


def measure(root, base, head, names):
    """Build and run benchmark files of both versions, each as *Measurement* in data-model.md."""
    valgrind = tool_version("valgrind")
    if valgrind is None:
        raise WrongUse("Valgrind is missing. Install valgrind, for example: apt install valgrind")
    rustc = tool_version("rustc", cwd=root)
    if rustc is None:
        raise WrongUse("Rust is missing. Install it from https://rustup.rs")
    unpack(root, base)
    shutil.rmtree(root / WORK / "run", ignore_errors=True)
    measured, jobs = [], []
    for version in (base, head):
        runner = runner_for(root, version)
        shutil.rmtree(version.folder / "gungraun", ignore_errors=True)
        files = {name: entry("absent", "") for name in names if name not in version.files}
        programs = build(root, version, [name for name in names if name in version.files])
        for name, (program, error) in programs.items():
            if program is None:
                files[name] = entry("build-failed", version.files[name], error=error)
            else:
                placed = place(root, version, name, program)
                jobs.append((files, version, name, placed, runner))
        measured.append(
            {
                "role": version.role,
                "commit": version.commit,
                "dirty": bool(version.edits),
                "edits": version.edits,
                "programs": str(version.build),
                "rustc": rustc,
                "runner": version.runner,
                "valgrind": valgrind,
                "cpu": processor(),
                "files": files,
            }
        )
    # Counts do not depend on the load, so as many at once as there are processors.
    with concurrent.futures.ThreadPoolExecutor(os.cpu_count() or 1) as pool:
        running = {pool.submit(run_file, *job[1:]): job for job in jobs}
        for done, future in enumerate(concurrent.futures.as_completed(running), 1):
            files, version, name, *_ = running[future]
            files[name] = future.result()
            note(f"[{done}/{len(jobs)}] {version.role} {name}: {files[name]['status']}")
    return tuple(measured)


# ----- Comparing -----


@dataclass
class Row:
    """One benchmark, or a whole file if it failed."""

    name: str
    state: str  # failed, over, accepted, listed, new, removed or unchanged
    base: int | None = None
    head: int | None = None
    errors: dict = field(default_factory=dict)  # role -> status and output, if failed
    changed: bool = False  # the benchmark's own file differs
    reason: str = ""  # why the increase is accepted, and the commit that says so
    commit: str = ""


def state_of(base, head):
    """The state of a benchmark that both versions have. Whole numbers only: no rounding."""
    more = head - base
    if more > LIMIT_INSTRUCTIONS and 100 * more > LIMIT_PERCENT * base:
        return "over"
    return "listed" if 100 * abs(more) > LIST_PERCENT * base else "unchanged"


def compare(base, head):
    """The rows for two versions' files. Both have an entry for every file."""
    rows = []
    for file in sorted(base):
        pair = {"base": base[file], "head": head[file]}
        errors = {
            role: f"{one['status']}: {one['error']}"
            for role, one in pair.items()
            if one["status"] not in ("ok", "absent")
        }
        if errors:
            rows.append(Row(file, "failed", errors=errors))
            continue
        old, new = base[file]["counts"], head[file]["counts"]
        changed = base[file]["source"] != head[file]["source"]
        for name in sorted(old.keys() | new.keys()):
            if name not in old:
                state = "new"
            elif name not in new:
                state = "removed"
            else:
                state = state_of(old[name], new[name])
            rows.append(Row(name, state, old.get(name), new.get(name), changed=changed))
    return rows


# ----- Parts: what one machine has measured -----


def choose(base, head, wanted):
    """The benchmark files to measure: all, or those named in `wanted`."""
    known = all_files(base, head)
    names = wanted.split()
    for name in names:
        if name not in known:
            near = difflib.get_close_matches(name.removesuffix(".rs"), known, 1)
            hint = f" Did you mean '{near[0]}'?" if near else ""
            raise WrongUse(f"there is no {BENCHES}/{name}.rs in either version (FILES=…).{hint}")
    return sorted(set(names)) or known


def shard_of(names, number, count):
    """The files of one part: every `count`-th, so that all machines agree without a list."""
    return names[number - 1 :: count]


def parse_shard(text):
    found = re.fullmatch(r"([0-9]+)/([0-9]+)", text)
    number, count = map(int, found.groups()) if found else (0, 0)
    if not 1 <= number <= count:
        raise WrongUse(f"a part is given as SHARD=i/n with i from 1 to n, not as '{text}'")
    return number, count


def read_part(path):
    """One part's content. ValueError if it is not one."""
    try:
        part = json.loads(path.read_text())
        number, count = part["shard"]
        for role in ("base", "head"):
            one = part[role]
            for key in ("commit", "edits", "rustc", "runner", "valgrind", "cpu"):
                if not isinstance(one[key], str):
                    raise TypeError(key)
            for file in one["files"].values():
                # Anything missing raises KeyError here and not later.
                file["status"], file["error"], file["source"], file["counts"].items()
        if not (isinstance(number, int) and isinstance(count, int)):
            raise TypeError("shard")
    except (ValueError, KeyError, TypeError, AttributeError, OSError) as error:
        raise ValueError(f"{path.name} cannot be read: {error!r}") from None
    return part


def is_of(part, base, head):
    """Whether a part has measured these two versions, uncommitted edits included."""
    return all(
        (part[version.role]["commit"], part[version.role]["edits"])
        == (version.commit, version.edits)
        for version in (base, head)
    )


def write_part(root, base, head, names, number, count):
    """Measure one part of the files and write it down."""
    folder = root / WORK / "parts"
    folder.mkdir(parents=True, exist_ok=True)
    for path in folder.glob("*.json"):
        try:
            part = read_part(path)
            keep = is_of(part, base, head) and part["shard"][1] == count
        except ValueError:
            keep = False
        if not keep:
            path.unlink()
    path = folder / f"part-{number}-of-{count}.json"
    path.unlink(missing_ok=True)
    old, new = measure(root, base, head, shard_of(names, number, count))
    path.write_text(json.dumps({"shard": [number, count], "base": old, "head": new}, indent=1))


@dataclass
class Result:
    """Everything the report says."""

    base: str = ""
    head: str = ""
    dirty: bool = False
    rows: list = field(default_factory=list)
    problems: list = field(default_factory=list)  # why the comparison itself is not valid
    remarks: list = field(default_factory=list)  # Bench-Accept lines without effect
    tools: list = field(default_factory=list)  # one line per kind of machine

    def having(self, *states):
        return [row for row in self.rows if row.state in states]

    @property
    def compared(self):
        return self.having("over", "accepted", "listed", "unchanged")

    @property
    def passed(self):
        return not self.problems and not self.having("over", "failed")


def join_parts(root, base, head, names):
    """Put the parts together and compare. What does not fit together is a problem."""
    result = Result(base.commit, head.commit, bool(head.edits))
    files = {"base": {}, "head": {}}
    counts, numbers, tools = set(), set(), set()
    for path in sorted((root / WORK / "parts").glob("*.json")):
        try:
            part = read_part(path)
        except ValueError as error:
            result.problems.append(str(error))
            continue
        number, count = part["shard"]
        label = f"part {number} of {count}"
        counts.add(count)
        numbers.add(number)
        if not is_of(part, base, head):
            result.problems.append(f"{label} has measured another version; measure again")
            continue
        for tool in ("rustc", "valgrind", "cpu"):
            if part["base"][tool] != part["head"][tool]:
                result.problems.append(f"{label}: {tool} differs between base and change")
        for version in (base, head):
            one = part[version.role]
            if one["runner"] != version.runner:
                result.problems.append(
                    f"{label}: the {version.role} was run with runner {one['runner']}, "
                    f"but its lock file names {version.runner}"
                )
            for name, file in one["files"].items():
                if name in files[version.role]:
                    if version is base:
                        result.problems.append(f"{name} was measured more than once")
                else:
                    files[version.role][name] = file
        one = part["head"]
        runners = " and ".join(sorted({part["base"]["runner"], one["runner"]}))
        tools.add(f"{one['rustc']}, {one['valgrind']}, gungraun-runner {runners}, {one['cpu']}")
    result.tools = sorted(tools)

    if len(counts) > 1:
        result.problems.append("the parts are from different divisions of the files")
    elif counts:
        count = counts.pop()
        for number in sorted(set(range(1, count + 1)) - numbers):
            result.problems.append(f"part {number} of {count} is missing")
    for name in names:
        if any(name not in files[role] for role in files):
            result.problems.append(f"{name} was not measured")
    both = [name for name in names if all(name in files[role] for role in files)]
    result.rows = compare(*({name: files[role][name] for name in both} for role in files))
    if not result.compared:
        result.problems.append("there is nothing that could be compared")
    return result


# ----- Accepted increases -----


@dataclass
class Acceptance:
    """One `Bench-Accept:` line, as contracts/acceptance-line.md describes it."""

    target: str
    reason: str
    commit: str

    def names(self, name):
        """Whether the line is about this benchmark: by name, by function or by file."""
        return name == self.target or name.startswith((self.target + "/", self.target + "::"))


def acceptances(root, base, head):
    """The lines in the messages of the commits that belong to the change."""
    found = []
    log = git_output(root, "log", "-z", "--format=%H%n%B", f"{base.commit}..{head.commit}")
    for entry_text in filter(None, log.split("\0")):
        commit, _, message = entry_text.partition("\n")
        # Anywhere in the message, and also as an entry of a list: a squash makes one.
        for line in re.findall(r"^[ \t]*(?:[*-][ \t]+)?Bench-Accept:(.*)$", message, re.M):
            target, _, reason = " ".join(line.split()).partition(" ")
            found.append(Acceptance(target, reason, commit))
    return found


def accept(result, lines, known_files):
    """Apply the lines: accept what they name, and say which are invalid or have no effect."""
    # A failed file's benchmarks are not known, so a name in it cannot be judged.
    failed = {row.name for row in result.having("failed")}
    names = {row.name for row in result.rows if row.state != "failed"}
    measured = failed | {name.partition("::")[0] for name in names}
    for line in lines:
        where = f"(commit {line.commit[:10]})"
        file = line.target.partition("::")[0]
        mine = [row for row in result.rows if line.names(row.name)]
        if not line.target:
            result.problems.append(f"a Bench-Accept line names no benchmark {where}")
        elif line.reason in ("", "<reason>"):
            result.problems.append(f"'Bench-Accept: {line.target}' gives no reason {where}")
        elif file in known_files and file not in measured:
            result.remarks.append(f"{line.target} {where}: not measured, so not checked")
        elif not mine and file not in failed:
            near = difflib.get_close_matches(line.target, sorted(names | known_files), 1)
            hint = f"; the closest name is {near[0]}" if near else ""
            result.problems.append(f"no benchmark is called {line.target} {where}{hint}")
        else:
            over = [row for row in mine if row.state in ("over", "accepted")]
            for row in over:
                row.state, row.reason, row.commit = "accepted", line.reason, line.commit
            if not over and file not in failed:
                result.remarks.append(f"{line.target} {where}: not over the limit")


# ----- The report -----


class Text:
    """How things are written: as Markdown for the run's page, or plain for a terminal."""

    def __init__(self, markdown):
        self.markdown = markdown

    def plain(self, text):
        """Text from outside. It must not be able to change the page around it."""
        text = " ".join(text.split())
        return re.sub(r"([\\`*_{}\[\]<>#|~&@])", r"\\\1", text) if self.markdown else text

    def code(self, text):
        if not self.markdown:
            return text
        return "`" + " ".join(text.split()).replace("`", "'").replace("|", r"\|") + "`"

    def head(self, text):
        return f"\n### {text}\n" if self.markdown else f"\n{text}\n"

    def block(self, text):
        if not self.markdown:
            return "\n".join("    " + line for line in text.splitlines())
        longest = max((len(run) for run in re.findall("`+", text)), default=0)
        fence = "`" * max(3, longest + 1)
        return f"{fence}text\n{text}\n{fence}"

    def table(self, heads, rows):
        """A table whose columns line up, so that it can be read in a terminal too."""
        lines = [heads, *rows]
        widths = [max(len(line[i]) for line in lines) for i in range(len(heads))]

        def write(cells):
            # Names and reasons to the left, numbers to the right.
            padded = [
                cell.rjust(width) if 1 <= i <= 2 else cell.ljust(width)
                for i, (cell, width) in enumerate(zip(cells, widths, strict=True))
            ]
            return "| " + " | ".join(padded) + " |"

        rule = ["-" * (w - 1) + ":" if 1 <= i <= 2 else "-" * w for i, w in enumerate(widths)]
        return "\n".join([write(heads), write(rule), *map(write, rows)])


def cut(entries):
    """The entries to show, and a line on how many are left out."""
    left = len(entries) - LIST_ENTRIES
    more = [f"\n… and {left} more; counts.json has them all."] if left > 0 else []
    return entries[:LIST_ENTRIES], more


def growth(row):
    """The increase as a fraction, to sort by."""
    return (row.head - row.base) / row.base if row.base else float("inf")


def number(count):
    return "–" if count is None else f"{count:,}"


def difference(row):
    text = f"{100 * growth(row):+,.2f} %" if row.base else "from 0"
    return text + (" (benchmark changed)" if row.changed else "")


def counted(count, one, many):
    return f"{count} {one if count == 1 else many}"


def render(result, markdown):
    """The report, from top to bottom as contracts/report-and-workflow.md says."""
    text = Text(markdown)
    out = []

    def rows_table(rows, reasons=False):
        shown, more = cut(rows)
        heads = ["Benchmark", "Base", "Change", "Difference"]
        cells = [
            [text.code(row.name), number(row.base), number(row.head), difference(row)]
            for row in shown
        ]
        if reasons:
            heads.append("Reason")
            for row, line in zip(shown, cells, strict=True):
                line.append(f"{text.plain(row.reason)} ({text.code(row.commit[:10])})")
        out.append(text.table(heads, cells))
        out.extend(more)

    over = sorted(result.having("over"), key=growth, reverse=True)
    accepted = sorted(result.having("accepted"), key=growth, reverse=True)
    failed = result.having("failed")
    first = f"{counted(len(result.compared), 'benchmark', 'benchmarks')} compared, "
    first += f"{len(over) or 'none'} over the limit"
    if accepted:
        first += f", {len(accepted)} accepted"
    if failed:
        first += f", {counted(len(failed), 'benchmark file', 'benchmark files')} failed"
    if result.problems:
        first += f", {counted(len(result.problems), 'problem', 'problems')}"
    verdict = "PASS" if result.passed else "FAIL"
    out.append(f"## {verdict}: {first}." if markdown else f"{verdict}: {first}.")
    edits = " with uncommitted edits" if result.dirty else ""
    out.append(f"\nBase {text.code(result.base[:10])}, change {text.code(result.head[:10])}{edits}.")

    if result.problems:
        out.append(text.head("Not valid"))
        shown, more = cut(result.problems)
        out.extend("- " + text.plain(problem) for problem in shown)
        out.extend(more)
    if over:
        out.append(text.head("Over the limit"))
        rows_table(over)
        out.append("\nIf an increase is intended, say why in a commit message of this change:\n")
        out.append(text.block("\n".join(f"Bench-Accept: {row.name} <reason>" for row in over)))
    if failed:
        out.append(text.head("Failed"))
        # A broken library fails every file in the same way: say it once.
        same = {}
        for row in failed:
            for role, error in row.errors.items():
                same.setdefault((role, error), []).append(row.name)
        shown, more = cut(list(same.items()))
        for (role, error), names in shown:
            which = "the base" if role == "base" else "the change"
            out.append(f"{', '.join(map(text.code, names))} in {which}:\n")
            out.append(text.block(error) + "\n")
        out.extend(more)

    if accepted:
        out.append(text.head("Accepted"))
        rows_table(accepted, reasons=True)
    if result.remarks:
        out.append(text.head("Bench-Accept lines without effect"))
        shown, more = cut(result.remarks)
        out.extend("- " + text.plain(remark) for remark in shown)
        out.extend(more)

    listed = sorted(result.having("listed"), key=growth, reverse=True)
    dearer = [row for row in listed if row.head > row.base]
    cheaper = [row for row in reversed(listed) if row.head < row.base]
    if dearer:
        out.append(text.head(f"Dearer by more than {LIST_PERCENT} %, within the limit"))
        rows_table(dearer)
    if cheaper:
        out.append(text.head(f"Cheaper by more than {LIST_PERCENT} %"))
        rows_table(cheaper)
    for state in ("new", "removed"):
        rows = result.having(state)
        if rows:
            out.append(text.head(state.capitalize()))
            shown, more = cut(rows)
            count = (lambda row: row.head) if state == "new" else (lambda row: row.base)
            out.extend(f"- {text.code(row.name)}: {number(count(row))}" for row in shown)
            out.extend(more)

    limits = f"The limit: more than {LIMIT_PERCENT} % and more than "
    limits += f"{LIMIT_INSTRUCTIONS} instructions dearer."
    out.append("\n" + limits)
    if result.tools:
        out.append("\nMeasured with " + "; ".join(map(text.plain, result.tools)) + ".")
    return "\n".join(out) + "\n"


def as_json(result):
    """All counts of both versions, also those the report does not show."""
    return {
        "verdict": "pass" if result.passed else "fail",
        "base": result.base,
        "head": result.head,
        "uncommitted_edits": result.dirty,
        "tools": result.tools,
        "problems": result.problems,
        "remarks": result.remarks,
        "benchmarks": [
            {"name": row.name, "state": row.state, "base": row.base, "head": row.head}
            | ({"reason": row.reason, "commit": row.commit} if row.reason else {})
            for row in result.rows
        ],
    }


def write_report(root, base, head, names):
    """Join the parts, write the report to everywhere it belongs, and decide."""
    result = join_parts(root, base, head, names)
    accept(result, acceptances(root, base, head), set(all_files(base, head)))
    path = root / WORK / "counts.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(as_json(result), indent=1) + "\n")
    print(render(result, markdown=False))
    page = os.environ.get("GITHUB_STEP_SUMMARY")
    if page:
        with open(page, "a", encoding="utf-8") as file:
            file.write(render(result, markdown=True))
    return 0 if result.passed else 1


# ----- The command line -----


def main(arguments=None):
    """Run one step and return the exit status: 0 pass, 1 fail, 2 wrong use."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    steps = parser.add_subparsers(dest="step", required=True)
    for step, text in (
        ("compare", "measure both versions, then report and decide"),
        ("measure", "measure both versions and write the part's result"),
        ("report", "put the parts together, report and decide"),
    ):
        one = steps.add_parser(step, help=text)
        one.add_argument("--base", default="origin/master", help="the version to compare with")
        one.add_argument("--files", default="", help="benchmark files, without .rs (default: all)")
        if step == "measure":
            one.add_argument("--shard", default="1/1", help="measure only part i of n: i/n")
    options = parser.parse_args(arguments)
    try:
        root = Path(git_output(Path.cwd(), "rev-parse", "--show-toplevel").strip())
        base, head = resolve(root, options.base)
        names = choose(base, head, options.files)
        if options.step == "measure":
            write_part(root, base, head, names, *parse_shard(options.shard))
            return 0
        if options.step == "compare":
            write_part(root, base, head, names, 1, 1)
        return write_report(root, base, head, names)
    except WrongUse as error:
        note(f"bench-compare: {error}")
        return 2


if __name__ == "__main__":
    sys.exit(main())
