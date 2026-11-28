# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.0] - 2026-11-28

### ⚠️ Breaking Changes

- The minimum Rust version is now 1.98.1. Local Python maintenance entry points and legacy performance commands are removed;
  use the shared Just recipes. Release comparisons require explicit tags and fresh benchmark evidence in the new format.
- Checkpoint format v2 and standalone backend snapshots use Delaunay's exact persistence schema. Checkpoint v1 and earlier backend representations are
  unsupported without migration. Present null/unit payloads follow upstream rejection rules. TriangulationOps::is_delaunay is removed; use
  DelaunayBackend::is_delaunay for Level 5 validation.
- The minimum supported Rust version increases from 1.98.1 to 1.99.0.
- InvalidConfiguration, InvalidSimulationConfiguration, InvalidGenerationParameters, and InvalidTriangulationMetadata now carry ObservedValue and
  ExpectedConstraint instead of String fields. Migrate field construction and string comparisons to typed variants; category-only matches using .. continue to
  work. Configuration and checkpoint wire formats are unchanged.
- The minimum supported Rust version increases from 1.99.0 to 1.99.1.
- Public CdtConfig and CdtConfigOverrides struct literals require the volume_fixing field or a struct-update default. Canonical proposal ordering changes seeded
  trajectories relative to earlier binaries.
- Final mesh exports now use Delaunay visualization schema v2. Consumers must accept v2 and preserve periodic simplex offsets when realizing toroidal geometry.
  Nonperiodic v1 data remains readable.
- Building causal-triangulations now requires Rust 1.100.0 or newer.
- Harden CDT chain diagnostics and checkpoint records [#338](https://github.com/acgetchell/causal-triangulations/pull/338)
- Chain and result JSON require the proposal-kernel tag, and embedded checkpoints require format version 5. Constructors replace action and schedule validation
  methods. Use `log_proposal_ratio()` for the Hastings correction on plans and step telemetry. The separate family and site-count log-ratio methods and the
  unused `NoEmbeddingCandidates` error variant have been removed. Call `ValidatedCdtConfig::to_action_config()` at runtime.

### Merged Pull Requests

- Clarify loop lengths and volume-fixing deltas [#343](https://github.com/acgetchell/causal-triangulations/pull/343)
- Clarify empirical ranks and offline notebook setup [#343](https://github.com/acgetchell/causal-triangulations/pull/343)
- Validate finite-volume CDT against the exact transfer matrix [#340](https://github.com/acgetchell/causal-triangulations/pull/340)
- Correct reverse support for CDT volume proposals [#339](https://github.com/acgetchell/causal-triangulations/pull/339)
- Harden CDT chain diagnostics and checkpoint records [#338](https://github.com/acgetchell/causal-triangulations/pull/338)
- Bump acgetchell/research-repo-tools/.github/workflows/dependabot-approve.yml [#337](https://github.com/acgetchell/causal-triangulations/pull/337)
- Verify release evidence and publish reviewed CDT crates [#336](https://github.com/acgetchell/causal-triangulations/pull/336)
- Adopt RRT 0.3.1 for Actions pins and require Rust 1.100 [#333](https://github.com/acgetchell/causal-triangulations/pull/333)
- Bump semgrep [#330](https://github.com/acgetchell/causal-triangulations/pull/330)
- Bump hatchling [#329](https://github.com/acgetchell/causal-triangulations/pull/329)
- Bump the github-actions group with 4 updates [#328](https://github.com/acgetchell/causal-triangulations/pull/328)
- Complete research-repo-tools v0.2.8 adoption [#326](https://github.com/acgetchell/causal-triangulations/pull/326)
- Bump the dependencies group with 5 updates [#324](https://github.com/acgetchell/causal-triangulations/pull/324)
- Bump astral-sh/setup-uv [#323](https://github.com/acgetchell/causal-triangulations/pull/323)
- Bump the github-actions group with 4 updates [#320](https://github.com/acgetchell/causal-triangulations/pull/320)
- Pin periodic regression validation evidence [#319](https://github.com/acgetchell/causal-triangulations/pull/319)
- Adopt published backend and tooling fixes [#319](https://github.com/acgetchell/causal-triangulations/pull/319)
- Record exact-ensemble validation blockers [#317](https://github.com/acgetchell/causal-triangulations/pull/317)
- Exercise construction rebuild directly [#315](https://github.com/acgetchell/causal-triangulations/pull/315)
- Preserve CDT construction on Delaunay 0.8.3 [#315](https://github.com/acgetchell/causal-triangulations/pull/315)
- Validate retained loops and support clearing volume bias [#315](https://github.com/acgetchell/causal-triangulations/pull/315)
- Preserve JSON bias overrides and expand validation coverage [#315](https://github.com/acgetchell/causal-triangulations/pull/315)
- Move tooling tests and update Rust and MCMC [#314](https://github.com/acgetchell/causal-triangulations/pull/314)
- Unify Semgrep with Python 3.15 tooling [#311](https://github.com/acgetchell/causal-triangulations/pull/311)
- Preserve benchmark release identity [#310](https://github.com/acgetchell/causal-triangulations/pull/310)
- Bump the dependencies group with 2 updates [#308](https://github.com/acgetchell/causal-triangulations/pull/308)
- Bump the github-actions group with 4 updates [#307](https://github.com/acgetchell/causal-triangulations/pull/307)
- Bump the github-actions group with 5 updates [#298](https://github.com/acgetchell/causal-triangulations/pull/298)
- Cover typed diagnostic context and count boundaries [#297](https://github.com/acgetchell/causal-triangulations/pull/297)
- Update changelog [#297](https://github.com/acgetchell/causal-triangulations/pull/297)
- Defer overflow diagnostic construction [#297](https://github.com/acgetchell/causal-triangulations/pull/297)
- Refine typed diagnostic contracts and regressions [#297](https://github.com/acgetchell/causal-triangulations/pull/297)
- Bump acgetchell/research-repo-tools/.github/workflows/dependabot-approve.yml [#296](https://github.com/acgetchell/causal-triangulations/pull/296)
- Adopt Rust 1.99 and harden CDT calculations [#295](https://github.com/acgetchell/causal-triangulations/pull/295)
- Streamline Semgrep rules and refresh tooling [#294](https://github.com/acgetchell/causal-triangulations/pull/294)
- Prevent Semgrep SARIF setup timeouts [#291](https://github.com/acgetchell/causal-triangulations/pull/291)
- Bump the github-actions group with 6 updates [#282](https://github.com/acgetchell/causal-triangulations/pull/282)
- Bump the github-actions group with 3 updates [#278](https://github.com/acgetchell/causal-triangulations/pull/278)

### Added

- [**breaking**] Adopt upstream Level 4 checkpoints and geometry edits
  [`f553906`](https://github.com/acgetchell/causal-triangulations/commit/f55390692323ada3ce39d73aa5d7d3be8da675ef)
  Closes [#268](https://github.com/acgetchell/causal-triangulations/issues/268).

  - Delegate exact persistence and visualization export to Delaunay, removing local snapshot and hydration mirrors.
  - Support transactional Euclidean insertion and deletion on evolved non-Delaunay states while retaining direct CDT bistellar moves.
  - Reuse proposal caches, maintain foliation counts incrementally, and share unchanged slab profiles across measurements and trace rows.
  - Reduce checked-query allocations and streamline dual-graph observables.
  - Preserve typed checkpoint and local invariant errors, distinguish candidate rejections from hard backend failures, and report the proposal stage that
    failed.
  - Retain primary output failures alongside rollback recovery paths.

- [**breaking**] Expose typed validation diagnostics
  [`4e2788a`](https://github.com/acgetchell/causal-triangulations/commit/4e2788ae76f4aa6f96825378f2db5fa8c1709d89)
  Closes [#149](https://github.com/acgetchell/causal-triangulations/issues/149).

  - Separate observed values and expected constraints from finite error categories.
  - Preserve numeric inputs, topology relationships, schedule settings, and overflow operands for caller matching.
  - Document the public matching workflow and retain readable diagnostics without introducing an error serialization format.

- [**breaking**] Add CDT volume control and chain diagnostics
  [`5ef8a14`](https://github.com/acgetchell/causal-triangulations/commit/5ef8a140f58d8c91306337db134b43e597f8ea50)
  Closes [#142](https://github.com/acgetchell/causal-triangulations/issues/142), [#237](https://github.com/acgetchell/causal-triangulations/issues/237).

  - Add opt-in quadratic triangle-volume fixing with separate physical and bias action terms and versioned checkpoint compatibility.
  - Export cadence-aligned circular spatial-loop measurements and complete, versioned chain artifacts.
  - Consume upstream autocorrelation, binning, ESS, mean and quantile MCSE, and combined rank-normalized and folded R-hat diagnostics with explicit inconclusive
    outcomes.
  - Preserve serialized continuation through canonical proposal ordering and document exact-volume conditioning and diagnostic evidence limits.

- Verify release evidence and publish reviewed CDT crates [#336](https://github.com/acgetchell/causal-triangulations/pull/336)
  [`95f7ac1`](https://github.com/acgetchell/causal-triangulations/commit/95f7ac1a4976b59f4f4c435e4bfff92334ca63fb)

#### feat: verify release evidence and publish reviewed CDT crates

- Adopt RRT v0.3.3 and reuse the original benchmark acquisition and signed Cargo evidence through release preparation, approval, and publication.
- Separate portable CI checks from native validation and preserve slow scientific regression coverage on the release commit.
- Update the Delaunay and MCMC integration, validate trace and audit inputs, and illustrate the foliated cylinder in the README.

#### fix: use locked Just for selective CI and release setup

- Launch native validation and tag preparation through the synced uv environment.
- Match release fixture reads to the exact repository, tag, release and asset IDs.
- Exercise both stale acceptance rejection and detection of a changed benchmark input.

#### fix: bind notebook summaries to completed simulations

- Validate summaries as each simulation completes and key its artifacts by the full run configuration.
- Reject colliding output directories before launching either simulation.
- Isolate the changed-source regression assertions and type the malformed receipt fixture explicitly.

#### fix: isolate analysis batches and preserve benchmark recovery inputs

- Keep simulation outputs and derived Parquet files in a fresh directory for each notebook batch.
- Resume with the original checkpoint and evidence owner, including custom paths.
- Check every archive derivation and the dispatch inputs consumed by the attachment workflow.

#### fix: recover registry dispatches that stopped before publication

- Require failed verification and a skipped publisher across every previous attempt before requesting a corrected approval.
- Verify registry absence, bind the original transfer, and document how to inspect or resume an upload.
- Reject nested notebook run directories before starting the first simulation.

#### test: verify release recovery rejects the selected run

- Check the exact rejection for mismatched, active and previously published dispatch attempts.
- Give the isolated release-series fixtures typed interfaces and keep the recovery guide within its documented line width.

#### test: bind release evidence to CI runners and signer steps [#336](https://github.com/acgetchell/causal-triangulations/pull/336)

- Compare the configured runner labels and signing requirements with the workflow that produces the release evidence.
- Document how maintainers review crates.io credential-action updates and check the workflow against its approved commit.

#### fix: preserve registry dispatch inputs on Windows [#336](https://github.com/acgetchell/causal-triangulations/pull/336)

- Keep jq output consumed by Bash consistent across Windows and Unix when selecting release runs and constructing the approval proof.
- Give the protected upload its own timeout and reserve time to check the public checksum.
- Verify each measured package version in the paired release benchmark schedule.

#### test: check release gate diagnostics and the accepted event [#336](https://github.com/acgetchell/causal-triangulations/pull/336)

- Verify each rejected event produces its expected diagnostic and a valid event reaches the source gate with the reviewed crate requirement.
- Keep checkout credential settings adjacent to the action pin for the repository workflow scan.

#### test: verify individual release command arguments [#336](https://github.com/acgetchell/causal-triangulations/pull/336)

- Require the named proof input in the recorded GitHub dispatch.
- Check that acceptance and transfer paths containing spaces survive as single arguments at the operator CLI boundary.

#### test: verify the full publishing recovery request sequence [#336](https://github.com/acgetchell/causal-triangulations/pull/336)

- Check the exact job-attempt queries and the subsequent registry, release-event, artifact and dispatch calls for each recovery outcome.

#### test: type the release evidence provider callbacks [#336](https://github.com/acgetchell/causal-triangulations/pull/336)

- Declare the return types of the checkout guard, recorded endpoint reader and draft receipt provider used in the release tests.

#### test: verify release provider boundaries and draft handoff [#336](https://github.com/acgetchell/causal-triangulations/pull/336)

- Fail immediately on provider access for invalid dispatches and require each published-event lookup to select CDT.
- Compare the signed evidence policy with every unconditional CI command, attestation and upload, including dependency verification.
- Exercise the retrieved draft target across review, archive verification and publication.

#### fix: accept tag-qualified publisher workflow paths [#336](https://github.com/acgetchell/causal-triangulations/pull/336)

- Authenticate a release run with either the bare workflow path or the same path qualified by its reviewed tag.
- Reject missing or incorrect transfer inventories before the first provider request.
- Bind the checkout-free benchmark workflow to its two exercised shell steps.

---

- [**breaking**] Harden CDT chain diagnostics and checkpoint records [#338](https://github.com/acgetchell/causal-triangulations/pull/338)
  [`ff75e9f`](https://github.com/acgetchell/causal-triangulations/commit/ff75e9fc32a6ded69ff8c7e334c88ebfefc7defa)

#### feat!: harden chain diagnostics and checkpoint records

- Retain per-chain blocked mean errors and quantile-indicator effective sample sizes alongside multi-chain diagnostics.
- Validate tagged transitions and historical loop profiles on restore with checkpoint format 4 and diagnostic report format 2.
- Use interval and exact arithmetic for CDT action bounds, proposal probabilities, time slices, and diagnostic thresholds.
- Check both sides of the foliation validation contract and replay the saved planar regression seeds.
- Separate release publication instructions from recovery procedures and refresh the documentation tooling.

#### fix: preserve action cancellation and verify move-family counts

- Round the exact mean of finite measurement actions, using interval bounds
  for the common case and rational arithmetic when the bounds are ambiguous.
- Reject checkpoint and result trajectories whose per-family attempts or
  acceptances disagree with their stored move statistics.
- Document the result snapshot format break and use numeric REST asset IDs
  when matching a release draft to its transfer records.

#### test: verify action fields against independent step records

- Exercise action-before, delta, and action-after mismatches with internally consistent trace rows.
- Retain malformed transition fixtures at the point where their action triples are checked.

#### fix: validate resumed slab transitions and preserve configuration patterns [#338](https://github.com/acgetchell/causal-triangulations/pull/338)

- Check the first resumed periodic move against the last validated slab profile.
- Distinguish unsupported open topology from a configuration detached from its results.
- Restore tuple and named-field patterns on the borrowed initial spatial-vertex view.

---

- Validate finite-volume CDT against the exact transfer matrix [#340](https://github.com/acgetchell/causal-triangulations/pull/340)
  [`e05259b`](https://github.com/acgetchell/causal-triangulations/commit/e05259b62ec5467b80aed3c57ccab7a6194dae7b)

#### feat: validate finite-volume CDT against the exact transfer matrix

- Compute exact periodic loop-profile weights from the Ambjørn–Loll transfer matrix at four fixed volumes.
- Compare 32 independent production chains with the exact distributions under a prespecified joint rule for histograms and 86 labeled moments.
- Record the frozen protocol, original confirmation and replay procedure, including input and build provenance.

#### fix: verify finite-volume diagnostics and calibration [#340](https://github.com/acgetchell/causal-triangulations/pull/340)

- Check target-volume sampling information and test the combined Holm decision and bootstrap radii at the production replicate count.
- Verify trace checksums for new acquisitions and recompute full-cadence diagnostics when replaying the original archived traces.
- Identify the measurement step, field and observed value when collection rejects a count or a loop length.
- Document the exact finite-volume comparison, the frozen confirmation and the later checks, and compile the opt-in benchmark in CI.

#### docs: run finite-volume replay from the repository root [#340](https://github.com/acgetchell/causal-triangulations/pull/340)

- Verify the archived files in a subshell so Cargo can locate the repository manifest.
- Start the replay only after all archive checksums pass.

---

- Add the external 1+1 validation runner [`bd1b0fe`](https://github.com/acgetchell/causal-triangulations/commit/bd1b0feb1ab609308d7091fa695f7dfa00148472)

  - Expose versioned periodic 1+1 chain configurations and verifiable raw
    bundles with cadence measurements, proposal outcomes, and provenance.
  - Document the packaged consumer workflow and clarify total variation
    distance and covariance notation in the finite-volume report.

### Changed

- Merge remote-tracking branch 'origin/main' into build/281-shared-tooling
  [`96ed580`](https://github.com/acgetchell/causal-triangulations/commit/96ed58040bf060ab1209b3fcd1c65ad41b7870c4)

- Cover typed diagnostic context and count boundaries [#297](https://github.com/acgetchell/causal-triangulations/pull/297)
  [`5e1e9e7`](https://github.com/acgetchell/causal-triangulations/commit/5e1e9e7f223d92b20c5383fba3a04ca62bd8aeb7)

  - Verify actionable rendering of validation bounds, topology, indices, schedule settings, and overflow operands.
  - Exercise empty profiles and reachable vertex and simplex count overflows before mesh allocation.

- [**breaking**] Move tooling tests and update Rust and MCMC [#314](https://github.com/acgetchell/causal-triangulations/pull/314)
  [`93bcfea`](https://github.com/acgetchell/causal-triangulations/commit/93bcfea974ee5c25317a78d96e700e22a42949a4)
  Closes [#313](https://github.com/acgetchell/causal-triangulations/issues/313).

  - Move Python consumer tests to tests/tooling and align discovery, linting, scanner coverage, review guidance, and documentation.
  - Adopt markov-chain-monte-carlo 0.5.2 and align the compiler, Clippy, and contributor requirements with Rust 1.99.1.
  - Refresh the SmallVec and root Python lockfile resolutions while retaining the unified Semgrep environment.
  - Require scientific corrections to preserve legitimate regression inputs and assertions.

- Exercise construction rebuild directly [#315](https://github.com/acgetchell/causal-triangulations/pull/315)
  [`ce3ebcd`](https://github.com/acgetchell/causal-triangulations/commit/ce3ebcd89046d05aa0ec99f3c40510a5b10f434a)

  - Extract the construction rebuild into a private helper without changing removal dispatch.
  - Cover survivor identity, geometry certification, policy preservation, and handle invalidation independently of upstream local deletion failures.

- Merge remote-tracking branch 'origin/main' into fix/repository-review
  [`9addcb0`](https://github.com/acgetchell/causal-triangulations/commit/9addcb09efdb92d1b471beda4d351d4482ecfc01)

### Dependencies

- Bump the github-actions group with 3 updates [#278](https://github.com/acgetchell/causal-triangulations/pull/278)
  [`c1fe01f`](https://github.com/acgetchell/causal-triangulations/commit/c1fe01f31176f2467bf568e66ba0689cc60e5250)
- Bump the github-actions group with 6 updates [#282](https://github.com/acgetchell/causal-triangulations/pull/282)
  [`70499f2`](https://github.com/acgetchell/causal-triangulations/commit/70499f2a353f61e24b6b6b36a974609e5d5e327c)
- Bump acgetchell/research-repo-tools/.github/workflows/dependabot-approve.yml [#296](https://github.com/acgetchell/causal-triangulations/pull/296)
  [`90cc2e0`](https://github.com/acgetchell/causal-triangulations/commit/90cc2e019713fceb22c8bdb6d3d3d028aeefd557)
- Bump the github-actions group with 5 updates [#298](https://github.com/acgetchell/causal-triangulations/pull/298)
  [`a7b0a90`](https://github.com/acgetchell/causal-triangulations/commit/a7b0a9034dc52020102f4b2dc16c7ad059e65b9e)
- Bump the github-actions group with 4 updates [#307](https://github.com/acgetchell/causal-triangulations/pull/307)
  [`39955d1`](https://github.com/acgetchell/causal-triangulations/commit/39955d118a24f961051740495ee4fdf23a5d628e)
- Bump the dependencies group with 2 updates [#308](https://github.com/acgetchell/causal-triangulations/pull/308)
  [`481fec2`](https://github.com/acgetchell/causal-triangulations/commit/481fec22defe8b6f7eb8f5255fa964f33f38197a)
- Bump the github-actions group with 4 updates [#320](https://github.com/acgetchell/causal-triangulations/pull/320)
  [`96eaf44`](https://github.com/acgetchell/causal-triangulations/commit/96eaf44866a298487df84dbcd9acae8ae17e05dc)
- Bump astral-sh/setup-uv [#323](https://github.com/acgetchell/causal-triangulations/pull/323)
  [`ae305da`](https://github.com/acgetchell/causal-triangulations/commit/ae305daa09a1a696cd19a961a9290478de22c236)
- Bump the dependencies group with 5 updates [#324](https://github.com/acgetchell/causal-triangulations/pull/324)
  [`42bce2d`](https://github.com/acgetchell/causal-triangulations/commit/42bce2d3610c2051d4682df74159f876c28ed2bc)
- Bump the github-actions group with 4 updates [#328](https://github.com/acgetchell/causal-triangulations/pull/328)
  [`05f6b48`](https://github.com/acgetchell/causal-triangulations/commit/05f6b481da059a32e05ce1bc5f6e886777167863)
- Bump hatchling [#329](https://github.com/acgetchell/causal-triangulations/pull/329)
  [`a5f1733`](https://github.com/acgetchell/causal-triangulations/commit/a5f173370c63a0b589d9b8db89d9baf5bd9ca54a)
- Bump semgrep [#330](https://github.com/acgetchell/causal-triangulations/pull/330)
  [`3e4e634`](https://github.com/acgetchell/causal-triangulations/commit/3e4e634c9fcaa409400698c848a8968edf7596d7)
- Bump acgetchell/research-repo-tools/.github/workflows/dependabot-approve.yml [#337](https://github.com/acgetchell/causal-triangulations/pull/337)
  [`1165dd1`](https://github.com/acgetchell/causal-triangulations/commit/1165dd1b27f970c0295cac52f61e3c8120e077e9)

### Documentation

- Propose typed error diagnostics [`17c0b74`](https://github.com/acgetchell/causal-triangulations/commit/17c0b747f3b0c0eefd58af65f30115b04b7eb0eb)

  Document the value and constraint model, caller migration, and serialization boundary before implementing the public error changes.

- Update changelog [`179551c`](https://github.com/acgetchell/causal-triangulations/commit/179551c673acdd2d3c04a389a2ae268b3c1b33d0)

  - Regenerate release notes with the typed diagnostic API migration and explicit breaking-change guidance.

- Update changelog [`061ac48`](https://github.com/acgetchell/causal-triangulations/commit/061ac485e5bac5928960e461484cc364ece6aeaf)

  - Refresh generated release notes after the overflow-diagnostic construction fix.

- Update changelog [`ef3dc94`](https://github.com/acgetchell/causal-triangulations/commit/ef3dc94663028a38ffead152d5554606466538b5)

  - Record the typed diagnostic coverage and count-boundary regression checks.

- Update changelog [#297](https://github.com/acgetchell/causal-triangulations/pull/297)
  [`6a5af1b`](https://github.com/acgetchell/causal-triangulations/commit/6a5af1b394d1b9200695b6d1398ffe7c133edf3d)

  - Regenerate release notes for the diagnostic review refinements.

- Record exact-ensemble validation blockers [#317](https://github.com/acgetchell/causal-triangulations/pull/317)
  [`3bdfa4c`](https://github.com/acgetchell/causal-triangulations/commit/3bdfa4ce1431d7879e7faae4a4cae98b79d82902)

  - Document the paper-ensemble representation gap and required upstream publication before CDT adoption.
  - Record the coordinate-state reverse-support limitation while retaining the v0.2.0 analytic gates.

- Audit 2d-cdt sphere mode and define release claim limits
  [`2f0cb99`](https://github.com/acgetchell/causal-triangulations/commit/2f0cb99a5aafde40527b185b3155f491b253b3cf)
  Closes [#258](https://github.com/acgetchell/causal-triangulations/issues/258).

  - Retain a reproducible topology and observable-adjacency audit of the pinned
    2d-cdt sphere option and scope periodic reference parity to sphere=false.
  - Preserve the original reverse-support counterexample and specify the
    combinatorial correction target without claiming the sampler is fixed.
  - Align v0.2.0 with the simulation and analysis foundation, retaining the
    unresolved sampler correction and exact-ensemble gates in v0.2.1.
  - Extend existing Python validation and static-analysis coverage to the
    reference audit and retain its source, configuration, and evidence hashes.

- Pin periodic regression validation evidence [#319](https://github.com/acgetchell/causal-triangulations/pull/319)
  [`2e4e62f`](https://github.com/acgetchell/causal-triangulations/commit/2e4e62fbed34dcf430a237def7ae1b7197ab63a9)

  - Separate the historical Delaunay 0.8.3 failure reproduction from the published 0.8.4 correction using revision-bound lockfiles.
  - Bind periodic-realization resolution claims to the exact passing source and native CI record.

- Verify the packaged crate on the host target [`10291d1`](https://github.com/acgetchell/causal-triangulations/commit/10291d1db921fc46a4191c768849cc6908379bb1)

  - Stop the release workflow on any packaging or verification failure.
  - Build and invoke the host executable with explicit Cargo target paths.
  - Demonstrate the scoped validation API in a Rust doctest.

- Document finite-volume reproduction and cite scientific methods
  [`d4b21a4`](https://github.com/acgetchell/causal-triangulations/commit/d4b21a45e1f0de91bb97886a66c7df5fda185506)

  - Show how to collect the 32 chains, replay their traces, and compare
    the results with the published transfer-matrix predictions.
  - Link CDT, sampling, and statistical methods to their sources from
    function documentation and record those works in REFERENCES.md.
  - Refresh the repository tree, condense completed roadmap milestones,
    and clarify the contributor and benchmark workflows.

- Clarify loop lengths and volume-fixing deltas [#343](https://github.com/acgetchell/causal-triangulations/pull/343)
  [`21182ce`](https://github.com/acgetchell/causal-triangulations/commit/21182ce17a57bc376c87d768a21909b943a398ac)

  - Scope spatial loop-length measurements to circular slices in foliated toroidal runs.
  - Explain that the quadratic bias change rounds once and can differ from subtracting separately rounded action values.

- Clarify empirical ranks and offline notebook setup [#343](https://github.com/acgetchell/causal-triangulations/pull/343)
  [`63f980b`](https://github.com/acgetchell/causal-triangulations/commit/63f980bbbc4ec178592c1c3a157b5854eb240ba2)

  - Describe how the bootstrap and calibration count opposite tails in the plus-one rank.
  - Identify the managed Python installation that the compute node needs to run the prepared notebook environment.

### Fixed

- Defer overflow diagnostic construction [#297](https://github.com/acgetchell/causal-triangulations/pull/297)
  [`743eb80`](https://github.com/acgetchell/causal-triangulations/commit/743eb80c3c525ea956382dc10969a1d56a9e1edb)

  - Construct typed product-overflow diagnostics only when checked multiplication fails.

- Refine typed diagnostic contracts and regressions [#297](https://github.com/acgetchell/causal-triangulations/pull/297)
  [`ed38450`](https://github.com/acgetchell/causal-triangulations/commit/ed3845079182e0b1ef97fa2074741dd5c1b55248)

  - Clarify intermediate count overflow and action-dependent temperature constraints.
  - Assert the reported action bound and match structured diagnostic fields directly.
  - Consolidate configuration error construction while preserving validation order.
  - Correct estimator failure guidance and current repository architecture references.

- Preserve benchmark release identity [#310](https://github.com/acgetchell/causal-triangulations/pull/310)
  [`1567481`](https://github.com/acgetchell/causal-triangulations/commit/1567481b99704506cc99fc346fcac998702c1c99)
  Closes [#309](https://github.com/acgetchell/causal-triangulations/issues/309).

  - Capture the verified release target before benchmarking and retain its
    repository, release ID, tag, and commit through baseline publication.
  - Reject changed targets, unexpected checkouts, and mismatched native baseline
    provenance while retaining registry-only writer jobs and manual publication.
  - Use compatible patched OpenTelemetry dependencies for Semgrep and select
    nested scanner and root tooling environments without activation warnings.
  - Refresh compatible Rust and Python dependencies and development tool pins.

- Preserve CDT construction on Delaunay 0.8.3 [#315](https://github.com/acgetchell/causal-triangulations/pull/315)
  [`db5c966`](https://github.com/acgetchell/causal-triangulations/commit/db5c96686c7594fc5559a1d3ede7bec453cae8be)

  - Adopt published Delaunay 0.8.3 and its la-stack 0.5.1 numerical kernels.
  - Preserve layered strip cores by ranking removal candidates across invalid faces using their time-label displacement.
  - Rebuild unchanged surviving vertices through upstream construction when local cavity deletion cannot complete, preserving vertex identities, coordinate
    bits, labels, and validation policy.
  - Keep simulation proposal edits and rollback local, and retain topology-aware Level 5 validation and exact checkpoint restoration.

- Validate retained loops and support clearing volume bias [#315](https://github.com/acgetchell/causal-triangulations/pull/315)
  [`e3e88dc`](https://github.com/acgetchell/causal-triangulations/commit/e3e88dc3cc8d24813e86db7b8e891e1d00098e0b)

  - Validate loop profiles throughout the terminal span without accepted vertex changes.
  - Let configuration overrides preserve, clear, or replace the volume-fixing bias.

- Preserve JSON bias overrides and expand validation coverage [#315](https://github.com/acgetchell/causal-triangulations/pull/315)
  [`41906cc`](https://github.com/acgetchell/causal-triangulations/commit/41906ccd6b1cb7eded343980bae8c4d5f2e60644)

  - Preserve omitted, null, and configured volume-fixing overrides across JSON round trips and configuration merges.
  - Expand coverage of analysis input contracts, observable values and units, numerical failures, artifact output errors, and construction rollback.

- Preserve CDT state and numerical invariants [`1af313b`](https://github.com/acgetchell/causal-triangulations/commit/1af313bdaa8a5c7c9176a99784e580fd95f22c12)

  - Preserve integer-count cancellation in Regge actions and local move deltas.
  - Retain geometry handle identity during rollback and validate checkpoint suffixes without rescanning trusted prefixes.
  - Preserve typed configuration and measurement errors, reject invalid RNG and duration states, and guard output coordination files.
  - Add fallible boundary queries and make CLI dependencies optional for library consumers.
  - Harden independent reference analysis, improve portable example workflows, and clarify scientific evidence limits.

- [**breaking**] Adopt published backend and tooling fixes [#319](https://github.com/acgetchell/causal-triangulations/pull/319)
  [`2d03f2d`](https://github.com/acgetchell/causal-triangulations/commit/2d03f2d66c0e6ef09d245847b704f2262bd84d8a)

  - Adopt Delaunay 0.8.4 and research-repo-tools 0.2.5 through normal registry resolution.
  - Preserve dimensioned periodic edge identity in handles, facet indexes, and proposal remapping.
  - Accept supported open-mesh schemas in the visualization notebook and document periodic realization data.
  - Preserve the original periodic-realization counterexample and record the published correction.
  - Clarify checkpoint policy documentation and the remaining scientific v0.2.0 release gates.

- [**breaking**] Correct reverse support for CDT volume proposals [#339](https://github.com/acgetchell/causal-triangulations/pull/339)
  [`3fa7684`](https://github.com/acgetchell/causal-triangulations/commit/3fa7684bce421efba711a635f738ece9c97edbee)
  Closes [#316](https://github.com/acgetchell/causal-triangulations/issues/316).

  - Sum all embedded proposal sites reaching each endpoint. Order sites by a Hilbert key in a fixed periodic chart and give absent reverse transitions zero
    probability.
  - Sample marked periodic triangle gluings with both directions of volume change and check small-state transition probabilities against independent
    enumeration.
  - Bound roundoff in the intrinsic log marking factor and stop before a proposed move can exceed the one-part-per-million tolerance.

- Use the CDT validation import boundaries [`3c246df`](https://github.com/acgetchell/causal-triangulations/commit/3c246df284f2f0637c47300283a089dd7bce6c96)

  - Route MCMC imports through the Metropolis adapter.
  - Expose the external runner through the focused simulation prelude.

- Verify validation traces against proposal outcomes
  [`b0941e8`](https://github.com/acgetchell/causal-triangulations/commit/b0941e82fd22359ff0fc2869b82e699b97471a66)

  - Reject oversized rows and profile changes during self-loop intervals.
  - Preserve artifact I/O diagnostics for buffered measurement writes.
  - Verify resolved downstream dependency identities and document local
    commands for the unpacked executable.

- Preserve the sampler resolution in the package smoke test
  [`ff0a48a`](https://github.com/acgetchell/causal-triangulations/commit/ff0a48a8899b867db28a13bfd2e8c98cdd45c1a2)

  - Seed the standalone consumer from the unpacked supplier lockfile.
  - Replay the seeded fixture using the same downstream executable.

- Verify validation bundles and reject degenerate flips
  [`8e08ab8`](https://github.com/acgetchell/causal-triangulations/commit/8e08ab89fde3dc75577f5558da380294aed8cf94)

  - Preserve typed configuration errors and require the documented JSON
    record shapes, completion delimiter, and sampler dependency fields.
  - Exercise the validation runner in routine CLI tests and distinguish
    the packaged CLI and replay executable in the release report.
  - Treat a degenerate replacement reported after flip rollback as a
    rejected proposal while keeping failures on existing simplices fatal.

- Enforce validation record shapes and line endings
  [`f9753a0`](https://github.com/acgetchell/causal-triangulations/commit/f9753a011eb7638c68a4f0400dc85d6f076ee1dc)

  - Require the documented JSON string and object forms for configuration fields.
  - Reject carriage returns in bundle records and accept unsigned timing
    values on coarse clocks.

- Require supplier dependency versions in validation manifests
  [`20a7c8f`](https://github.com/acgetchell/causal-triangulations/commit/20a7c8f82beb3372ac8c269e13376fdfe6302c7d)

  - Reject empty or whitespace-only sampler dependency versions.
  - Cover both invalid cases while accepting provenance from another supplier build.

- Verify the validation bundle schema unambiguously
  [`26f182a`](https://github.com/acgetchell/causal-triangulations/commit/26f182a90edfbbb4fd950cee3ade1ca0264bbd33)

  - Reject duplicate keys in the supplier dependency record.
  - Document measurement whitespace accepted within the line limit.
  - Verify that self-loop intervals cannot change a measured profile even after an earlier accepted proposal.

### Maintenance

- [**breaking**] Adopt Rust 1.98.1 and shared research tooling
  [`4c7994b`](https://github.com/acgetchell/causal-triangulations/commit/4c7994b9b1c3179d8d7ac02c2dc30a6c30097f42)
  Closes [#277](https://github.com/acgetchell/causal-triangulations/issues/277).

  - Update Delaunay to 0.8.2, MCMC to 0.5.0, and transitive la-stack to 0.4.6; refresh dependency locks and development tools.
  - Replace local maintenance scripts and Python packaging with pinned research-repo-tools 0.1.7 commands and consumer configuration.
  - Unify local and CI toolchain management, release preparation, changelog generation, notebook execution, and example validation.
  - Enforce complete Python typing guards, including negative fixtures, and add opt-in shared CodeRabbit review commands.
  - Retire historical benchmark reports and start a fresh evidence series with absolute timings, confidence bounds, and relative comparisons.
  - Replace CodeRabbit approval polling with the shared Dependabot approval and native squash auto-merge workflow.

- Prevent Semgrep SARIF setup timeouts [#291](https://github.com/acgetchell/causal-triangulations/pull/291)
  [`6f87442`](https://github.com/acgetchell/causal-triangulations/commit/6f874425522881a3f0d118936f3d075e46ee891d)

  - Run Semgrep through the locked uv development environment and shared Just tooling.
  - Skip unnecessary Rust and Cargo-tool installation that exhausted the job's time limit.

- Align docs, Just workflows, and security tooling
  [`56006a2`](https://github.com/acgetchell/causal-triangulations/commit/56006a2d07de090431f6c05e9b52627a2621913f)
  Closes [#279](https://github.com/acgetchell/causal-triangulations/issues/279), [#281](https://github.com/acgetchell/causal-triangulations/issues/281),
  [#290](https://github.com/acgetchell/causal-triangulations/issues/290).

  - Clarify documentation ownership, API navigation, CDT model scope, scientific conventions, and validation limits.
  - Add a documentation index, rename task guides, and update navigation while preserving citation anchors and historical paths.
  - Complete generated Just help, sort and describe public recipes, remove redundant entry points, and enforce Justfile formatting.
  - Add opt-in dependency and secret scans with managed OSV Scanner and Gitleaks versions.
  - Regenerate changelog history in the shared format to resolve archive conflicts while preserving declared release dates.
  - Align contributor setup, review, and release guidance with the published shared tooling contract, and correct the runnable simulation example.

- Complete security workflows and streamline Just tooling
  [`90767bb`](https://github.com/acgetchell/causal-triangulations/commit/90767bb9e7183a613154fe704a59f3e55ce44a76)

  - Add OSV and Gitleaks workflows for pull requests, main-branch pushes, weekly scans, and manual runs, with retained reports and Dependabot support.
  - Add missing security badges in the same order as MCMC.
  - Add managed-cache cleanup, shared Python adoption, tag preview, and published-release inspection recipes.
  - Check retained performance reports during local validation and CI, allowing an empty initial inventory while rejecting stale or orphaned output.
  - Consolidate duplicate recipes under check, examples-validate, shell-fix, and toml-fix, and reuse the parameterized benchmark baseline recipe.
  - Shorten README selection guidance, link scientific details to their owning document, and align AI guidance with the other repositories.

- Streamline Semgrep rules and refresh tooling [#294](https://github.com/acgetchell/causal-triangulations/pull/294)
  [`a65c5bb`](https://github.com/acgetchell/causal-triangulations/commit/a65c5bb0fdcfac721ca3622009f7ef4030e4b69c)

#### chore: streamline Semgrep rules and refresh tooling

- Remove redundant Ruff and Zizmor checks and the obsolete sampler synchronization rule.
- Strengthen backend import, diagnostic, and floating-point doctest checks while allowing standard Error::source implementations.
- Refresh development tools and dependencies, including MCMC 0.5.1, and update shared subprocess guidance.
- Correct nested bullets in the archived 0.0.1 changelog.
- Allow explicitly requested Git operations in agent guidance.

#### fix: recognize additional Rustdoc fence attributes

- Detect forbidden algebraic float operations in standalone and target-ignored doctests in line and block documentation comments.
- Correct the tooling change record to acknowledge updated development-tool pins.

---

- [**breaking**] Adopt Rust 1.99 and harden CDT calculations [#295](https://github.com/acgetchell/causal-triangulations/pull/295)
  [`737c502`](https://github.com/acgetchell/causal-triangulations/commit/737c5023df2089428b523704513a881ebbed7b65)

  - Align the crate MSRV, contributor toolchain, Clippy, and documentation on Rust 1.99.
  - Use fused arithmetic for CDT coordinates and slab fluctuations, and prevent overflow in large-strip coordinates.
  - Run static checks and benchmark compilation before CI workloads and reuse the release suite in commit-check.
  - Improve empty-collection and I/O-error diagnostics and document slab fluctuation conventions.
  - Refresh Rust and notebook dependencies and the spelling tool.

- Adopt published shared tooling and maintenance APIs
  [`f30e7fd`](https://github.com/acgetchell/causal-triangulations/commit/f30e7fda92c2d4a4bfd2e49c175ea57455b60786)
  Closes [#299](https://github.com/acgetchell/causal-triangulations/issues/299), [#304](https://github.com/acgetchell/causal-triangulations/issues/304).

  - Adopt research-repo-tools 0.2.3 and Python 3.15 while isolating Semgrep
    on Python 3.14 with its patched dependency policy.
  - Delegate Python checks, aggregate Semgrep reports, workflow Action
    allowlists, and Just inspection to supported shared interfaces.
  - Consolidate consumer tests under tooling, remove the top-level scripts
    directory, and refresh Cargo, Python, and managed-tool dependencies.
  - Document retained scientific release gates, upstream adoption gaps,
    and scoped Git operations with explicit authorization.

- Unify Semgrep with Python 3.15 tooling [#311](https://github.com/acgetchell/causal-triangulations/pull/311)
  [`b78c6dd`](https://github.com/acgetchell/causal-triangulations/commit/b78c6dd0927186642005948285071ff89781053e)

  - Run Semgrep from the root development environment and remove its separate
    Python 3.14 project and lockfile.
  - Preserve patched MCP and OpenTelemetry dependencies, select Python 3.15
    Windows wheels, and carry over Delaunay's Linux stack-limit workaround.
  - Align dependency audits, update inventories, and development guidance with
    the unified environment.

- Complete research-repo-tools v0.2.8 adoption [#326](https://github.com/acgetchell/causal-triangulations/pull/326)
  [`20444e7`](https://github.com/acgetchell/causal-triangulations/commit/20444e79fb28a8159dd19a9e566411996b87c598)
  Closes [#300](https://github.com/acgetchell/causal-triangulations/issues/300), [#301](https://github.com/acgetchell/causal-triangulations/issues/301),
  [#302](https://github.com/acgetchell/causal-triangulations/issues/302), [#303](https://github.com/acgetchell/causal-triangulations/issues/303),
  [#305](https://github.com/acgetchell/causal-triangulations/issues/305), [#312](https://github.com/acgetchell/causal-triangulations/issues/312),
  [#325](https://github.com/acgetchell/causal-triangulations/issues/325).

#### chore: adopt research-repo-tools v0.2.7

- Align the published tooling dependency, isolated release runners, and reusable workflow with v0.2.7.
- Add Python and Cargo dependency provenance commands with locked native build inputs.
- Cache managed Cargo compilation separately from verified tool installations.
- Adapt Criterion consumers to typed confidence intervals and refresh declared dependencies and tools.

---

- [**breaking**] Adopt RRT 0.3.1 for Actions pins and require Rust 1.100 [#333](https://github.com/acgetchell/causal-triangulations/pull/333)
  [`a738cd8`](https://github.com/acgetchell/causal-triangulations/commit/a738cd8af53716a37cfd1bc618c81d1f67c7a2bd)
  Closes [#327](https://github.com/acgetchell/causal-triangulations/issues/327).

  - Check coupled setup-uv and CodeQL pins offline during CI and reconcile them through the shared updater.
  - Bind benchmark dispatch and draft evidence checks to an explicit stable tag and commit.
  - Adopt Delaunay 0.8.5 and refresh the patched Semgrep dependencies.

## Archives

Older releases are archived by minor series:

- [0.1.x](docs/archives/changelog/0.1.md)
- [0.0.x](docs/archives/changelog/0.0.md)

[0.2.0]: https://github.com/acgetchell/causal-triangulations/compare/v0.1.1...v0.2.0
