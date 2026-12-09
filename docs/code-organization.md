# Code Organization Guide

This guide explains where the crate's geometry, CDT, and tooling responsibilities live. See [Repository Areas](#repository-areas) for entry points.

## Project Structure

### Complete Directory Tree

The tree shows the files tracked by Git in this checkout. To regenerate it from the repository root, run:

```bash
git --no-pager ls-files | LC_ALL=C sort | LC_ALL=C tree -a --charset UTF-8 --dirsfirst --noreport -F --fromfile
```

```text
./
├── .config/
│   └── nextest.toml
├── .github/
│   ├── actions/
│   │   └── setup-toolchain/
│   │       └── action.yml
│   ├── workflows/
│   │   ├── audit.yml
│   │   ├── ci.yml
│   │   ├── codecov.yml
│   │   ├── codeql.yml
│   │   ├── dependabot-auto-merge.yml
│   │   ├── gitleaks.yml
│   │   ├── osv.yml
│   │   ├── performance.yml
│   │   ├── prepare-release.yml
│   │   ├── publish-crates.yml
│   │   ├── release-benchmarks.yml
│   │   ├── rust-clippy.yml
│   │   ├── semgrep-sarif.yml
│   │   └── zizmor.yml
│   ├── CODEOWNERS
│   ├── action-updates.toml
│   └── dependabot.yml
├── benches/
│   ├── finite_volume/
│   │   ├── acquire.rs
│   │   ├── assessment.rs
│   │   ├── bootstrap.rs
│   │   ├── build.rs
│   │   ├── calibration.rs
│   │   ├── data.rs
│   │   ├── evidence.rs
│   │   ├── final-confirmation-report.json
│   │   ├── main.rs
│   │   ├── moment_controls.rs
│   │   ├── oracle.rs
│   │   └── probability.rs
│   ├── support/
│   │   └── or_abort.rs
│   ├── README.md
│   ├── allocation_profile.rs
│   ├── cdt_benchmarks.rs
│   └── ci_performance_suite.rs
├── benchmark-series/
│   └── cdt-release-signal.toml
├── docs/
│   ├── archives/
│   │   └── changelog/
│   │       ├── 0.0.md
│   │       └── 0.1.md
│   ├── assets/
│   │   └── foliated-spacetime.svg
│   ├── audits/
│   │   ├── 2d-cdt_sphere/
│   │   │   ├── checks/
│   │   │   │   ├── __init__.py
│   │   │   │   ├── test_topology.py
│   │   │   │   └── topology.py
│   │   │   ├── evidence/
│   │   │   │   ├── build.sha256
│   │   │   │   ├── census.json
│   │   │   │   ├── compiler.txt
│   │   │   │   ├── false-evolved.dat
│   │   │   │   ├── false-evolved.json
│   │   │   │   ├── false-initial.dat
│   │   │   │   ├── false-initial.json
│   │   │   │   ├── gap-input.dat
│   │   │   │   ├── history.json
│   │   │   │   ├── import-false-initial.dat
│   │   │   │   ├── import-false-initial.json
│   │   │   │   ├── import-gap-initial.dat
│   │   │   │   ├── import-gap-initial.json
│   │   │   │   ├── import-true-initial.dat
│   │   │   │   ├── import-true-initial.json
│   │   │   │   ├── platform.txt
│   │   │   │   ├── readme-history.json
│   │   │   │   ├── releases.json
│   │   │   │   ├── sphere-history.json
│   │   │   │   ├── stdlib.txt
│   │   │   │   ├── true-evolved.dat
│   │   │   │   ├── true-evolved.json
│   │   │   │   ├── true-initial.dat
│   │   │   │   └── true-initial.json
│   │   │   ├── README.md
│   │   │   ├── SHA256SUMS
│   │   │   ├── config.json
│   │   │   ├── harness.cpp
│   │   │   ├── instrumentation.patch
│   │   │   └── source.tar.gz
│   │   ├── README.md
│   │   └── delaunay-periodic-realization.md
│   ├── dev/
│   │   ├── DEVELOPING.md
│   │   ├── python.md
│   │   ├── rust.md
│   │   ├── testing.md
│   │   └── tooling-alignment.md
│   ├── performance/
│   │   ├── runs/
│   │   │   ├── runs/
│   │   │   │   └── dfe86b85ef8d0b029372c5f0bf81581109d3e06bfd5856b830eab9d176aa6121/
│   │   │   │       ├── evidence.json
│   │   │   │       ├── report.md
│   │   │   │       └── run.json
│   │   │   ├── README.md
│   │   │   ├── index.json
│   │   │   └── latest.json
│   │   └── current.md
│   ├── ANALYZING.md
│   ├── BENCHMARKING.md
│   ├── README.md
│   ├── RECOVERING_RELEASES.md
│   ├── RELEASING.md
│   ├── RUNNING-ON-HPC.md
│   ├── RUNNING.md
│   ├── VALIDATING.md
│   ├── code-organization.md
│   ├── error-diagnostics.md
│   ├── finite-volume-validation.md
│   ├── foliation.md
│   ├── metropolis.md
│   ├── moves.md
│   ├── roadmap.md
│   ├── scientific-basis.md
│   └── testing.md
├── examples/
│   ├── scripts/
│   │   ├── README.md
│   │   ├── basic_simulation.sh
│   │   ├── parameter_sweep.sh
│   │   └── performance_test.sh
│   ├── basic_cdt.rs
│   ├── find_good_seeds.rs
│   ├── observables.rs
│   ├── output_and_checkpoint.rs
│   └── validation_diagnostics.rs
├── notebooks/
│   ├── 00_quickstart.ipynb
│   ├── 01_spacetime_visualization.ipynb
│   └── 02_analysis_caches.ipynb
├── proptest-regressions/
│   └── cdt/
│       └── triangulation/
│           └── state.txt
├── src/
│   ├── bin/
│   │   └── cdt-validation.rs
│   ├── cdt/
│   │   ├── metropolis/
│   │   │   ├── intrinsic/
│   │   │   │   └── tests.rs
│   │   │   ├── adapter.rs
│   │   │   ├── checkpoint.rs
│   │   │   ├── helpers.rs
│   │   │   ├── intrinsic.rs
│   │   │   ├── runner.rs
│   │   │   └── telemetry.rs
│   │   ├── triangulation/
│   │   │   ├── builders.rs
│   │   │   ├── foliation.rs
│   │   │   ├── moves.rs
│   │   │   ├── state.rs
│   │   │   └── validation.rs
│   │   ├── validation/
│   │   │   └── bundle.rs
│   │   ├── action.rs
│   │   ├── analysis.rs
│   │   ├── ergodic_moves.rs
│   │   ├── foliation.rs
│   │   ├── observables.rs
│   │   ├── proposal_policy.rs
│   │   ├── results.rs
│   │   ├── validation.rs
│   │   └── volume_fixing.rs
│   ├── errors/
│   │   └── diagnostics.rs
│   ├── geometry/
│   │   ├── backends/
│   │   │   ├── delaunay.rs
│   │   │   └── mock.rs
│   │   ├── coordinates.rs
│   │   ├── generators.rs
│   │   ├── operations.rs
│   │   └── traits.rs
│   ├── config.rs
│   ├── errors.rs
│   ├── lib.rs
│   ├── main.rs
│   └── util.rs
├── tests/
│   ├── common/
│   │   └── proptest_config.rs
│   ├── finite_volume/
│   │   └── validation.rs
│   ├── packaged-validation/
│   │   └── smoke.rs
│   ├── semgrep/
│   │   ├── .github/
│   │   │   └── workflows/
│   │   │       └── action_policy.yml
│   │   ├── docs/
│   │   │   ├── cli_vertices.sh
│   │   │   └── command_order.sh
│   │   ├── doctests/
│   │   │   ├── assert_matches.txt
│   │   │   └── unwrap_expect.txt
│   │   ├── notebooks/
│   │   │   ├── clean.ipynb
│   │   │   └── dirty.ipynb
│   │   ├── scripts/
│   │   │   └── tests/
│   │   │       └── python_exceptions.py
│   │   ├── src/
│   │   │   └── project_rules/
│   │   │       ├── algebraic_float.rs
│   │   │       ├── bench_example_usage.rs
│   │   │       └── rust_style.rs
│   │   └── tooling/
│   │       └── package.sh
│   ├── tooling/
│   │   ├── __init__.py
│   │   ├── test_release_benchmarks.py
│   │   ├── test_release_evidence.py
│   │   ├── test_shared_adoption.py
│   │   └── test_shared_tooling.py
│   ├── cli.rs
│   ├── error_diagnostics.rs
│   ├── integration_tests.rs
│   ├── large_scale_debug.rs
│   ├── physics_integration.rs
│   ├── proposal_policy.rs
│   ├── proptest_config.rs
│   ├── proptest_foliation.rs
│   ├── proptest_metropolis.proptest-regressions
│   ├── proptest_metropolis.rs
│   ├── regressions.rs
│   ├── trait_bound_ergonomics.rs
│   └── validation_analysis.rs
├── tooling/
│   ├── README.md
│   ├── benchmark.toml
│   ├── command-timing.toml
│   ├── draft-receipt.toml
│   ├── examples.toml
│   ├── performance-interpretation.md
│   ├── performance-readme.example.toml
│   ├── performance-release.toml
│   ├── performance-report.toml
│   ├── published-event.toml
│   ├── release-assets.toml
│   ├── release-evidence.toml
│   ├── release-workflow.toml
│   ├── selected-actions.json
│   ├── series-readme.toml
│   └── series-report.toml
├── .bencher.toml
├── .codecov.yml
├── .coderabbit.yml
├── .gitignore
├── .gitleaks.toml
├── .python-version
├── .taplo.toml
├── .yamllint
├── AGENTS.md
├── CHANGELOG.md
├── CITATION.cff
├── CODE_OF_CONDUCT.md
├── CONTRIBUTING.md
├── Cargo.lock
├── Cargo.toml
├── LICENSE
├── README.md
├── REFERENCES.md
├── SECURITY.md
├── clippy.toml
├── dependency-sources.toml
├── dprint.json
├── justfile
├── pyproject.toml
├── rumdl.toml
├── rust-toolchain.toml
├── rustfmt.toml
├── semgrep.yaml
├── ty.toml
├── typos.toml
└── uv.lock
```

## Architecture Layers

The crate is split into two intentionally different layers:

- `src/geometry/` is the backend interface layer. It is the only layer that talks directly to the `delaunay` crate, wrapping upstream types behind crate-owned
  traits, opaque handles, generators, and backend adapters. Structural incidence, orientation, manifold, embedding, and Euler-topology validation delegate to
  upstream Delaunay checks whenever available.
- `src/cdt/` is the CDT domain layer. It owns causal triangulation semantics: foliation and causality checks, CDT topology metadata, ergodic moves, Regge
  action, Metropolis sampling adapters, measurements, and observables. It does not reimplement backend geometry validators.

Code outside `src/geometry/` must not import `delaunay::` directly. CDT modules should depend on `TriangulationQuery` / `TriangulationMut`, crate-owned Delaunay
handle wrappers, `DelaunayBackend2D`, and generator functions from `crate::geometry`.

Generic MCMC mechanics should be delegated to `markov-chain-monte-carlo` through thin CDT adapters. CDT owns domain state, proposal-site enumeration,
foliation/causality validation, topology metadata checks, measurements, and result translation; the upstream MCMC crate owns Metropolis-Hastings acceptance,
proposal-ratio application, chain counters, planned-proposal commit ordering, and reusable sampler continuation behavior. Repository-owned Semgrep rules
enforce this boundary against new CDT-local generic acceptance draws or manual accepted/rejected sampler counters.

## Repository Areas

- `src/` — the Rust library, the [`cdt` simulation CLI](../src/main.rs), and the [`cdt-validation` chain runner](../src/bin/cdt-validation.rs).
- `examples/` — runnable public API examples and shell workflows for simulation, observables, output, checkpoints, parameter sweeps, and performance checks.
- `notebooks/` — notebook front ends and analysis consumers for CLI-generated artifacts such as trace CSV and JSON summary files. Notebook code may run the
  binary for tutorials, but simulation logic stays in Rust.
- `docs/audits/delaunay-periodic-realization.md` — minimized geometry-validator failure, independent exact-rational witness, and upstream repair boundary.
- `tests/` — CLI, integration, physics, property-based, property-configuration, regression, slow-debug, project-rule, and consumer tooling tests, with shared
  property-test configuration under `tests/common/` and Python consumer contracts under `tests/tooling/`.
- `benches/` — Criterion timing suites, allocation assertions, and the opt-in Rust finite-volume scientific benchmark in `finite_volume/`.
- `docs/` — user guides, architecture notes, development rules, and release/testing/performance documentation.
  The [performance report](performance/current.md) links the measured workloads and their provenance.
  [The documentation index](README.md) maps their owners; [documentation policy](dev/DEVELOPING.md#documentation-and-command-policy) defines guide naming.
- `tooling/` — benchmark measurement, example validation, report and README publication contracts, signed release evidence and draft asset policies.
  `published-event.toml` and `release-workflow.toml` bind the registry dispatch to the original event receipt, signed crate and benchmark assets.
  Consumer integration tests live under `tests/tooling/`.
  Generic infrastructure uses `research-repo-tools`; tooling, notebooks and Semgrep share the root Python 3.15 environment.
- `dependency-sources.toml` — registry-source and native source-build policy for Python and Cargo release dependency provenance.

## Key Modules

### `cdt/foliation.rs` — Foliation

Assigns each vertex to a discrete time slice, enabling classification of edges as spacelike or timelike and triangles as up or down. See `docs/foliation.md` for
design details.

- `Foliation` — aggregate bookkeeping (per-slice vertex counts, total slices, and a checked labeled-vertex total maintained by local edits)
- `EdgeType` — `Spacelike` (same slice) or `Timelike` (adjacent slices)
- `SimplexType` — `Up` (2,1) or `Down` (1,2) triangle classification, encoded as `i32` simplex data
- Time labels are stored directly as vertex data (`Vertex.data: Option<u32>`), mirroring CDT-plusplus’s `vertex->info()`

### `cdt/triangulation/` — CDT Triangulation State and Builders

This is CDT domain logic layered over the geometry backend interface. It may use `DelaunayBackend2D` and crate-owned Delaunay handles, but it does not reach
through to upstream `delaunay::` APIs directly.

- Owns the `CdtTriangulation` state, `CdtMetadata`, creation metadata, metadata validation, cached simplex-count accessors, and common backend-agnostic state
  methods
- Defines `CdtTriangulation2D`, the CDT-domain alias that binds `CdtTriangulation` to the supported 2D Delaunay backend
- `CdtSimplexCounts` carries the CDT-domain proof that constructed triangulations have positive vertex, edge, and triangle counts as `NonZeroUsize`, while
  raw geometry queries remain `usize` so backend construction, clearing, and collection-style count APIs can represent zero
- `from_cdt_strip(vertices_per_slice, num_slices)` — exact-time open-boundary 1+1 CDT strip imported through the Delaunay adapter with strict Up/Down simplex
  classification and upstream Level 1–4 realization validation before wrapping
- `from_filtered_delaunay_strip(vertices_per_slice, num_slices)` — open-boundary 1+1 CDT initial-state constructor that starts from surplus labeled Delaunay
  points, removes vertices incident to non-strict CDT simplices through the backend `remove_vertex` path, explicitly refines Delaunay connectivity between
  filtering passes, and returns only after the strict causal simplex violation count converges to zero and full initial validation passes
- `from_cdt_strip_spatial_vertex_profile(profile)` — exact-time open-boundary 1+1 CDT strip from explicit nonuniform per-slice vertex counts; builds balanced
  staircase connectivity and delegates Level 1–4 realization validation to the Delaunay adapter
- `from_toroidal_cdt(vertices_per_slice, num_slices)` — periodic Delaunay S¹×S¹ toroidal CDT (χ = 0) with upstream Level 1–5 validation before wrapping;
  requires `vertices_per_slice ≥ 3` and `num_slices ≥ 3`
- `from_toroidal_cdt_spatial_vertex_profile(profile)` — periodic S¹×S¹ toroidal CDT from explicit per-slice vertex counts, preserving closed spatial
  slices and periodic time
- `assign_foliation_by_y(num_slices)` — bin existing vertices into time slices
- Query methods: `time_label`, `edge_type`, `vertices_at_time`, `slice_sizes`, `has_foliation`, `strict_causal_simplex_violation_count`
- Validation: `CdtValidationProfile` names initial-Delaunay, evolved, and optional strict-Delaunay contracts. Strict Delaunay constructors require Level 1–5;
  exact layered constructors require Level 1–4 plus the complete CDT-domain invariant set. `validate()` selects the evolved profile with Level 1–4 embedding
  validity plus CDT topology, foliation, causality, and strict Up/Down simplex classification; `validate_with_profile()` exposes explicit lifecycle and
  strict-mode selection. Named profiles reject missing foliation rather than treating the mandatory causal checks as vacuously successful; raw unfoliated
  geometry experiments use a separate internal geometry/topology contract.
- Mutable backend access is not exposed. CDT code mutates Delaunay state only through narrow crate-internal operations (`flip_edge`, `subdivide_face`,
  `remove_vertex`, `set_vertex_data`) that invalidate cached counts and foliation synchronization bookkeeping on success.

The implementation lives under `src/cdt/triangulation/` and is wired from `src/lib.rs` to avoid `mod.rs` files:

- `builders.rs` — Delaunay-backed random/seeded/labeled builders plus strip and periodic toroidal CDT builders
- `foliation.rs` — foliation assignment, slice and label queries, slab-triangle profiles, simplex/edge classification, and foliation synchronization
  including immutable shared profile snapshots with checked totals and local per-slab change receipts
- `moves.rs` — narrow crate-internal Delaunay mutation hooks used by ergodic moves
- `state.rs` — module entry point, `CdtTriangulation`, `CdtMetadata`, triangulation serialization, cached geometry accessors, and backend-agnostic state
  methods; it does not store a duplicate simulation event log
- `validation.rs` — named CDT validation profiles, whole-state validation, and Delaunay-backed causality checks

### `config.rs` — `CdtTopology` enum

- `OpenBoundary` (default) — finite connected strip with boundary, χ = 1
- `Toroidal` — periodic in space and time, S¹×S¹, χ = 0
- Wired through `CdtConfig.topology`, `CdtConfigOverrides.topology`, the CLI `--topology` flag, and `CdtMetadata.topology`
- `run_simulation()` accepts `ValidatedCdtConfig` and dispatches on topology and profile mode: regular `Toroidal` → `from_toroidal_cdt`, regular
  `OpenBoundary` → `from_cdt_strip`, and explicit `CdtConfig.spatial_vertex_profile` → the matching profile constructor; `vertices` is always the total
  vertex count

### `cdt/metropolis/` — Metropolis move ordering

`MetropolisAlgorithm::run()` is the current CDT production runner for proposal-before-mutation sampling. It proposes a move type, samples an explicit local
proposal site from the same universe used for proposal counts, plans that site on a cloned triangulation, computes `ΔS` and the forward/reverse
Metropolis-Hastings ratio from all atoms realizing the actual embedded endpoints, accepts or rejects the concrete proposal, and only replaces the live
triangulation after
acceptance. Ordinary causal, geometric, and backend edit failures are self-loop proposal outcomes recorded in `ProposalStatistics`; hard backend failures
remain structured errors. `MetropolisAlgorithm::with_policy()` binds a family policy once so fresh-run, result-plus-checkpoint, checkpoint-only, and resume
terminals share one orthogonal execution surface rather than separate policy-suffixed methods.
Toroidal move finalization rejects and rolls back candidate sites that would violate χ = 0 or the closed-S¹ per-slice foliation invariant.

The module tree is declared from `src/lib.rs` to avoid the `metropolis.rs` plus `metropolis/` layout pattern. `adapter.rs` owns the shared CDT target and
the coordinate-bearing proposal adapter. `runner.rs` owns `MetropolisAlgorithm::run_steps`, which rebuilds the upstream `Chain`/`Sampler`
continuation view, delegates generic acceptance, proposal-ratio application, chain counters, and planned-proposal commit ordering to the upstream MCMC crate,
then moves the chain state back into the CDT result. Proposal planning uses isolated mesh drafts, and the continuation handoff moves ownership of the live
mesh. CDT-owned telemetry and RNG state travel beside it. `checkpoint.rs` owns resumable state, the versioned CDT-owned JSON envelope, RNG/duration adapters,
and resume validation. Version 5 identifies runs using actual embedded transition probabilities and delegates exact geometry persistence to Delaunay's
Level 4 owner snapshot.
`telemetry.rs` owns public step/proposal telemetry, and `helpers.rs` holds shared CDT-domain calculations.

Checkpoint JSON first decodes raw CDT records, then runs the same typed constructors used by standalone configuration and telemetry APIs. Domain errors retain
their variants; malformed encodings remain serialization errors. RNG errors identify the acceptance or proposal stream, and sampler failures retain the
planning, scoring, ratio, or commit stage. Local backend edits preserve adapter errors and only recognized candidate failures become ordinary rejections.

See `docs/metropolis.md` for the current planned-proposal ordering and enforced MCMC backend boundary.

### `cdt/metropolis/intrinsic.rs` — Marked periodic CDT gluings

The intrinsic state encodes each oriented annulus as a cyclic word of Up and Down triangles with a spatial origin on each boundary.
`geometry/backends/delaunay.rs` assigns independent cell-occurrence IDs and delegates closed-torus validation to Delaunay. The CDT kernel sums the atoms
reaching each endpoint and uses the upstream delayed sampler. The intrinsic target divides the Boltzmann weight by the number of choices of slice
origins. See [Scientific Basis](scientific-basis.md#intrinsic-periodic-cdt-measure) for the measure.

### `cdt/results.rs` — Simulation outputs

- `Measurement` records combined/physical/fixing actions, simplex counts, optional slab-triangle profiles, and optional circular spatial-loop profiles.
- Measurements and scalar trace rows share immutable profile snapshots with the current geometry; unchanged local edits preserve sharing. Public profile
  accessors and serialized numeric arrays retain their existing shape, and deserialization shares equal adjacent snapshots after trajectory validation.
- `SimulationEvent` is the public value type for reconstructed history entries.
- `SimulationResultsBackend` owns the final triangulation, Monte Carlo step telemetry, upstream scalar trace rows, move statistics, and measurement history.
- `SimulationHistory` is an allocation-free, exact-size borrowed iterator that reconstructs creation, attempted-move, accepted-move, and measurement events
  from immutable creation metadata plus the canonical step and measurement streams; results and checkpoints do not serialize a duplicate event vector.
- Result methods summarize acceptance rate, average action, post-thermalization slab-triangle profiles, sample slab-triangle fluctuations, and final-state
  finite-graph effective Hausdorff/spectral estimates.
- `scalar_trace()` and `write_trace_csv()` expose step diagnostics through `markov-chain-monte-carlo::Trace`, using a rectangular CSV table suitable for Polars
  and other downstream dataframe tools.

### `cdt/proposal_policy.rs` — Checked Family Policies And Borrowed Inspection

- `CdtMoveFamilyPolicy` evaluates finite nonnegative relative weights from one invariant-safe family view at a time; CDT normalizes state-dependent output,
  while `UniformCdtMoveFamilyPolicy` and `CdtMoveFamilyDistribution` provide checked static distributions that avoid unrelated family-cache refreshes.
- Family probabilities are quantized to the proposal RNG's exact 53-bit categorical grid, preserving positive support and keeping sampled mass identical to
  the probabilities used in the Hastings correction.
- `CdtProposalPolicyView` borrows a validated triangulation and one synchronized family cache without exposing mutable geometry or cloning the triangulation.
- `MoveType::REVERSIBLE_1P1`, `MoveType::identifier`, and `MoveType::reverse` define the stable family order, external identifiers, and reverse mapping.
- `CdtProposalSiteId` is an opaque family ordinal with triangulation-instance and modification-version provenance; fresh views reject foreign, stale,
  cross-family, and out-of-range IDs through `CdtProposalSiteIdError`.
- Offered-site counts and deterministic ID iteration share `MoveSiteCache` and the exact visitor used by conventional sampler selection and reverse-site
  accounting. These sites belong to the actual proposal support but are not an eligible/executable-site mask: later backend edits or CDT validation may still
  reject an offered site as an ordinary self-loop proposal.
- Each family retains two entries with owner and modification provenance, allowing speculative reverse inspection without evicting the live entry.
- Embedded cache entries store sites in [Hilbert order](scientific-basis.md#hilbert-order-for-embedded-proposal-sites). The ordinal is local to the
  family's ordered list; the ID also carries owner and revision provenance.
- `tests/proposal_policy.rs` verifies the public boundary, including empty families, ordering, state facts, invalidation, marginal transition probabilities,
  fixed-policy checkpoint reproducibility, and representative accepted toroidal inverse moves.

### `cdt/observables.rs` — User-facing estimators

- `estimate_all_scale_effective_hausdorff_slope` — fits an explicitly finite-graph all-scale slope from combinatorial dual-graph geodesic ball growth,
  returning `Ok(None)` when fewer than two usable radii remain; unresolved face adjacency or unrepresentable fitting inputs return a typed error
- `estimate_short_time_effective_spectral_dimension` — fits an explicitly finite-window effective spectral dimension from dual-graph diffusion return
  probability, returning `None` when the graph is too small or lacks enough positive return-probability samples for a fit
- `average_dual_ball_volume_curve` and `average_dual_return_probability_curve` expose the underlying radius- and diffusion-time-indexed curves so callers can
  choose and report fit windows instead of relying only on scalar summaries
- `CdtTriangulation::slab_triangle_profile` measures per-slab triangle counts on a triangulation; `SimulationResultsBackend` provides aggregate slab-profile
  summaries for simulation outputs
- `spatial_loop_lengths` uses the existing foliation ring validator before measuring circular S¹ slices; open intervals cannot be mislabeled as loops.
- Import triangulation-focused analysis APIs through `prelude::observables`; use `prelude::simulation` when constructing or inspecting simulation result
  containers

### `cdt/analysis.rs` And `cdt/volume_fixing.rs` — Validation Inputs And Diagnostics

`VolumeFixing` owns validated opt-in quadratic triangle targets and strengths. `ActionConfig` keeps the physical and fixing terms separately inspectable;
the target adapter composes them through upstream `AdditiveTarget`. Count-level proposal deltas include the same bias without subtracting extensive actions.

`ValidationChain` reparses versioned JSON configuration, identity, complete measurement cadence, action components, and closed-periodic profile/count
identities. The analysis adapter delegates ACF, integrated time, binning, mean/bulk/tail ESS, MCSE, and combined R-hat to published MCMC APIs. Reports retain
estimator identities, original units, sample/split counts, block-selection policy, and explicit unavailable outcomes without duplicating raw histories.
`prelude::observables` owns this analysis API; simulation telemetry remains in `prelude::simulation`.

`examples/validation_diagnostics.rs` demonstrates raw chain round trips and report export. `tests/validation_analysis.rs` covers independent edge-incidence
measurements, fixed/bare production fixtures, checkpoint continuation, transport failures, and synthetic dependence/convergence controls.
The [finite-volume writeup](finite-volume-validation.md) explains the development run, both independent confirmations, and the exact reference distributions.
`benches/finite_volume/final-confirmation-report.json` records the final confirmation under the four-torus rule.
`moment_controls.rs` scores synthetic cohorts from the exact law. To collect and score your own chains, follow the
[reproduction instructions](finite-volume-validation.md#reproducing-the-results).
The build script in `benches/finite_volume/` captures Cargo's compiler and enumerates Rust inputs for the benchmark's source digest.
`src/lib.rs` wires the bounded finite-volume tests into the library test target. The standalone Cargo benchmark owns full acquisition and scoring.
[Chain analysis](ANALYZING.md) covers the embedded analysis API.

### `geometry/traits.rs` — Backend-neutral interface

- `GeometryBackend` defines unconstrained associated coordinate and handle types plus the backend error type; algorithms place numeric, cloning, identity, and
  hashing bounds only on the methods that use those capabilities
- `TriangulationQuery` is the read-only surface used by CDT logic for counts, handles, adjacency, coordinates, face vertices, and validation. Entity and
  adjacency scans are lazy borrowed iterators, face vertices are exact-size iterators, and coordinates are borrowed slices over canonical storage.
- `TriangulationMut` is the narrow mutation surface used by CDT-owned move kernels through CDT state mutation methods, not broad mutable backend exposure
- `TriangulationOps` supplies blanket hull and boundary operations to sized and unsized query implementations, with handle capabilities constrained per
  operation. Structural validity remains on `TriangulationQuery`; the Level 5 `is_delaunay` predicate belongs to `DelaunayBackend`.
- Result structs such as `FlipResult`, `EdgeAdjacentFaces`, and `SubdivisionResult` keep local topology operations backend-neutral
- Use `prelude::geometry` for real backend construction and geometry traits; use `prelude::testing` for mock-backend doctests or downstream fixture code

### `geometry/coordinates.rs` — Crate-Owned Coordinate Types

- `SpacetimeCoordinate` parses raw 2D backend coordinate vectors into finite 1+1 coordinates with named spatial and time accessors
- The type serializes as a two-element `[x, y]` array for notebook and JSON compatibility while keeping CDT code from depending on raw coordinate indexes
- `SpacetimeCoordinateError` reports wrong-dimensional and non-finite raw coordinate payloads at the boundary

### `geometry/backends/delaunay.rs` — Delaunay adapter

- Wraps the upstream Level 1–4 `Triangulation` in `DelaunayBackend`; certified Level 1–5 `DelaunayTriangulation` values are accepted at strict construction
  boundaries and then demoted to the mutable representation
- Defines crate-owned opaque handles (`DelaunayVertexHandle`, `DelaunayEdgeHandle`, `DelaunayFaceHandle`) so CDT code does not depend on upstream key types.
  Handles are hashable for runtime maps and sets, but owner and topology-generation provenance makes them non-durable; clones, deserialization, and topology
  mutation reject old handles with typed foreign/stale errors.
- Translates upstream Delaunay operations and errors into this crate's trait contracts
- Separates recognized candidate geometry/link failures from backend contract failures before translating upstream diagnostics
- Resolves owner-checked edge handles through upstream checked edge views, retaining incidence diagnostics without materializing incident-edge sets
- Exposes named validation adapters for Level 1–3 structure, Level 1–4 embedding/realization, and Level 1–5 Delaunay validity
- Delegates mesh export and exact persistence to upstream Level 1–4 owner APIs, preserving CDT's export producer identity.
  General Euclidean insertion/deletion uses upstream transactional Level 1–4 edits; toroidal evolution uses
  direct local bistellar moves. Successful general edits rebuild the derived facet index; rejected edits preserve handles, geometry, and the index.
- Shares the same borrowed serialization and exact `TriangulationSnapshot::try_into_triangulation` restoration path between standalone backends and MCMC
  checkpoint geometry. Wrapping the upstream owner builds the adapter index without repeating its Level 1–4 validation. Exact restoration preserves
  layered and evolved non-Delaunay states without repair; CDT validates metadata and foliation
  before publishing the restored checkpoint. Older checkpoint formats and standalone backend representations have no compatibility reader.
- Together with `geometry/generators.rs`, this is the only place that directly imports from the `delaunay` crate

### `geometry/generators.rs` — Delaunay triangulation generators

- `generate_delaunay2` — builds a 2D Delaunay triangulation with optional seed
- `build_delaunay2_with_data` — builds from coordinate + vertex-data pairs
- `build_delaunay2_from_simplices` / `build_delaunay2_with_topology` — builds from explicit simplex connectivity (no Delaunay point insertion); the latter
  also accepts `TopologyGuarantee` and `GlobalTopology` metadata for supported explicit topologies
- `build_layered_delaunay2_from_simplices` — crate-private exact-layer import path that uses upstream Level 1–4 realization validation without forcing
  Level 5
- `build_toroidal_delaunay2` — API-compatibility wrapper for explicit toroidal meshes; with `delaunay` v0.8 it validates the domain and reports the upstream
  explicit-toroidal topology limitation
- `build_periodic_toroidal_delaunay2` — builds true periodic toroidal Delaunay meshes through the upstream image-point constructor
- `random_delaunay2`, `seeded_delaunay2` — convenience wrappers
- `DelaunayTriangulation2D` — type alias for the concrete 2D triangulation type

Together with `backends/delaunay.rs`, this module is the only place that directly imports from the `delaunay` crate.

The toroidal CDT constructor builds from labeled lattice vertices and delegates to the upstream periodic image-point constructor, then validates the resulting
Delaunay triangulation before CDT foliation, causality, topology, and simplex-classification checks run.

### `util.rs` — Crate-private numeric helpers

- `usize_to_f64` — checked `usize`→`f64` conversion for observable estimators
- `f64_band_to_u32` — clamped `f64`→`u32` conversion for internal y-coordinate binning
- `within_scaled_tolerance` — inclusive action-consistency and binning-plateau comparisons using interval bounds and an exact rational fallback
- Simulation action inputs use native `usize` topology counts; validated CDT count snapshots use `NonZeroUsize`; measurement and trace telemetry downcasts to
  `u32` are checked at construction boundaries

## Notebooks

Notebook files live in `notebooks/` and should wrap the CLI or consume generated artifacts rather than reimplementing CDT sampling logic:

- `notebooks/00_quickstart.ipynb` — builds or finds the `cdt` binary, runs a tiny quickstart simulation, reads the generated trace CSV and JSON summary, plots
  acceptance/action/volume diagnostics, and points users to safe first parameter changes.
- `notebooks/01_spacetime_visualization.ipynb` — runs a small 1+1 CDT simulation, reads the exported final triangulation mesh from the JSON summary, and
  generates a static example spacetime visualization under `target/notebooks/visualization/`.
- `notebooks/02_analysis_caches.ipynb` — runs moderate deterministic CDT simulations for debugging, reads stable trace CSV and summary JSON outputs with
  Polars, materializes local Parquet caches, flattens slab-triangle profiles into long-form tables with run metadata, and plots exploratory run diagnostics.

## Key Dependencies

- `delaunay` (v0.8.5) — geometry backend (Delaunay triangulations, vertex data for time labels, checked TDS reconstruction with topology context,
  `set_vertex_data_by_key` for O(1) label mutation)
- `la-stack` (v0.5.4, `exact` feature) — Delaunay supplies vertex coordinates and CDT assigns them to time slices. CDT depends directly on `la-stack`
  to bound each slice index and resolve ambiguous boundaries using the exact binary64 inputs. CDT also uses it to bound actions, apportion move-family
  probabilities, and compare checkpoint actions and binning errors against their tolerances.
- `markov-chain-monte-carlo` (v0.5.3) — MCMC framework (`DelayedProposal`, `Chain::step_delayed`, invariant-bearing `Step<Info>` telemetry, `Target`)
- `num-traits` — `ToPrimitive` and `NumCast` for checked or saturating numeric conversions
