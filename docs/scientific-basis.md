# Scientific Basis and Scope

This page records the scientific contract for `causal-triangulations`: what the crate implements and validates today, what belongs to downstream scientific
analysis, and where the current 1+1-dimensional foundation release deliberately stops.

For a notebook-first run, start with [`notebooks/00_quickstart.ipynb`](../notebooks/00_quickstart.ipynb). For command-line examples, see
[`docs/RUNNING.md`](RUNNING.md).

## Contents

- [CDT Model](#cdt-model)
- [API Selection](#api-selection)
- [Geometry Backend Role](#geometry-backend-role)
- [Action Calibration](#action-calibration)
- [Ensemble And Volume Behavior](#ensemble-and-volume-behavior)
- [Profile Conventions](#profile-conventions)
- [What The Crate Validates](#what-the-crate-validates)
  - [Finite-Volume Transfer Matrix Benchmark](#finite-volume-transfer-matrix-benchmark)
- [CDT++ Construction Lesson](#cdt-construction-lesson)
- [Effective Dimensional Observables](#effective-dimensional-observables)
- [Move And Sampler Contract](#move-and-sampler-contract)
  - [Hilbert Order For Embedded Proposal Sites](#hilbert-order-for-embedded-proposal-sites)
  - [Intrinsic Periodic CDT Measure](#intrinsic-periodic-cdt-measure)
- [Volume Fixing](#volume-fixing)
- [User Responsibilities](#user-responsibilities)

## CDT Model

Causal Dynamical Triangulations defines a gravitational path integral by summing over causally well-behaved triangulated spacetimes. The causal structure is
encoded by a discrete proper-time foliation: vertices carry time labels, edges are classified as spacelike or timelike, and simplices must respect the
allowed causal pattern.

The original 1+1 model is due to [Ambjørn and Loll (1998)](../REFERENCES.md#metropolis-hastings-algorithm-in-cdt); the
[CDT reviews](../REFERENCES.md#comprehensive-reviews) supply broader context. References to higher-dimensional studies do not extend the implemented scope.

This crate currently implements a validated 1+1-dimensional CDT foundation. It supports:

- local `(2,2)`, `(1,3)`, and `(3,1)` CDT move proposals;
- embedded and intrinsic periodic Metropolis-Hastings kernels through the `markov-chain-monte-carlo` backend;
- open-boundary strip initial data;
- periodic S¹×S¹ toroidal initial data;
- Regge-style action evaluation with configurable couplings;
- trace CSV and summary JSON exports for downstream analysis.

The simulation dimension is `2` (1+1 spacetime). Open strips have open space and time boundaries, χ = 1, at least four vertices per initial slice, and at
least two slices. Toroidal initial data are periodic in both directions, χ = 0, with at least three vertices per slice and three slices. The input size is
an initial count, not a fixed-volume constraint.

The [finite-volume benchmark](#finite-volume-transfer-matrix-benchmark) tests the intrinsic sampler at four periodic 1+1 conditions.
The [chain-analysis workflow](ANALYZING.md) describes explicit volume fixing and dependence-aware diagnostics. The
[roadmap](roadmap.md) covers varying-volume coupling scans, higher-dimensional models and further visualization workflows.

## API Selection

Use the [published API reference](https://docs.rs/causal-triangulations/latest/causal_triangulations/) for callable contracts:

- `prelude::config` parses raw settings into `ValidatedCdtConfig`.
- `prelude::triangulation` constructs and inspects foliated CDT states.
- `prelude::simulation` runs embedded chains with checkpoints and telemetry and exposes the intrinsic periodic kernel for direct delayed sampling.
- `prelude::observables` measures profiles and finite-graph estimators.

The [CLI guide](RUNNING.md) and [quickstart notebook](../notebooks/00_quickstart.ipynb) are runnable entry points. Detailed domain contracts stay in
[foliation](foliation.md), [moves](moves.md), and [Metropolis sampling](metropolis.md).

## Geometry Backend Role

The Delaunay backend is an implementation substrate, not the sampled physics ensemble. It gives the crate a robust way to construct or import an initial
piecewise-linear manifold, validate its geometric realization, and perform checked local edit primitives. Exact layered strips preserve integer proper-time
coordinates and require upstream validation Levels 1-4; constructors that explicitly promise a Delaunay mesh additionally require the Level 5
empty-circumsphere predicate.

After initialization, the simulation does not enforce the Delaunay condition as part of the Markov-chain state. The sampled ensemble is defined by CDT moves,
foliation/topology/causality constraints, the configured action, and Metropolis-Hastings acceptance.

The embedded periodic backend distinguishes edges by their endpoints and relative lattice displacement. The exact CDT transfer matrix counts
abstract gluing occurrences, which can include distinct timelike edges with the same endpoints. For example, three of the ten one-entrance-marked strips
between length-three loops contain repeated endpoint pairs. The intrinsic kernel represents each occurrence explicitly and uses the triangle-gluing
validation published in [Delaunay 0.8.5](https://github.com/acgetchell/delaunay/issues/667). Its normalization is given in the
[intrinsic periodic measure](#intrinsic-periodic-cdt-measure).

[`delaunay`](https://docs.rs/delaunay/latest/delaunay/) owns structural geometry algorithms; its
[bibliography](https://github.com/acgetchell/delaunay/blob/main/REFERENCES.md) owns generic geometry attribution.
[`markov-chain-monte-carlo`](https://docs.rs/markov-chain-monte-carlo/latest/markov_chain_monte_carlo/) owns acceptance decisions, chain counters, and
delayed commits; its [scientific basis](https://github.com/acgetchell/markov-chain-monte-carlo/blob/main/docs/scientific_basis.md) owns generic sampling theory.
CDT owns action-to-log-weight conversion, concrete proposal probabilities, foliation, and ensemble conventions.

## Action Calibration

The default 1+1 action constants use:

```text
kappa_0 = 0
kappa_2 = 0
lambda_edge = (2 / 3) ln 2 ~= 0.46209812037329684
```

In pure 1+1 gravity, the curvature/Newton term is topological at fixed topology, so the default vertex and triangle couplings are zero. The exactly solved 2D
CDT model has critical cosmological coupling `lambda_c = ln 2` in the triangle-volume convention where configurations are weighted by `exp(-lambda N2)`.
See the [exact-model sources](../REFERENCES.md#exact-11-cdt-benchmarks-and-coupling-calibration) and
[Regge-action foundations](../REFERENCES.md#regge-calculus-and-discrete-action); the complete action and move deltas belong to [the move guide](moves.md).

This crate's historical action writes the cosmological term as `lambda_edge N1`. For closed toroidal 1+1 triangulations, `N1 = 3 N2 / 2`, so
`lambda_edge = (2 / 3) ln 2` maps the edge-count convention to the standard critical triangle-volume coupling. Open-boundary strips have boundary-count
corrections, so the same default should be treated as a practical baseline rather than an exact open-boundary critical value.

The embedded target weight is `exp(-S / T)`. The intrinsic target multiplies that Boltzmann factor by its
[marking correction](#intrinsic-periodic-cdt-measure). In both kernels, changing `T` changes every effective coupling to its configured value divided by `T`.
The quoted critical-coupling calibration assumes `T = 1`. Retune the configured couplings to preserve the same effective values at another temperature.

## Ensemble And Volume Behavior

Default simulations do not apply volume fixing. Volume-changing moves may change the total number of vertices and simplices during a run, so the default
ensemble is the grand-canonical, unfixed-volume ensemble defined by the configured CDT action and Metropolis-Hastings proposal rules.

This is intentional for now: in 1+1 CDT, unfixed-volume simulations controlled by the cosmological constant are a standard toy-model setting, as in Israel and
Lindner, [Quantum gravity on a laptop: 1+1 Dimensional Causal Dynamical Triangulation simulation](https://doi.org/10.1016/j.rinp.2012.10.001).

In a grand-canonical CDT ensemble, the cosmological constant is the coupling that controls volume growth or shrinkage because it is conjugate to the lattice
volume term in the action. Values too far from the useful finite-volume regime can drive the run toward minimum-volume configurations or toward rapid growth;
this is expected physics for the unfixed-volume ensemble, not an implementation failure.

Automated λ-scan utilities for finding practical finite-volume windows are planned as
[`causal-triangulations#143`](https://github.com/acgetchell/causal-triangulations/issues/143). For the current release, tune `--cosmological-constant`
manually and inspect volume, action, and acceptance diagnostics.

## Profile Conventions

Initial-data configuration uses a **spatial-vertex profile** `N₀(t)`: each entry is the number of vertices on one spatial slice. The embedded runner's
scalar trace CSV records the **slab-triangle profile** `N₂(t)`, the number of triangles between successive slices. In foliated toroidal runs, scheduled
measurements also record **spatial loop lengths**. Each length counts spacelike links around one circular slice and equals that slice's vertex count.
The [finite-volume benchmark](finite-volume-validation.md#sampling-protocol) compares these ordered loop lengths with the exact law.

Assigning normalized edge lengths makes each simplex of a given causal type carry a fixed geometric volume factor; it does not make a vertex count equal to a
triangle count. Convert counts to physical volumes only after choosing lattice spacings and the relevant simplex-volume normalization.

## What The Crate Validates

Constructors and simulation paths perform the following checks.

- topology metadata and Euler-characteristic consistency for supported initial data;
- foliation labels and slice-size constraints;
- adjacent-slice causality, including periodic time distance for toroidal runs;
- strict Up/Down simplex classification in 1+1 dimensions;
- rollback or rejection of local move candidates that would break CDT invariants;
- proposal-before-mutation Metropolis ordering and actual endpoint probability accounting.

These checks make the implemented CDT state space and transition kernel explicit. They do not prove that a Markov chain has mixed, that a finite run is in an
asymptotic scaling regime, or that a chosen observable analysis supports a particular physical interpretation.

| Evidence level | Current boundary |
| --- | --- |
| Structural and proposal-bookkeeping checks | See [tests](testing.md), the [v0.1.1 checklist][claims], and [limits](#move-and-sampler-contract) |
| Whole-embedding validation | The [published correction](audits/delaunay-periodic-realization.md#published-correction) links passing source and native CI evidence |
| Analytic ensemble validation | All four tori passed the [independent confirmation](finite-volume-validation.md#independent-production-confirmation) |
| Reference implementation comparison | A separate [follow-up][reference-validation], not existing Rust validation evidence |
| Continuum interpretation | Requires downstream mixing, scaling, fit-window, and uncertainty analyses |

[claims]: https://github.com/acgetchell/causal-triangulations/blob/a738cd8af53716a37cfd1bc618c81d1f67c7a2bd/docs/RELEASING.md#v011-scientific-claim-checklist
[reference-validation]: roadmap.md#v02x-11-follow-up-and-brunekreef-reference-validation

The [2d-cdt sphere audit](audits/2d-cdt_sphere/README.md) establishes a specific reference boundary: the pinned implementation retains a toroidal stored
complex under `sphere=true` while modifying observable adjacency. Its advertised effective-sphere option is acknowledged but excluded from planned
periodic 1+1 parity. The [exact-ensemble benchmark][exact-validation] and the [external reference comparison][reference-validation] have separate
acceptance criteria. The bounded audit supplies evidence about the reference's stored topology and observable adjacency.

[exact-validation]: roadmap.md#v020-exact-11-ensemble-validation

### Finite-Volume Transfer Matrix Benchmark

Ambjørn and Loll’s 1998 transfer matrix gives the weight for a circular spatial slice of one length to evolve into a slice of another length in one
time step, with a vertex marked on the entrance loop. Multiplying those weights around periodic time and conditioning on the total triangle count gives
an exact probability for each ordered sequence of spatial loop lengths. The benchmark restricts each loop to at least three spacelike links, as in the
intrinsic sampler. The observable is the full sequence, with the time labels retained.
See [the paper, §2, equation (17)](https://arxiv.org/pdf/hep-th/9805108#page=6) and [the crate’s marking convention](#intrinsic-periodic-cdt-measure).

At four time slices and 40 triangles, all admissible triangulations have the same bare action, yet different numbers of gluings give each labeled
profile. For example, the exact solution assigns 2.171% probability to the flat profile (5,5,5,5) and 0.0192% to the peaked profile (11,3,3,3).
The Rust sampler visited both profiles and all 163 others at this volume. Comparing the full distribution tests the intrinsic move
kernel, its acceptance probabilities and the marking correction together. The final independent run passed on the three four-slice tori and
the eight-slice, 64-triangle torus. All 86 labeled moments met their point tolerances and the joint interval criterion.
See the [four-condition results and uncertainty estimates](finite-volume-validation.md#results).

At fixed volume the cosmological weight is common to every profile and cancels on normalization. Testing that coupling requires varying the volume.
The paper’s continuum limit and its model allowing spatial topology change also require separate comparisons.
See the [frozen benchmark criteria](finite-volume-validation.md#frozen-rule-for-the-final-confirmation).

## CDT++ Construction Lesson

The predecessor implementation, [`CDT-plusplus`](https://github.com/acgetchell/CDT-plusplus), used CGAL Delaunay triangulations as a geometric substrate and
then filtered the result through CDT causality rules. Its key reusable lesson is the separation between generic triangulation editing and CDT-domain validity:
start from a Delaunay-built PL manifold, classify cells by stored time labels, identify acausal or unclassified cells, delete selected offending vertices
through the geometry backend, and let the backend retriangulate the affected cavities before rechecking CDT invariants. In large constructions this may require
many passes; the Rust implementation treats convergence to zero strict causal simplex violations as the acceptance condition rather than assuming one cleanup
pass is enough.

Its [software citation](../REFERENCES.md#cdt-simulation-implementation-and-ensembles) records implementation lineage separately from the original CDT papers.

That approach is not treated as current validation evidence for this Rust crate. `CDT-plusplus` is referenced as implementation lineage and a source of design
experience; it may become a useful independent regression oracle if modernized enough to build and run representative fixtures. The Rust follow-up tracked as
[`causal-triangulations#192`](https://github.com/acgetchell/causal-triangulations/issues/192) implements a causality-filtering Delaunay construction path
without moving generic PL-manifold editing into the CDT layer. The invariant itself is documented in [`docs/foliation.md`](foliation.md): every current foliated
top-dimensional simplex must be strictly causal, with `strict_causal_simplex_violation_count() == 0`.

## Effective Dimensional Observables

The public scalar dimensional routines are intentionally named
`estimate_all_scale_effective_hausdorff_slope` and `estimate_short_time_effective_spectral_dimension`. The first fits all usable radii of the finite dual graph;
the second fits a bounded early-diffusion window. Neither scalar alone demonstrates a scale-independent continuum dimension or a plateau.

Use `average_dual_ball_volume_curve` and `average_dual_return_probability_curve` to inspect the underlying curves, select scientifically justified windows,
and attach uncertainty estimates across independent samples. The crate does not claim those choices or uncertainties on behalf of downstream analyses.
See the [dimensional-observable literature](../REFERENCES.md#volume-profiles-topology-and-dimensional-observables) for the scientific context, not a
validation claim for these finite-graph scalar fits.

## Move And Sampler Contract

The CDT move layer owns domain-specific proposal sites and invariant checks. The generic Metropolis-Hastings mechanics are delegated to
`markov-chain-monte-carlo` through thin CDT adapters.

[Alexander/Pachner moves](../REFERENCES.md#ergodic-moves-and-alexander-moves) provide combinatorial background; they do not by themselves prove ergodicity of
this causality-constrained move set. [Hastings](../REFERENCES.md#metropolis-hastings-algorithm-in-cdt) supplies the generic proposal-asymmetry correction.

The [#316](https://github.com/acgetchell/causal-triangulations/issues/316) regression uses the original 4×4 torus, proposal seed 1, caller seed 17,
deleted coordinate and two valid endpoints. Its independent integer-residue calculation excludes all periodic lifts of every destination face.
The embedded sampler uses actual transitions between realized meshes and assigns the regression's removal zero reverse probability.
The intrinsic sampler uses the gluing measure below for the periodic ensemble in [#238](https://github.com/acgetchell/causal-triangulations/issues/238).

### Hilbert Order For Embedded Proposal Sites

The embedded sampler orders each family's offered sites by a two-dimensional Hilbert index with 16 bits per axis, using Delaunay's implementation of
[Skilling's algorithm](../REFERENCES.md#hilbert-ordering). On a torus the fixed chart is `[0, Lx) × [0, Lt)`. Wrap each representative into that rectangle
and divide each coordinate by its own period before indexing. A flip uses the midpoint of the actual lifted edge, an insertion uses its proposed vertex
position, and a removal uses the vertex's position. Open meshes normalize by their vertex bounds. Exact labeled geometry, including relative periodic lifts,
breaks index ties.

For the same realized mesh and build, this convention gives each site a deterministic ordinal across reconstruction. Reordering changes which site a seed
selects, while every offered site still has equal probability within its family. The intrinsic kernel has combinatorial sites and uses its own enumeration.

A cache miss rebuilds the ordered family list. A future locality scan must account for wraparound at both chart seams. Incremental maintenance of eligible
sites in the sense of [Brunekreef, Loll, and Görlich](../REFERENCES.md#cdt-simulation-implementation-and-ensembles) is a separate extension.

### Intrinsic Periodic CDT Measure

The time origin and direction are fixed by labels `0, …, T-1`. Each spatial circle has a common orientation, and equivalences preserve this orientation
and all time labels. Each live state additionally marks one computational origin per slice. Edges and triangles are occurrences, so two timelike
edges sharing both endpoints can remain distinct. Drawing coordinates and allocation identities play no role.

An oriented annulus from lengths `l` to `l'` can be traversed across its timelike edges. Starting at the Up triangle on lower edge zero fixes
the cyclic origin of the word. Its remaining positions contain `l-1` Up triangles and `l'` Down triangles. The upper vertex at the first Up
triangle can be any of the `l'` indexed vertices independently. It specifies the relative rotation to the next slab, including the final slab
across the time seam. This gives `l' binomial(l+l'-1,l-1)` marked realizations per slab. The ordered words and shifts reconstruct all cells and
identifications in the supported oriented annuli.

Let `L = product_t l_t`. Rotations of the computational origins act on marked encodings as the product of the cyclic groups of order `l_t`.
The action has `L / |Aut(C)|` distinct marked representations of an unmarked gluing `C`, because the stabilizer consists of time- and
orientation-preserving automorphisms. Fixing the spatial origins fixes each directed boundary edge. The adjacent triangle on each slab side
is then fixed and traversal across timelike edges fixes their occurrences. This holds even when two timelike edges have the same endpoints.
Weight each marked encoding by `exp(-S/temperature) / L`. Summing over its orbit gives
`exp(-S/temperature) / |Aut(C)|`. At a fixed profile the product of upper lengths from all slabs cancels `L`. The resulting profile
factor is exactly the product of the one-marked-entrance binomial factors. At fixed total volume the slice labels remain in place and
the action and any total-volume bias are constant. See [Ambjørn and Loll, section 2](https://arxiv.org/pdf/hep-th/9805108).

The sampler compares absolute binary64 log weights. An insertion on a loop of length `l` changes the log marking factor by `-ln(1 + 1/l)`.
Each endpoint allows a roundoff budget of half a part per million of this change on its longest loop. The check accounts for the action and
fixing terms before cancellation and for accumulation of the slice logarithms. If either endpoint exceeds its budget, scoring stops before the move.

For a finite offered-site kernel, let `p_m(C)` be the actual sampled family probability, `S_m(C)` its offered sites, and `F(C,m,s)` the complete realized
outcome. The transition probability is the sum of all atoms producing the same intrinsic destination:

```text
q(D | C) = sum_m p_m(C) / |S_m(C)| * count{s in S_m(C): F(C,m,s) = D}.
```

An empty family contributes its mass to the self-loop, without division by zero. A failed realization also contributes to the self-loop. Denominators
remain the offered-site counts. The intrinsic kernel has no stochastic placement draw. It sums duplicate volume paths and the two flip-family names
whenever they realize the same transition.

For `q(D | C) > 0`, the upstream Metropolis-Hastings backend receives `log q(C | D) - log q(D | C)`. Absent reverse support gives exactly negative
infinity. Delaunay validates each intrinsic gluing through the geometry adapter. Independent cyclic-word tests cover both directions, failed sites,
parallel edges, the periodic seams, and the projection of the original #316 endpoints.

At a fixed profile, interchanging adjacent unlike triangles moves individual Down triangles around the lower cycle. These interchanges generate every
allocation of Down runs. Moving a Down triangle around the complete cycle changes the upper start by one while restoring the run lengths. Above
the minimum length, the same interchanges can prepare a non-origin vertex for collapse by bringing together its two Up and two Down steps. Both
orientations of volume change therefore connect all admissible profiles through the minimum profile under positive flip, add, and remove weights.
The preflight verified forward and reverse support for every labeled profile in all four benchmark conditions.
The [finite-volume validation report](finite-volume-validation.md) records the separate evidence from sampling.

For details, see:

- [`docs/moves.md`](moves.md) for local move semantics, proposal-site definitions, rollback behavior, and volume-changing move interpretation;
- [`docs/metropolis.md`](metropolis.md) for proposal-before-mutation ordering, proposal-ratio correction, trace semantics, and sampler/backend boundaries;
- [`docs/foliation.md`](foliation.md) for time labels, spacelike/timelike classification, causality validation, and toroidal time handling.

## Volume Fixing

Higher-dimensional CDT studies often use explicit approximate volume fixing for finite-size numerical work. For example, Ambjørn et al. discuss quadratic
volume fixing in [The Semiclassical Limit of Causal Dynamical Triangulations](https://arxiv.org/abs/1102.3929), and the toroidal phase-structure study uses
quadratic volume fixing in [The phase structure of Causal Dynamical Triangulations with toroidal spatial topology](https://arxiv.org/abs/1802.10434).

The explicit quadratic triangle-volume mode is opt-in and samples a modified action. Physical and fixing action terms remain separately inspectable.
At an exact fixed N2, a total-volume-only bias is constant and cancels in the conditional profile distribution. Samples must be selected offline from
state-independent measurement cadence, with dependence-aware uncertainty. See [chain analysis](ANALYZING.md) for the contract and evidence limits.

## User Responsibilities

Downstream analyses remain responsible for:

- choosing physically meaningful parameter ranges;
- running enough independent chains or diagnostics to assess mixing;
- estimating burn-in, autocorrelation, and finite-size effects;
- interpreting observables with appropriate uncertainty estimates;
- documenting when a modified ensemble, such as volume fixing, is being sampled.

The crate's job is to make the implemented discrete state, transition kernel, and exported diagnostics explicit enough that those scientific choices can be
reviewed rather than hidden.
