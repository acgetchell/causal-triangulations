# CDT CLI Examples

This page collects `cdt` command-line patterns for users who want scriptable runs. For the notebook-first beginner path, start with
[`notebooks/00_quickstart.ipynb`](../notebooks/00_quickstart.ipynb).

The examples use the installed `cdt` binary. From a repository clone, build with `cargo build --release` and replace `cdt` with `./target/release/cdt`.

> **Current simulation status:** commands with `--simulate` run the Metropolis-Hastings loop over the 2D CDT move kernels. Omit `--simulate` when you only want
> triangulation generation and the initial measurement. `cdt` uses embedded meshes. To run the intrinsic periodic kernel, use
> [`cdt-validation`](VALIDATING.md#run-one-chain) or the [Rust sampling interface](metropolis.md#intrinsic-periodic-sampling).

## Argument Groups

Initial spatial-vertex counts can be specified in one of three ways:

- `--vertices-per-slice <N>` with `--timeslices <T>`: regular equal-slice initial data; total vertices are `N × T`.
- `--vertices <N>` with `--timeslices <T>`: total regular initial vertex count; `N` must divide evenly by `T`.
- `--spatial-vertex-profile <N0,N1,...>`: explicit nonuniform initial spatial vertex counts. If `--timeslices` is omitted, the profile length sets it.

Core simulation flags:

- `--dimension <D>`: currently only `2`.
- `--topology <open-boundary|toroidal>`: open strip or periodic S¹×S¹ initial data.
- `--steps <N>`: number of Metropolis proposals to evaluate when `--simulate` is set.
- `--thermalization-steps <N>`: early steps excluded from scheduled measurements.
- `--measurement-frequency <N>`: scheduled measurement interval for JSON output.
- `--seed <N>`: reproducible RNG seed.
- `--output-csv <PATH>` and `--output-json <PATH>`: write scalar trace rows and structured summary/final state.

Physics and sampler flags:

- `--temperature <T>`: overall action-scaling parameter in `exp(-S/T)`; changing it changes every effective coupling and therefore the sampled ensemble. Keep
  `1.0` for quoted λ calibrations unless all effective couplings are deliberately retuned.
- `--coupling-0 <κ₀>` and `--coupling-2 <κ₂>`: vertex and triangle action couplings.
- `--cosmological-constant <λ>`: edge-count cosmological coupling. In unfixed-volume runs it controls volume growth or shrinkage.

## Tiny Smoke Run

This is the same small run used by the beginner notebook:

```bash
RUST_LOG=info cdt \
  --dimension 2 \
  --vertices-per-slice 4 \
  --timeslices 5 \
  --topology open-boundary \
  --steps 100 \
  --thermalization-steps 10 \
  --measurement-frequency 10 \
  --temperature 1.0 \
  --cosmological-constant 0.46209812037329684 \
  --seed 105 \
  --simulate \
  --output-csv cdt-runs/quickstart/trace.csv \
  --output-json cdt-runs/quickstart/summary.json
```

The command builds a small 1+1-dimensional CDT strip, runs 100 Metropolis-Hastings proposal steps, and writes analysis artifacts under
`cdt-runs/quickstart/`. Parent directories are created automatically.

## Topology Examples

### Open-Boundary Strip

```bash
cdt \
  --vertices-per-slice 4 \
  --timeslices 5 \
  --topology open-boundary \
  --output-json open-boundary-summary.json
```

Open-boundary runs require at least 4 vertices per slice and at least 2 time slices.

### Periodic Toroidal Run

```bash
cdt \
  --vertices-per-slice 8 \
  --timeslices 6 \
  --topology toroidal \
  --steps 200 \
  --thermalization-steps 20 \
  --measurement-frequency 10 \
  --seed 105 \
  --simulate \
  --output-csv toroidal-trace.csv \
  --output-json toroidal-summary.json
```

Toroidal runs require at least 3 vertices per slice and at least 3 time slices. The constructor builds periodic S¹×S¹ initial data and validates topology,
foliation, causality, and simplex classification before simulation.

### Nonuniform Initial Spatial-Vertex Profile

```bash
cdt \
  --spatial-vertex-profile 4,6,5 \
  --steps 100 \
  --thermalization-steps 10 \
  --measurement-frequency 10 \
  --seed 42 \
  --simulate \
  --output-csv profile-trace.csv \
  --output-json profile-summary.json
```

Use `--spatial-vertex-profile` for explicit initial slice vertex counts `N₀(t)`. The open-boundary example above runs at unfixed volume.
For a toroidal run, specify `--topology toroidal` and supply both `--target-triangles` and `--volume-fixing-strength` to enable the quadratic bias.
See [chain analysis](ANALYZING.md#volume-fixing) for the conditioning contract.

## Output Patterns

### CSV And JSON For Analysis

```bash
cdt \
  --vertices-per-slice 5 \
  --timeslices 10 \
  --steps 200 \
  --thermalization-steps 20 \
  --measurement-frequency 10 \
  --simulate \
  --output-csv trace.csv \
  --output-json summary.json
```

The CSV trace records one row per completed Metropolis step. The JSON file records the `proposal_kernel` identifier, configuration, summary statistics,
move/proposal statistics, scheduled measurements, and the final triangulation state.

Hidden filenames ending in `.causal-triangulations.lock`, `.causal-triangulations.tmp`, or `.causal-triangulations.backup` are reserved for output
coordination, staging, and recovery. These suffixes are matched without ASCII case sensitivity, including on case-insensitive filesystems; configured
destinations using them are rejected before creating directories or acquiring locks.

#### Final Mesh Interchange

`final_triangulation.mesh` is Delaunay's stable simplicial-complex export, not a CDT-specific compact-index schema. External tools should first require
`metadata.schema == "delaunay.simplicial_complex"` and a supported integer `metadata.schema_version`. Delaunay 0.8.5 emits version `2`; its reader also
accepts nonperiodic version `1` data. The metadata records the producer, dimension, counts, topology kind, and topology guarantee. Periodic version `2`
exports include `periodic.periods` and `periodic.simplex_vertex_offsets`, keyed by simplex UUID. Preserve these offsets when realizing periodic simplices;
canonical vertex coordinates alone do not specify their covering-space geometry. The spacetime-strip notebook accepts both versions for its open topology.

Treat entity IDs as the format's identity boundary:

- Build the vertex table from `mesh.vertices`, keyed by each vertex UUID in `id`; `coordinates` are ordered by triangulation dimension.
- Build maximal simplices from `mesh.simplices`, keyed by simplex `id`, and resolve each `vertex_ids` UUID through the vertex table. Do not interpret record
  positions as vertex or simplex identities.
- Use `mesh.adjacency` when facet-neighbor relationships are needed. Each row identifies a source `simplex_id`, local `facet_index`, and optional
  `neighbor_simplex_id`; `null` denotes a boundary facet.
- Join CDT foliation data from `final_triangulation.vertex_time_labels` to the vertex table by `vertex_id`. This sidecar is deliberately outside the upstream
  mesh value so Delaunay-aware consumers can deserialize and validate `mesh` directly.

Consumers should reject unsupported schema versions before interpreting connectivity, and should regenerate an export after any triangulation mutation because
the JSON value is a detached snapshot.

### Logging

```bash
RUST_LOG=info cdt --vertices-per-slice 4 --timeslices 5 --simulate
RUST_LOG=debug cdt --vertices-per-slice 4 --timeslices 5 --simulate
RUST_LOG=warn cdt --vertices-per-slice 5 --timeslices 10 --simulate
```

Use `info` for normal run summaries, `debug` for detailed diagnostic output, and `warn` when you only want warnings and errors.

## Batch Runs

For maintained shell-script examples, see [`examples/scripts/README.md`](../examples/scripts/README.md). A minimal parameter sweep looks like:

```bash
for temp in 0.5 1.0 1.5 2.0; do
  cdt \
    --vertices-per-slice 4 \
    --timeslices 8 \
    --temperature "$temp" \
    --steps 2000 \
    --simulate \
    --output-csv "sweep_T${temp}.csv" \
    --output-json "sweep_T${temp}.json"
done
```

## Performance Runs

Use release builds for representative timings. For benchmark-quality comparisons, use [benches/README.md](../benches/README.md) and
[BENCHMARKING.md](BENCHMARKING.md) rather than ad hoc CLI timings.

```bash
cdt \
  --vertices-per-slice 8 \
  --timeslices 25 \
  --steps 10000 \
  --measurement-frequency 100 \
  --simulate
```

## Troubleshooting

`cdt: command not found`

: Install with `cargo install causal-triangulations`, ensure `~/.cargo/bin` is on `PATH`, or use `./target/release/cdt` from a local clone.

Parameter validation errors

: Check minimum topology requirements: open-boundary runs need at least 4 vertices per slice, toroidal runs need at least 3 vertices per slice and at least
  3 time slices. `--dimension` must be `2`.

Unexpected volume growth or shrinkage

: Volume fixing is disabled by default. Adjust `--cosmological-constant`, reduce the run length, or start from a smaller initial volume while tuning.
  For toroidal 1+1 runs, paired `--target-triangles` and `--volume-fixing-strength` options enable a quadratic soft bias; volume still fluctuates.
  See the [ensemble and evidence limits](scientific-basis.md) before interpreting either mode statistically.

Slow runs

: Use a release binary, reduce `--vertices-per-slice`, reduce `--timeslices`, increase `--measurement-frequency`, or use the Criterion benchmarks to isolate
  the bottleneck.
