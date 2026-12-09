"""Check CDT's release workflows and maintainer recipes against their configured contracts."""

import json
import shlex
import tomllib
from pathlib import Path

import pytest
import yaml
from research_repo_tools.process import run_safe_command
from research_repo_tools.release_interfaces import load_evidence_policy, load_published_event_policy

ROOT = Path(__file__).resolve().parents[2]
POLICY = load_evidence_policy(ROOT / "tooling/release-evidence.toml")
EVENT_POLICY = load_published_event_policy(ROOT / "tooling/published-event.toml")
SHA = "a" * 40
VERSION = "0.2.0"


def test_registry_approval_contract() -> None:
    """Bind the actual read-only event steps, approval permissions and single native upload."""
    workflow = yaml.safe_load((ROOT / ".github/workflows/publish-crates.yml").read_bytes())
    jobs = workflow["jobs"]
    events = workflow.get("on", workflow.get(True))
    assert events["release"] == {"types": ["published"]}
    assert set(events["workflow_dispatch"]["inputs"]) == {"tag", "transfer", "proof"}
    for name in ("verify", "published-release"):
        assert jobs[name]["permissions"] == {"contents": "read", "checks": "read", "actions": "read"}
    workflow_policy = tomllib.loads((ROOT / "tooling/release-workflow.toml").read_text(encoding="utf-8"))
    assert workflow_policy["benchmark-asset"] == EVENT_POLICY.benchmark_asset
    assert workflow_policy["event-policy"] == "tooling/published-event.toml"
    assert workflow_policy["registry-workflow"] == EVENT_POLICY.validation.workflow == ".github/workflows/publish-crates.yml"
    benchmark = yaml.safe_load((ROOT / ".github/workflows" / workflow_policy["benchmark-workflow"]).read_bytes())
    verifier = benchmark["jobs"][workflow_policy["benchmark-job"]]
    assert workflow_policy["benchmark-step"] in [step.get("name") for step in verifier["steps"]]
    event_job, required = EVENT_POLICY.validation.required_steps[0]
    assert set(required) <= {step.get("name") for step in jobs[event_job]["steps"]}
    title = EVENT_POLICY.display_title.replace("{tag}", "{0}").replace("{release_id}", "{1}")
    assert f"format('{title}', github.event.release.tag_name, github.event.release.id)" in workflow["run-name"]
    assert "format('Publish {0} to crates.io', inputs.tag)" in workflow["run-name"]
    publish = jobs["publish"]
    assert "github.ref == format('refs/tags/{0}', inputs.tag)" in jobs["verify"]["if"]
    prepare = yaml.safe_load((ROOT / ".github/workflows/prepare-release.yml").read_bytes())
    assert prepare.get("on", prepare.get(True))["push"]["tags"] == ["v*"]
    for job in (jobs["verify"], publish):
        (checkout,) = (step for step in job["steps"] if step.get("uses", "").startswith("actions/checkout@"))
        assert checkout["with"] == {"ref": "${{ github.sha }}", "fetch-depth": 0, "persist-credentials": False}
        commands = "\n".join(step.get("run", "") for step in job["steps"])
        assert "refs/tags/$GITHUB_REF_NAME^{commit}" in commands
        assert "docker run" not in commands
    assert publish["environment"] == "crates-io"
    assert publish["needs"] == "verify"
    assert publish["permissions"] == {**jobs["verify"]["permissions"], "id-token": "write"}
    recheck, auth, upload, observe = publish["steps"][-4:]
    verify = "\n".join(step.get("run", "") for step in jobs["verify"]["steps"])
    assert verify.index("cargo publish --dry-run --locked") < verify.index("release workflow check-dispatch")
    assert "release workflow check-dispatch" in recheck["run"]
    approved = "\n".join(step.get("run", "") for step in publish["steps"])
    assert approved.index("release runtime verify") < approved.index("cargo package --no-verify --locked") < approved.index(recheck["run"])
    assert not any("cargo publish --dry-run" in step.get("run", "") for step in publish["steps"])
    allowed = json.loads((ROOT / "tooling/selected-actions.json").read_bytes())["patterns_allowed"]
    assert [ref for ref in allowed if ref.startswith("rust-lang/crates-io-auth-action@")] == [auth["uses"]]
    assert upload["env"] == {"CARGO_REGISTRY_TOKEN": "${{ steps.auth.outputs.token }}"}
    assert "cargo publish --locked --no-verify --registry crates-io" in upload["run"]
    assert '--manifest-path "$RRT_CARGO_MANIFEST" --package "$RRT_CARGO_PACKAGE"' in upload["run"]
    assert upload["continue-on-error"] is True
    assert sum(step["timeout-minutes"] for step in publish["steps"]) <= publish["timeout-minutes"]
    assert observe["if"] == "${{ !cancelled() && steps.auth.outcome == 'success' }}"
    assert not observe.get("continue-on-error", False)
    assert '--target "$RUNNER_TEMP/approved-target.json"' in observe["run"]
    assert ".inputs.transfer | fromjson | .target" in observe["run"]
    assert "--require-crate-asset --publication-only" in observe["run"]


@pytest.mark.parametrize(
    ("recipe", "expected"),
    [
        (["release-evidence"], ["release", "evidence", "accept"]),
        (["release-preflight"], ["release", "workflow", "preflight"]),
        (["release-stage", "v0.2.1"], ["release", "workflow", "stage", "v0.2.1", "--approve"]),
        (["release-benchmarks", "v0.2.1", "--recover-run", "19"], ["release", "workflow", "benchmarks", "v0.2.1", "--recover-run", "19"]),
        (["release-inspect", "v0.2.1"], ["release", "workflow", "inspect", "v0.2.1"]),
        (["release-review", "v0.2.1"], ["release", "workflow", "review", "v0.2.1"]),
        (["release-publish", "v0.2.1"], ["release", "workflow", "publish", "v0.2.1", "--approve"]),
        (["release-upload", "v0.2.1"], ["release", "workflow", "upload", "v0.2.1", "--approve"]),
        (["release-upload", "v0.2.1", "19"], ["release", "workflow", "upload", "v0.2.1", "19", "--approve"]),
        (["release-verify", "v0.2.1"], ["release", "workflow", "verify", "v0.2.1"]),
    ],
)
def test_operator_commands_use_original_acquisition(recipe: list[str], expected: list[str], tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    """Run the real maintainer interface and propagate the controller's verdict without changing the tag or owner."""
    script = tmp_path / "controller"
    script.write_text('printf "%s\\n" "$RRT_RELEASE_ACQUISITION" "$@" > "$CALLS"\nexit "$RESULT"\n', encoding="utf-8", newline="\n")
    owner = tmp_path / "release owner"
    calls = tmp_path / "calls"
    monkeypatch.setenv("CDT_RELEASE_OWNER", str(owner))
    monkeypatch.setenv("CALLS", str(calls))
    for status in (0, 23):
        monkeypatch.setenv("RESULT", str(status))
        result = run_safe_command(
            "just", ["--set", "_release_cargo", "", "--set", "_release_tools", f"sh {shlex.quote(str(script))}", *recipe], cwd=ROOT, check=False
        )
        assert result.returncode == status, result.stderr
        assert calls.read_text(encoding="utf-8").splitlines() == [str(owner), *expected]


def test_tag_preview_revalidates_saved_evidence(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    """Preview only after the original frozen selection and its exact release commit are present."""
    script = tmp_path / "controller"
    script.write_text('echo "$@" >> "$CALLS"\n', encoding="utf-8", newline="\n")
    calls = tmp_path / "calls"
    monkeypatch.setenv("CALLS", str(calls))
    state = tmp_path / "handoff"
    args = [
        "--set",
        "_commit",
        SHA,
        "--set",
        "_final",
        shlex.quote(str(state)),
        "--set",
        "_release_controller",
        f"sh {shlex.quote(str(script))}",
        "tag",
        f"v{VERSION}",
        "--commit",
        SHA,
        "--dry-run",
    ]
    assert run_safe_command("just", args, cwd=ROOT, check=False).returncode != 0
    assert not calls.exists()
    (state / "evidence").mkdir(parents=True)
    (state / "evidence/selection.json").write_text("{}", encoding="utf-8")
    (state / "acceptance.json").write_text("{}", encoding="utf-8")
    for commit, expected in (("b" * 40, False), (SHA, True)):
        (state / "policy.json").write_text(json.dumps({"tag": f"v{VERSION}", "commit": commit}), encoding="utf-8")
        result = run_safe_command("just", args, cwd=ROOT, check=False)
        assert (result.returncode == 0) == expected, result.stderr
        commands = calls.read_text(encoding="utf-8").splitlines()
        assert commands == (["release evidence accept", f"changelog tag v{VERSION} --commit {SHA} --dry-run"] if expected else ["release evidence accept"])
        calls.unlink()


def test_policy_names_match_workflow_coverage() -> None:
    """Require the actual CI jobs, named steps, runner labels and checkout-free signer."""
    ci = yaml.safe_load((ROOT / ".github/workflows/ci.yml").read_text(encoding="utf-8"))["jobs"]
    matrix = ci["build"]["strategy"]["matrix"]["os"]
    assert ci["build"]["runs-on"] == "${{ matrix.os }}"
    runners = {name: (ci[name]["runs-on"],) for name in ("repository-tooling", "package")}
    runners.update({f"build ({runner})": (runner,) for runner in matrix})
    assert dict(POLICY.validation.runner_labels) == runners
    assert {name for name, _ in POLICY.validation.required_steps} == set(runners)
    assert POLICY.signing_job is not None
    signer, _ = POLICY.signing_job
    assert signer == "sign-package"
    for name, required in (*POLICY.validation.required_steps, POLICY.signing_job):
        job = ci["build"] if name.startswith("build (") else ci[name]
        # Evidence covers unconditional command steps and the attestation and artifact uploads.
        gates = {
            step["name"]
            for step in job["steps"]
            if ("run" in step and "if" not in step) or step.get("uses", "").startswith(("actions/attest@", "actions/upload-artifact@"))
        }
        assert set(required) == gates
    assert "just release-dependency-builds release-dependencies" in {step.get("run") for step in ci["package"]["steps"]}
    handoff = next(step for step in ci["package"]["steps"] if step.get("id") == "package")
    assert 'release cargo-handoff --directory "$RUNNER_TEMP/validated"' in handoff["run"]
    assert ci["package"]["needs"] == "build"
    assert ci["build"]["needs"] == "repository-tooling"
    assert ci["build"]["if"] == "${{ always() }}"
    guard = ci["build"]["steps"][0]
    assert guard["if"] == "${{ cancelled() || needs.repository-tooling.result != 'success' }}"
    assert guard["run"] == "exit 1"
    assert ci["sign-package"]["needs"] == "package"
    assert not any("checkout" in step.get("uses", "") for step in ci["sign-package"]["steps"])
    assert ci["sign-package"]["permissions"]["id-token"] == "write"
    assert all("id-token" not in ci[name].get("permissions", {}) for name in ("build", "package"))
