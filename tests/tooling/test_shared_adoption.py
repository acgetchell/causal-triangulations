"""Published shared-tooling contracts exercised with CDT's actual declarations."""

import os
import tomllib
from pathlib import Path

import pytest
import yaml
from packaging.requirements import Requirement
from research_repo_tools.just_inspect import dry_run
from research_repo_tools.process import run_safe_command

ROOT = Path(__file__).resolve().parents[2]


def test_consumer_inherits_shared_toolchains() -> None:
    project = tomllib.loads((ROOT / "pyproject.toml").read_text(encoding="utf-8"))
    policy = project["tool"]["research-repo-tools"]["toolchain"]
    assert all(policy[key] for key in ("inherit-python", "inherit-python-tools", "inherit-rust"))
    for group in ("tooling", "notebooks"):
        selected = [Requirement(raw) for raw in project["dependency-groups"][group] if isinstance(raw, str)]
        assert "python-tools" in next(item.extras for item in selected if item.name == "research-repo-tools")


def test_action_recipes_cover_workflows_and_composites() -> None:
    allowlist = dry_run(ROOT, "actions-allowlist-check").stderr
    assert "actions allowlist --policy tooling/selected-actions.json .github/workflows .github/actions" in allowlist
    scope = "'.github/workflows' '.github/actions/setup-toolchain/action.yml'"
    assert all(command.endswith(scope) for command in dry_run(ROOT, "actions-check").stderr.splitlines())
    assert f'{scope} "$@"' in dry_run(ROOT, "update-actions", ("--dry-run",)).stderr


def test_dependabot_reserves_only_coupled_version_updates_for_the_shared_updater() -> None:
    """Keep security updates eligible for each identity managed by the shared updater."""
    updates = yaml.safe_load((ROOT / ".github/dependabot.yml").read_bytes())["updates"]
    actions = next(entry for entry in updates if entry["package-ecosystem"] == "github-actions")
    policy = tomllib.loads((ROOT / ".github/action-updates.toml").read_text(encoding="utf-8"))
    version_updates = {f"version-update:semver-{level}" for level in ("major", "minor", "patch")}
    assert {entry["dependency-name"]: set(entry["update-types"]) for entry in actions["ignore"]} == dict.fromkeys(policy["actions"], version_updates)


def test_notebook_recipe_uses_cdt_launch_settings() -> None:
    config = tomllib.loads((ROOT / "pyproject.toml").read_text(encoding="utf-8"))["tool"]["research-repo-tools"]["notebooks"]
    assert config["group"] == "notebooks"
    assert config["lab"] == {"browser": True, "scratch-dir": "target/notebooks"}
    assert 'notebooks launch "$1"' in dry_run(ROOT, "notebook", ["notebooks/00_quickstart.ipynb"]).stderr


def test_exploratory_timing_workloads() -> None:
    policy = tomllib.loads((ROOT / "tooling/command-timing.toml").read_text(encoding="utf-8"))
    assert policy["preflight"] == [["cargo", "build", "--locked", "--release", "--bin", "cdt"]]
    assert policy["environment"] == {"RUST_LOG": "error", "CARGO_TARGET_DIR": "target"}
    assert (policy["warmups"], policy["repeats"], policy["timeout"]) == (0, 1, 600)
    sizes = {"small": (4, 5, 1000), "medium": (4, 8, 2000), "large": (5, 10, 3000), "extra-large": (8, 15, 5000)}
    assert sorted(case["id"] for case in policy["cases"]) == sorted(sizes)
    for case in policy["cases"]:
        vertices, slices, steps = sizes[case["id"]]
        assert case["command"] == [
            "target/release/cdt",
            "--vertices-per-slice",
            str(vertices),
            "--timeslices",
            str(slices),
            "--steps",
            str(steps),
            "--thermalization-steps",
            str(steps // 10),
            "--measurement-frequency",
            str(steps // 50),
            "--simulate",
        ]


@pytest.mark.parametrize("serial", [False, True])
@pytest.mark.parametrize("failure", [False, True])
def test_ci_runtime_lanes_overlap_only_when_enabled_and_preserve_failure(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, *, serial: bool, failure: bool
) -> None:
    """Real Just scheduling preserves the serial fallback and each lane's status."""
    (tmp_path / "justfile").write_bytes((ROOT / "justfile").read_bytes())
    stub = tmp_path / "uv"
    stub.write_text(
        "#!/bin/sh\nset -eu\n"
        'test "$UV_NO_SYNC" = 1\n'
        'printf "%s\\n" "$*" >> "$LANE_COMMANDS"\n'
        'case "$*" in\n'
        '  *"python -m pytest"*) lane=python; other=rust ;;\n'
        '  *"cargo nextest run"*) lane=rust; other=python ;;\n'
        "  *) exit 0 ;;\n"
        "esac\n"
        'printf "start %s\\n" "$lane" >> "$LANE_LOG"\n'
        'touch "$LANE_ROOT/$lane"\n'
        'if [ "$LANE_SERIAL" = 0 ]; then\n'
        "  attempts=0\n"
        '  while [ ! -f "$LANE_ROOT/$other" ]; do\n'
        '    attempts=$((attempts + 1)); test "$attempts" -lt 200; sleep 0.02\n'
        "  done\n"
        "fi\n"
        'printf "end %s\\n" "$lane" >> "$LANE_LOG"\n'
        'if [ "$lane" = python ]; then exit "$LANE_FAILURE"; fi\n',
        encoding="utf-8",
        newline="\n",
    )
    stub.chmod(0o700)
    log = tmp_path / "lanes.log"
    for name, value in {
        "PATH": str(tmp_path) + os.pathsep + os.environ["PATH"],
        "LANE_ROOT": ".",
        "LANE_LOG": "lanes.log",
        "LANE_COMMANDS": "commands.log",
        "LANE_SERIAL": str(int(serial)),
        "LANE_FAILURE": "23" if failure else "0",
    }.items():
        monkeypatch.setenv(name, value)
    jobs = "1" if serial else "2"
    result = run_safe_command("just", ["--jobs", jobs, "_ci-runtime"], cwd=tmp_path, check=False)
    assert result.returncode == (23 if failure else 0), result.stderr
    commands = (tmp_path / "commands.log").read_text(encoding="utf-8").splitlines()
    assert len(commands) == 6
    expected = (
        "cargo nextest run --release --profile ci --lib --tests --verbose",
        "cargo test --doc --verbose",
        "notebooks execute --output-dir target/notebooks notebooks/00_quickstart.ipynb notebooks/01_spacetime_visualization.ipynb",
        "cargo bench --profile perf --bench allocation_profile",
        "validation cargo-examples tooling/examples.toml",
    )
    native = [command for command in commands if "python -m pytest" not in command]
    assert all(command.endswith(suffix) for command, suffix in zip(native, expected, strict=True))
    events = log.read_text(encoding="utf-8").splitlines()
    if serial:
        # Either dependency can acquire Just's single job slot first.
        assert events in (
            ["start python", "end python", "start rust", "end rust"],
            ["start rust", "end rust", "start python", "end python"],
        )
    else:
        assert set(events[:2]) == {"start python", "start rust"}
        assert set(events[2:]) == {"end python", "end rust"}
