# Roadmap

This roadmap records likely directions for the `causal-triangulations` crate. It is not a stability promise; release scope depends on scientific need, API
maturity, and validation quality. Concrete implementation tasks should be tracked as GitHub issues; keep this document focused on release direction, candidate
themes, and non-goals.

## v0.1.0 CDT Foundations

The foundation release introduced foliated 1+1 strips and periodic tori, local moves, Metropolis sampling, checkpoints, and trace export.
The [0.1.x changelog](archives/changelog/0.1.md) records the delivered features and tooling.

## v0.1.1 Maturity And API Polish

The patch release added checks for toroidal seams, action deltas, rollback, and checkpoint continuation. It checked family and site probabilities,
assuming that the named inverse could reach the original embedded state. The [#316 counterexample](scientific-basis.md#move-and-sampler-contract)
showed where that assumption failed. The [testing overview](testing.md#current-coverage) describes the regression and the corrected proposal accounting.

<!-- Preserve the earlier release-plan deep link. -->
<!-- rumdl-disable-next-line MD033 -->
<a id="v020-validated-11-cdt-baseline"></a>

## v0.2.0 Simulation And Analysis Foundation

The implementation provides optional volume control, spatial-loop measurements, reproducible chain artifacts, and dependence-aware diagnostics. The
[#316 changes](https://github.com/acgetchell/causal-triangulations/issues/316) use actual endpoint probabilities for the embedded runner and integrate
the periodic intrinsic sampler through Delaunay 0.8.5. The [#258 audit](audits/2d-cdt_sphere/README.md) defines the scope of the external reference.

The [v0.2.0 release tracker](https://github.com/acgetchell/causal-triangulations/issues/335) tracks review of the finite-volume evidence, the #165/#166
diagnostics and the [external validation bundle](VALIDATING.md), along with native package checks, provenance, and publication.

<!-- Preserve the earlier exact-validation release-plan deep link. -->
<!-- rumdl-disable-next-line MD033 -->
<a id="v021-exact-11-ensemble-validation"></a>

## v0.2.0 Exact 1+1 Ensemble Validation

The final independent production run passed the fixed-volume transfer-matrix comparison on all four tori.
The [scientific report](finite-volume-validation.md#results) records both independent confirmations and their protocols.

The benchmark has circular S¹ spatial slices and periodic time, giving a torus. The [intrinsic target](scientific-basis.md#intrinsic-periodic-cdt-measure)
divides each state’s Boltzmann weight by the product of its spatial loop lengths to account for the marked origins. The benchmark and external runner landed in
[PR #340](https://github.com/acgetchell/causal-triangulations/pull/340) and [PR #341](https://github.com/acgetchell/causal-triangulations/pull/341).
Use [`cdt-validation`](VALIDATING.md#run-one-chain) to collect intrinsic chains. The [`cdt` CLI](RUNNING.md) and its checkpoints use the embedded sampler.

### Validation hierarchy

The project distinguishes four different claims:

1. **Structural validation.** Existing validators and tests establish combinatorial, manifold, topology, foliation, causality, embedding, rollback, and
   geometric invariants. These checks prove that states are admissible CDT triangulations; they do not prove that the Markov chain samples the intended
   probability distribution.
2. **Analytic physics validation — v0.2.0.** The final independent confirmation passed the distribution and labeled-moment criteria at all four sizes.
   The release tracker reviews the [finite-volume results](finite-volume-validation.md) for the v0.2.0 claim.
3. **1+1 follow-up validation — v0.2.1.** After the fixed-volume analytic result is established, validate the cosmological-coupling normalization in the
   grand-canonical ensemble, separate public spatial-topology and temporal-boundary contracts, and compare the conventional sampler with Brunekreef's
   `2d-cdt`. This broadens the evidence without making the reference code the definition of the ensemble.
4. **2+1 reference-implementation validation — v0.3.x.** Conventional simulations with S² spatial slices and periodic time must be compared with
   Brunekreef's `3d-cdt` implementation under matched conventions.

### Primary exact benchmark

The [exact reference distribution](finite-volume-validation.md#exact-reference-distribution) gives the marked-strip weights and the finite-volume
normalizer for each torus. It predicts the distribution of labeled loop-length profiles conditional on total triangle count.

A possible independent cross-check is the critical vertex-order law `p(j) = (j - 3) / 2^(j - 2)` for `j >= 4`, once the observable and ensemble
conventions are matched. See [Ambjørn, Anagnostopoulos, and Loll (1999)](https://doi.org/10.1103/PhysRevD.60.104035).
Grand-canonical volume probabilities derived from the same transfer matrix provide a coupling-sensitive secondary benchmark.
That comparison is tracked by [#143](https://github.com/acgetchell/causal-triangulations/issues/143) for v0.2.1 because the fixed-volume primary distribution
cannot test an action contribution that is constant within each fixed-`N2` sector.

### Simulation and measurement contract

The [sampling protocol](finite-volume-validation.md#sampling-protocol) describes the four tori, flat and peaked starts, burn-in, cadence, conditioning,
and reachability check. The [reproduction guide](finite-volume-validation.md#reproducing-the-results) shows how to collect 32 chains and score them.

<!-- rumdl-disable-next-line MD033 -->
<a id="v020-release-criteria"></a>

<!-- Preserve the earlier acceptance-criteria deep link. -->
<!-- rumdl-disable-next-line MD033 -->
<a id="v021-analytic-acceptance-criteria"></a>

### v0.2.0 analytic acceptance criteria

The [frozen decision rule](finite-volume-validation.md#frozen-rule-for-the-final-confirmation) specifies the diagnostic thresholds, calibrated distribution
tests, and tolerances and simultaneous intervals for all 86 labeled moments. The [final results](finite-volume-validation.md#results) support agreement
with the exact conditional profile law at the four tested sizes. Relative frequencies of triangulations sharing a profile, the marginal volume law, and
continuum scaling require separate measurements.

### Architecture path

The design should prepare the direct topology progression without prematurely implementing the complete 2+1 model:

```text
1+1: S¹ spatial slices
  ↓
2+1: S² spatial slices with periodic time — Brunekreef 3d-cdt comparison
  ↓
3+1: S³ spatial slices
```

Represent spatial topology separately from temporal boundary conditions and derive the full spacetime topology from both. Keep actions, simplex classes, move
sets, and volume observables dimension-qualified. Prefer concrete per-dimension domain types behind narrow shared interfaces over a speculative generic
higher-dimensional rewrite. Preserve the existing CDT-to-geometry backend boundary and delegate generic sampler mechanics and diagnostics to
`markov-chain-monte-carlo`.

<!-- rumdl-disable-next-line MD033 -->
<a id="v02x-11-follow-up-and-brunekreef-reference-validation"></a>

## v0.2.1 Follow-Up And Brunekreef Reference Validation

The v0.2.1 milestone builds on the completed fixed-volume comparison and prepares the higher-dimensional topology API:

- [#143](https://github.com/acgetchell/causal-triangulations/issues/143) validates the cosmological-coupling convention against exact grand-canonical volume
  probabilities at multiple supercritical couplings.
- [#236](https://github.com/acgetchell/causal-triangulations/issues/236) separates spatial topology from temporal boundary conditions in public configuration,
  metadata, serialization, and validation dispatch before the 2+1 topology API is fixed.
- [#240](https://github.com/acgetchell/causal-triangulations/issues/240) compares the analytically validated conventional sampler with Brunekreef's
  [`JorenB/2d-cdt`](https://github.com/JorenB/2d-cdt) under the same periodic 1+1 topology: circular S¹ spatial slices and full spacetime topology
  S¹(time) × S¹(space).

The [fixed-volume prerequisite #238](https://github.com/acgetchell/causal-triangulations/issues/238) is complete. The comparison in #240 still depends
on #143, #236, the [reference compatibility protocol](https://github.com/acgetchell/causal-triangulations/issues/255), and a downstream workflow
that runs both implementations. Issue #236 also precedes the first 2+1 topology work in #241.

The [#258 audit](audits/2d-cdt_sphere/README.md) selects Outcome A: `2d-cdt`'s `sphere=true` option retains toroidal stored geometry and modifies observable
graphs. The comparison uses `sphere=false`; neither compatibility with that option nor true spherical 1+1 support is included in this parity claim.

Both implementations must pass the exact finite transfer-matrix oracle independently before pairwise agreement is interpreted. The reference comparison must
also distinguish Brunekreef's unmodified return-to-target measurement protocol from an ensemble-safe, state-independent-cadence instrumentation path. The
analytic result remains authoritative when the two implementations or measurement protocols disagree.

This release validates the external comparison harness, convention matrix, negative controls, and reproducible artifact workflow in the exactly solvable
dimension before they are reused for 2+1 CDT.

## v0.3.x 2+1 S² Development And Brunekreef Validation

The v0.3.x series develops conventional 2+1 CDT with compact spherical S² spatial slices and periodic time. The full spacetime topology is
S¹(time) × S²(space), matching Brunekreef's `3d-cdt` implementation. The primary implementation references are
[`JorenB/3d-cdt`](https://github.com/JorenB/3d-cdt) and J. Brunekreef, R. Loll, and A. Görlich, “Simulating CDT quantum gravity,” Computer Physics
Communications 300 (2024), [doi:10.1016/j.cpc.2024.109170](https://doi.org/10.1016/j.cpc.2024.109170).

### v0.3.0 foundation

The initial v0.3.0 release establishes the dimension-qualified scientific foundation without claiming a complete sampler or reference comparison. The public
topology/boundary separation in [#236](https://github.com/acgetchell/causal-triangulations/issues/236) must land before its 2+1 topology contract:

- [#241](https://github.com/acgetchell/causal-triangulations/issues/241) adds the 2+1 S² domain model, periodic foliation, manifold/topology checks, and
  explicit `(3,1)`, `(1,3)`, and `(2,2)` causal tetrahedron types.
- [#242](https://github.com/acgetchell/causal-triangulations/issues/242) adds the Brunekreef-compatible Euclidean Regge action
  `S_E = -k_0 N_0 + k_3 N_3`, with action deltas and the labeled-measure/proposal factors kept separate.

### Subsequent v0.3.x conventional-sampler series

Later v0.3.x releases complete the conventional simulation and evidence surface in dependency order:

- [#243](https://github.com/acgetchell/causal-triangulations/issues/243) implements the reversible `(2,6)/(6,2)`, `(4,4)`, and `(2,3)/(3,2)` move families
  with exact forward/reverse proposal accounting, typed self-loops, rollback, and shared conventional/external family-policy execution.
- [#244](https://github.com/acgetchell/causal-triangulations/issues/244) adds explicit `N_3`/`N_31` volume conventions, quadratic volume fixing, staged
  coupling tuning, and raw volume diagnostics.
- [#245](https://github.com/acgetchell/causal-triangulations/issues/245) adds the per-slice spatial two-volume profile `N_2^SL(t)`, causal-simplex counts,
  action components, proposal diagnostics, and reproducible comparison artifacts.
- [#246](https://github.com/acgetchell/causal-triangulations/issues/246) extends the invariant-safe family-policy, typed telemetry, chunking, timing, and
  versioned checkpoint contracts needed for external orchestration.

Issue #246 is external-policy integration infrastructure. `causal-triangulations` owns valid states, proposal support, action and volume deltas, checked
mutation, physical observables, and CDT-owned checkpoints. `markov-chain-monte-carlo` owns generic sampler mechanics and diagnostics. Downstream clients own
their policy implementations, artifacts, orchestration, and analysis. The contingent site-level contract in
[#232](https://github.com/acgetchell/causal-triangulations/issues/232) remains outside this series unless downstream family-only evidence justifies it.

### v0.3.x validation capstone

The final feature in the series is [#239](https://github.com/acgetchell/causal-triangulations/issues/239), the quantitative comparison with Brunekreef's
`3d-cdt`. It is blocked by the v0.2.1 `2d-cdt` rehearsal and the 2+1 prerequisites above; it does not reimplement their scope.

The conventional Metropolis-Hastings comparison should match, as closely as practical:

- spatial topology and temporal periodicity;
- action normalization and coupling conventions;
- allowed 2+1 CDT simplex types and local move set;
- target volume, chosen volume observable, and volume-fixing action;
- initial triangulation and randomization procedure;
- thermalization rule, independent-chain strategy, and measurement cadence; and
- reported volume profiles, simplex counts, acceptance statistics, and other observables available from both implementations.

Every unavoidable convention or implementation difference must be recorded before interpreting the comparison. The capstone requires quantitative uncertainty,
convergence, and reproducibility evidence, not visual similarity. Its purpose is an implementation-to-implementation cross-check of the conventional ensemble.

## Alternative And Later Topology Tracks

- Keep 2+1 CDT with toroidal T² spatial slices ([#144](https://github.com/acgetchell/causal-triangulations/issues/144)) as an optional later topology track.
  It is scientifically valid, but it is not on the shortest validation path to Brunekreef's S² implementation and should not block v0.2.1 or v0.3.x.
- Advance to 3+1 CDT with S³ spatial slices only after the 2+1 S² reference comparison establishes the higher-dimensional architecture and validation
  workflow.
- Treat toroidal T³ spatial slices and other boundary-condition families as separate tracks with their own topology, action, move-set, and validation
  contracts.
- Add periodic-time variants only where the full spacetime topology and backend invariants are explicit.

## Later Distribution Ergonomics

- Ship prebuilt `cdt` release binaries
  ([#169](https://github.com/acgetchell/causal-triangulations/issues/169)). This should make the command-line tool easier to try once the notebook and local
  source-build path are stable, while keeping `cargo install` and local release builds supported.

## Observables and Dual Geometry

CDT observables should remain user-facing analysis APIs and should grow in lockstep with validation:

- Extend slab-volume observables from 1+1 triangle profiles to spatial-simplex profiles in 2+1 and 3+1 dimensions; the first 2+1 comparison surface is tracked
  by [#245](https://github.com/acgetchell/causal-triangulations/issues/245)
- Add geodesic-distance distributions, shell-volume curves, two-point functions, and finite-size scaling helpers
- Add curvature-oriented Regge observables when the local simplex data is sufficiently validated
- Keep the current finite-window effective Hausdorff and spectral estimators available on combinatorial dual adjacency graphs
- Reuse Voronoi tessellation support from the `delaunay` crate when it lands, so observables can opt into full dual/Voronoi regions rather than rebuilding only
  face- or simplex-adjacency graphs
- Preserve a clear distinction between combinatorial dual graphs, geometric Voronoi tessellations, and visualization/export representations

## Visualization and Workflow Support

Visualization should help inspect CDT structure without turning this crate into a plotting package:

- The [embedded mesh export](RUNNING.md#final-mesh-interchange) and [spacetime notebook](../notebooks/01_spacetime_visualization.ipynb) already support
  rendering a foliated strip. Extend interchange and examples to dual graphs and higher-dimensional meshes.
- Add optional diagnostic outputs for move acceptance, topology preservation, volume evolution, and diffusion-return curves
- Keep publication-quality plotting and broad downstream statistical analysis in companion tools unless needed for core CDT validation

## Longer-Term Ideas

Exploratory directions:

- Support additional topology and boundary-condition families when geometry backend invariants can validate them cleanly
- Add ensemble-analysis helpers for CDT research workflows beyond the core estimators
- Integrate parallel-chain workflows while keeping random-stream management explicit
- Explore alternative discrete gravity actions once the Regge-action path is well covered

## Non-Goals

The crate should remain a focused CDT physics library layered over a geometry backend. General-purpose mesh editing, a replacement Delaunay implementation,
publication plotting, broad MCMC diagnostics, and domain-specific downstream analyses belong in separate crates or tools unless they are needed to validate core
CDT behavior.
