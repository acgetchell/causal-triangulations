# Ergodic Moves

Ergodic moves are the local Monte Carlo updates that allow the triangulation to explore the space of geometries. This module implements the standard ergodic
moves for 2D Causal Dynamical Triangulations (see `src/cdt/ergodic_moves.rs`).

For public examples, doctests, benchmarks, and integration tests, import the focused move API with `use causal_triangulations::prelude::moves::*;`. Combine it
with `prelude::triangulation::*` for CDT wrappers and `prelude::geometry::*` when constructing explicit Delaunay fixtures.

## Types

### `MoveType`

Enumerates the available move types:

- `Move22` — (2,2) move: flip the shared edge between two triangles, preserving vertex count; causality-aware — the CDT layer validates and rejects moves
  that break causal layering
- `Move13Add` — (1,3) move: insert a new vertex by adding local CDT volume; every foliated run splits a spacelike link by subdividing an adjacent face and
  flipping the original spacelike link away. Open-boundary sites are restricted to interior slices, while toroidal time wraps. Unfoliated geometry fixtures
  retain bare triangle subdivision.
- `Move31Remove` — (3,1) move: remove a vertex by collapsing local CDT volume; every foliated run uses the inverse flip-then-collapse path for degree-4
  spacelike-link-split configurations and preserves the topology-specific minimum slice size. Unfoliated geometry fixtures retain direct degree-3 collapse.
- `EdgeFlip` — API-compatible alias for the 2D k=2 edge flip used by `Move22`; it records separate statistics but uses the same causal prechecks

### `MoveResult`

Returned by each `attempt_*` method:

- `Success` — move was applied
- `CausalityViolation` — rejected because the move would break causal layering
- `GeometricViolation` — rejected because no geometrically valid candidate move exists
- `Rejected(CdtError)` — rejected for another reason, with details; backend mutation failures are reported as `CdtError::BackendMutationFailed` rather than
  collapsed into `GeometricViolation`
- `HardFailure(CdtError)` — the move already mutated geometry but then failed a required post-mutation synchronization step; this is distinct from
  `Rejected(CdtError)`, which reports reversible rejection reasons before an accepted mutation is finalized. See the `MoveResult` enum and
  `HardFailure(CdtError)` variant in `src/cdt/ergodic_moves.rs`.

### `MoveStatistics`

Tracks per-move-type attempts, accepted moves, and hard failures. Attempts count every selected proposal. Accepted counts include only moves that committed and
validated successfully. Hard failures are distinct from ordinary proposal rejections: they remain in the attempt denominator, do not increment accepted counts,
and are reported through the `*_hard_failed` fields and `total_hard_failures()`.

Key methods:

- `record_attempt(MoveType)` — increment the attempt counter
- `record_success(MoveType)` — increment the committed-and-validated acceptance counter
- `record_hard_failure(MoveType)` — increment post-mutation invariant failure telemetry without treating the move as accepted
- `acceptance_rate(MoveType) -> f64` — accepted / attempted ratio for a single move type
- `total_acceptance_rate() -> f64` — accepted / attempted ratio across all move types
- `total_hard_failures() -> u64` — total hard failures across all move types

### `ErgodicsSystem`

Owns a `MoveStatistics` instance and a serializable seeded RNG stream. Public API:

- `new()` / `Default::default()` — construct
- `select_random_move() -> MoveType` — samples uniformly from all four move types
- `attempt_22_move(&mut CdtTriangulation2D) -> MoveResult`
- `attempt_13_move(&mut CdtTriangulation2D) -> MoveResult`
- `attempt_31_move(&mut CdtTriangulation2D) -> MoveResult`
- `attempt_edge_flip(&mut CdtTriangulation2D) -> MoveResult`
- `attempt_random_move(&mut CdtTriangulation2D) -> MoveResult` — delegates to one of the above

Accepted moves mutate the triangulation through narrow CDT-owned edit operations. Given a validated pre-state, finalization applies the local foliation
delta, refreshes touched vertex degrees and new-face classifications, and updates profile totals and caches. It combines those local checks with the
backend transaction's embedding evidence; it does not rebuild or globally rescan every slice after each move. Debug finalization rescans CDT-owned invariants
using that embedding evidence. Configured validation cadence, explicit validation, and final result construction also request whole-embedding validation.
The [periodic realization audit](audits/delaunay-periodic-realization.md#published-correction) documents the rounding defect fixed in Delaunay 0.8.4.
Unfoliated geometry experiments retain a separate
geometry/topology-only finalization contract and do not claim CDT causal validity. The raw mutable backend is not exposed as part of the CDT API.

## Architecture

Move validation follows a two-layer design:

- **`delaunay` crate** — pure geometric operations (`flip_k2`, `flip_k1_insert`, `flip_k1_remove`) with no physics constraints
- **Geometry backend interface layer (`src/geometry/`)** — wraps upstream Delaunay operations behind crate-owned traits, handles conversion, validation, and
  error translation between the upstream library and CDT's internal geometry types
- **CDT domain layer (`src/cdt/`)** — chooses candidate sites, checks causality and time-slice integrity, and resynchronizes foliation metadata after accepted
  moves

Move code lives in the CDT domain layer. It may call `DelaunayBackend2D` methods and trait-backed mutation hooks, but it must not import upstream `delaunay::`
APIs directly.

The upstream k-flip surface is available. This crate intentionally retains a CDT-owned move API for causal candidate selection, validation, and metadata
resynchronization while mapping geometric mutations onto Delaunay k-flip primitives through the geometry backend layer.

### Bistellar Flips And CDT Moves

Pachner's theorem gives the PL-manifold backdrop: within a fixed topology, triangulations of a piecewise-linear manifold are connected by finite sequences of
bistellar moves. The `delaunay` crate exposes the geometric 2D operations this crate needs as bistellar-style k-flips:

- `flip_k2` — the geometric edge flip, corresponding to the 2D `(2,2)` move;
- `flip_k1_insert` — local vertex insertion, the geometric substrate for a `(1,3)` subdivision;
- `flip_k1_remove` — local vertex removal, the geometric substrate for a `(3,1)` collapse.

Proposal-site scans call the matching immutable Delaunay 0.8 feasibility validators through `TriangulationMut`: `can_flip_edge` delegates to `can_flip_k2`,
`can_subdivide_face` delegates to `can_flip_k1_insert`, and `can_collapse_vertex` delegates to `can_flip_k1_remove`. These validators were introduced by
[`delaunay#419`](https://github.com/acgetchell/delaunay/issues/419) and share deterministic pre-mutation checks with the mutating edits. CDT still applies its
own causal, foliation, and topology predicates, and composite foliated moves retain rollback because later primitive edits and final CDT validation can fail.

The backend-neutral `TriangulationMut::remove_vertex` lifecycle operation is broader than the focused inverse k=1 move. It may select that fast path for a
compatible local configuration or perform generic cavity retriangulation, and its `Result<()>` reports only whether the validated mutation committed. CDT
callers rebuild foliation and query the resulting topology after success; they do not infer replacement faces from the return value. If a future workflow
requires cavity metadata, the backend interface should expose a dedicated structured result rather than fabricate replacement handles.

CDT cannot apply arbitrary geometric k-flips directly. A CDT move must also preserve the discrete time foliation, keep every simplex classified as causal
(`Up` or `Down` in 1+1), obey topology-specific slice-size constraints, and pass topology/causality validation after the edit. The implementation therefore
maps Delaunay's local edit primitives into foliation-preserving CDT proposals:

- `Move22` / `EdgeFlip` use the k=2 edge flip only when the replacement diagonal preserves adjacent-slice causality and simplex classification.
- Foliated `Move13Add` splits a spacelike link. Subdivide its past-side face, label the new vertex on the link's slice, then flip the original
  spacelike link away. Open-boundary sites require both adjacent time slabs. The first toroidal slice takes its past-side face from the last slab.
- Foliated `Move31Remove` uses a flip-then-collapse configuration and preserves open-path or closed-S¹ slice minima as appropriate. This local combinatorial
  pattern can remove a vertex that barycentric insertion cannot reproduce. The embedded sampler requires an actual return atom. See the
  [#316 regression](scientific-basis.md#move-and-sampler-contract).
- Unfoliated geometry experiments use the bare k=1 insertion and degree-3 removal primitives without claiming a CDT causal transition.

This is why the public move API is expressed in CDT/Pachner language while the backend layer is expressed in Delaunay k-flip language. The local geometric
operation is necessary but not sufficient; the CDT layer supplies the foliation, causality, topology, and proposal-ratio bookkeeping needed for a valid
Metropolis-Hastings transition.

Public `attempt_*` methods snapshot only after a valid local site has been selected and mutation is about to begin; ordinary geometric or causal rejections do
not clone the triangulation. If a selected mutation or required post-mutation synchronization fails, the method restores that snapshot before returning the
non-success `MoveResult`. Toroidal post-move topology or closed-ring foliation failures are treated as rollbackable local-site rejections, because the candidate
site was geometrically editable but would break the periodic CDT contract.

The Metropolis loop first selects an explicit local proposal site, clones the current triangulation, and applies that exact site on the cloned proposed state;
see `src/cdt/metropolis/runner.rs` and `src/cdt/metropolis/adapter.rs`. The CDT proposal adapter scores the planned move with its action change and
forward/reverse endpoint probabilities, then the upstream `markov-chain-monte-carlo` sampler owns the Metropolis-Hastings accept/reject draw and generic chain
counters; see `docs/metropolis.md`. Only accepted proposals swap the cloned, mutated state into the live simulation. Ordinary causal, geometric, or recognized
backend candidate failures on the cloned state are self-loop proposal outcomes recorded in `ProposalStatistics`; hard backend mutation or invariant-refresh
failures return `CdtError::MetropolisProposalApplicationFailed` with the failing stage. Because the cloned proposed state already provides isolation, this path
uses the draft mutation entry point and its backend primitives use caller-owned rollback rather than taking another full-mesh snapshot. Direct public CDT move
attempts use the same primitive path under their own outer rollback snapshot, while standalone geometry-backend mutations retain a backend-owned transaction
guard.

## Ensemble And Volume Fixing

Volume fixing is disabled by default. The `(1,3)` and `(3,1)` kernels change volume, so accepted moves may change vertex and simplex counts. The default target
is the grand-canonical, unfixed-volume ensemble specified by the action. Opt-in quadratic triangle-volume fixing is available for toroidal 1+1 CDT through
`VolumeFixing::quadratic_triangles` or the paired `--target-triangles` and `--volume-fixing-strength` CLI options. It adds `epsilon * (N2 - target)^2` to the
action. Volume can still change between proposals. Conditioning the intrinsic sampler's measurements on the target triangle count gives the
fixed-volume profile distribution tested on four periodic tori. The marginal distribution of total volume requires a separate comparison.
See the [finite-volume results](finite-volume-validation.md#results) and [scientific scope](scientific-basis.md#finite-volume-transfer-matrix-benchmark).

This is a valid 1+1 CDT setting rather than an implementation accident. Israel and Lindner use a 1+1 CDT Monte Carlo model where add/remove moves satisfy
detailed balance and the cosmological constant controls whether the universe size is stable, shrinking, or diverging:
[Quantum gravity on a laptop: 1+1 Dimensional Causal Dynamical Triangulation simulation](https://doi.org/10.1016/j.rinp.2012.10.001).

For unfixed-volume runs, tune the cosmological constant rather than expecting the move kernels to preserve volume. The cosmological constant is conjugate to
the lattice volume term, so changing it changes the relative acceptance of volume-increasing and volume-decreasing trajectories through the ordinary action
difference. The current binary exposes this as `--cosmological-constant`, and programmatic callers set it through `ActionConfig`.

The default 1+1 action constants are calibrated to the standard 2D CDT critical cosmological coupling. They use zero curvature couplings and set the edge-count
cosmological constant to `(2 / 3) ln 2`, mapping this crate's `λ N1` action convention to `λc N2` with `λc = ln 2` on closed 1+1 triangulations where
`N1 = 3 N2 / 2`. Open-boundary strips have boundary-count corrections, so the same default is a practical baseline rather than an exact open-boundary critical
value.

Approximate volume fixing is also standard in higher-dimensional CDT when the scientific goal is a finite-size ensemble at a chosen lattice volume. In that
case the fixing term is part of the sampled action, for example a quadratic penalty around a target volume, and detailed balance is with respect to the
modified ensemble. See Ambjørn et al.,
[The Semiclassical Limit of Causal Dynamical Triangulations](https://arxiv.org/abs/1102.3929), and the toroidal topology study,
[The phase structure of Causal Dynamical Triangulations with toroidal spatial topology](https://arxiv.org/abs/1802.10434). The implemented 1+1 bias is explicit
and opt-in; these higher-dimensional references do not validate this crate's sampler.

## Planned Work

The [family-policy interface](metropolis.md#injected-family-policies) exposes the number of offered sites to embedded policies. The performance of
weighting families by that count remains an empirical question.
