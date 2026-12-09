# Releasing causal-triangulations

Use this procedure to retain the release benchmarks and signed crate, publish the GitHub Release and approve the crates.io upload.

Merge library and tool updates in a separate PR before starting the release. Run `just update` on the maintenance branch. Use the reviewed library
versions and pinned `uv` version throughout the release. If an update runs during the release,
[recover the pinned environment](RECOVERING_RELEASES.md#recover-after-an-unintended-update).

Use the milestone's [release tracker][release-issues] to identify its scientific acceptance criteria. Compare the claims with the
[scientific basis](scientific-basis.md) and [roadmap](roadmap.md). Verify results in the workflow runs and generated reports for the release commit.

## Contents

| [Step 1. Prepare the release PR](#step-1-prepare-the-release-pr) | [Step 2. Publish after merge](#step-2-publish-after-the-pr-is-merged) |
| --- | --- |
| [1.1 Prepare the environment][s1.1] | [2.1 Check out the release commit][s2.1] |
| [1.2 Create the release branch][s1.2] | [2.2 Wait for CI on the merge commit][s2.2] |
| [1.3 Update the release metadata][s1.3] | [2.3 Accept the signed evidence][s2.3] |
| [1.4 Generate the release notes][s1.4] | [2.4 Back up the accepted evidence][s2.4] |
| [1.5 Build the dependency receipts][s1.5] | [2.5 Create the annotated tag][s2.5] |
| [1.6 Verify the published dependencies][s1.6] | [2.6 Push the annotated tag][s2.6] |
| [1.7 Check the release version and date][s1.7] | [2.7 Wait for draft preparation][s2.7] |
| [1.8 Run the slow scientific test][s1.8] | [2.8 Stage the crate and benchmark archive][s2.8] |
| [1.9 Acquire release benchmarks][s1.9] | [2.9 Dispatch benchmark verification][s2.9] |
| [1.10 Back up the benchmark acquisition][s1.10] | [2.10 Wait for the staged benchmark verification][s2.10] |
| [1.11 Update the README from the benchmark report][s1.11] | [2.11 Inspect the draft][s2.11] |
| [1.12 Stage the release candidate][s1.12] | [2.12 Record the draft review][s2.12] |
| [1.13 Review the staged diff][s1.13] | [2.13 Publish the GitHub Release][s2.13] |
| [1.14 Commit the candidate][s1.14] | [2.14 Verify the published GitHub Release][s2.14] |
| [1.15 Verify the benchmark evidence][s1.15] | [2.15 Confirm Trusted Publishing][s2.15] |
| [1.16 Verify the Cargo packages][s1.16] | [2.16 Dispatch the crates.io workflow][s2.16] |
| [1.17 Validate the packaged external consumer][s1.17] | [2.17 Wait for registry verification][s2.17] |
| [1.18 Run the security checks][s1.18] | [2.18 Approve the crates.io deployment][s2.18] |
| [1.19 Run local CI][s1.19] | [2.19 Wait for the crate upload][s2.19] |
| [1.20 Review the outgoing changes][s1.20] | [2.20 Verify the registry checksum][s2.20] |
| [1.21 Push the release branch][s1.21] | [2.21 Test the published crate][s2.21] |
| [1.22 Open the release PR][s1.22] | [2.22 Verify the Zenodo record][s2.22] |
| [1.23 Merge the release PR][s1.23] | [2.23 Close the release tracker][s2.23] |

## Step 1: Prepare the release PR

### 1.1 Prepare the environment

Start on a clean, current `main` with the [development environment](../CONTRIBUTING.md#getting-started). Set the stable release tag in Bash or Zsh.
Check the pinned tools and the maintainer account’s GitHub access.

```bash
TAG=vX.Y.Z
just tools-check && gh auth status
```

[Recover the release environment](RECOVERING_RELEASES.md#recover-the-release-environment).

### 1.2 Create the release branch

```bash
git switch -c "release/$TAG"
```

[Recover metadata and notes](RECOVERING_RELEASES.md#recover-metadata-and-notes).

### 1.3 Update the release metadata

```bash
just update-version "$TAG"
```

Review the Cargo metadata, lockfile, citation date and installation examples. The updater looks up the previous stable release.

[Recover metadata and notes](RECOVERING_RELEASES.md#recover-metadata-and-notes).

### 1.4 Generate the release notes

```bash
just changelog-release "$TAG"
```

Check the generated changelog and any rotated archives against the release date in `CITATION.cff`.

[Recover metadata and notes](RECOVERING_RELEASES.md#recover-metadata-and-notes).

### 1.5 Build the dependency receipts

```bash
just release-dependency-builds
```

[Recover the release checks](RECOVERING_RELEASES.md#recover-the-release-checks).

### 1.6 Verify the published dependencies

```bash
just release-dependencies
```

[Recover the release checks](RECOVERING_RELEASES.md#recover-the-release-checks).

### 1.7 Check the release version and date

```bash
just release-version-check
```

Confirm the package version and dated changelog agree.

[Recover the release checks](RECOVERING_RELEASES.md#recover-the-release-checks).

### 1.8 Run the slow scientific test

Run the toroidal stress test on the prepared working tree before acquiring benchmarks.

```bash
just test-slow
```

[Recover the slow scientific test](RECOVERING_RELEASES.md#recover-the-slow-scientific-test).

### 1.9 Acquire release benchmarks

```bash
just performance-release
```

Review the workloads, uncertainty, host and compiler in the [promoted report](BENCHMARKING.md#fresh-release-evidence).
The first release in a series reports absolute timings. A compatible successor uses paired trials.

[Resume benchmarks or report promotion](RECOVERING_RELEASES.md#resume-benchmarks-or-report-promotion).

### 1.10 Back up the benchmark acquisition

Run `just release-status` and back up the entire acquisition owner directory. Record its absolute path, including any `CDT_RELEASE_OWNER` override.
Preserve `preparation.json` and the original scratch payload and manifest from `target/bench-reports/` alongside the owner backup.
The scratch pair, `run.json` and `evidence.json`, must match the owner's copies byte for byte. Keep the full payload with each case's raw
measurements, including `tukey.json`.

[Recover the acquisition backup](RECOVERING_RELEASES.md#recover-the-acquisition-backup).

### 1.11 Update the README from the benchmark report

```bash
just performance-readme --preview
```

Compare the preview with the promoted report and raw run records. Apply it once they agree.

```bash
just performance-readme
```

[Resume the README update](RECOVERING_RELEASES.md#resume-the-readme-update).

### 1.12 Stage the release candidate

From the repository root, inspect tracked changes, deletions and new files.

```bash
git --no-pager status --short --untracked-files=all
```

Account for the release metadata, changelog and archives, README, benchmark report and new run records under `docs/performance/`.
When every listed change belongs to the reviewed release, stage the complete candidate.

```bash
git add -A -- .
```

For unrelated unstaged edits, select only the release paths with `git add -A -- <paths>`. If unrelated changes are already staged, preserve that index
and prepare the candidate in a clean release checkout using the original acquisition.

[Recover the candidate commit](RECOVERING_RELEASES.md#recover-the-candidate-commit).

### 1.13 Review the staged diff

Check whitespace and inspect the complete staged patch, including added files and deletions. Confirm every change belongs to the release
and that all intended generated outputs are staged.

```bash
git --no-pager diff --cached --check && git --no-pager diff --cached
```

[Recover the candidate commit](RECOVERING_RELEASES.md#recover-the-candidate-commit).

### 1.14 Commit the candidate

Once the staged diff matches the reviewed candidate, use the subject the changelog generator skips.

```bash
git commit -m "chore(release): prepare $TAG"
```

[Recover the candidate commit](RECOVERING_RELEASES.md#recover-the-candidate-commit).

### 1.15 Verify the benchmark evidence

From the clean release commit, verify the original benchmark acquisition against the candidate.

```bash
just release-preflight
```

[Recover the release commit checks](RECOVERING_RELEASES.md#recover-the-release-commit-checks).

### 1.16 Verify the Cargo packages

Check the clean default and all-feature Cargo packages.

```bash
just publish-check
```

[Recover the release commit checks](RECOVERING_RELEASES.md#recover-the-release-commit-checks).

### 1.17 Validate the packaged external consumer

For v0.2.0, run the [packaged external 1+1 consumer test](VALIDATING.md#test-the-release-candidate) on the reviewed source.
Record the package identity, contract version and report in [#335](https://github.com/acgetchell/causal-triangulations/issues/335).
For subsequent releases, follow the acceptance criteria in the milestone’s tracker.

[Recover the release commit checks](RECOVERING_RELEASES.md#recover-the-release-commit-checks).

### 1.18 Run the security checks

```bash
just security
```

[Recover the push gates](RECOVERING_RELEASES.md#recover-the-push-gates).

### 1.19 Run local CI

```bash
just ci
```

[Recover the push gates](RECOVERING_RELEASES.md#recover-the-push-gates).

### 1.20 Review the outgoing changes

Review the final release commit against the current base, including the benchmark report and README update.

```bash
just review origin/main
```

[Recover the push gates](RECOVERING_RELEASES.md#recover-the-push-gates).

### 1.21 Push the release branch

Once the push gates pass on the final commit, push the reviewed branch.

```bash
git push -u origin "release/$TAG"
```

[Recover the release PR](RECOVERING_RELEASES.md#recover-the-release-pr).

### 1.22 Open the release PR

```bash
gh pr create --base main --head "release/$TAG" --title "chore(release): release $TAG"
```

Link the release tracker, scientific acceptance criteria and local results for this candidate.

[Recover the release PR](RECOVERING_RELEASES.md#recover-the-release-pr).

### 1.23 Merge the release PR

Merge once the required hosted checks and CodeRabbit review pass for the final commit. Retain the PR number and merge commit SHA.

[Recover the release PR](RECOVERING_RELEASES.md#recover-the-release-pr).

## Step 2: Publish after the PR is merged

### 2.1 Check out the release commit

From a clean checkout, synchronize `main` and match `HEAD` to the release PR’s merge SHA.

```bash
git switch main && git pull --ff-only origin main && git --no-pager rev-parse HEAD
```

[Check out the release commit](RECOVERING_RELEASES.md#check-out-the-release-commit).

### 2.2 Wait for CI on the merge commit

In **Actions → CI**, wait for the original **push to main** on that SHA to succeed. Check the repository tooling, Linux, macOS and Windows jobs,
library-only build, slow tests, Cargo packaging, packaged public docs and signing. Verify the required OSV, Gitleaks, CodeQL, Clippy SARIF,
repository-rule SARIF and workflow security checks on the same commit.

[Recover signed CI evidence](RECOVERING_RELEASES.md#recover-signed-ci-evidence).

### 2.3 Accept the signed evidence

```bash
just release-evidence
```

Check the commit, CI run and attempt, signed crate checksum and original CDT benchmark acquisition.

[Recover signed CI evidence](RECOVERING_RELEASES.md#recover-signed-ci-evidence).

### 2.4 Back up the accepted evidence

Back up the entire commit-specific handoff printed by `just release-status`. Preserve the candidate’s `policy.json` and `acceptance.json`,
the `evidence/` directory with its ZIP and native selection, and the separate original benchmark acquisition.
Verify the ZIP against `artifact.digest` in `evidence/selection.json` before tagging.

[Preserve the original signed evidence](RECOVERING_RELEASES.md#preserve-the-original-signed-evidence).

### 2.5 Create the annotated tag

```bash
just tag "$TAG"
```

Inspect the printed annotation and confirm the tag resolves to the accepted commit.

[Reconcile the tag push](RECOVERING_RELEASES.md#reconcile-the-tag-push).

### 2.6 Push the annotated tag

```bash
git push origin "refs/tags/$TAG"
```

The tag push starts **Prepare GitHub release**.

[Reconcile the tag push](RECOVERING_RELEASES.md#reconcile-the-tag-push).

### 2.7 Wait for draft preparation

Wait for **Prepare GitHub release** to succeed on the original tag push. Its authenticated receipt identifies the draft for staging.

[Recover draft preparation](RECOVERING_RELEASES.md#recover-draft-preparation).

### 2.8 Stage the crate and benchmark archive

```bash
just release-stage
```

Keep the draft URL and the `transfer.json` for this commit. The staged inventory contains the signed `.crate`,
`causal-triangulations-$TAG-cdt-series.tar.gz`, `policy.json` and `acceptance.json`.

[Recover staging and inspect the draft](RECOVERING_RELEASES.md#recover-staging-and-inspect-the-draft).

### 2.9 Dispatch benchmark verification

```bash
just release-benchmarks "$TAG"
```

Keep the dispatch run ID with the original staged transfer.

[Recover the benchmark dispatch](RECOVERING_RELEASES.md#recover-the-benchmark-dispatch).

### 2.10 Wait for the staged benchmark verification

Open the original **Release Benchmarks** run for the tag and commit. Wait for `verify-attachment` to verify the staged archive against its accepted
acquisition. Draft review uses the successful first attempt.

[Recover the benchmark dispatch](RECOVERING_RELEASES.md#recover-the-benchmark-dispatch).

### 2.11 Inspect the draft

```bash
just release-inspect "$TAG"
```

Open the draft URL. Compare its release ID, tag, title and notes with the captured target and changelog. Check asset IDs, sizes and digests
against the signed crate, benchmark archive, policy and acceptance.

[Inspect the draft asset digests](RECOVERING_RELEASES.md#inspect-the-draft-asset-digests).

### 2.12 Record the draft review

After all draft writers finish, retain exclusive control through publication confirmation. Record the reviewed inventory and original benchmark run.

```bash
just release-review "$TAG"
```

[Recover GitHub publication](RECOVERING_RELEASES.md#recover-github-publication).

### 2.13 Publish the GitHub Release

From the same reviewed checkout, publish the verified draft and confirm its immutable asset identities.

```bash
just release-publish "$TAG"
```

[Recover GitHub publication](RECOVERING_RELEASES.md#recover-github-publication).

### 2.14 Verify the published GitHub Release

In **Actions → Publish to crates.io**, wait for `published-release` on the original `release: published` event to verify the source and signed crate
and retain the `published-release-<run>-<attempt>` receipt.

[Recover the published-event receipt](RECOVERING_RELEASES.md#recover-the-published-event-receipt).

### 2.15 Confirm Trusted Publishing

In the crate’s **Settings → Trusted Publishing**, confirm repository `acgetchell/causal-triangulations`, workflow `publish-crates.yml`
and environment `crates-io`.

[Recover the Trusted Publishing registration](RECOVERING_RELEASES.md#recover-the-trusted-publishing-registration).

### 2.16 Dispatch the crates.io workflow

```bash
just release-upload "$TAG"
```

Open the indicated **Publish to crates.io** run titled `Publish <tag> to crates.io` for the reviewed tag and commit.

[Recover crates.io publication](RECOVERING_RELEASES.md#recover-cratesio-publication).

### 2.17 Wait for registry verification

Wait for `verify` on that dispatch to pass. The read-only job runs the locked Cargo publish dry run and checks the reproduced archive against
the signed selection and original dispatch.

[Recover crates.io publication](RECOVERING_RELEASES.md#recover-cratesio-publication).

### 2.18 Approve the crates.io deployment

In the verified run, choose **Review deployments**, select **crates-io**, then choose **Approve and deploy**.

[Recover crates.io publication](RECOVERING_RELEASES.md#recover-cratesio-publication).

### 2.19 Wait for the crate upload

Wait for `publish` on that attempt to finish. It rechecks the original evidence and package bytes before obtaining the short-lived token,
then uploads with `cargo publish --locked --no-verify` and checks crates.io even if Cargo times out.

[Recover crates.io publication](RECOVERING_RELEASES.md#recover-cratesio-publication).

### 2.20 Verify the registry checksum

```bash
just release-verify "$TAG"
```

Confirm the crates.io checksum matches the reviewed immutable GitHub crate asset.

[Recover crates.io publication](RECOVERING_RELEASES.md#recover-cratesio-publication).

### 2.21 Test the published crate

From the release checkout, use its pinned Cargo to check default-feature resolution and compilation from a fresh consumer.

```bash
consumer=$(mktemp -d)
dependency="causal-triangulations@=${TAG#v}"
cargo new --quiet --vcs none --name cdt_release_smoke "$consumer/consumer"
cargo add --manifest-path "$consumer/consumer/Cargo.toml" "$dependency"
cargo check --locked --manifest-path "$consumer/consumer/Cargo.toml"
```

[Recover downstream verification](RECOVERING_RELEASES.md#recover-downstream-verification).

### 2.22 Verify the Zenodo record

Follow the concept DOI in `CITATION.cff` and confirm the published version has its own Zenodo record.

[Recover downstream verification](RECOVERING_RELEASES.md#recover-downstream-verification).

### 2.23 Close the release tracker

Record the publishing run and attempt, registry checksum, downstream consumer result and Zenodo record in the release tracker.
Close it once its scientific and publication acceptance criteria pass.

[Recover downstream verification](RECOVERING_RELEASES.md#recover-downstream-verification).

[s1.1]: #11-prepare-the-environment
[s1.2]: #12-create-the-release-branch
[s1.3]: #13-update-the-release-metadata
[s1.4]: #14-generate-the-release-notes
[s1.5]: #15-build-the-dependency-receipts
[s1.6]: #16-verify-the-published-dependencies
[s1.7]: #17-check-the-release-version-and-date
[s1.8]: #18-run-the-slow-scientific-test
[s1.9]: #19-acquire-release-benchmarks
[s1.10]: #110-back-up-the-benchmark-acquisition
[s1.11]: #111-update-the-readme-from-the-benchmark-report
[s1.12]: #112-stage-the-release-candidate
[s1.13]: #113-review-the-staged-diff
[s1.14]: #114-commit-the-candidate
[s1.15]: #115-verify-the-benchmark-evidence
[s1.16]: #116-verify-the-cargo-packages
[s1.17]: #117-validate-the-packaged-external-consumer
[s1.18]: #118-run-the-security-checks
[s1.19]: #119-run-local-ci
[s1.20]: #120-review-the-outgoing-changes
[s1.21]: #121-push-the-release-branch
[s1.22]: #122-open-the-release-pr
[s1.23]: #123-merge-the-release-pr
[s2.1]: #21-check-out-the-release-commit
[s2.2]: #22-wait-for-ci-on-the-merge-commit
[s2.3]: #23-accept-the-signed-evidence
[s2.4]: #24-back-up-the-accepted-evidence
[s2.5]: #25-create-the-annotated-tag
[s2.6]: #26-push-the-annotated-tag
[s2.7]: #27-wait-for-draft-preparation
[s2.8]: #28-stage-the-crate-and-benchmark-archive
[s2.9]: #29-dispatch-benchmark-verification
[s2.10]: #210-wait-for-the-staged-benchmark-verification
[s2.11]: #211-inspect-the-draft
[s2.12]: #212-record-the-draft-review
[s2.13]: #213-publish-the-github-release
[s2.14]: #214-verify-the-published-github-release
[s2.15]: #215-confirm-trusted-publishing
[s2.16]: #216-dispatch-the-cratesio-workflow
[s2.17]: #217-wait-for-registry-verification
[s2.18]: #218-approve-the-cratesio-deployment
[s2.19]: #219-wait-for-the-crate-upload
[s2.20]: #220-verify-the-registry-checksum
[s2.21]: #221-test-the-published-crate
[s2.22]: #222-verify-the-zenodo-record
[s2.23]: #223-close-the-release-tracker

[release-issues]: https://github.com/acgetchell/causal-triangulations/issues?q=is%3Aissue+label%3Arelease
