# Recovering an unfinished release

Follow the [release guide](RELEASING.md) for the normal procedure. To resume, use the original prepared checkout and set `TAG` again. Keep the original
checkpoint, evidence, tag, and draft while you determine where the run stopped.

## Choose a recovery path

```bash
just release-status
```

The default owner directory is `$HOME/.local/state/causal-triangulations/$TAG`, inferred from the prepared Cargo version. If acquisition used
`CDT_RELEASE_OWNER`, restore that same absolute path. `release-status` prints the acquisition directory, the commit-specific release handoff and its
retained records. Read the captured release ID from `draft/target.json` in that handoff. Check GitHub
and crates.io separately for any operation whose outcome is uncertain.

| Observed state | Recovery procedure |
| --- | --- |
| Setup or GitHub CLI access failed | [Recover the release environment](#recover-the-release-environment) |
| `uv` changed or `just update` ran during the release | [Recover after an unintended update](#recover-after-an-unintended-update) |
| Release branch already exists or metadata and notes are incomplete | [Recover metadata and notes](#recover-metadata-and-notes) |
| Dependency or version checks failed | [Recover the release checks](#recover-the-release-checks) |
| Slow scientific test failed or stopped | [Recover the slow scientific test](#recover-the-slow-scientific-test) |
| Benchmark measurement or promotion stopped | [Resume benchmarks or report promotion](#resume-benchmarks-or-report-promotion) |
| Acquisition backup or README update stopped | [Backup](#recover-the-acquisition-backup) or [README update](#resume-the-readme-update) |
| Staged diff check or candidate commit failed | [Recover the candidate commit](#recover-the-candidate-commit) |
| Preflight or review found a difference after acquisition | [Correct the candidate after acquisition](#correct-the-candidate-after-acquisition) |
| Preflight or Cargo packaging failed on the release commit | [Recover the release commit checks](#recover-the-release-commit-checks) |
| Security, CI, or local review is incomplete | [Recover the push gates](#recover-the-push-gates) |
| Release branch push, PR creation, or merge was interrupted | [Recover the release PR](#recover-the-release-pr) |
| Synchronizing `main` failed or `main` has advanced | [Check out the release commit](#check-out-the-release-commit) |
| Main CI is pending, ambiguous, or missing its signed artifact | [Recover signed CI evidence](#recover-signed-ci-evidence) |
| Tag creation failed or push was interrupted | [Reconcile the tag push](#reconcile-the-tag-push) |
| Draft preparation stopped | [Recover draft preparation](#recover-draft-preparation) |
| Staging stopped or draft assets differ | [Recover staging and inspect the draft](#recover-staging-and-inspect-the-draft) |
| Benchmark dispatch or verification stopped | [Recover the benchmark dispatch](#recover-the-benchmark-dispatch) |
| Published-event receipt is missing | [Recover the published-event receipt](#recover-the-published-event-receipt) |
| Trusted Publishing registration differs | [Recover the registration](#recover-the-trusted-publishing-registration) |
| GitHub publication stopped | [Recover GitHub publication](#recover-github-publication) |
| Registry approval, dispatch, upload, or verification stopped | [Recover crates.io publication](#recover-cratesio-publication) |
| Registry checksum agrees, but the consumer check or Zenodo record is pending | [Recover downstream verification](#recover-downstream-verification) |

## Recover the release environment

For missing tools or a version mismatch, follow [development setup](../CONTRIBUTING.md#getting-started), open a new shell if setup changed `PATH`, and run
`just tools-check`. If `gh auth status` fails, restore the maintainer account's GitHub CLI access and repeat that check. Preserve any existing edits and
prepare a clean checkout for the release.

If tools or dependencies changed during an active release, [restore the reviewed environment](#recover-after-an-unintended-update).

Confirm the checkout, tools, account and tag in [step 1.1][s1.1], then [create the release branch][s1.2].

## Recover after an unintended update

Pause the release and inspect the installed `uv` version and changes to the checkout.

```bash
uv --version
git --no-pager status --short
git --no-pager diff HEAD -- Cargo.toml Cargo.lock pyproject.toml uv.lock
```

Reconcile any changes against the intended release state, including prepared version metadata. Restore the reviewed dependency requirements, lockfiles,
and tool pins if the updater changed them. Use the exact `uv` version from `required-version` in the reviewed `pyproject.toml` on `PATH`.
[Version-specific uv installation](https://docs.astral.sh/uv/getting-started/installation/#standalone-installer)

Confirm the restored `uv --version`, synchronize the pinned environment with `just setup` if needed, then run `just tools-check`. If the restored inputs
differ from the recorded acquisition, [reconcile the candidate against the retained evidence](#correct-the-candidate-after-acquisition).

Once the environment and candidate verify, resume at the first unfinished substep in [PR preparation](RELEASING.md#step-1-prepare-the-release-pr) or
[publication](RELEASING.md#step-2-publish-after-the-pr-is-merged). If an operation's outcome is uncertain, [choose a recovery path](#choose-a-recovery-path)
for that operation before retrying it.

## Recover metadata and notes

If the branch creation was interrupted, inspect `git --no-pager status --short --branch`. Reuse the matching release branch in [step 1.2][s1.2].
Preserve unrelated work if a different branch or release owns the existing name.

After a partial metadata update, inspect the working tree and index. Reconcile the version and citation date in [step 1.3][s1.3].
For offline preparation, use `just update-version "$TAG" --previous-release "$PREVIOUS_TAG"` with the independently confirmed previous stable tag.
To set the citation date explicitly, use `just update-version "$TAG" --date YYYY-MM-DD`.

Once metadata is ready, [generate and review the notes][s1.4]. Continue with [the dependency receipts][s1.5].

## Recover the release checks

- If `just release-dependency-builds` fails, inspect the failed build or tool setup. After restoring its prerequisite, rerun it so the receipts match the
  prepared dependency graph.
- If `just release-dependencies` fails, check the locked dependency and supplier versions and the failing receipt. Restore registry access or the receipt as
  appropriate. Land any required dependency update separately before restarting release preparation.
- If `just release-version-check` fails, [reconcile the metadata and notes](#recover-metadata-and-notes).

Resume the failed check at [build receipts][s1.5], [verify dependencies][s1.6] or [check the version and date][s1.7].
Repeat earlier checks affected by a correction, then continue with [the slow scientific test][s1.8].

## Recover the slow scientific test

For an interrupted run, rerun `just test-slow` on the prepared working tree. For a failed assertion, investigate and fix the cause with the same test
inputs and expected behavior. Repeat any affected checks from [step 1.5][s1.5] through [step 1.7][s1.7], then rerun [the slow test][s1.8].
Once it passes, [acquire the release benchmarks][s1.9].

## Resume benchmarks or report promotion

For an interrupted measurement with an intact checkpoint, resume the same acquisition.

```bash
just performance-resume
```

For a custom owner directory, pass the original checkpoint and owner as `just performance-resume "$CHECKPOINT" "$OWNER"`. If capture or promotion stopped,
keep the original scratch payload and manifest. Restore missing evidence from its independent backup, verifying its digests. Keep partial or conflicting
records for inspection. In the acquisition checkout, recover capture or promotion using the same owner.

```bash
just performance-capture
```

When capture and promotion finish, verify the report against the original workload and acquisition in [step 1.9][s1.9], then [back up that acquisition][s1.10].

## Recover the acquisition backup

Locate the original owner with `just release-status`. Restore the recorded `CDT_RELEASE_OWNER` if acquisition used a custom directory.
Compare the backup files and the recorded acquisition and publication digests with the original. If the owner is incomplete, restore the matching
independent backup. If capture or promotion needs to resume, restore any missing `preparation.json`, `run.json` and `evidence.json` to
`target/bench-reports/` in the acquisition checkout. Verify the scratch payload and manifest against the owner's copies before
[resuming the original capture](#resume-benchmarks-or-report-promotion). Complete [step 1.10][s1.10] before updating the README.

## Resume the README update

Use the acquisition checkout and promoted report from [step 1.9][s1.9]. Rerun the preview in [step 1.11][s1.11] and inspect the README diff.
Use `just performance-check` to validate the promoted reports. If the README differs from the reviewed preview, apply it with `just performance-readme`.
Run `just performance-readme --check` to verify the README block before [staging the candidate][s1.12].

## Recover the candidate commit

Inspect the index, working tree and latest commit before retrying.

```bash
git --no-pager status --short --untracked-files=all
git --no-pager diff --cached
git --no-pager log -1 --stat
```

- If intended files are missing from the index, return to [staging][s1.12]. Preserve unrelated edits and staged work.
- If whitespace, a hook or the staged contents need attention, [reconcile the correction](#correct-the-candidate-after-acquisition), stage the intended files
  and repeat [the full staged-diff review][s1.13].
- If the reviewed patch is staged and the commit is absent, resume at [commit the candidate][s1.14].
  If it already exists with the intended files and the tree is clean, continue at [benchmark preflight][s1.15].

## Correct the candidate after acquisition

Inspect the paths named by preflight or review. For a correction limited to declared generated outputs, use the original acquisition checkout and retained
records to [regenerate the outputs](#resume-benchmarks-or-report-promotion). Review and commit the corrections, then resume at
[verify the benchmark evidence][s1.15] on the clean candidate.

For a change to measured source, the harness, or another input bound to the acquisition, preserve the original checkout and owner. Prepare a fresh checkout
with the intended corrections and a fresh external `CDT_RELEASE_OWNER`. Resume at [prepare the release PR](RELEASING.md#step-1-prepare-the-release-pr)
and acquire new benchmark evidence for the corrected inputs.

## Recover the release commit checks

If `just release-preflight` cannot find the acquisition records, use `just release-status` to confirm the original owner and checkout. Restore missing
records from the independent backup and verify their digests. If preflight reports a difference,
[reconcile the candidate](#correct-the-candidate-after-acquisition).

If `just publish-check` fails, inspect the Cargo diagnostic and confirm the release commit is clean. Restore the failed prerequisite or follow
[candidate correction](#correct-the-candidate-after-acquisition) if the package needs a tracked change.

For preflight, resume at [step 1.15][s1.15]. For Cargo packaging, resume at [step 1.16][s1.16]. Repeat both if the commit changed.
If external scientific validation fails, retain the package identity and diagnostic, reconcile changes against the acquisition and
repeat [the packaged consumer validation][s1.17] on the reviewed package before continuing.

## Recover the push gates

For a failure in `just security` or `just ci`, inspect the failing scan or test and resolve the cause. For an incomplete `just review origin/main`, use the
[local CodeRabbit review guidance](dev/DEVELOPING.md#local-coderabbit-review) to diagnose the base, authentication, or review result.

If a correction changes tracked files, [reconcile the candidate against the acquisition](#correct-the-candidate-after-acquisition), repeat validation,
then run [security][s1.18], [local CI][s1.19] and [outgoing review][s1.20] on the corrected commit.
For a transient failure, resume the affected gate if its commit and review base still match. Once all pass, [push the release branch][s1.21].

## Recover the release PR

If a push or PR command was interrupted, compare the remote branch with the reviewed local SHA, then look for an existing PR for that branch and commit.

```bash
git --no-pager rev-parse HEAD
git --no-pager ls-remote origin "refs/heads/release/$TAG"
gh pr list --head "release/$TAG" --base main --state all --json number,state,headRefOid,url | cat
```

- If the branch is absent, [push the reviewed branch][s1.21].
- If the remote branch matches and the PR is absent, [open the PR][s1.22].
- If the matching PR is open, [resume the merge checks][s1.23]. If a correction is needed, follow
  [candidate correction](#correct-the-candidate-after-acquisition) and [push-gate recovery](#recover-the-push-gates).
- If the matching PR is merged, [check out its merge SHA][s2.1].

If a lookup fails, the branch points at an unexpected commit, or the matching PR was closed without merging, inspect the existing state before another write.

## Check out the release commit

If a switch or fast-forward fails, inspect the local checkout and its relationship to `origin/main`. Preserve local edits and commits and use a clean
checkout with access to the reviewed merge commit. If `main` has advanced, set `RELEASE_COMMIT` to the full merge SHA shown on the release PR and switch
to that commit. If GitHub access fails, [restore the release environment](#recover-the-release-environment) first.

```bash
git switch --detach "$RELEASE_COMMIT"
```

Match the checked-out SHA to the release PR as in [step 2.1][s2.1], then [check the original main-push CI attempt][s2.2].

## Recover signed CI evidence

Set `RELEASE_COMMIT` to the full merge commit SHA shown on the release PR. Inspect the original main-push run and its exact attempt.

```bash
gh run list --workflow ci.yml --event push --branch main --commit "$RELEASE_COMMIT" --json databaseId,attempt,status,conclusion,url | cat
```

GitHub retains the signed Cargo artifact for 30 days. Let an eligible pending run finish. A PR run, manual dispatch, or failed-jobs-only rerun cannot supply
complete main-push evidence.

A complete CI rerun produces a new build record. Reuse the retained benchmark acquisition while its provenance still verifies for the candidate.

- **Before evidence acceptance.** If the original main-push run can be rerun, use **Re-run all jobs**. Wait for the complete attempt on the same SHA.
  Review the signer, run, attempt, artifact ID and digests in the new evidence. A matching crate checksum establishes that the bytes match.
  The attempt and attestation still have their own identities. Resume at [accept the evidence][s2.3].
- **After evidence acceptance.** Preserve the existing `selection.json`, `acceptance.json`, and any receipts issued from them. The release recipes recheck
  the selected attempt and artifact against GitHub. A backup preserves the evidence for audit. If the original hosted evidence is unavailable or the attempt
  has changed, pause at the affected release substep for maintainer reconciliation. Keep any existing tag and draft with the original selection. If access
  is restored and the accepted attempt verifies, return to the interrupted substep in [publish after merge](RELEASING.md#step-2-publish-after-the-pr-is-merged).

If the original run can no longer be completed and no evidence has been accepted, use a newly reviewed release commit and follow
[candidate correction](#correct-the-candidate-after-acquisition) for any effects on the benchmark inputs. Resume at
[wait for main CI][s2.2] for the new merge SHA.

### Preserve the original signed evidence

In GitHub Actions, open the accepted CI run and download `cargo-package-<run>-<attempt>` from **Artifacts**. Its ZIP contains the `.crate`,
`validation.json`, and `validation.sigstore.json`. Compare the ZIP's SHA-256 with `artifact.digest` in the retained `selection.json`.
If download or checksum verification fails, [inspect the original artifact and attempt](#recover-signed-ci-evidence) before tagging.

Restore the original directory layout. The commit-specific handoff contains the candidate `policy.json` and `acceptance.json` alongside
`evidence/selection.json`, its native acceptance and the signed ZIP. Back up the handoff and the original benchmark acquisition separately.
Complete [the backup and digest check][s2.4], then [create the annotated tag][s2.5]. If a tag already exists, [reconcile it](#reconcile-the-tag-push).

## Reconcile the tag push

If tagging fails while revalidating the acceptance, [recover the signed CI evidence](#recover-signed-ci-evidence). If the tag may already exist, compare
the remote annotated tag object and its peeled commit with the local tag and reviewed SHA.

```bash
git --no-pager rev-parse "refs/tags/$TAG" "refs/tags/$TAG^{}"
git --no-pager ls-remote origin "refs/tags/$TAG" "refs/tags/$TAG^{}"
```

If both tag identities match and resolve to the accepted commit, [wait for draft preparation][s2.7].
If the remote lookup succeeds and the tag is absent, [create the tag][s2.5] only if it is also absent locally.
If the correct local annotated tag exists, resume at [push the tag][s2.6]. Reconcile any conflicting identity before pushing.

## Recover draft preparation

Set `RELEASE_COMMIT` to the full reviewed merge SHA. Locate the original tag-push run by its workflow, tag, and commit.

```bash
gh run list --workflow prepare-release.yml --event push --branch "$TAG" --commit "$RELEASE_COMMIT" --json databaseId,attempt,status,conclusion,url | cat
```

For a failed writer, retain the original handoff, journal and captured target. Inspect the exact release ID after any uncertain write. Use the
[authenticated draft recovery procedure][draft-recovery] for reconciliation. Follow the original preparation run in [step 2.7][s2.7].
Once its draft receipt verifies, [stage the crate and archive][s2.8].

## Recover staging and inspect the draft

Use `just release-draft "$TAG"` after preparation succeeds to locate the authenticated draft target. Resume [staging][s2.8] against the same draft
and journal. The recipe reconciles the original asset IDs and bytes. Once the staging transfer is complete, [dispatch benchmark verification][s2.9].

## Recover the benchmark dispatch

Inspect the retained request and any **Release Benchmarks** run for the same tag, commit and transfer.
If no request was sent, resume at [step 2.9][s2.9]. If GitHub accepted the dispatch but its response was lost, set `RUN_ID` to the original run and use:

```bash
just release-benchmarks "$TAG" --recover-run "$RUN_ID"
```

For a pending run, [wait for its first attempt][s2.10]. If it fails, inspect `verify-attachment` and compare the transfer, archive and acceptance
with the original handoff. Preserve the run and resolve the discrepancy before review. After verification succeeds, [inspect the draft][s2.11].

## Inspect the draft asset digests

Set `RELEASE_ID` to the numeric release ID in the captured `target.json`. Compare the numeric REST asset IDs, upload states, sizes, and digests
with the retained transfer and evidence records.

```bash
gh api --paginate "repos/{owner}/{repo}/releases/$RELEASE_ID/assets" \
  --jq '.[] | [.id, .name, .state, .size, .digest] | @tsv'
```

If an asset differs, keep the draft unpublished and [recover staging](#recover-staging-and-inspect-the-draft) against the original target and journal.
Complete [draft inspection][s2.11] against the original transfer. Once all draft writers finish, [record the review][s2.12].

## Recover GitHub publication

For a failed review, check the [required checks][s2.2], [signed evidence](#recover-signed-ci-evidence), [benchmark run](#recover-the-benchmark-dispatch)
and [staged assets](#inspect-the-draft-asset-digests). Resume [review][s2.12] once the inputs agree.
If publication stopped before a write and the reviewed draft still matches, resume [publication][s2.13].

If publication disconnected or returned an uncertain result, set `RELEASE_ID` to the numeric ID in the captured `target.json`. Inspect that release's
state, notes, and asset digests before another write.

```bash
gh api "repos/{owner}/{repo}/releases/$RELEASE_ID" \
  --jq '{id, tag_name, draft, prerelease, immutable, body, assets: [.assets[] | {id, name, state, size, digest}]}'
```

- For an intact mutable draft, return to [inspect the draft][s2.11] and confirm the review before publishing.
- For an immutable release matching the reviewed inventory, continue at [published-event verification][s2.14].
- For a conflicting release ID or inventory, preserve the records and reconcile the difference before another write.

## Recover the published-event receipt

Open **Publish to crates.io** for the original published event. Match the tag, commit and release ID. Inspect the `published-release` job and its
`published-release-<run>-<attempt>` artifact. If the run is pending, [wait for that run][s2.14]. If the first attempt failed or its receipt is missing,
preserve the original run and reconcile the missing receipt before dispatch. Once the receipt verifies, [confirm Trusted Publishing][s2.15].

## Recover the Trusted Publishing registration

Compare the crate’s registration with [step 2.15][s2.15]. Check the repository, registered workflow filename and protected environment.
Have the crate owner correct any mismatch and verify the registration before [dispatching][s2.16].
If a dispatch already exists, [reconcile that run](#recover-cratesio-publication).

## Recover crates.io publication

Inspect the original dispatch and exact registry version. Keep the reviewed transfer, acceptance and dispatch journal.
Running `just release-upload "$TAG"` again verifies an already published version or identifies the existing pending deployment.

- If the version is absent and no dispatch was sent, resume at [dispatch the workflow][s2.16].
- If the run is verifying, [wait for the read-only job][s2.17]. If it is awaiting approval, [approve that existing deployment][s2.18].
- If approval already occurred, [follow the original upload][s2.19]. If the version exists, [verify its checksum][s2.20].

If verification rejected incorrect dispatch inputs, restore the originally approved inputs and inspect all prior attempts. A corrected dispatch requires
every prior attempt to have failed in `verify` and skipped `publish`. Set `FAILED_RUN_ID` to the latest failed dispatch ID. The recipe checks registry
absence before dispatching.

```bash
just release-upload "$TAG" "$FAILED_RUN_ID"
```

Return to [verify the new dispatch][s2.17] after corrective dispatch succeeds.

If an attempt reached the publisher, inspect that original upload and use `just release-verify "$TAG"`. Cargo may time out after a successful upload.
If the registry exposes the reviewed checksum, resume at [test the published crate][s2.21] for the downstream check.
If the checksum conflicts, the release identity differs, or the registry outcome is uncertain, reconcile the original run and immutable asset before any retry.
When the run has stopped, the exact version is absent, and the original publisher can complete, select **Re-run all jobs** on the original dispatch.
[Wait for `verify` to succeed][s2.17] in the new attempt, then [approve that attempt's deployment][s2.18].

### Publish from the original tag as a crate owner

Use this fallback when the original publisher cannot complete, all upload attempts have stopped, the version is absent, and registry policy permits an
owner upload. Keep the original checkout, tag, immutable release ID, and reviewed transfer. From a clean worktree, set `RELEASE_ID` and `RELEASE_COMMIT`
from the original reviewed `draft/target.json`. Run the rehearsal as a single block so a failed comparison stops the sequence.

```bash
(
  set -euo pipefail
  git switch --detach "refs/tags/$TAG"
  test "$(git rev-parse HEAD)" = "$RELEASE_COMMIT"
  test -z "$(git status --porcelain)"
  crate="causal-triangulations-${TAG#v}.crate"
  work=$(mktemp -d)
  digest=$(gh api "repos/acgetchell/causal-triangulations/releases/$RELEASE_ID" |
    jq -er --arg tag "$TAG" --arg name "$crate" '
      select(.immutable and (.draft | not) and (.prerelease | not) and .tag_name == $tag) |
      [.assets[] | select(.name == $name and .state == "uploaded") | .digest] |
      select(length == 1) | .[0] | select(test("^sha256:[0-9a-f]{64}$")) | ltrimstr("sha256:")')
  cargo publish --dry-run --locked --registry crates-io --package causal-triangulations --target-dir "$work"
  # Cargo versions place the dry-run archive in different package subdirectories.
  found=0
  for path in "$work/package/"{tmp-crate/,tmp-registry/,}"$crate"; do
    if test -f "$path"; then
      printf '%s  %s\n' "$digest" "$path" | shasum -a 256 --check
      found=1
    fi
  done
  test "$found" = 1
)
```

After a successful rehearsal, confirm the original dispatch is still stopped and the version is still absent. From that same clean tagged checkout,
run the owner upload once and verify the checksum, including after a timeout or lost response.

```bash
uv run --locked --group tooling research-repo-tools release registry "$TAG" --expect absent &&
  cargo publish --locked --registry crates-io --package causal-triangulations
just release-verify "$TAG"
```

After the owner upload, confirm [the registry checksum][s2.20] before testing the downstream consumer.

## Recover downstream verification

If the registry checksum agrees and the fresh consumer check failed, keep the diagnostic and verify the exact crate pin and supported Rust toolchain.
After resolving a local tool or registry access failure, resume at the fresh Cargo consumer commands in
[test the published crate][s2.21]. If the verified package fails in a supported fresh consumer, retain the diagnostic
and prepare the correction under a new version.

If the consumer check passed, retain its result and [verify the Zenodo record][s2.22] under the concept DOI in `CITATION.cff`.
Leave the tracker open while the version record is missing or incorrect. Once all criteria pass, [record the results and close the tracker][s2.23].
For an interrupted tracker update, inspect the existing comments and issue state before repeating it.

[draft-recovery]: https://github.com/acgetchell/research-repo-tools/blob/main/docs/PREPARING_DRAFTS.md#retry-and-recovery

[s1.1]: RELEASING.md#11-prepare-the-environment
[s1.2]: RELEASING.md#12-create-the-release-branch
[s1.3]: RELEASING.md#13-update-the-release-metadata
[s1.4]: RELEASING.md#14-generate-the-release-notes
[s1.5]: RELEASING.md#15-build-the-dependency-receipts
[s1.6]: RELEASING.md#16-verify-the-published-dependencies
[s1.7]: RELEASING.md#17-check-the-release-version-and-date
[s1.8]: RELEASING.md#18-run-the-slow-scientific-test
[s1.9]: RELEASING.md#19-acquire-release-benchmarks
[s1.10]: RELEASING.md#110-back-up-the-benchmark-acquisition
[s1.11]: RELEASING.md#111-update-the-readme-from-the-benchmark-report
[s1.12]: RELEASING.md#112-stage-the-release-candidate
[s1.13]: RELEASING.md#113-review-the-staged-diff
[s1.14]: RELEASING.md#114-commit-the-candidate
[s1.15]: RELEASING.md#115-verify-the-benchmark-evidence
[s1.16]: RELEASING.md#116-verify-the-cargo-packages
[s1.17]: RELEASING.md#117-validate-the-packaged-external-consumer
[s1.18]: RELEASING.md#118-run-the-security-checks
[s1.19]: RELEASING.md#119-run-local-ci
[s1.20]: RELEASING.md#120-review-the-outgoing-changes
[s1.21]: RELEASING.md#121-push-the-release-branch
[s1.22]: RELEASING.md#122-open-the-release-pr
[s1.23]: RELEASING.md#123-merge-the-release-pr
[s2.1]: RELEASING.md#21-check-out-the-release-commit
[s2.2]: RELEASING.md#22-wait-for-ci-on-the-merge-commit
[s2.3]: RELEASING.md#23-accept-the-signed-evidence
[s2.4]: RELEASING.md#24-back-up-the-accepted-evidence
[s2.5]: RELEASING.md#25-create-the-annotated-tag
[s2.6]: RELEASING.md#26-push-the-annotated-tag
[s2.7]: RELEASING.md#27-wait-for-draft-preparation
[s2.8]: RELEASING.md#28-stage-the-crate-and-benchmark-archive
[s2.9]: RELEASING.md#29-dispatch-benchmark-verification
[s2.10]: RELEASING.md#210-wait-for-the-staged-benchmark-verification
[s2.11]: RELEASING.md#211-inspect-the-draft
[s2.12]: RELEASING.md#212-record-the-draft-review
[s2.13]: RELEASING.md#213-publish-the-github-release
[s2.14]: RELEASING.md#214-verify-the-published-github-release
[s2.15]: RELEASING.md#215-confirm-trusted-publishing
[s2.16]: RELEASING.md#216-dispatch-the-cratesio-workflow
[s2.17]: RELEASING.md#217-wait-for-registry-verification
[s2.18]: RELEASING.md#218-approve-the-cratesio-deployment
[s2.19]: RELEASING.md#219-wait-for-the-crate-upload
[s2.20]: RELEASING.md#220-verify-the-registry-checksum
[s2.21]: RELEASING.md#221-test-the-published-crate
[s2.22]: RELEASING.md#222-verify-the-zenodo-record
[s2.23]: RELEASING.md#223-close-the-release-tracker
