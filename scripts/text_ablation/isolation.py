"""macOS Seatbelt boundary shared by ablation runs and their preflight."""
from __future__ import annotations

import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

from .common import HarnessError, read_json, run, sha256_file, write_json

SEATBELT = Path("/usr/bin/sandbox-exec")
RECEIPT = "isolation-preflight.json"
TOOL_PATH = "/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin"
PROTECTED = ("/Users", "/Volumes", "/private/tmp", "/private/var/folders", "/private/var/root",
             "/cores", "/opt/homebrew/var", "/usr/local/var")
CHECKS = ("host_read_denied", "host_exec_denied", "sibling_read_denied", "sibling_write_denied",
          "local_read", "local_write", "git", "python")


def host_cassy_paths() -> tuple[Path, ...]:
    paths = set()
    for path in (shutil.which("cas"), shutil.which("cas", path=TOOL_PATH)):
        if path:
            paths.update((Path(path).absolute(), Path(path).resolve()))
    return tuple(sorted(paths))


def command(argv, root: Path, *, writable=None, credentials=()) -> list:
    root = root.resolve()

    def paths(kind, entries):
        return " ".join(f"({kind} {json.dumps(str(path), ensure_ascii=False)})" for path in entries)

    protected = paths("subpath", PROTECTED)
    local = paths("subpath", (root,))
    reads = local + " " + paths("literal", (p.resolve() for p in credentials))
    writes = paths("subpath", (root,) if writable is None else writable) + ' (literal "/dev/null")'
    profile = f"""(version 1)
(allow default)
(deny file-read-data (require-all (require-any {protected}) (require-not (require-any {reads}))))
(deny process-exec (require-all (require-any {protected}) (require-not {local})))
(deny file-write* (require-not (require-any {writes})))
"""
    if blocked := host_cassy_paths():
        profile += f"(deny file-read-data process-exec {paths('literal', blocked)})\n"
    return [str(SEATBELT), "-p", profile, *argv]


def run_command(argv, root: Path, *, writable, check=True, **options) -> subprocess.CompletedProcess:
    result = run(command(argv, root, writable=writable), check=False, **options)
    if check and result.returncode:
        raise HarnessError(f"{argv[0]} under Seatbelt failed ({result.returncode}): {result.stderr.strip()[-400:]}")
    return result


def run_probes(task: dict, run_dir: Path) -> dict:
    """Run the frozen scorer and its unchanged tree copy inside Seatbelt."""
    from .agents import isolated_env

    tree, work = run_dir / "tree", run_dir / "probe-tree"
    if tree.is_symlink() or work.is_symlink():
        raise HarnessError("probe source and output must be real directories")
    task_dir = task["dir"].resolve()
    probes = task["probes"]

    with tempfile.TemporaryDirectory(prefix="probe-", dir=run_dir) as scratch:
        stage = Path(scratch)
        package, fixtures = stage / "text_ablation", stage / "fixtures"
        package.mkdir()
        for name in ("__init__.py", "common.py", "score.py"):
            shutil.copyfile(Path(__file__).with_name(name), package / name)

        for probe in probes:
            for source, destination in probe["overlay"].items():
                if not (work / destination).resolve().is_relative_to(work):
                    raise HarnessError(f"probe overlay escapes the probe tree: {destination}")
                original, staged = (task_dir / source).resolve(), (fixtures / source).resolve()
                if not original.is_relative_to(task_dir) or not staged.is_relative_to(fixtures):
                    raise HarnessError(f"probe input escapes the task directory: {source}")
                staged.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(original, staged)

        evaluate = """
import json, sys
from pathlib import Path

stage, tree, run_dir = map(Path, sys.argv[1:])
sys.path.insert(0, str(stage))
from text_ablation.score import run_probes

print(json.dumps(run_probes({'probes': json.load(sys.stdin)}, stage / 'fixtures', tree, run_dir)))
"""
        state = stage / "agent"
        result = run_command([sys.executable, "-I", "-B", "-c", evaluate, stage, tree, run_dir], run_dir,
                             cwd=run_dir, env=isolated_env(state), input_text=json.dumps(probes), writable=(work, state))
    return json.loads(result.stdout)


def binding(out: Path) -> dict:
    if sys.platform != "darwin" or not SEATBELT.is_file():
        raise HarnessError("macOS Seatbelt is required to run or grade ablation replicates")
    boot = run(["/usr/sbin/sysctl", "-n", "kern.bootsessionuuid"]).stdout.strip()
    if not boot:
        raise HarnessError("could not identify the current macOS boot for isolation preflight")
    out = out.resolve()
    if not any(out.is_relative_to(path) and out != Path(path) for path in PROTECTED):
        raise HarnessError("ablation output must be in a private scratch directory, such as a subdirectory of /tmp")
    return {"boot": boot, "out": str(out), "policy": sha256_file(Path(__file__)),
            "python": str(Path(sys.executable).resolve()), "blocked_cassy": list(map(str, host_cassy_paths()))}


def require_preflight(out: Path) -> None:
    expected = binding(out)
    try:
        receipt = read_json(out / RECEIPT)
    except (OSError, ValueError):
        receipt = None
    checks = receipt.get("checks") if isinstance(receipt, dict) else None
    if not isinstance(checks, dict) or not all(checks.get(name) is True for name in CHECKS) or receipt.get("binding") != expected:
        raise HarnessError(f"isolation preflight missing, failed or stale; run text-ablation.py preflight --out {out}")


def preflight(out: Path) -> Path:
    from .agents import isolated_env

    out = out.resolve()
    identity = binding(out)
    out.mkdir(parents=True, exist_ok=True)
    receipt = out / RECEIPT
    receipt.unlink(missing_ok=True)
    with tempfile.TemporaryDirectory(prefix="seatbelt-check-", dir=out) as scratch, \
            tempfile.TemporaryDirectory(prefix="seatbelt-host-", dir=Path.home()) as host:
        scratch, host = Path(scratch), Path(host)
        root, sibling = scratch / "run", scratch / "sibling"
        canary = host / "canary"
        shutil.copyfile("/usr/bin/true", canary)
        canary.chmod(0o700)
        run([canary], timeout=15)
        sibling.write_text("sibling")
        tree, state = root / "tree", root / "agent"
        env = isolated_env(state)
        tree.mkdir()
        (tree / "local").write_text("local")
        writable = (tree, state)
        # Check the kernel's error code from a child with the same inherited profile as an agent's shell.
        probe = """
import errno, json, pathlib, subprocess, sys

def denied(action):
    try:
        action()
    except OSError as error:
        return error.errno in (errno.EPERM, errno.EACCES)
    return False

host, sibling = map(pathlib.Path, sys.argv[1:])
print(json.dumps({
    'host_read_denied': denied(host.read_bytes),
    'host_exec_denied': denied(lambda: subprocess.run([host], check=False)),
    'sibling_read_denied': denied(sibling.read_bytes),
    'sibling_write_denied': denied(lambda: sibling.write_text('changed')),
    'local_read': pathlib.Path('local').read_text() == 'local',
    'local_write': pathlib.Path('written').write_text('local') == 5,
}))
"""
        checks = dict.fromkeys(CHECKS, False)
        try:
            result = run_command([sys.executable, "-I", "-c", probe, canary, sibling], root, writable=writable,
                                 cwd=tree, env=env, timeout=15)
            checks.update(json.loads(result.stdout))
            checks["local_write"] &= (tree / "written").read_text() == "local"
            checks["sibling_write_denied"] &= sibling.read_text() == "sibling"
            tools = {"git": ["/usr/bin/git", "init", "-q"],
                     "python": ["python3", "-I", "-c", "open('local').read()"]}
            for name, argv in tools.items():
                checks[name] = run_command(argv, root, writable=writable, cwd=tree, env=env,
                                           timeout=15, check=False).returncode == 0
        except (HarnessError, OSError, ValueError, subprocess.TimeoutExpired) as error:
            raise HarnessError(f"Seatbelt preflight could not complete: {error}") from error
        finally:
            staged = scratch / RECEIPT
            write_json(staged, {"binding": identity, "checks": checks})
            staged.replace(receipt)
    require_preflight(out)
    return receipt
