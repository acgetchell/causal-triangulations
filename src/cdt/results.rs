#![forbid(unsafe_code)]

//! Simulation result containers and post-simulation summaries.
//!
//! This module owns measurement records, complete simulation outputs, and
//! convenience analysis methods that summarize recorded measurements or inspect
//! the final triangulation state.

use crate::cdt::action::ActionConfig;
use crate::cdt::ergodic_moves::{MoveStatistics, MoveType};
use crate::cdt::metropolis::{
    ChainId, MetropolisConfig, MonteCarloStep, MonteCarloStepOutcome, ProposalStatistics, Trace,
    TraceError, TraceRecord, TraceStepOutcome,
    checkpoint::{chain_counters, checkpoint_resume_failed},
    helpers::{
        action_delta_matches, actions_match, expected_measurement_count, expected_measurement_step,
    },
    telemetry::MonteCarloStepOutcomeWire,
};
use crate::cdt::observables::{
    SpatialLoopError, estimate_all_scale_effective_hausdorff_slope,
    estimate_short_time_effective_spectral_dimension, loop_lengths_from_validated_slices,
};
use crate::cdt::triangulation::{CdtSimplexCounts, CdtTriangulation2D, SlabTriangleProfile};
use crate::config::{CdtConfig, CdtTopology, ValidatedCdtConfig};
use crate::errors::{
    CdtError, CdtResult, CdtValidationCheck, CdtValidationFailure, CheckpointMoveCounter,
    CheckpointResumeFailure, MeasurementCountField, OutputFormat, OutputPreparationStage,
    OutputWriteStage, ProposalTelemetryCounter, ScalarTraceField, SimplexCountField,
};
use crate::geometry::backends::delaunay::DelaunayMeshExport;
use crate::geometry::traits::TriangulationQuery;
use crate::util::usize_to_f64;
use la_stack::{BigInt, BigRational, Interval};
use num_traits::ToPrimitive;
use serde::{Deserialize, Deserializer, Serialize, de::Error as DeError};
use serde_json::to_writer_pretty;
use std::fmt::Display;
use std::fs::{File, create_dir_all};
use std::io::{BufWriter, Write};
use std::iter::FusedIterator;
use std::num::{NonZeroU32, NonZeroU64, NonZeroUsize};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

/// Scalar measurement data collected during simulation.
///
/// Use [`Self::new`] and builder-style methods such as
/// [`Self::try_with_slab_triangle_profile`] rather than struct literals outside this
/// crate; additional measurement fields may be added over time. Simplex counts
/// are stored as [`NonZeroU32`] so serialized results cannot represent an empty
/// measured triangulation. Use [`NonZeroU32::get`] when raw `u32` counts are
/// needed for reporting or arithmetic.
#[derive(Debug, Clone, Serialize)]
#[non_exhaustive]
pub struct Measurement {
    /// Monte Carlo step when measurement was taken.
    step: u32,
    /// Current action value.
    action: f64,
    /// Nonzero number of vertices.
    vertices: NonZeroU32,
    /// Nonzero number of edges.
    edges: NonZeroU32,
    /// Nonzero number of triangles.
    triangles: NonZeroU32,
    /// Per-slice triangle counts `N₂(t)` from
    /// [`CdtTriangulation::slab_triangle_profile`](crate::cdt::triangulation::CdtTriangulation::slab_triangle_profile).
    ///
    /// Entry `t` counts classifiable CDT triangles assigned to time slab `t`;
    /// the vector is empty when the measured triangulation has no current
    /// foliation.
    slab_triangle_profile: SlabTriangleProfile,
    /// Cadence-aligned S¹ loop lengths; absent for open or unfoliated data.
    #[serde(skip_serializing_if = "Option::is_none")]
    spatial_loop_lengths: Option<Arc<[u32]>>,
    /// Physical action, before the optional total-volume bias.
    physical_action: f64,
    /// Explicit quadratic total-volume bias, in action units.
    fixing_action: f64,
}

/// Event reconstructed from canonical CDT result or checkpoint telemetry.
///
/// Complete histories are exposed lazily by
/// [`SimulationResultsBackend::simulation_history`] and
/// [`CdtMcmcCheckpoint::simulation_history`](crate::cdt::metropolis::CdtMcmcCheckpoint::simulation_history).
/// Events are derived from creation metadata, step telemetry, and measurement
/// telemetry rather than stored as a duplicate log.
///
/// # Examples
///
/// ```
/// use causal_triangulations::prelude::simulation::{MoveType, SimulationEvent};
/// use std::assert_matches;
///
/// let event = SimulationEvent::MoveAttempted {
///     move_type: MoveType::Move13Add,
///     step: 7,
/// };
///
/// assert_matches!(
///     event,
///     SimulationEvent::MoveAttempted {
///         move_type: MoveType::Move13Add,
///         step: 7,
///     }
/// );
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SimulationEvent {
    /// Triangulation creation event.
    Created {
        /// Initial number of vertices.
        vertex_count: usize,
        /// Number of time slices.
        time_slices: u32,
    },
    /// Ergodic move proposal event.
    MoveAttempted {
        /// Type of move attempted.
        move_type: MoveType,
        /// Simulation step number.
        step: u64,
    },
    /// Accepted ergodic move event.
    MoveAccepted {
        /// Type of move accepted.
        move_type: MoveType,
        /// Simulation step number.
        step: u64,
        /// Change in action from this move.
        action_change: f64,
    },
    /// Observable measurement event.
    MeasurementTaken {
        /// Simulation step number.
        step: u64,
        /// Action value measured.
        action: f64,
    },
}

/// Lazy chronological view of simulation events reconstructed from canonical telemetry.
///
/// The iterator yields the triangulation creation event, an optional step-0
/// measurement, and then each attempted move, accepted move, and scheduled
/// measurement in step order. It borrows result or checkpoint storage and does
/// not allocate or duplicate the serialized step and measurement streams.
#[derive(Debug, Clone)]
pub struct SimulationHistory<'a> {
    initial_vertex_count: usize,
    time_slices: u32,
    steps: &'a [MonteCarloStep],
    measurements: &'a [Measurement],
    step_index: usize,
    measurement_index: usize,
    phase: SimulationHistoryPhase,
    remaining: usize,
}

#[derive(Debug, Clone, Copy)]
enum SimulationHistoryPhase {
    Created,
    InitialMeasurement,
    Attempted,
    Accepted,
    StepMeasurements,
    Finished,
}

impl<'a> SimulationHistory<'a> {
    /// Creates a borrowed event view over validated trajectory telemetry.
    pub(crate) fn new(
        triangulation: &CdtTriangulation2D,
        steps: &'a [MonteCarloStep],
        measurements: &'a [Measurement],
    ) -> Self {
        let mut measurement_index = usize::from(
            measurements
                .first()
                .is_some_and(|measurement| measurement.step() == 0),
        );
        let mut reachable_measurements = measurement_index;
        for step in steps {
            if measurements
                .get(measurement_index)
                .is_some_and(|measurement| measurement.step() == step.step().get())
            {
                measurement_index += 1;
                reachable_measurements += 1;
            }
        }
        let remaining = 1
            + reachable_measurements
            + steps.len()
            + steps.iter().filter(|step| step.accepted()).count();
        Self {
            initial_vertex_count: triangulation.metadata().initial_vertex_count(),
            time_slices: triangulation.time_slices().get(),
            steps,
            measurements,
            step_index: 0,
            measurement_index: 0,
            phase: SimulationHistoryPhase::Created,
            remaining,
        }
    }

    const fn yielded(&mut self, event: SimulationEvent) -> SimulationEvent {
        self.remaining -= 1;
        event
    }
}

impl Iterator for SimulationHistory<'_> {
    type Item = SimulationEvent;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            match self.phase {
                SimulationHistoryPhase::Created => {
                    self.phase = SimulationHistoryPhase::InitialMeasurement;
                    return Some(self.yielded(SimulationEvent::Created {
                        vertex_count: self.initial_vertex_count,
                        time_slices: self.time_slices,
                    }));
                }
                SimulationHistoryPhase::InitialMeasurement => {
                    self.phase = SimulationHistoryPhase::Attempted;
                    if let Some(measurement) = self.measurements.get(self.measurement_index)
                        && measurement.step() == 0
                    {
                        self.measurement_index += 1;
                        return Some(self.yielded(SimulationEvent::MeasurementTaken {
                            step: 0,
                            action: measurement.action(),
                        }));
                    }
                }
                SimulationHistoryPhase::Attempted => {
                    let Some(step) = self.steps.get(self.step_index) else {
                        self.phase = SimulationHistoryPhase::Finished;
                        continue;
                    };
                    self.phase = SimulationHistoryPhase::Accepted;
                    return Some(self.yielded(SimulationEvent::MoveAttempted {
                        move_type: step.move_type(),
                        step: u64::from(step.step().get()),
                    }));
                }
                SimulationHistoryPhase::Accepted => {
                    let step = &self.steps[self.step_index];
                    self.phase = SimulationHistoryPhase::StepMeasurements;
                    if step.accepted() {
                        return Some(self.yielded(SimulationEvent::MoveAccepted {
                            move_type: step.move_type(),
                            step: u64::from(step.step().get()),
                            action_change:
                                step.action_after().unwrap_or_else(|| step.action_before())
                                    - step.action_before(),
                        }));
                    }
                }
                SimulationHistoryPhase::StepMeasurements => {
                    let step = self.steps[self.step_index].step().get();
                    if let Some(measurement) = self.measurements.get(self.measurement_index)
                        && measurement.step() == step
                    {
                        self.measurement_index += 1;
                        return Some(self.yielded(SimulationEvent::MeasurementTaken {
                            step: u64::from(step),
                            action: measurement.action(),
                        }));
                    }
                    self.step_index += 1;
                    self.phase = SimulationHistoryPhase::Attempted;
                }
                SimulationHistoryPhase::Finished => return None,
            }
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl ExactSizeIterator for SimulationHistory<'_> {}
impl FusedIterator for SimulationHistory<'_> {}

/// Base observable columns emitted by [`SimulationResultsBackend::scalar_trace`].
const SCALAR_TRACE_BASE_OBSERVABLES: [&str; 13] = [
    "action",
    "vertices",
    "edges",
    "triangles",
    "move_family",
    "delta_action",
    "delta_action_present",
    "action_before",
    "action_after",
    "action_after_present",
    "seed_low_u32",
    "seed_high_u32",
    "seed_present",
];

/// Single-chain identifier used by CDT result exports.
const CDT_TRACE_CHAIN_ID: ChainId = ChainId::new(0);

/// A rectangular scalar trace row captured from the upstream planned-step outcome.
#[derive(Debug, Clone)]
pub(crate) struct CdtScalarTraceRow {
    step: NonZeroU32,
    payload: MonteCarloStepOutcome,
    log_prob: f64,
    action: f64,
    vertices: NonZeroU32,
    edges: NonZeroU32,
    triangles: NonZeroU32,
    move_type: MoveType,
    action_before: f64,
    seed: Option<u64>,
    /// Step-0 profile retained independently of the initial measurement.
    initial_slab_triangle_profile: Option<Vec<u32>>,
    slab_triangle_profile: SlabTriangleProfile,
}

/// One durable transition. The profile is present on the first row and whenever it changes.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TrajectoryRecord<P, O = MonteCarloStepOutcomeWire> {
    step: u32,
    move_type: MoveType,
    action_before: f64,
    outcome: O,
    vertices: u32,
    edges: u32,
    triangles: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    initial_slab_triangle_profile: Option<P>,
    #[serde(skip_serializing_if = "Option::is_none")]
    slab_triangle_profile: Option<P>,
}

pub(crate) fn serialize_trajectory<S: serde::Serializer>(
    rows: &[CdtScalarTraceRow],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let mut previous: Option<&[u32]> = None;
    serializer.collect_seq(rows.iter().map(|row| {
        let profile = row.slab_triangle_profile.as_slice();
        let changed =
            previous.is_none_or(|previous| !std::ptr::eq(previous, profile) && previous != profile);
        previous = Some(profile);
        TrajectoryRecord {
            step: row.step.get(),
            move_type: row.move_type,
            action_before: row.action_before,
            outcome: row.payload,
            vertices: row.vertices.get(),
            edges: row.edges.get(),
            triangles: row.triangles.get(),
            initial_slab_triangle_profile: row.initial_slab_triangle_profile.as_deref(),
            slab_triangle_profile: changed.then_some(profile),
        }
    }))
}

pub(crate) fn restore_trajectory(
    records: Vec<TrajectoryRecord<Vec<u32>>>,
    config: &MetropolisConfig,
) -> CdtResult<Vec<CdtScalarTraceRow>> {
    let mut previous = None;
    records
        .into_iter()
        .enumerate()
        .map(|(index, wire)| {
            let step = NonZeroU32::new(wire.step).ok_or_else(|| {
                checkpoint_resume_failed(CheckpointResumeFailure::ScalarTraceStepZero {
                    actual: wire.step,
                })
            })?;
            let vertices =
                nonzero_scalar_trace_count(MeasurementCountField::Vertices, wire.vertices)?;
            let edges = nonzero_scalar_trace_count(MeasurementCountField::Edges, wire.edges)?;
            let triangles =
                nonzero_scalar_trace_count(MeasurementCountField::Triangles, wire.triangles)?;
            if index != 0 && wire.initial_slab_triangle_profile.is_some() {
                return Err(checkpoint_resume_failed(
                    CheckpointResumeFailure::UnexpectedInitialProfile { step: step.get() },
                ));
            }
            if let Some(counts) = wire.slab_triangle_profile {
                previous = Some(SlabTriangleProfile::try_new(counts)?);
            }
            let profile = previous.as_ref().ok_or_else(|| {
                checkpoint_resume_failed(CheckpointResumeFailure::MissingFirstSlabProfile)
            })?;
            if profile.total() > u64::from(triangles.get()) {
                return Err(checkpoint_resume_failed(
                    CheckpointResumeFailure::ScalarTraceSlabTriangleProfileExceedsTriangles {
                        step: step.get(),
                        profile_total: profile.total(),
                        triangles: u64::from(triangles.get()),
                    },
                ));
            }
            let payload = MonteCarloStepOutcome::from_wire(step, wire.action_before, wire.outcome)?;
            let action = payload.action_after().unwrap_or(wire.action_before);
            let row = CdtScalarTraceRow {
                step,
                payload,
                log_prob: -action / config.temperature(),
                action,
                vertices,
                edges,
                triangles,
                move_type: wire.move_type,
                action_before: wire.action_before,
                seed: config.seed(),
                initial_slab_triangle_profile: wire.initial_slab_triangle_profile,
                slab_triangle_profile: profile.clone(),
            };
            validate_scalar_trace_finite_fields(&row)?;
            Ok(row)
        })
        .collect()
}

impl CdtScalarTraceRow {
    /// Restores the checked public step view from the single persisted transition.
    pub(crate) fn to_step(&self) -> CdtResult<MonteCarloStep> {
        MonteCarloStep::new(self.step, self.move_type, self.action_before, self.payload)
    }
    /// Captures geometry and diagnostics for an already checked transition.
    pub(crate) fn capture(
        transition: &MonteCarloStep,
        log_prob: f64,
        action: f64,
        triangulation: &CdtTriangulation2D,
        seed: Option<u64>,
    ) -> CdtResult<Self> {
        let counts = triangulation.simplex_counts()?;
        let step = transition.step();
        let payload = *transition.outcome();
        let action_before = transition.action_before();
        let move_type = transition.move_type();
        let row = Self {
            step,
            payload,
            log_prob,
            action,
            vertices: nonzero_usize_measurement_count(
                MeasurementCountField::Vertices,
                counts.vertex_count(),
            )?,
            edges: nonzero_usize_measurement_count(
                MeasurementCountField::Edges,
                counts.edge_count(),
            )?,
            triangles: nonzero_usize_measurement_count(
                MeasurementCountField::Triangles,
                counts.triangle_count(),
            )?,
            move_type,
            action_before,
            seed,
            initial_slab_triangle_profile: None,
            slab_triangle_profile: triangulation.slab_triangle_profile_snapshot()?,
        };
        validate_scalar_trace_finite_fields(&row)?;
        Ok(row)
    }

    /// Retains the trusted pre-sampling profile on the first trace row.
    pub(crate) fn with_initial_slab_triangle_profile(
        mut self,
        initial_slab_triangle_profile: Vec<u32>,
    ) -> Self {
        self.initial_slab_triangle_profile = Some(initial_slab_triangle_profile);
        self
    }

    /// Converts the stored CDT outcome into the upstream trace outcome.
    fn outcome(&self) -> TraceStepOutcome {
        self.payload.sampler_outcome().into()
    }

    /// Returns observable values in scalar trace observable order.
    fn observable_values(
        &self,
        slab_triangle_profile_len: usize,
        action_config: &ActionConfig,
    ) -> Vec<f64> {
        let (seed_low, seed_high, seed_present) = seed_observables(self.seed);
        let delta_action = self.payload.delta_action();
        let action_after = self.payload.action_after();
        let mut values =
            Vec::with_capacity(SCALAR_TRACE_BASE_OBSERVABLES.len() + slab_triangle_profile_len + 2);
        values.extend([
            self.action,
            f64::from(self.vertices.get()),
            f64::from(self.edges.get()),
            f64::from(self.triangles.get()),
            f64::from(move_type_code(self.move_type)),
            delta_action.unwrap_or(0.0),
            option_presence(delta_action),
            self.action_before,
            action_after.unwrap_or(0.0),
            option_presence(action_after),
            seed_low,
            seed_high,
            seed_present,
        ]);
        values.extend((0..slab_triangle_profile_len).map(|index| {
            self.slab_triangle_profile
                .get(index)
                .map_or(0.0, |&volume| f64::from(volume))
        }));
        values.push(action_config.physical_action(
            self.vertices.get() as usize,
            self.edges.get() as usize,
            self.triangles.get() as usize,
        ));
        values.push(action_config.fixing_action(self.triangles.get() as usize));
        values
    }
}

impl Measurement {
    /// Returns circular spatial loop lengths, distinct from slab-triangle counts.
    #[must_use]
    pub fn spatial_loop_lengths(&self) -> Option<&[u32]> {
        self.spatial_loop_lengths.as_deref()
    }

    /// Returns the physical action in the same units as the combined action.
    #[must_use]
    pub const fn physical_action(&self) -> f64 {
        self.physical_action
    }

    /// Returns the explicit fixing bias in action units.
    #[must_use]
    pub const fn fixing_action(&self) -> f64 {
        self.fixing_action
    }

    /// Attaches independently inspectable physical and fixing action terms.
    ///
    /// # Errors
    /// Rejects nonfinite terms, a negative bias, or disagreement with combined action.
    pub fn try_with_action_components(mut self, physical: f64, fixing: f64) -> CdtResult<Self> {
        if physical.is_finite() && fixing == 0.0 && !actions_match(self.action, physical) {
            return Err(checkpoint_resume_failed(
                CheckpointResumeFailure::MeasurementActionStateMismatch {
                    step: self.step,
                    actual: self.action,
                    expected: physical,
                },
            ));
        }
        if !physical.is_finite()
            || !fixing.is_finite()
            || fixing < 0.0
            || !actions_match(self.action, physical + fixing)
        {
            return Err(CdtError::InvalidMeasurementActionComponents {
                step: self.step,
                physical,
                fixing,
                combined: self.action,
            });
        }
        self.physical_action = physical;
        self.fixing_action = fixing;
        Ok(self)
    }

    /// Attaches a closed periodic 1+1 spatial-loop profile.
    ///
    /// # Errors
    /// Rejects slices shorter than three or a violation of `2 sum(l_t) = N2`.
    pub fn try_with_spatial_loop_lengths(self, profile: Vec<u32>) -> CdtResult<Self> {
        self.try_with_optional_loop_lengths(Some(Arc::from(profile)))
    }

    /// Parses optional compact profile storage without trusting its count identity.
    fn try_with_optional_loop_lengths(mut self, profile: Option<Arc<[u32]>>) -> CdtResult<Self> {
        if let Some(profile) = &profile {
            let total = profile
                .iter()
                .try_fold(0u64, |total, &length| total.checked_add(u64::from(length)));
            if profile.len() < 3
                || profile.iter().any(|&length| length < 3)
                || total.and_then(|total| total.checked_mul(2))
                    != Some(u64::from(self.triangles.get()))
            {
                return Err(SpatialLoopError::InvalidProfile {
                    profile: profile.to_vec(),
                    triangles: self.triangles.get(),
                }
                .into());
            }
        }
        self.spatial_loop_lengths = profile;
        Ok(self)
    }

    /// Captures action components and trusted ring lengths, reusing unchanged snapshots.
    pub(crate) fn with_state_observables(
        self,
        config: &ActionConfig,
        triangulation: &CdtTriangulation2D,
        previous: Option<&Self>,
    ) -> CdtResult<Self> {
        let physical = if config.volume_fixing().is_some() {
            config.physical_action(
                triangulation.vertex_count(),
                triangulation.edge_count(),
                triangulation.face_count(),
            )
        } else {
            // Bare telemetry forwards the accepted action. The owning result
            // boundary checks it against geometry, preserving error priority.
            self.action
        };
        let measurement = self.try_with_action_components(
            physical,
            config.fixing_action(triangulation.face_count()),
        )?;
        if triangulation.metadata().topology() != CdtTopology::Toroidal
            || !triangulation.has_foliation()
        {
            return Ok(measurement);
        }
        let previous = previous.and_then(|measurement| measurement.spatial_loop_lengths.as_ref());
        let profile = match previous.filter(|profile| {
            profile.len() == triangulation.slice_sizes().len()
                && profile
                    .iter()
                    .zip(triangulation.slice_sizes())
                    .all(|(&left, &right)| usize::try_from(left) == Ok(right))
        }) {
            Some(profile) => Arc::clone(profile),
            None => Arc::from(loop_lengths_from_validated_slices(triangulation)?),
        };
        measurement.try_with_optional_loop_lengths(Some(profile))
    }
    /// Creates a measurement with an empty slab-triangle profile from validated counts.
    ///
    /// This constructor records scalar simulation counts. Attach per-slice
    /// slab-triangle data with [`Self::try_with_slab_triangle_profile`] when the measured
    /// triangulation has a foliation.
    ///
    /// Use [`Self::try_new`] when converting raw counts from serialized data,
    /// test fixtures, or other boundary inputs.
    ///
    /// # Errors
    ///
    /// Returns [`CdtError::InvalidMeasurementAction`] when `action` is not finite.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::simulation::Measurement;
    /// use std::num::NonZeroU32;
    ///
    /// let unit_count = NonZeroU32::MIN;
    /// let measurement = Measurement::new(10, -12.5, unit_count, unit_count, unit_count)?;
    /// assert_eq!(measurement.step(), 10);
    /// assert_eq!(measurement.vertices().get(), 1);
    /// assert!(measurement.slab_triangle_profile().is_empty());
    /// # Ok::<(), causal_triangulations::prelude::errors::CdtError>(())
    /// ```
    pub fn new(
        step: u32,
        action: f64,
        vertices: NonZeroU32,
        edges: NonZeroU32,
        triangles: NonZeroU32,
    ) -> CdtResult<Self> {
        validate_measurement_action(step, action)?;
        Ok(Self {
            step,
            action,
            vertices,
            edges,
            triangles,
            slab_triangle_profile: SlabTriangleProfile::default(),
            spatial_loop_lengths: None,
            physical_action: action,
            fixing_action: 0.0,
        })
    }

    /// Creates a measurement from raw scalar counts.
    ///
    /// # Errors
    ///
    /// Returns [`CdtError::InvalidMeasurementCount`] when any count is zero, or
    /// [`CdtError::InvalidMeasurementAction`] when `action` is not finite.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::simulation::Measurement;
    ///
    /// let measurement = Measurement::try_new(10, -12.5, 64, 180, 117)?;
    /// assert_eq!(measurement.vertices().get(), 64);
    /// # Ok::<(), causal_triangulations::prelude::errors::CdtError>(())
    /// ```
    pub fn try_new(
        step: u32,
        action: f64,
        vertices: u32,
        edges: u32,
        triangles: u32,
    ) -> CdtResult<Self> {
        Self::new(
            step,
            action,
            nonzero_measurement_count(MeasurementCountField::Vertices, vertices)?,
            nonzero_measurement_count(MeasurementCountField::Edges, edges)?,
            nonzero_measurement_count(MeasurementCountField::Triangles, triangles)?,
        )
    }

    /// Creates a measurement from a validated CDT simplex-count snapshot.
    ///
    /// # Errors
    ///
    /// Returns [`CdtError::MeasurementCountOverflow`] when any live count exceeds
    /// `u32::MAX`, or [`CdtError::InvalidMeasurementAction`] when `action` is not
    /// finite.
    pub(crate) fn try_from_simplex_counts(
        step: u32,
        action: f64,
        counts: CdtSimplexCounts,
    ) -> CdtResult<Self> {
        Self::new(
            step,
            action,
            nonzero_usize_measurement_count(
                MeasurementCountField::Vertices,
                counts.vertex_count(),
            )?,
            nonzero_usize_measurement_count(MeasurementCountField::Edges, counts.edge_count())?,
            nonzero_usize_measurement_count(
                MeasurementCountField::Triangles,
                counts.triangle_count(),
            )?,
        )
    }

    /// Returns the Monte Carlo step when this measurement was taken.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::simulation::Measurement;
    ///
    /// let measurement = Measurement::try_new(10, -12.5, 64, 180, 117)?;
    /// assert_eq!(measurement.step(), 10);
    /// # Ok::<(), causal_triangulations::prelude::errors::CdtError>(())
    /// ```
    #[must_use]
    pub const fn step(&self) -> u32 {
        self.step
    }

    /// Returns the finite action value recorded at this measurement.
    ///
    /// # Examples
    ///
    /// ```
    /// use approx::assert_relative_eq;
    /// use causal_triangulations::prelude::simulation::Measurement;
    ///
    /// let measurement = Measurement::try_new(10, -12.5, 64, 180, 117)?;
    /// assert_relative_eq!(measurement.action(), -12.5);
    /// # Ok::<(), causal_triangulations::prelude::errors::CdtError>(())
    /// ```
    #[must_use]
    pub const fn action(&self) -> f64 {
        self.action
    }

    /// Returns the nonzero vertex count.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::simulation::Measurement;
    ///
    /// let measurement = Measurement::try_new(10, -12.5, 64, 180, 117)?;
    /// assert_eq!(measurement.vertices().get(), 64);
    /// # Ok::<(), causal_triangulations::prelude::errors::CdtError>(())
    /// ```
    #[must_use]
    pub const fn vertices(&self) -> NonZeroU32 {
        self.vertices
    }

    /// Returns the nonzero edge count.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::simulation::Measurement;
    ///
    /// let measurement = Measurement::try_new(10, -12.5, 64, 180, 117)?;
    /// assert_eq!(measurement.edges().get(), 180);
    /// # Ok::<(), causal_triangulations::prelude::errors::CdtError>(())
    /// ```
    #[must_use]
    pub const fn edges(&self) -> NonZeroU32 {
        self.edges
    }

    /// Returns the nonzero triangle count.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::simulation::Measurement;
    ///
    /// let measurement = Measurement::try_new(10, -12.5, 64, 180, 117)?;
    /// assert_eq!(measurement.triangles().get(), 117);
    /// # Ok::<(), causal_triangulations::prelude::errors::CdtError>(())
    /// ```
    #[must_use]
    pub const fn triangles(&self) -> NonZeroU32 {
        self.triangles
    }

    /// Returns per-slice triangle counts `N₂(t)` by time slab.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::simulation::Measurement;
    ///
    /// let measurement =
    ///     Measurement::try_new(10, -12.5, 64, 180, 117)?.try_with_slab_triangle_profile(vec![39, 39, 39])?;
    /// assert_eq!(measurement.slab_triangle_profile(), &[39, 39, 39]);
    /// # Ok::<(), causal_triangulations::prelude::errors::CdtError>(())
    /// ```
    #[must_use]
    pub fn slab_triangle_profile(&self) -> &[u32] {
        &self.slab_triangle_profile
    }

    /// Returns this measurement with a validated per-slab triangle profile attached.
    ///
    /// The profile entries are triangle counts `N₂(t)` by time slab, matching
    /// [`CdtTriangulation::slab_triangle_profile`](crate::cdt::triangulation::CdtTriangulation::slab_triangle_profile).
    /// An empty profile represents a measurement whose triangulation has no
    /// current foliation. Non-empty profiles may include zero-count slices, but
    /// their total must not exceed [`Self::triangles`].
    ///
    /// # Errors
    ///
    /// Returns [`CdtError::InvalidMeasurementSlabTriangleProfile`] when the profile
    /// total exceeds this measurement's stored triangle count, or
    /// [`CdtError::SlabTriangleProfileTotalOverflow`] if the sum exceeds `u64::MAX`.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::simulation::Measurement;
    ///
    /// let measurement =
    ///     Measurement::try_new(20, -10.0, 12, 26, 12)?.try_with_slab_triangle_profile(vec![6, 6, 0])?;
    /// assert_eq!(measurement.slab_triangle_profile(), &[6, 6, 0]);
    /// # Ok::<(), causal_triangulations::prelude::errors::CdtError>(())
    /// ```
    pub fn try_with_slab_triangle_profile(
        self,
        slab_triangle_profile: Vec<u32>,
    ) -> CdtResult<Self> {
        self.try_with_profile_snapshot(SlabTriangleProfile::try_new(slab_triangle_profile)?)
    }

    /// Shares a checked profile and verifies its cached total against this measurement.
    pub(crate) fn try_with_profile_snapshot(
        mut self,
        slab_triangle_profile: SlabTriangleProfile,
    ) -> CdtResult<Self> {
        let profile_total = slab_triangle_profile.total();
        if profile_total > u64::from(self.triangles.get()) {
            return Err(CdtError::InvalidMeasurementSlabTriangleProfile {
                step: self.step,
                profile_total,
                triangles: self.triangles.get(),
            });
        }
        self.slab_triangle_profile = slab_triangle_profile;
        Ok(self)
    }
}

/// Raw measurement shape used only while deserializing result and checkpoint payloads.
///
/// Serialized measurements stay JSON-numeric for compatibility with analysis
/// tools, while conversion through [`Measurement::try_new`] and
/// [`Measurement::try_with_slab_triangle_profile`] rejects zero counts, non-finite
/// actions, and impossible slab-triangle-profile totals before the public
/// [`Measurement`] stores them.
#[derive(Deserialize)]
pub(crate) struct MeasurementWire {
    step: u32,
    action: f64,
    vertices: u32,
    edges: u32,
    triangles: u32,
    slab_triangle_profile: Vec<u32>,
    #[serde(default)]
    spatial_loop_lengths: Option<Vec<u32>>,
    #[serde(default)]
    physical_action: Option<f64>,
    #[serde(default)]
    fixing_action: f64,
}

impl TryFrom<MeasurementWire> for Measurement {
    type Error = CdtError;

    fn try_from(wire: MeasurementWire) -> Result<Self, Self::Error> {
        Self::try_new(
            wire.step,
            wire.action,
            wire.vertices,
            wire.edges,
            wire.triangles,
        )?
        .try_with_slab_triangle_profile(wire.slab_triangle_profile)?
        .try_with_action_components(
            wire.physical_action.unwrap_or(wire.action),
            wire.fixing_action,
        )?
        .try_with_optional_loop_lengths(wire.spatial_loop_lengths.map(Arc::from))
    }
}

impl<'de> Deserialize<'de> for Measurement {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        MeasurementWire::deserialize(deserializer)?
            .try_into()
            .map_err(DeError::custom)
    }
}

/// Parses a raw measurement count into its nonzero domain type.
///
fn nonzero_measurement_count(field: MeasurementCountField, value: u32) -> CdtResult<NonZeroU32> {
    NonZeroU32::new(value).ok_or(CdtError::InvalidMeasurementCount {
        field,
        provided_value: value,
    })
}

/// Parses a raw scalar trace count into its nonzero domain type.
fn nonzero_scalar_trace_count(field: MeasurementCountField, value: u32) -> CdtResult<NonZeroU32> {
    NonZeroU32::new(value).ok_or(CdtError::InvalidScalarTraceCount {
        field,
        provided_value: value,
    })
}

/// Rejects scalar trace profiles that cannot fit the stored triangle count.
fn validate_scalar_trace_slab_triangle_profile(
    step: NonZeroU32,
    triangles: NonZeroU64,
    slab_triangle_profile: &[u32],
) -> CdtResult<()> {
    let Some(profile_total) = slab_triangle_profile_total(slab_triangle_profile) else {
        return Ok(());
    };
    if profile_total > triangles.get() {
        return Err(checkpoint_resume_failed(
            CheckpointResumeFailure::ScalarTraceSlabTriangleProfileExceedsTriangles {
                step: step.get(),
                profile_total,
                triangles: triangles.get(),
            },
        ));
    }
    Ok(())
}

/// Widens a reconstructed nonzero simplex count without discarding its proof.
fn scalar_trace_triangle_count(triangles: NonZeroUsize) -> CdtResult<NonZeroU64> {
    NonZeroU64::try_from(triangles).map_err(|_| {
        checkpoint_resume_failed(CheckpointResumeFailure::ScalarTraceTriangleCountOverflow {
            triangles: triangles.get(),
        })
    })
}

/// Sums non-empty slab-triangle profiles in a wider type.
fn slab_triangle_profile_total(slab_triangle_profile: &[u32]) -> Option<u64> {
    if slab_triangle_profile.is_empty() {
        return None;
    }
    Some(
        slab_triangle_profile
            .iter()
            .map(|&volume| u64::from(volume))
            .sum(),
    )
}

fn nonzero_usize_measurement_count(
    field: MeasurementCountField,
    value: usize,
) -> CdtResult<NonZeroU32> {
    let value = u32::try_from(value).map_err(|_| CdtError::MeasurementCountOverflow {
        field,
        provided_value: value,
        max: u32::MAX,
    })?;
    nonzero_measurement_count(field, value)
}

/// Checks that a measurement action is finite before storage.
const fn validate_measurement_action(step: u32, action: f64) -> CdtResult<()> {
    if action.is_finite() {
        Ok(())
    } else {
        Err(CdtError::InvalidMeasurementAction {
            step,
            provided_value: action,
        })
    }
}

/// Complete output from a Metropolis-Hastings CDT simulation.
///
/// Values are produced by [`MetropolisAlgorithm::run`](crate::cdt::metropolis::MetropolisAlgorithm::run)
/// and include raw Monte Carlo steps, recorded measurements, final geometry,
/// and convenience methods for common post-simulation summaries.
///
/// Serde serialization preserves the complete result object, including the
/// final triangulation checkpoint. Use [`Self::write_summary_json`] when you
/// want an analysis-friendly JSON report with configuration, aggregate
/// statistics, step telemetry, and measurements. Deserialization validates the
/// proposal-kernel tag, configuration, action parameters, and final evolved-CDT triangulation
/// invariants, mapping any validation failure into the serde deserializer error.
#[derive(Debug, Serialize)]
pub struct SimulationResultsBackend {
    /// The sampling semantics that produced this trajectory.
    proposal_kernel: EmbeddedProposalKernel,
    /// Configuration used for the simulation
    config: MetropolisConfig,
    /// Action configuration used
    action_config: ActionConfig,
    /// Metropolis-level ergodic move statistics
    move_stats: MoveStatistics,
    /// Concrete proposal-kernel telemetry
    proposal_stats: ProposalStatistics,
    /// Indexed public projection of the persisted trajectory.
    #[serde(skip)]
    steps: Vec<MonteCarloStep>,
    /// Measurements taken during simulation
    measurements: Vec<Measurement>,
    /// Upstream-compatible scalar trace rows for completed Metropolis steps
    #[serde(serialize_with = "serialize_trajectory")]
    scalar_trace_rows: Vec<CdtScalarTraceRow>,
    /// Total simulation time
    elapsed_time: Duration,
    /// Final triangulation state
    triangulation: CdtTriangulation2D,
}

/// Distinguishes endpoint-scored results from older, untagged trajectories.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum EmbeddedProposalKernel {
    MarginalEndpoint,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SimulationResultsBackendWire {
    #[serde(rename = "proposal_kernel")]
    _proposal_kernel: EmbeddedProposalKernel,
    config: MetropolisConfig,
    action_config: ActionConfig,
    move_stats: MoveStatistics,
    proposal_stats: ProposalStatistics,
    measurements: Vec<Measurement>,
    scalar_trace_rows: Vec<TrajectoryRecord<Vec<u32>>>,
    elapsed_time: Duration,
    triangulation: CdtTriangulation2D,
}

/// Validated components for constructing a simulation result snapshot.
pub(crate) struct SimulationResultsParts {
    config: MetropolisConfig,
    action_config: ActionConfig,
    move_stats: MoveStatistics,
    proposal_stats: ProposalStatistics,
    steps: Vec<MonteCarloStep>,
    measurements: Vec<Measurement>,
    scalar_trace_rows: Vec<CdtScalarTraceRow>,
    elapsed_time: Duration,
    triangulation: CdtTriangulation2D,
}

impl SimulationResultsParts {
    /// Parses raw result components into a validated result-parts proof.
    #[expect(
        clippy::too_many_arguments,
        reason = "result snapshots are assembled from independent telemetry streams"
    )]
    pub(crate) fn new(
        config: MetropolisConfig,
        action_config: ActionConfig,
        move_stats: MoveStatistics,
        proposal_stats: ProposalStatistics,
        steps: Vec<MonteCarloStep>,
        measurements: Vec<Measurement>,
        scalar_trace_rows: Vec<CdtScalarTraceRow>,
        elapsed_time: Duration,
        triangulation: CdtTriangulation2D,
    ) -> CdtResult<Self> {
        triangulation.validate_supported_state()?;
        validate_result_telemetry(
            &config,
            &action_config,
            &move_stats,
            &proposal_stats,
            &steps,
            &measurements,
            &scalar_trace_rows,
            &triangulation,
        )?;
        Ok(Self {
            config,
            action_config,
            move_stats,
            proposal_stats,
            steps,
            measurements,
            scalar_trace_rows,
            elapsed_time,
            triangulation,
        })
    }
}

impl TryFrom<SimulationResultsBackendWire> for SimulationResultsBackend {
    type Error = CdtError;

    fn try_from(wire: SimulationResultsBackendWire) -> Result<Self, Self::Error> {
        let rows = restore_trajectory(wire.scalar_trace_rows, &wire.config)?;
        let mut results = Self::new(
            wire.config,
            wire.action_config,
            wire.move_stats,
            wire.proposal_stats,
            rows.iter()
                .map(CdtScalarTraceRow::to_step)
                .collect::<CdtResult<_>>()?,
            wire.measurements,
            rows,
            wire.elapsed_time,
            wire.triangulation,
        )?;
        share_restored_profile_snapshots(
            &results.triangulation,
            &mut results.scalar_trace_rows,
            &mut results.measurements,
        )?;
        Ok(results)
    }
}

/// Reuses equal adjacent snapshots after wire values have passed trajectory validation.
///
/// The wire format stays a sequence of numeric arrays. Restore performs this
/// cold pass so continued runs retain the same sharing as freshly sampled runs.
pub(crate) fn share_restored_profile_snapshots(
    triangulation: &CdtTriangulation2D,
    rows: &mut [CdtScalarTraceRow],
    measurements: &mut [Measurement],
) -> CdtResult<()> {
    let mut previous: Option<Arc<[u32]>> = None;
    for measurement in measurements.iter_mut() {
        if measurement.spatial_loop_lengths == previous {
            measurement.spatial_loop_lengths.clone_from(&previous);
        } else {
            previous.clone_from(&measurement.spatial_loop_lengths);
        }
    }
    let mut current = triangulation.slab_triangle_profile_snapshot()?;
    let mut measurements = measurements.iter_mut().rev().peekable();
    for row in rows.iter_mut().rev() {
        if row.slab_triangle_profile == current {
            row.slab_triangle_profile = current.clone();
        } else {
            current = row.slab_triangle_profile.clone();
        }
        if measurements
            .peek()
            .is_some_and(|measurement| measurement.step == row.step.get())
            && let Some(measurement) = measurements.next()
            && measurement.slab_triangle_profile == current
        {
            measurement.slab_triangle_profile = current.clone();
        }
    }
    for measurement in measurements {
        if measurement.slab_triangle_profile == current {
            measurement.slab_triangle_profile = current.clone();
        }
    }
    Ok(())
}

impl<'de> Deserialize<'de> for SimulationResultsBackend {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        SimulationResultsBackendWire::deserialize(deserializer)?
            .try_into()
            .map_err(DeError::custom)
    }
}

/// Validates that public result snapshots contain coherent chain telemetry.
///
/// This protects the [`SimulationResultsBackend`] contract when data crosses a
/// serialization boundary or is assembled by crate-internal tests: step records,
/// measurements, move counters, and proposal counters must describe the same
/// completed chain, or the initial construction snapshot produced when callers
/// build a triangulation without running Metropolis sampling.
#[expect(
    clippy::too_many_arguments,
    reason = "result validation correlates every independently serialized telemetry stream"
)]
fn validate_result_telemetry(
    config: &MetropolisConfig,
    action_config: &ActionConfig,
    move_stats: &MoveStatistics,
    proposal_stats: &ProposalStatistics,
    steps: &[MonteCarloStep],
    measurements: &[Measurement],
    scalar_trace_rows: &[CdtScalarTraceRow],
    triangulation: &CdtTriangulation2D,
) -> CdtResult<()> {
    if is_initial_construction_snapshot(
        move_stats,
        proposal_stats,
        steps,
        measurements,
        scalar_trace_rows,
    ) {
        return validate_trajectory_observables(
            action_config,
            steps,
            measurements,
            scalar_trace_rows,
            None,
            triangulation,
        );
    }

    let expected_steps = usize::try_from(config.steps().get()).unwrap_or(usize::MAX);
    if steps.len() != expected_steps {
        return Err(checkpoint_resume_failed(
            CheckpointResumeFailure::StepTelemetryLengthMismatch {
                actual: steps.len(),
                expected: expected_steps,
            },
        ));
    }

    let (accepted, rejected) = chain_counters(move_stats)?;
    let total_moves = accepted.checked_add(rejected).ok_or_else(|| {
        checkpoint_resume_failed(CheckpointResumeFailure::CounterConversionOverflow {
            counter: CheckpointMoveCounter::Attempted,
        })
    })?;
    if total_moves != steps.len() {
        return Err(checkpoint_resume_failed(
            CheckpointResumeFailure::StepTelemetryLengthMismatch {
                actual: steps.len(),
                expected: total_moves,
            },
        ));
    }

    validate_result_steps(steps, accepted)?;
    validate_result_measurements(config, steps, measurements)?;
    validate_result_proposal_stats(proposal_stats, steps.len(), accepted, rejected)?;
    validate_scalar_trace_rows(config, proposal_stats, move_stats, steps, scalar_trace_rows)?;
    validate_trajectory_observables(
        action_config,
        steps,
        measurements,
        scalar_trace_rows,
        None,
        triangulation,
    )
}

/// Recognizes a construction-only result before Metropolis steps have run.
const fn is_initial_construction_snapshot(
    move_stats: &MoveStatistics,
    proposal_stats: &ProposalStatistics,
    steps: &[MonteCarloStep],
    measurements: &[Measurement],
    scalar_trace_rows: &[CdtScalarTraceRow],
) -> bool {
    steps.is_empty()
        && scalar_trace_rows.is_empty()
        && move_stats.total_attempted() == 0
        && move_stats.total_accepted() == 0
        && move_stats.total_hard_failures() == 0
        && proposal_stats.move_family_proposals() == 0
        && proposal_stats.observed_forward_sites() == 0
        && proposal_stats.rejected_transitions() == 0
        && proposal_stats.accepted_transitions() == 0
        && proposal_stats.hard_failures() == 0
        && matches!(measurements, [measurement] if measurement.step() == 0)
}

/// One reconstructed trajectory state with action derived from its simplex counts.
#[derive(Debug, Clone, Copy)]
struct CdtTrajectorySnapshot {
    counts: CdtSimplexCounts,
    action: f64,
    physical_action: f64,
    fixing_action: f64,
}

impl CdtTrajectorySnapshot {
    /// Derives the action from the same count snapshot retained for observable checks.
    fn new(action_config: &ActionConfig, counts: CdtSimplexCounts) -> Self {
        Self {
            physical_action: action_config.physical_action(
                counts.vertex_count(),
                counts.edge_count(),
                counts.triangle_count(),
            ),
            fixing_action: action_config.fixing_action(counts.triangle_count()),
            action: action_config.calculate_action(
                counts.vertex_count(),
                counts.edge_count(),
                counts.triangle_count(),
            ),
            counts,
        }
    }
}

/// Parses all persisted observables against one shared count/action trajectory.
///
/// Callers must validate that `steps` and `scalar_trace_rows` have equal lengths first.
/// For a resumed suffix, `previous_row` is the last row of the validated prefix.
pub(crate) fn validate_trajectory_observables(
    action_config: &ActionConfig,
    steps: &[MonteCarloStep],
    measurements: &[Measurement],
    scalar_trace_rows: &[CdtScalarTraceRow],
    previous_row: Option<&CdtScalarTraceRow>,
    triangulation: &CdtTriangulation2D,
) -> CdtResult<()> {
    let final_counts = triangulation.simplex_counts()?;
    let final_slab_triangle_profile = triangulation.slab_triangle_profile()?;
    let initial_counts = steps.iter().rev().try_fold(final_counts, |counts, step| {
        rewind_accepted_step_counts(step, counts)
    })?;
    let mut current = CdtTrajectorySnapshot::new(action_config, initial_counts);
    let final_step = steps.last().map_or(0, |step| step.step().get());
    if let Some(row) = scalar_trace_rows.first()
        && let Some(initial_slab_triangle_profile) = row.initial_slab_triangle_profile.as_deref()
    {
        validate_scalar_trace_slab_triangle_profile(
            row.step,
            scalar_trace_triangle_count(initial_counts.triangles())?,
            initial_slab_triangle_profile,
        )?;
    }
    let initial_slab_triangle_profile = match (steps.first(), scalar_trace_rows.first()) {
        (None, None) => Some(final_slab_triangle_profile.as_slice()),
        (Some(step), Some(row)) => row.initial_slab_triangle_profile.as_deref().or_else(|| {
            (!step.accepted() || matches!(step.move_type(), MoveType::Move22 | MoveType::EdgeFlip))
                .then_some(row.slab_triangle_profile.as_slice())
        }),
        _ => None,
    };
    let mut measurement_index = if let Some(initial_measurement) = measurements.first()
        && initial_measurement.step() == 0
    {
        validate_measurement_snapshot(initial_measurement, &current)?;
        if let Some(initial_slab_triangle_profile) = initial_slab_triangle_profile {
            validate_measurement_profile_matches(
                initial_measurement,
                initial_slab_triangle_profile,
            )?;
        }
        1
    } else {
        0
    };

    for (step, row) in steps.iter().zip(scalar_trace_rows) {
        let step_number = step.step().get();
        validate_step_action_before(step, &current)?;

        let proposed = if step.accepted() || step.delta_action().is_some() {
            Some(CdtTrajectorySnapshot::new(
                action_config,
                advance_proposed_step_counts(step, current.counts)?,
            ))
        } else {
            None
        };
        if let (Some(actual_delta), Some(proposed)) = (step.delta_action(), proposed) {
            let expected_delta = proposed.action - current.action;
            if !action_delta_matches(current.action, actual_delta, proposed.action) {
                return Err(checkpoint_resume_failed(
                    CheckpointResumeFailure::StepDeltaActionStateMismatch {
                        step: step_number,
                        actual: actual_delta,
                        expected: expected_delta,
                    },
                ));
            }
        }
        let after = if step.accepted() {
            proposed
                .ok_or_else(|| invalid_step_count_transition(step, SimplexCountField::Vertices))?
        } else {
            current
        };
        validate_step_action(step, &after)?;
        validate_scalar_trace_snapshot(row, &after)?;

        if let Some(measurement) = measurements.get(measurement_index)
            && measurement.step() == step_number
        {
            validate_measurement_snapshot(measurement, &after)?;
            validate_measurement_profile_matches(measurement, &row.slab_triangle_profile)?;
            if step_number == final_step {
                validate_measurement_profile_matches(measurement, &final_slab_triangle_profile)?;
            }
            measurement_index += 1;
        }
        current = after;
    }

    if let Some(final_row) = scalar_trace_rows.last()
        && final_row.slab_triangle_profile.as_slice() != final_slab_triangle_profile
    {
        return Err(checkpoint_resume_failed(
            CheckpointResumeFailure::ScalarTraceSlabTriangleProfileStateMismatch {
                step: final_row.step.get(),
                actual: final_row.slab_triangle_profile.to_vec(),
                expected: final_slab_triangle_profile,
            },
        ));
    }
    validate_measured_loop_history(triangulation, scalar_trace_rows, measurements, previous_row)
}

/// Checks stored loops against their topology and the realized periodic moves.
fn validate_measured_loop_history(
    triangulation: &CdtTriangulation2D,
    rows: &[CdtScalarTraceRow],
    measurements: &[Measurement],
    previous_row: Option<&CdtScalarTraceRow>,
) -> CdtResult<()> {
    if triangulation.metadata().topology() == CdtTopology::Toroidal && triangulation.has_foliation()
    {
        periodic_start_from_history(triangulation, rows, measurements, previous_row)?;
    } else if measurements
        .iter()
        .any(|sample| sample.spatial_loop_lengths().is_some())
    {
        return Err(SpatialLoopError::UnsupportedTopology.into());
    }
    Ok(())
}

/// Rewinds periodic volume changes and checks sampled rings against the reconstructed state.
fn periodic_start_from_history(
    triangulation: &CdtTriangulation2D,
    rows: &[CdtScalarTraceRow],
    measurements: &[Measurement],
    previous_row: Option<&CdtScalarTraceRow>,
) -> CdtResult<Vec<u32>> {
    let mut rings = loop_lengths_from_validated_slices(triangulation)?;
    let mut remaining = measurements;
    for (index, row) in rows.iter().enumerate().rev() {
        if let Some((sample, earlier)) = remaining.split_last()
            && sample.step() == row.step.get()
        {
            validate_observed_rings(sample, &rings)?;
            remaining = earlier;
        }
        let prior = index
            .checked_sub(1)
            .map(|i| &rows[i])
            .or(previous_row)
            .map(|row| row.slab_triangle_profile.as_slice())
            .or(row.initial_slab_triangle_profile.as_deref());
        rewind_periodic_ring(&mut rings, row, prior).ok_or_else(|| {
            checkpoint_resume_failed(CheckpointResumeFailure::InvalidPeriodicSlabTransition {
                step: row.step.get(),
            })
        })?;
    }
    for sample in remaining {
        validate_observed_rings(sample, &rings)?;
    }
    Ok(rings)
}

fn validate_observed_rings(sample: &Measurement, rings: &[u32]) -> CdtResult<()> {
    if let Some(profile) = sample.spatial_loop_lengths()
        && profile != rings
    {
        return Err(SpatialLoopError::InvalidProfile {
            profile: profile.to_vec(),
            triangles: sample.triangles.get(),
        }
        .into());
    }
    Ok(())
}

/// A unit change to ring i changes exactly slabs i-1 and i, including the seam.
fn rewind_periodic_ring(
    rings: &mut [u32],
    row: &CdtScalarTraceRow,
    before: Option<&[u32]>,
) -> Option<()> {
    let after = row.slab_triangle_profile.as_slice();
    let delta = match (row.payload, row.move_type) {
        (MonteCarloStepOutcome::Accepted(_), MoveType::Move13Add) => 1_i32,
        (MonteCarloStepOutcome::Accepted(_), MoveType::Move31Remove) => -1_i32,
        _ => {
            return before
                .is_none_or(|p| std::ptr::eq(p, after) || p == after)
                .then_some(());
        }
    };
    let before = before?;
    if before.len() != rings.len() || after.len() != rings.len() {
        return None;
    }
    let mut changed = before
        .iter()
        .zip(after)
        .enumerate()
        .filter(|(_, (a, b))| a != b);
    let (a, (&old_a, &new_a)) = changed.next()?;
    let (b, (&old_b, &new_b)) = changed.next()?;
    if changed.next().is_some()
        || old_a.checked_add_signed(delta) != Some(new_a)
        || old_b.checked_add_signed(delta) != Some(new_b)
    {
        return None;
    }
    let slice = if b == a + 1 {
        b
    } else if a == 0 && b == rings.len() - 1 {
        0
    } else {
        return None;
    };
    rings[slice] = rings[slice].checked_add_signed(-delta)?;
    (rings[slice] >= 3).then_some(())
}

/// Checks a step's action-before value against its reconstructed pre-step state.
fn validate_step_action_before(
    step: &MonteCarloStep,
    before: &CdtTrajectorySnapshot,
) -> CdtResult<()> {
    if actions_match(step.action_before(), before.action) {
        return Ok(());
    }
    Err(checkpoint_resume_failed(
        CheckpointResumeFailure::StepActionBeforeStateMismatch {
            step: step.step().get(),
            actual: step.action_before(),
            expected: before.action,
        },
    ))
}

/// Checks a step's effective action against its reconstructed post-step state.
fn validate_step_action(step: &MonteCarloStep, after: &CdtTrajectorySnapshot) -> CdtResult<()> {
    let actual = step.action_after().unwrap_or_else(|| step.action_before());
    if actions_match(actual, after.action) {
        return Ok(());
    }
    Err(checkpoint_resume_failed(
        CheckpointResumeFailure::StepActionStateMismatch {
            step: step.step().get(),
            actual,
            expected: after.action,
        },
    ))
}

/// Rewinds one accepted move's fixed simplex-count delta from a post-step state.
fn rewind_accepted_step_counts(
    step: &MonteCarloStep,
    counts: CdtSimplexCounts,
) -> CdtResult<CdtSimplexCounts> {
    if !step.accepted() {
        return Ok(counts);
    }
    match step.move_type() {
        MoveType::Move22 | MoveType::EdgeFlip => Ok(counts),
        MoveType::Move13Add => transition_counts(step, counts, false, [1, 3, 2]),
        MoveType::Move31Remove => transition_counts(step, counts, true, [1, 3, 2]),
    }
}

/// Applies one scored proposal's fixed simplex-count delta to its pre-step state.
fn advance_proposed_step_counts(
    step: &MonteCarloStep,
    counts: CdtSimplexCounts,
) -> CdtResult<CdtSimplexCounts> {
    match step.move_type() {
        MoveType::Move22 | MoveType::EdgeFlip => Ok(counts),
        MoveType::Move13Add => transition_counts(step, counts, true, [1, 3, 2]),
        MoveType::Move31Remove => transition_counts(step, counts, false, [1, 3, 2]),
    }
}

/// Applies a checked three-field simplex-count transition while preserving positivity.
fn transition_counts(
    step: &MonteCarloStep,
    counts: CdtSimplexCounts,
    add: bool,
    amounts: [usize; 3],
) -> CdtResult<CdtSimplexCounts> {
    let vertices = transition_count(
        step,
        SimplexCountField::Vertices,
        counts.vertex_count(),
        amounts[0],
        add,
    )?;
    let edges = transition_count(
        step,
        SimplexCountField::Edges,
        counts.edge_count(),
        amounts[1],
        add,
    )?;
    let triangles = transition_count(
        step,
        SimplexCountField::Triangles,
        counts.triangle_count(),
        amounts[2],
        add,
    )?;
    CdtSimplexCounts::try_new(vertices, edges, triangles)
}

/// Performs one checked count adjustment for a reconstructed move transition.
fn transition_count(
    step: &MonteCarloStep,
    field: SimplexCountField,
    value: usize,
    amount: usize,
    add: bool,
) -> CdtResult<usize> {
    let adjusted = if add {
        value.checked_add(amount)
    } else {
        value.checked_sub(amount).filter(|adjusted| *adjusted > 0)
    };
    adjusted.ok_or_else(|| invalid_step_count_transition(step, field))
}

/// Builds the typed restore error for an impossible move count transition.
const fn invalid_step_count_transition(
    step: &MonteCarloStep,
    field: SimplexCountField,
) -> CdtError {
    checkpoint_resume_failed(CheckpointResumeFailure::StepSimplexCountTransitionInvalid {
        step: step.step().get(),
        move_type: step.move_type(),
        field,
    })
}

/// Checks one scalar trace row's observables against its reconstructed post-step state.
fn validate_scalar_trace_snapshot(
    row: &CdtScalarTraceRow,
    snapshot: &CdtTrajectorySnapshot,
) -> CdtResult<()> {
    validate_scalar_trace_count(
        row.step.get(),
        MeasurementCountField::Vertices,
        row.vertices.get(),
        snapshot.counts.vertex_count(),
    )?;
    validate_scalar_trace_count(
        row.step.get(),
        MeasurementCountField::Edges,
        row.edges.get(),
        snapshot.counts.edge_count(),
    )?;
    validate_scalar_trace_count(
        row.step.get(),
        MeasurementCountField::Triangles,
        row.triangles.get(),
        snapshot.counts.triangle_count(),
    )
}

/// Checks one scalar trace count against its reconstructed state.
fn validate_scalar_trace_count(
    step: u32,
    field: MeasurementCountField,
    actual: u32,
    expected: usize,
) -> CdtResult<()> {
    if usize::try_from(actual).ok() == Some(expected) {
        return Ok(());
    }
    Err(checkpoint_resume_failed(
        CheckpointResumeFailure::ScalarTraceSimplexCountStateMismatch {
            step,
            field,
            actual,
            expected,
        },
    ))
}

/// Checks one measurement's action and counts against its reconstructed state.
fn validate_measurement_snapshot(
    measurement: &Measurement,
    snapshot: &CdtTrajectorySnapshot,
) -> CdtResult<()> {
    if !actions_match(measurement.action(), snapshot.action) {
        return Err(checkpoint_resume_failed(
            CheckpointResumeFailure::MeasurementActionStateMismatch {
                step: measurement.step(),
                actual: measurement.action(),
                expected: snapshot.action,
            },
        ));
    }
    if !actions_match(measurement.physical_action, snapshot.physical_action)
        || !actions_match(measurement.fixing_action, snapshot.fixing_action)
    {
        return Err(CdtError::InvalidMeasurementActionComponents {
            step: measurement.step,
            physical: measurement.physical_action,
            fixing: measurement.fixing_action,
            combined: snapshot.action,
        });
    }
    validate_measurement_count(
        measurement.step(),
        MeasurementCountField::Vertices,
        measurement.vertices().get(),
        snapshot.counts.vertex_count(),
    )?;
    validate_measurement_count(
        measurement.step(),
        MeasurementCountField::Edges,
        measurement.edges().get(),
        snapshot.counts.edge_count(),
    )?;
    validate_measurement_count(
        measurement.step(),
        MeasurementCountField::Triangles,
        measurement.triangles().get(),
        snapshot.counts.triangle_count(),
    )
}

/// Checks one measurement count against its reconstructed state.
fn validate_measurement_count(
    step: u32,
    field: MeasurementCountField,
    actual: u32,
    expected: usize,
) -> CdtResult<()> {
    if usize::try_from(actual).ok() == Some(expected) {
        return Ok(());
    }
    Err(checkpoint_resume_failed(
        CheckpointResumeFailure::MeasurementSimplexCountStateMismatch {
            step,
            field,
            actual,
            expected,
        },
    ))
}

/// Checks a measurement profile against independent telemetry for the same state.
fn validate_measurement_profile_matches(
    measurement: &Measurement,
    expected: &[u32],
) -> CdtResult<()> {
    if let Some(profile) = measurement.spatial_loop_lengths()
        && (profile.len() != expected.len()
            || profile.iter().enumerate().any(|(slice, &length)| {
                u64::from(length) + u64::from(profile[(slice + 1) % profile.len()])
                    != u64::from(expected[slice])
            }))
    {
        return Err(SpatialLoopError::InvalidProfile {
            profile: profile.to_vec(),
            triangles: measurement.triangles.get(),
        }
        .into());
    }
    if measurement.slab_triangle_profile() == expected {
        return Ok(());
    }
    Err(checkpoint_resume_failed(
        CheckpointResumeFailure::MeasurementSlabTriangleProfileStateMismatch {
            step: measurement.step(),
            actual: measurement.slab_triangle_profile().to_vec(),
            expected: expected.to_vec(),
        },
    ))
}

/// Checks per-step records against accepted-count and action-delta invariants.
fn validate_result_steps(steps: &[MonteCarloStep], accepted: usize) -> CdtResult<()> {
    let accepted_steps = steps.iter().filter(|step| step.accepted()).count();
    if accepted_steps != accepted {
        return Err(checkpoint_resume_failed(
            CheckpointResumeFailure::StepTelemetryAcceptedCountMismatch {
                actual: accepted_steps,
                expected: accepted,
            },
        ));
    }

    for (index, step) in steps.iter().enumerate() {
        let expected_step = u32::try_from(index + 1).map_err(|_| {
            checkpoint_resume_failed(CheckpointResumeFailure::StepTelemetryIndexOverflow)
        })?;
        let step_number = step.step().get();
        if step_number != expected_step {
            return Err(checkpoint_resume_failed(
                CheckpointResumeFailure::StepTelemetrySequenceMismatch {
                    actual: step_number,
                    expected: expected_step,
                },
            ));
        }
    }
    Ok(())
}

/// Checks post-thermalization measurement cadence and finite measured actions.
///
/// This mirrors the runner's measurement schedule so result deserialization
/// rejects samples from the thermalization window instead of treating them as
/// post-thermalization data.
fn validate_result_measurements(
    config: &MetropolisConfig,
    steps: &[MonteCarloStep],
    measurements: &[Measurement],
) -> CdtResult<()> {
    let current_step = u32::try_from(steps.len()).map_err(|_| {
        checkpoint_resume_failed(CheckpointResumeFailure::StepTelemetryIndexOverflow)
    })?;
    let expected_measurements = expected_measurement_count(
        current_step,
        config.thermalization_steps(),
        config.measurement_frequency(),
    )
    .ok_or_else(|| checkpoint_resume_failed(CheckpointResumeFailure::MeasurementCountOverflow))?;
    if measurements.len() != expected_measurements {
        return Err(checkpoint_resume_failed(
            CheckpointResumeFailure::MeasurementCountMismatch {
                actual: measurements.len(),
                expected: expected_measurements,
            },
        ));
    }

    for (index, measurement) in measurements.iter().enumerate() {
        let expected_step = expected_measurement_step(
            index,
            config.thermalization_steps(),
            config.measurement_frequency(),
        )
        .ok_or_else(|| {
            checkpoint_resume_failed(CheckpointResumeFailure::MeasurementStepOverflow)
        })?;
        if measurement.step() != expected_step {
            return Err(checkpoint_resume_failed(
                CheckpointResumeFailure::MeasurementStepMismatch {
                    actual: measurement.step(),
                    expected: expected_step,
                },
            ));
        }
    }
    Ok(())
}

/// Checks proposal counters against step and move-counter outcomes.
///
/// Completed result snapshots must have one terminal proposal outcome per
/// recorded step and no hard failures. This keeps public
/// [`Self::proposal_stats`](SimulationResultsBackend::proposal_stats) accessors
/// from exposing counters that cannot describe the recorded chain.
fn validate_result_proposal_stats(
    proposal_stats: &ProposalStatistics,
    steps: usize,
    accepted: usize,
    rejected: usize,
) -> CdtResult<()> {
    if proposal_stats.hard_failures() != 0 {
        return Err(checkpoint_resume_failed(
            CheckpointResumeFailure::ProposalHardFailures {
                actual: proposal_stats.hard_failures(),
            },
        ));
    }
    let steps = u64::try_from(steps).map_err(|_| {
        checkpoint_resume_failed(CheckpointResumeFailure::ProposalCounterOverflow {
            counter: ProposalTelemetryCounter::MoveFamilyProposals,
        })
    })?;
    if proposal_stats.move_family_proposals() != steps {
        return Err(checkpoint_resume_failed(
            CheckpointResumeFailure::ProposalMoveFamilyCountMismatch {
                actual: proposal_stats.move_family_proposals(),
                expected: steps,
            },
        ));
    }

    let accepted = u64::try_from(accepted).map_err(|_| {
        checkpoint_resume_failed(CheckpointResumeFailure::ProposalCounterOverflow {
            counter: ProposalTelemetryCounter::AcceptedTransitions,
        })
    })?;
    if proposal_stats.accepted_transitions() != accepted {
        return Err(checkpoint_resume_failed(
            CheckpointResumeFailure::ProposalAcceptedCountMismatch {
                actual: proposal_stats.accepted_transitions(),
                expected: accepted,
            },
        ));
    }

    let rejected = u64::try_from(rejected).map_err(|_| {
        checkpoint_resume_failed(CheckpointResumeFailure::ProposalCounterOverflow {
            counter: ProposalTelemetryCounter::RejectedTransitions,
        })
    })?;
    let actual_rejected = proposal_stats.rejected_transitions();
    if actual_rejected != rejected {
        return Err(checkpoint_resume_failed(
            CheckpointResumeFailure::ProposalRejectedCountMismatch {
                actual: actual_rejected,
                expected: rejected,
            },
        ));
    }
    Ok(())
}

/// Checks scalar trace rows against step and proposal telemetry.
///
/// Trace rows are serialized result/checkpoint state, so they are validated at
/// the same boundary as steps, measurements, and proposal counters before later
/// code can trust them for CSV export.
pub(crate) fn validate_scalar_trace_rows(
    config: &MetropolisConfig,
    proposal_stats: &ProposalStatistics,
    move_stats: &MoveStatistics,
    steps: &[MonteCarloStep],
    scalar_trace_rows: &[CdtScalarTraceRow],
) -> CdtResult<()> {
    let observed = validate_scalar_trace_row_slice(
        config,
        steps,
        scalar_trace_rows,
        proposal_stats.accepted_transitions(),
        proposal_stats.metropolis_rejections(),
        scalar_trace_no_proposal_count(proposal_stats)?,
    )?;
    for move_type in MoveType::REVERSIBLE_1P1 {
        for (counter, actual, expected) in [
            (
                CheckpointMoveCounter::Attempted,
                observed.attempted(move_type),
                move_stats.attempted(move_type),
            ),
            (
                CheckpointMoveCounter::Accepted,
                observed.accepted(move_type),
                move_stats.accepted(move_type),
            ),
        ] {
            if actual != expected {
                return Err(checkpoint_resume_failed(
                    CheckpointResumeFailure::ScalarTraceMoveCountMismatch {
                        move_type,
                        counter,
                        actual,
                        expected,
                    },
                ));
            }
        }
    }
    Ok(())
}

/// Checks a scalar-trace slice and returns the move-family counts its rows represent.
pub(crate) fn validate_scalar_trace_row_slice(
    config: &MetropolisConfig,
    steps: &[MonteCarloStep],
    scalar_trace_rows: &[CdtScalarTraceRow],
    expected_accepted: u64,
    expected_rejected_proposal: u64,
    expected_no_proposal: u64,
) -> CdtResult<MoveStatistics> {
    if scalar_trace_rows.len() != steps.len() {
        return Err(checkpoint_resume_failed(
            CheckpointResumeFailure::ScalarTraceLengthMismatch {
                actual: scalar_trace_rows.len(),
                expected: steps.len(),
            },
        ));
    }

    let mut observed = MoveStatistics::new();
    let mut rejected_proposal = 0_u64;
    let mut no_proposal = 0_u64;
    for (step, row) in steps.iter().zip(scalar_trace_rows) {
        validate_scalar_trace_row(config, step, row)?;
        observed.record_attempt(row.move_type);
        match row.payload {
            MonteCarloStepOutcome::Accepted(_) => observed.record_success(row.move_type),
            MonteCarloStepOutcome::RejectedProposal(_) => {
                rejected_proposal = rejected_proposal.saturating_add(1);
            }
            MonteCarloStepOutcome::NoProposal => no_proposal = no_proposal.saturating_add(1),
        }
    }

    let accepted = observed.total_accepted();
    if accepted != expected_accepted {
        return Err(checkpoint_resume_failed(
            CheckpointResumeFailure::ScalarTraceAcceptedCountMismatch {
                actual: accepted,
                expected: expected_accepted,
            },
        ));
    }
    if rejected_proposal != expected_rejected_proposal {
        return Err(checkpoint_resume_failed(
            CheckpointResumeFailure::ScalarTraceRejectedProposalCountMismatch {
                actual: rejected_proposal,
                expected: expected_rejected_proposal,
            },
        ));
    }
    if no_proposal != expected_no_proposal {
        return Err(checkpoint_resume_failed(
            CheckpointResumeFailure::ScalarTraceNoProposalCountMismatch {
                actual: no_proposal,
                expected: expected_no_proposal,
            },
        ));
    }

    Ok(observed)
}

/// Checks one scalar trace row against the corresponding step telemetry.
fn validate_scalar_trace_row(
    config: &MetropolisConfig,
    step: &MonteCarloStep,
    row: &CdtScalarTraceRow,
) -> CdtResult<()> {
    let step_number = step.step().get();
    let row_step = row.step.get();
    if row.step != step.step() {
        return Err(checkpoint_resume_failed(
            CheckpointResumeFailure::ScalarTraceStepMismatch {
                actual: row_step,
                expected: step_number,
            },
        ));
    }
    if row.move_type != step.move_type() {
        return Err(checkpoint_resume_failed(
            CheckpointResumeFailure::ScalarTraceMoveTypeMismatch {
                step: step_number,
                actual: row.move_type,
                expected: step.move_type(),
            },
        ));
    }
    let expected_outcome = step.outcome().sampler_outcome();
    if row.payload.sampler_outcome() != expected_outcome {
        return Err(checkpoint_resume_failed(
            CheckpointResumeFailure::ScalarTraceOutcomeMismatch {
                step: step_number,
                actual: row.payload.sampler_outcome(),
                expected: expected_outcome,
            },
        ));
    }
    if row.seed != config.seed() {
        return Err(checkpoint_resume_failed(
            CheckpointResumeFailure::ScalarTraceSeedMismatch {
                step: step_number,
                actual: row.seed,
                expected: config.seed(),
            },
        ));
    }
    if !actions_match(row.action_before, step.action_before()) {
        return Err(checkpoint_resume_failed(
            CheckpointResumeFailure::ScalarTraceActionBeforeMismatch { step: step_number },
        ));
    }
    if !optional_actions_match(row.payload.delta_action(), step.delta_action()) {
        return Err(checkpoint_resume_failed(
            CheckpointResumeFailure::ScalarTraceDeltaActionMismatch { step: step_number },
        ));
    }
    if !optional_actions_match(row.payload.action_after(), step.action_after()) {
        return Err(checkpoint_resume_failed(
            CheckpointResumeFailure::ScalarTraceActionAfterMismatch { step: step_number },
        ));
    }
    let expected_action = step.action_after().unwrap_or_else(|| step.action_before());
    if !actions_match(row.action, expected_action) {
        return Err(checkpoint_resume_failed(
            CheckpointResumeFailure::ScalarTraceActionMismatch { step: step_number },
        ));
    }
    let expected_log_prob = -row.action / config.temperature();
    if !actions_match(row.log_prob, expected_log_prob) {
        return Err(checkpoint_resume_failed(
            CheckpointResumeFailure::ScalarTraceLogProbMismatch { step: step_number },
        ));
    }
    Ok(())
}

/// Checks finite scalar trace numeric fields.
fn validate_scalar_trace_finite_fields(row: &CdtScalarTraceRow) -> CdtResult<()> {
    validate_scalar_trace_finite(row.step, ScalarTraceField::LogProb, row.log_prob)?;
    validate_scalar_trace_finite(row.step, ScalarTraceField::Action, row.action)?;
    validate_scalar_trace_finite(row.step, ScalarTraceField::ActionBefore, row.action_before)?;
    if let Some(delta_action) = row.payload.delta_action() {
        validate_scalar_trace_finite(row.step, ScalarTraceField::DeltaAction, delta_action)?;
    }
    if let Some(action_after) = row.payload.action_after() {
        validate_scalar_trace_finite(row.step, ScalarTraceField::ActionAfter, action_after)?;
    }
    Ok(())
}

/// Checks one finite scalar trace value.
const fn validate_scalar_trace_finite(
    step: NonZeroU32,
    field: ScalarTraceField,
    value: f64,
) -> CdtResult<()> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(checkpoint_resume_failed(
            CheckpointResumeFailure::NonFiniteScalarTraceValue {
                step: step.get(),
                field,
            },
        ))
    }
}

/// Compares optional action-like telemetry with the configured float tolerance.
fn optional_actions_match(left: Option<f64>, right: Option<f64>) -> bool {
    match (left, right) {
        (Some(left), Some(right)) => actions_match(left, right),
        (None, None) => true,
        (Some(_), None) | (None, Some(_)) => false,
    }
}

/// Computes aggregate no-proposal trace outcomes from proposal telemetry.
pub(crate) fn scalar_trace_no_proposal_count(
    proposal_stats: &ProposalStatistics,
) -> CdtResult<u64> {
    [
        proposal_stats.no_site_proposals(),
        proposal_stats.site_causality_rejections(),
        proposal_stats.site_geometric_rejections(),
        proposal_stats.site_backend_rejections(),
    ]
    .into_iter()
    .try_fold(0_u64, |total, count| {
        total.checked_add(count).ok_or_else(|| {
            checkpoint_resume_failed(CheckpointResumeFailure::ProposalCounterOverflow {
                counter: ProposalTelemetryCounter::RejectedTransitions,
            })
        })
    })
}

/// Converts a known CDT step number into an upstream trace row index.
fn step_to_trace_index(step: NonZeroU32) -> usize {
    usize::try_from(step.get()).unwrap_or(usize::MAX)
}

/// Stable numeric move-family codes used in scalar trace exports.
const fn move_type_code(move_type: MoveType) -> u32 {
    match move_type {
        MoveType::Move22 => 22,
        MoveType::Move13Add => 13,
        MoveType::Move31Remove => 31,
        MoveType::EdgeFlip => 1,
    }
}

/// Encodes optional numeric fields without introducing blank cells into trace CSV.
const fn option_presence(value: Option<f64>) -> f64 {
    if value.is_some() { 1.0 } else { 0.0 }
}

/// Splits an optional seed into exactly representable numeric columns.
fn seed_observables(seed: Option<u64>) -> (f64, f64, f64) {
    let Some(seed) = seed else {
        return (0.0, 0.0, 0.0);
    };
    let low = seed & u64::from(u32::MAX);
    let high = seed >> 32;
    let low = u32::try_from(low).unwrap_or(u32::MAX);
    let high = u32::try_from(high).unwrap_or(u32::MAX);
    (f64::from(low), f64::from(high), 1.0)
}

#[derive(Serialize)]
struct SimulationSummary<'a> {
    proposal_kernel: &'a EmbeddedProposalKernel,
    config: &'a CdtConfig,
    metropolis_config: &'a MetropolisConfig,
    action_config: &'a ActionConfig,
    move_stats: &'a MoveStatistics,
    proposal_stats: &'a ProposalStatistics,
    aggregate: AggregateSummary,
    final_triangulation: TriangulationSummary,
    steps: &'a [MonteCarloStep],
    measurements: &'a [Measurement],
}

#[derive(Serialize)]
struct AggregateSummary {
    acceptance_rate: f64,
    average_action: f64,
    elapsed_time_ms: u128,
    measurement_count: usize,
    step_count: usize,
    average_slab_triangle_profile: Vec<f64>,
    slab_triangle_fluctuations: Vec<f64>,
}

/// Serializable final-triangulation section for summary JSON output.
///
/// The scalar counts keep the existing summary shape, while `mesh` passes
/// through Delaunay's stable simplicial-complex export. CDT time labels remain
/// a separate UUID-keyed sidecar so the upstream mesh schema stays reusable.
#[derive(Serialize)]
struct TriangulationSummary {
    vertices: usize,
    edges: usize,
    triangles: usize,
    time_slices: u32,
    topology: CdtTopology,
    mesh: DelaunayMeshExport<2>,
    vertex_time_labels: Vec<TriangulationVertexTimeLabel>,
}

/// CDT foliation label associated with one stable Delaunay vertex id.
#[derive(Serialize)]
struct TriangulationVertexTimeLabel {
    /// Stable Delaunay vertex UUID serialized by the upstream mesh schema.
    vertex_id: String,
    /// Optional CDT time label stored on the vertex.
    time: Option<u32>,
}

/// Builds the CDT foliation sidecar for Delaunay's stable mesh export.
///
/// Rows are sorted by stable UUID so external tools can join them to
/// `mesh.vertices` without depending on backend handle or traversal order.
fn triangulation_vertex_time_labels(
    triangulation: &CdtTriangulation2D,
) -> CdtResult<Vec<TriangulationVertexTimeLabel>> {
    let geometry = triangulation.geometry();
    let mut labels = Vec::with_capacity(geometry.vertex_count());
    for handle in geometry.vertices() {
        let vertex_id =
            geometry
                .vertex_export_id(&handle)
                .map_err(|err| CdtError::ValidationFailed {
                    check: CdtValidationCheck::Geometry,
                    failure: CdtValidationFailure::BackendGeometry {
                        detail: format!(
                            "failed to resolve stable mesh-export id for vertex {handle:?}: {err}"
                        ),
                    },
                })?;
        let time = triangulation.time_label(&handle)?;
        labels.push(TriangulationVertexTimeLabel { vertex_id, time });
    }
    labels.sort_by(|left, right| left.vertex_id.cmp(&right.vertex_id));
    Ok(labels)
}

impl SimulationResultsBackend {
    /// Recovers the labeled periodic start from the verified trajectory.
    pub(crate) fn initial_periodic_loop_lengths(&self) -> CdtResult<Vec<u32>> {
        periodic_start_from_history(&self.triangulation, &self.scalar_trace_rows, &[], None)
    }

    /// Creates a validated simulation result snapshot from explicit components.
    ///
    /// This constructor is crate-internal because the component set is
    /// invariant-heavy: move counters, proposal counters, step telemetry,
    /// measurement cadence, and final triangulation state must all describe the
    /// same completed chain. Public callers normally obtain results from
    /// [`MetropolisAlgorithm`](crate::cdt::metropolis::MetropolisAlgorithm) or
    /// from deserializing a previously emitted result snapshot.
    ///
    /// The supplied [`MoveStatistics`] and [`ProposalStatistics`] are preserved
    /// verbatim after validation so serialized telemetry keeps the same wire
    /// shape as results produced by the Metropolis runner.
    ///
    /// # Errors
    ///
    /// Returns [`CdtError::CheckpointResumeFailed`] when the supplied counters,
    /// step telemetry, measurements, scalar trace rows, actions, or sampling
    /// schedule do not describe one coherent completed chain.
    ///
    /// The final triangulation is checked with the crate's evolved-CDT validation
    /// path, so this can also return backend validation, topology, foliation,
    /// causality, or simplex-classification errors, including
    /// [`CdtError::DelaunayValidationFailed`], [`CdtError::TopologyMismatch`],
    /// [`CdtError::Foliation`], [`CdtError::CausalityViolation`], and
    /// [`CdtError::ValidationFailed`].
    ///
    #[expect(
        clippy::too_many_arguments,
        reason = "constructor mirrors the serialized simulation result components"
    )]
    pub(crate) fn new(
        config: MetropolisConfig,
        action_config: ActionConfig,
        move_stats: MoveStatistics,
        proposal_stats: ProposalStatistics,
        steps: Vec<MonteCarloStep>,
        measurements: Vec<Measurement>,
        scalar_trace_rows: Vec<CdtScalarTraceRow>,
        elapsed_time: Duration,
        triangulation: CdtTriangulation2D,
    ) -> CdtResult<Self> {
        Ok(Self::from_parts(SimulationResultsParts::new(
            config,
            action_config,
            move_stats,
            proposal_stats,
            steps,
            measurements,
            scalar_trace_rows,
            elapsed_time,
            triangulation,
        )?))
    }

    /// Creates a result snapshot from components that were already validated by this crate.
    pub(crate) fn from_parts(parts: SimulationResultsParts) -> Self {
        Self {
            proposal_kernel: EmbeddedProposalKernel::MarginalEndpoint,
            config: parts.config,
            action_config: parts.action_config,
            move_stats: parts.move_stats,
            proposal_stats: parts.proposal_stats,
            steps: parts.steps,
            measurements: parts.measurements,
            scalar_trace_rows: parts.scalar_trace_rows,
            elapsed_time: parts.elapsed_time,
            triangulation: parts.triangulation,
        }
    }

    /// Returns the Metropolis configuration used for this result.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::simulation::{
    ///     ActionConfig, CdtResult, CdtTriangulation, MetropolisAlgorithm, MetropolisConfig,
    /// };
    ///
    /// fn main() -> CdtResult<()> {
    ///     let config = MetropolisConfig::new(1.0, 1, 0, 1)?.with_seed(7);
    ///     let results = MetropolisAlgorithm::new(
    ///         config.clone(),
    ///         ActionConfig::default(),
    ///     )
    ///     .run(CdtTriangulation::from_cdt_strip(4, 3)?)?;
    ///     assert_eq!(results.config(), &config);
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    pub const fn config(&self) -> &MetropolisConfig {
        &self.config
    }

    /// Returns the action configuration used for this result.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::simulation::{
    ///     ActionConfig, CdtResult, CdtTriangulation, MetropolisAlgorithm, MetropolisConfig,
    /// };
    ///
    /// fn main() -> CdtResult<()> {
    ///     let action_config = ActionConfig::new(1.0, 0.0, 0.1)?;
    ///     let results = MetropolisAlgorithm::new(
    ///         MetropolisConfig::new(1.0, 1, 0, 1)?.with_seed(7),
    ///         action_config.clone(),
    ///     )
    ///     .run(CdtTriangulation::from_cdt_strip(4, 3)?)?;
    ///     assert_eq!(results.action_config(), &action_config);
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    pub const fn action_config(&self) -> &ActionConfig {
        &self.action_config
    }

    /// Returns Metropolis-level ergodic move statistics.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::simulation::{
    ///     ActionConfig, CdtResult, CdtTriangulation, MetropolisAlgorithm, MetropolisConfig,
    /// };
    ///
    /// fn main() -> CdtResult<()> {
    ///     let results = MetropolisAlgorithm::new(
    ///         MetropolisConfig::new(1.0, 1, 0, 1)?.with_seed(7),
    ///         ActionConfig::default(),
    ///     )
    ///     .run(CdtTriangulation::from_cdt_strip(4, 3)?)?;
    ///     assert_eq!(results.move_stats().total_attempted(), 1);
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    pub const fn move_stats(&self) -> &MoveStatistics {
        &self.move_stats
    }

    /// Returns concrete proposal-kernel telemetry.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::simulation::{
    ///     ActionConfig, CdtResult, CdtTriangulation, MetropolisAlgorithm, MetropolisConfig,
    /// };
    ///
    /// fn main() -> CdtResult<()> {
    ///     let results = MetropolisAlgorithm::new(
    ///         MetropolisConfig::new(1.0, 1, 0, 1)?.with_seed(13),
    ///         ActionConfig::default(),
    ///     )
    ///     .run(CdtTriangulation::from_cdt_strip(4, 3)?)?;
    ///
    ///     assert_eq!(results.proposal_stats().move_family_proposals(), 1);
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    pub const fn proposal_stats(&self) -> &ProposalStatistics {
        &self.proposal_stats
    }

    /// Returns recorded Monte Carlo step telemetry.
    ///
    /// These entries describe completed Metropolis transitions and therefore
    /// start at step 1. Step-0 construction or initial-state snapshots are
    /// represented by [`Measurement`] values returned from [`Self::measurements`].
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::simulation::{
    ///     ActionConfig, CdtResult, CdtTriangulation, MetropolisAlgorithm, MetropolisConfig,
    /// };
    ///
    /// fn main() -> CdtResult<()> {
    ///     let results = MetropolisAlgorithm::new(
    ///         MetropolisConfig::new(1.0, 1, 0, 1)?.with_seed(7),
    ///         ActionConfig::default(),
    ///     )
    ///     .run(CdtTriangulation::from_cdt_strip(4, 3)?)?;
    ///     assert_eq!(results.steps().len(), 1);
    ///     assert_eq!(results.steps()[0].step().get(), 1);
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    pub fn steps(&self) -> &[MonteCarloStep] {
        &self.steps
    }

    /// Returns recorded measurements.
    ///
    /// For Metropolis runs, measurements are recorded on the configured cadence
    /// at or after [`MetropolisConfig::thermalization_steps`]. Construction-only
    /// results produced by [`run_simulation`](crate::run_simulation) with
    /// simulation disabled contain a single step-0 construction snapshot.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::simulation::{
    ///     ActionConfig, CdtResult, CdtTriangulation, MetropolisAlgorithm, MetropolisConfig,
    /// };
    ///
    /// fn main() -> CdtResult<()> {
    ///     let results = MetropolisAlgorithm::new(
    ///         MetropolisConfig::new(1.0, 1, 0, 1)?.with_seed(7),
    ///         ActionConfig::default(),
    ///     )
    ///     .run(CdtTriangulation::from_cdt_strip(4, 3)?)?;
    ///     assert_eq!(results.measurements().len(), 2);
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    pub fn measurements(&self) -> &[Measurement] {
        &self.measurements
    }

    /// Reconstructs the chronological simulation history without allocating.
    ///
    /// Creation facts come from the final triangulation's immutable metadata;
    /// move and measurement events borrow the canonical telemetry returned by
    /// [`Self::steps`] and [`Self::measurements`]. The history itself is not
    /// serialized as a second, potentially divergent event log.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::simulation::*;
    /// use std::assert_matches;
    ///
    /// let results = MetropolisAlgorithm::new(
    ///     MetropolisConfig::new(1.0, 1, 0, 1)?.with_seed(7),
    ///     ActionConfig::default(),
    /// )
    /// .run(CdtTriangulation::from_cdt_strip(4, 3)?)?;
    ///
    /// assert_matches!(
    ///     results.simulation_history().next(),
    ///     Some(SimulationEvent::Created { .. })
    /// );
    /// # Ok::<(), causal_triangulations::CdtError>(())
    /// ```
    #[must_use]
    pub fn simulation_history(&self) -> SimulationHistory<'_> {
        SimulationHistory::new(&self.triangulation, &self.steps, &self.measurements)
    }

    /// Builds an upstream scalar trace for every completed Metropolis step.
    ///
    /// The trace uses chain id `0` and stores upstream accept/proposal metadata in
    /// the fixed trace columns. CDT observables are numeric and rectangular:
    /// current action, vertex/edge/triangle counts, stable move-family code
    /// (`22`, `13`, `31`, or `1` for edge flip), action-delta fields, the RNG
    /// seed split into exactly representable `u32` halves when available, and
    /// zero-filled `slab_triangle_profile_*` columns for per-slab triangle counts.
    ///
    /// # Errors
    ///
    /// Returns [`TraceError`] if the upstream trace header or row widths are
    /// rejected.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::simulation::{
    ///     ActionConfig, CdtError, CdtResult, CdtTriangulation, MetropolisAlgorithm,
    ///     MetropolisConfig,
    /// };
    ///
    /// fn main() -> CdtResult<()> {
    ///     let results = MetropolisAlgorithm::new(
    ///         MetropolisConfig::new(1.0, 2, 0, 1)?.with_seed(7),
    ///         ActionConfig::default(),
    ///     )
    ///     .run(CdtTriangulation::from_cdt_strip(4, 3)?)?;
    ///
    ///     let trace = results.scalar_trace().map_err(|err| CdtError::OutputPreparationFailed {
    ///         path: "in-memory scalar trace".to_string(),
    ///         format: causal_triangulations::prelude::errors::OutputFormat::Csv,
    ///         stage: causal_triangulations::prelude::errors::OutputPreparationStage::ScalarTrace,
    ///         detail: err.to_string(),
    ///     })?;
    ///     assert_eq!(trace.len(), results.steps().len());
    ///     Ok(())
    /// }
    /// ```
    pub fn scalar_trace(&self) -> Result<Trace, TraceError> {
        let mut observable_names = SCALAR_TRACE_BASE_OBSERVABLES
            .into_iter()
            .map(str::to_string)
            .collect::<Vec<_>>();
        let slab_triangle_profile_len = self
            .scalar_trace_rows
            .iter()
            .map(|row| row.slab_triangle_profile.len())
            .max()
            .unwrap_or(0);
        observable_names.extend(
            (0..slab_triangle_profile_len).map(|index| format!("slab_triangle_profile_{index}")),
        );
        observable_names.extend(["physical_action".to_owned(), "fixing_action".to_owned()]);

        let mut trace = Trace::new(observable_names)?;
        for row in &self.scalar_trace_rows {
            trace.push(TraceRecord::new(
                CDT_TRACE_CHAIN_ID,
                step_to_trace_index(row.step),
                row.outcome(),
                row.log_prob,
                row.observable_values(slab_triangle_profile_len, &self.action_config),
            ))?;
        }
        Ok(trace)
    }

    /// Returns total wall-clock time recorded for the run.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::simulation::{
    ///     ActionConfig, CdtResult, CdtTriangulation, MetropolisAlgorithm, MetropolisConfig,
    /// };
    ///
    /// fn main() -> CdtResult<()> {
    ///     let results = MetropolisAlgorithm::new(
    ///         MetropolisConfig::new(1.0, 1, 0, 1)?.with_seed(7),
    ///         ActionConfig::default(),
    ///     )
    ///     .run(CdtTriangulation::from_cdt_strip(4, 3)?)?;
    ///     let _elapsed = results.elapsed_time();
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    pub const fn elapsed_time(&self) -> Duration {
        self.elapsed_time
    }

    /// Returns the final triangulation state.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::simulation::{
    ///     ActionConfig, CdtResult, CdtTriangulation, MetropolisAlgorithm, MetropolisConfig,
    /// };
    ///
    /// fn main() -> CdtResult<()> {
    ///     let results = MetropolisAlgorithm::new(
    ///         MetropolisConfig::new(1.0, 1, 0, 1)?.with_seed(7),
    ///         ActionConfig::default(),
    ///     )
    ///     .run(CdtTriangulation::from_cdt_strip(4, 3)?)?;
    ///     assert_eq!(results.triangulation().slice_sizes(), &[4, 4, 4]);
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    pub const fn triangulation(&self) -> &CdtTriangulation2D {
        &self.triangulation
    }

    /// Calculates the acceptance rate for the simulation.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::simulation::{
    ///     ActionConfig, CdtResult, CdtTriangulation, MetropolisAlgorithm, MetropolisConfig,
    /// };
    ///
    /// fn main() -> CdtResult<()> {
    ///     let results = MetropolisAlgorithm::new(
    ///         MetropolisConfig::new(1.0, 1, 0, 1)?.with_seed(7),
    ///         ActionConfig::default(),
    ///     )
    ///     .run(CdtTriangulation::from_cdt_strip(4, 3)?)?;
    ///     assert!((0.0..=1.0).contains(&results.acceptance_rate()));
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    pub fn acceptance_rate(&self) -> f64 {
        if self.steps.is_empty() {
            return 0.0;
        }

        let accepted_count = self.steps.iter().filter(|step| step.accepted()).count();
        let total_count = self.steps.len();

        let Some(accepted_f64) = usize_to_f64(accepted_count) else {
            return 0.0;
        };
        let Some(total_f64) = usize_to_f64(total_count) else {
            return 0.0;
        };

        accepted_f64 / total_f64
    }

    /// Calculates the average action over all measurements.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::simulation::{
    ///     ActionConfig, CdtResult, CdtTriangulation, MetropolisAlgorithm, MetropolisConfig,
    /// };
    ///
    /// fn main() -> CdtResult<()> {
    ///     let results = MetropolisAlgorithm::new(
    ///         MetropolisConfig::new(1.0, 1, 0, 1)?.with_seed(7),
    ///         ActionConfig::default(),
    ///     )
    ///     .run(CdtTriangulation::from_cdt_strip(4, 3)?)?;
    ///     assert!(results.average_action().is_finite());
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    pub fn average_action(&self) -> f64 {
        mean_measurement_action(&self.measurements)
    }

    /// Averages [`Measurement::slab_triangle_profile`] values after thermalization.
    ///
    /// The result has one entry per measured time slice.  Missing entries in a
    /// measurement are treated as zero, which keeps unfoliated simulations
    /// represented by an empty profile rather than a partially inferred one.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::simulation::{
    ///     ActionConfig, CdtResult, CdtTriangulation, MetropolisAlgorithm, MetropolisConfig,
    /// };
    ///
    /// fn main() -> CdtResult<()> {
    ///     let config = MetropolisConfig::new(1.0, 20, 10, 5)?.with_seed(7);
    ///     let results = MetropolisAlgorithm::new(
    ///         config,
    ///         ActionConfig::default(),
    ///     )
    ///     .run(CdtTriangulation::from_cdt_strip(4, 3)?)?;
    ///     let profile = results.average_slab_triangle_profile();
    ///     assert_eq!(profile.len(), results.triangulation().slice_sizes().len());
    ///     assert!(profile.iter().all(|volume| volume.is_finite()));
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    pub fn average_slab_triangle_profile(&self) -> Vec<f64> {
        let measurements = self.post_thermalization_measurements();
        if measurements.is_empty() {
            return Vec::new();
        }
        let mut totals = Vec::new();
        for measurement in measurements {
            let profile = measurement.slab_triangle_profile();
            totals.resize(totals.len().max(profile.len()), 0_u128);
            for (total, &volume) in totals.iter_mut().zip(profile) {
                // Even usize::MAX measurements of u32::MAX triangles fit in u128.
                *total += u128::from(volume);
            }
        }
        totals
            .into_iter()
            .map(|total| mean_slab_count(total, measurements.len()))
            .collect()
    }

    /// Computes per-slice standard deviations of [`Measurement::slab_triangle_profile`].
    /// It first computes each slice's mean, then sums squared deviations in a second pass.
    /// See the [two-pass variance algorithm of Chan, Golub, and LeVeque](https://doi.org/10.1080/00031305.1983.10483115).
    ///
    /// The sample standard deviation is evaluated over post-thermalization
    /// measurements, using the same configured selection as
    /// [`Self::average_slab_triangle_profile`]. Each entry is in triangle-count
    /// units and uses the `n - 1` denominator for `n` measurements. Missing slab
    /// entries are treated as zero. Returns an empty vector when fewer
    /// than two post-thermalization measurements are available.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::simulation::{
    ///     ActionConfig, CdtResult, CdtTriangulation, MetropolisAlgorithm, MetropolisConfig,
    /// };
    ///
    /// fn main() -> CdtResult<()> {
    ///     let config = MetropolisConfig::new(1.0, 20, 10, 5)?.with_seed(7);
    ///     let results = MetropolisAlgorithm::new(
    ///         config,
    ///         ActionConfig::default(),
    ///     )
    ///     .run(CdtTriangulation::from_cdt_strip(4, 3)?)?;
    ///     let fluctuations = results.slab_triangle_fluctuations();
    ///     assert_eq!(fluctuations.len(), results.triangulation().slice_sizes().len());
    ///     assert!(fluctuations.iter().all(|volume| volume.is_finite()));
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    pub fn slab_triangle_fluctuations(&self) -> Vec<f64> {
        let means = self.average_slab_triangle_profile();
        if means.is_empty() {
            return Vec::new();
        }

        let mut measurement_count = 0_usize;
        let mut variances = vec![0.0; means.len()];
        for measurement in self.post_thermalization_measurements() {
            measurement_count += 1;
            for (index, mean) in means.iter().enumerate() {
                let volume = measurement
                    .slab_triangle_profile()
                    .get(index)
                    .map_or(0.0, |&volume| <f64 as From<u32>>::from(volume));
                let delta = volume - mean;
                variances[index] = delta.mul_add(delta, variances[index]);
            }
        }

        let Some(sample_count) = measurement_count.checked_sub(1).filter(|&count| count > 0) else {
            return Vec::new();
        };
        let Some(denominator) = usize_to_f64(sample_count) else {
            return Vec::new();
        };
        variances
            .into_iter()
            .map(|variance| (variance / denominator).sqrt())
            .collect()
    }

    /// Estimates the all-scale effective Hausdorff slope of the final triangulation.
    /// For the graph-distance volume observable, see [Ambjørn, Budd, and Watabiki](https://doi.org/10.1016/j.physletb.2014.07.047).
    ///
    /// This is a single-state post-simulation observable computed from
    /// `self.triangulation`, the final triangulation, using dual-graph geodesic
    /// ball growth through [`estimate_all_scale_effective_hausdorff_slope`]. It does not
    /// average over post-thermalization measurements; doing so would require storing
    /// triangulation snapshots in [`Measurement`] or rerunning the chain.
    /// For ensemble-style recorded data, see [`Self::average_slab_triangle_profile`].
    ///
    /// # Errors
    ///
    /// Returns [`CdtError::ValidationFailed`] if the final triangulation's
    /// backend face adjacency cannot be resolved or if observable counters cannot
    /// be represented as finite fitting inputs.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::simulation::{
    ///     ActionConfig, CdtResult, CdtTriangulation, MetropolisAlgorithm, MetropolisConfig,
    /// };
    ///
    /// fn main() -> CdtResult<()> {
    ///     let results = MetropolisAlgorithm::new(
    ///         MetropolisConfig::new(1.0, 1, 0, 1)?.with_seed(7),
    ///         ActionConfig::default(),
    ///     )
    ///     .run(CdtTriangulation::from_cdt_strip(4, 3)?)?;
    ///     assert!(results
    ///         .all_scale_effective_hausdorff_slope()?
    ///         .is_some_and(f64::is_finite));
    ///     Ok(())
    /// }
    /// ```
    pub fn all_scale_effective_hausdorff_slope(&self) -> CdtResult<Option<f64>> {
        estimate_all_scale_effective_hausdorff_slope(&self.triangulation)
    }

    /// Estimates the short-time effective spectral dimension of the final triangulation.
    /// For the diffusion-return definition, see [Ambjørn, Jurkiewicz, and Loll](https://doi.org/10.1103/PhysRevLett.95.171301).
    ///
    /// This is a single-state post-simulation observable computed from
    /// `self.triangulation`, the final triangulation, using dual-graph
    /// diffusion return probability through [`estimate_short_time_effective_spectral_dimension`].
    /// It does not average over post-thermalization measurements; doing so would
    /// require storing triangulation snapshots in [`Measurement`] or rerunning
    /// the chain. For ensemble-style recorded data, see
    /// [`Self::average_slab_triangle_profile`].
    ///
    /// # Errors
    ///
    /// Returns [`CdtError::ValidationFailed`] if the final triangulation's
    /// backend face adjacency cannot be resolved or if observable counters cannot
    /// be represented as finite fitting inputs.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::simulation::{
    ///     ActionConfig, CdtResult, CdtTriangulation, MetropolisAlgorithm, MetropolisConfig,
    /// };
    ///
    /// fn main() -> CdtResult<()> {
    ///     let results = MetropolisAlgorithm::new(
    ///         MetropolisConfig::new(1.0, 1, 0, 1)?.with_seed(7),
    ///         ActionConfig::default(),
    ///     )
    ///     .run(CdtTriangulation::from_toroidal_cdt(6, 6)?)?;
    ///     assert!(results
    ///         .short_time_effective_spectral_dimension()?
    ///         .is_some_and(f64::is_finite));
    ///     Ok(())
    /// }
    /// ```
    pub fn short_time_effective_spectral_dimension(&self) -> CdtResult<Option<f64>> {
        estimate_short_time_effective_spectral_dimension(&self.triangulation)
    }

    /// Returns measurements after thermalization.
    ///
    /// Metropolis runs record measurements only after the configured
    /// thermalization boundary, at completed-move counts divisible by
    /// [`MetropolisConfig::measurement_frequency`]. This accessor selects
    /// `measurement.step() >= thermalization_steps`, so a
    /// measurement taken exactly on the thermalization boundary is included.
    /// Measurements must be ordered by ascending step because this accessor
    /// uses a binary partition point. Validated results guarantee that order;
    /// direct internal constructors and test fixtures must preserve it.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::simulation::{
    ///     ActionConfig, CdtResult, CdtTriangulation, MetropolisAlgorithm, MetropolisConfig,
    /// };
    ///
    /// fn main() -> CdtResult<()> {
    ///     let config = MetropolisConfig::new(1.0, 2, 1, 1)?.with_seed(7);
    ///     let results = MetropolisAlgorithm::new(
    ///         config,
    ///         ActionConfig::default(),
    ///     )
    ///     .run(CdtTriangulation::from_cdt_strip(4, 3)?)?;
    ///     assert_eq!(results.post_thermalization_measurements().len(), 2);
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    pub fn post_thermalization_measurements(&self) -> &[Measurement] {
        let start = self
            .measurements
            .partition_point(|measurement| measurement.step() < self.config.thermalization_steps());
        &self.measurements[start..]
    }

    /// Writes the upstream scalar trace CSV for every completed Metropolis step.
    ///
    /// This uses [`Self::scalar_trace`] and therefore delegates the table shape
    /// and CSV escaping rules to `markov-chain-monte-carlo`.
    ///
    /// # Errors
    ///
    /// Returns [`CdtError::OutputPreparationFailed`] if scalar-trace construction
    /// fails. Returns [`CdtError::OutputWriteFailed`] if the file or a parent
    /// directory cannot be created or writing the CSV fails.
    /// # Examples
    ///
    /// ```no_run
    /// use causal_triangulations::prelude::simulation::*;
    ///
    /// fn main() -> CdtResult<()> {
    ///     let tri = CdtTriangulation::from_cdt_strip(4, 3)?;
    ///     let results = MetropolisAlgorithm::new(
    ///         MetropolisConfig::new(1.0, 2, 1, 1)?,
    ///         ActionConfig::default(),
    ///     )
    ///     .run(tri)?;
    ///     results.write_trace_csv("trace.csv")?;
    ///     Ok(())
    /// }
    /// ```
    pub fn write_trace_csv(&self, path: impl AsRef<Path>) -> CdtResult<()> {
        let path = path.as_ref();
        ensure_parent_directory(path, OutputFormat::Csv)?;
        let trace = self.scalar_trace().map_err(|err| {
            output_preparation_error(
                path,
                OutputFormat::Csv,
                OutputPreparationStage::ScalarTrace,
                err,
            )
        })?;
        let file = File::create(path).map_err(|err| {
            output_write_error(path, OutputFormat::Csv, OutputWriteStage::CreateFile, err)
        })?;
        let mut writer = BufWriter::new(file);
        trace.write_csv(&mut writer).map_err(|err| {
            output_write_error(path, OutputFormat::Csv, OutputWriteStage::Serialize, err)
        })?;
        writer.flush().map_err(|err| {
            output_write_error(path, OutputFormat::Csv, OutputWriteStage::Flush, err)
        })
    }

    /// Writes a JSON summary for external analysis and run bookkeeping.
    ///
    /// The summary stores the validated top-level CLI/configuration parameters,
    /// action and Metropolis configuration, aggregate statistics, final
    /// triangulation counts, Delaunay mesh entity ids/connectivity, CDT foliation
    /// labels, Monte Carlo step telemetry, and
    /// all measurements. The aggregate `average_action` is computed from
    /// [`Self::post_thermalization_measurements`]: measurements at or after the
    /// thermalization boundary, including the initial snapshot when that boundary is zero.
    ///
    /// Pass the same [`ValidatedCdtConfig`] used to create the run so the
    /// serialized summary cannot pair accepted telemetry with an invalid or
    /// unrelated raw configuration.
    ///
    /// # Errors
    ///
    /// Returns [`CdtError::OutputPreparationFailed`] if the final-triangulation
    /// mesh cannot be exported. Returns the original validation error if vertex
    /// labels cannot be exported. Returns [`CdtError::OutputWriteFailed`] if the
    /// file or a parent directory cannot be created or JSON serialization fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use causal_triangulations::prelude::simulation::*;
    ///
    /// fn main() -> CdtResult<()> {
    ///     let validated = CdtConfig {
    ///         simulate: true,
    ///         steps: 2,
    ///         thermalization_steps: 1,
    ///         measurement_frequency: 1,
    ///         ..CdtConfig::new(12, 3)
    ///     }
    ///     .into_validated()?;
    ///     let results = causal_triangulations::run_simulation(&validated)?;
    ///     results.write_summary_json(&validated, "summary.json")?;
    ///     Ok(())
    /// }
    /// ```
    pub fn write_summary_json(
        &self,
        config: &ValidatedCdtConfig,
        path: impl AsRef<Path>,
    ) -> CdtResult<()> {
        let path = path.as_ref();
        let mesh = self.triangulation.geometry().mesh_export().map_err(|err| {
            output_preparation_error(
                path,
                OutputFormat::Json,
                OutputPreparationStage::MeshExport,
                err,
            )
        })?;
        let vertex_time_labels = triangulation_vertex_time_labels(&self.triangulation)?;
        let summary = SimulationSummary {
            proposal_kernel: &self.proposal_kernel,
            config: config.config(),
            metropolis_config: &self.config,
            action_config: &self.action_config,
            move_stats: &self.move_stats,
            proposal_stats: &self.proposal_stats,
            aggregate: AggregateSummary {
                acceptance_rate: self.acceptance_rate(),
                average_action: mean_measurement_action(self.post_thermalization_measurements()),
                elapsed_time_ms: self.elapsed_time.as_millis(),
                measurement_count: self.measurements.len(),
                step_count: self.steps.len(),
                average_slab_triangle_profile: self.average_slab_triangle_profile(),
                slab_triangle_fluctuations: self.slab_triangle_fluctuations(),
            },
            final_triangulation: TriangulationSummary {
                vertices: self.triangulation.vertex_count(),
                edges: self.triangulation.edge_count(),
                triangles: self.triangulation.face_count(),
                time_slices: self.triangulation.time_slices().get(),
                topology: self.triangulation.metadata().topology(),
                mesh,
                vertex_time_labels,
            },
            steps: &self.steps,
            measurements: &self.measurements,
        };

        ensure_parent_directory(path, OutputFormat::Json)?;
        let file = File::create(path).map_err(|err| {
            output_write_error(path, OutputFormat::Json, OutputWriteStage::CreateFile, err)
        })?;
        let mut writer = BufWriter::new(file);
        to_writer_pretty(&mut writer, &summary).map_err(|err| {
            output_write_error(path, OutputFormat::Json, OutputWriteStage::Serialize, err)
        })?;
        writeln!(writer).map_err(|err| {
            output_write_error(
                path,
                OutputFormat::Json,
                OutputWriteStage::WriteTerminator,
                err,
            )
        })?;
        writer.flush().map_err(|err| {
            output_write_error(path, OutputFormat::Json, OutputWriteStage::Flush, err)
        })
    }
}

/// Rounds the exact ratio once, including for accumulated slab counts above 2^53.
fn mean_slab_count(total: u128, samples: usize) -> f64 {
    // A scheduled measurement has a distinct u32 step, so samples fits exactly.
    if total <= 1_u128 << f64::MANTISSA_DIGITS {
        return total.to_f64().expect("u128 fits binary64 range")
            / usize_to_f64(samples).expect("usize fits binary64 range");
    }
    BigRational::new(total.into(), samples.into())
        .to_f64()
        .expect("finite mean of u32 slab counts")
}

/// Rounds the arithmetic mean of finite measurement actions once.
/// A [dynamic interval filter](https://doi.org/10.1016/S0166-218X(00)00231-6) accepts the mean when both endpoints round
/// identically after division. Otherwise the sum and division use exact rationals.
fn mean_measurement_action(measurements: &[Measurement]) -> f64 {
    if measurements.is_empty() {
        return 0.0;
    }
    // Distinct u32 measurement steps keep the divisor exactly representable.
    let count = usize_to_f64(measurements.len()).expect("usize fits binary64 range");
    let enclosure = measurements.iter().try_fold(Interval::ZERO, |sum, row| {
        sum.try_add(&Interval::point(row.action())?)
    });
    if let Ok(sum) = enclosure {
        let lower = sum.lower() / count;
        if lower.to_bits() == (sum.upper() / count).to_bits() {
            return lower;
        }
    }
    let total: BigRational = measurements
        .iter()
        .map(|row| BigRational::from_float(row.action()).expect("finite measurement action"))
        .sum();
    (total / BigInt::from(measurements.len()))
        .to_f64()
        .expect("mean is bounded by the finite actions")
}

/// Creates a parent directory for configured output paths when needed.
pub(crate) fn ensure_parent_directory(path: &Path, format: OutputFormat) -> CdtResult<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        create_dir_all(parent).map_err(|err| {
            output_write_error(path, format, OutputWriteStage::CreateParentDirectory, err)
        })?;
    }
    Ok(())
}

/// Builds a typed output preparation error without exposing dependencies in public APIs.
fn output_preparation_error(
    path: &Path,
    format: OutputFormat,
    stage: OutputPreparationStage,
    err: impl Display,
) -> CdtError {
    CdtError::OutputPreparationFailed {
        path: path.display().to_string(),
        format,
        stage,
        detail: err.to_string(),
    }
}

/// Builds a typed output write error without exposing I/O dependencies in public APIs.
fn output_write_error(
    path: &Path,
    format: OutputFormat,
    stage: OutputWriteStage,
    err: impl Display,
) -> CdtError {
    CdtError::OutputWriteFailed {
        path: path.display().to_string(),
        format,
        stage,
        detail: err.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cdt::ergodic_moves::{ErgodicsSystem, MoveResult};
    use crate::cdt::foliation::FoliationError;
    use crate::cdt::metropolis::{CdtMcmcCheckpoint, MetropolisAlgorithm, StepOutcome};
    use crate::cdt::proposal_policy::CdtMoveFamilyDistribution;
    use crate::cdt::triangulation::CdtTriangulation;
    use crate::errors::{ConfigurationSetting, ExpectedConstraint, ObservedValue};
    use approx::assert_relative_eq;
    use serde_json::{Value, from_str, from_value, json, to_string, to_value};
    use std::assert_matches;
    use std::collections::HashSet;
    use std::env;
    use std::fs;
    use std::path::PathBuf;
    use std::process;
    use std::thread;

    fn trace_fixture_outcome(
        step: NonZeroU32,
        outcome: StepOutcome,
        action_before: f64,
        delta_action: Option<f64>,
        action_after: Option<f64>,
    ) -> CdtResult<MonteCarloStepOutcome> {
        if let Some(delta) = delta_action {
            validate_scalar_trace_finite(step, ScalarTraceField::DeltaAction, delta)?;
        }
        if let Some(after) = action_after {
            validate_scalar_trace_finite(step, ScalarTraceField::ActionAfter, after)?;
        }
        match (outcome, delta_action, action_after) {
            (StepOutcome::Accepted, Some(delta_action), Some(action_after)) => {
                MonteCarloStepOutcome::accepted_transition(
                    step,
                    action_before,
                    action_after,
                    delta_action,
                )
            }
            (StepOutcome::Accepted, None, _) | (StepOutcome::NoProposal, Some(_), _) => {
                Err(checkpoint_resume_failed(
                    CheckpointResumeFailure::ScalarTraceDeltaActionMismatch { step: step.get() },
                ))
            }
            (StepOutcome::Accepted, Some(_), None)
            | (StepOutcome::RejectedProposal, _, Some(_))
            | (StepOutcome::NoProposal, None, Some(_)) => Err(checkpoint_resume_failed(
                CheckpointResumeFailure::ScalarTraceActionAfterMismatch { step: step.get() },
            )),
            (StepOutcome::RejectedProposal, delta_action, None) => {
                MonteCarloStepOutcome::rejected_proposal(step, delta_action)
            }
            (StepOutcome::NoProposal, None, None) => Ok(MonteCarloStepOutcome::NoProposal),
            (outcome, _, _) => Err(CdtError::UnexpectedPlannedStepOutcome {
                step: step.get(),
                outcome,
            }),
        }
    }

    impl CdtScalarTraceRow {
        /// Captures one post-step CDT scalar trace row.
        ///
        /// # Errors
        ///
        /// Returns [`CdtError::InvalidSimplexCount`] if the triangulation reports zero
        /// vertices, edges, or triangles at the completed step,
        /// [`CdtError::MeasurementCountOverflow`] if any live count cannot fit the
        /// compact trace storage type, or [`CdtError::CheckpointResumeFailed`] if a
        /// scalar trace field is non-finite.
        #[expect(
            clippy::too_many_arguments,
            reason = "trace rows mirror the upstream step outcome plus CDT scalar observables"
        )]
        pub(crate) fn new(
            step: NonZeroU32,
            outcome: StepOutcome,
            log_prob: f64,
            action: f64,
            triangulation: &CdtTriangulation2D,
            move_type: MoveType,
            delta_action: Option<f64>,
            action_before: f64,
            action_after: Option<f64>,
            seed: Option<u64>,
        ) -> CdtResult<Self> {
            validate_scalar_trace_finite(step, ScalarTraceField::ActionBefore, action_before)?;
            let outcome =
                trace_fixture_outcome(step, outcome, action_before, delta_action, action_after)?;
            let transition = MonteCarloStep::new(step, move_type, action_before, outcome)?;
            Self::capture(&transition, log_prob, action, triangulation, seed)
        }
    }

    #[test]
    fn unchanged_trace_profiles_share_storage_across_results_and_restore() {
        let triangulation = CdtTriangulation2D::from_cdt_strip(4, 8).expect("strip");
        let config = MetropolisConfig::new(1.0, 8, 0, 2)
            .expect("config")
            .with_seed(7);
        let policy =
            CdtMoveFamilyDistribution::from_weights([0.0, 0.0, 1.0, 0.0]).expect("removal policy");
        let checkpoint = MetropolisAlgorithm::new(config, ActionConfig::default())
            .with_policy(policy)
            .run_to_checkpoint(triangulation)
            .expect("unchanged chain");
        let encoded = to_value(&checkpoint).expect("serialize checkpoint");
        let rows = encoded["scalar_trace_rows"]
            .as_array()
            .expect("trajectory records");
        assert!(rows[0].get("slab_triangle_profile").is_some());
        assert!(
            rows[1..]
                .iter()
                .all(|row| row.get("slab_triangle_profile").is_none())
        );
        for row in rows {
            for derived in ["log_prob", "action", "seed", "action_after", "delta_action"] {
                assert!(row.get(derived).is_none(), "redundant column {derived}");
            }
        }
        let mut incomplete = encoded.clone();
        incomplete["scalar_trace_rows"][0]
            .as_object_mut()
            .expect("row")
            .remove("slab_triangle_profile");
        assert_matches!(
            CdtMcmcCheckpoint::from_json(&incomplete.to_string()).map(drop),
            Err(CdtError::CheckpointResumeFailed {
                failure: CheckpointResumeFailure::MissingFirstSlabProfile
            })
        );
        let restored: CdtMcmcCheckpoint = from_value(encoded.clone()).expect("restore checkpoint");
        let profile = restored
            .triangulation()
            .slab_triangle_profile_snapshot()
            .expect("profile");
        for row in restored.scalar_trace_rows_for_test() {
            assert_eq!(row.slab_triangle_profile.as_ptr(), profile.as_ptr());
        }
        for measurement in restored.measurements() {
            assert_eq!(
                measurement.slab_triangle_profile().as_ptr(),
                profile.as_ptr()
            );
        }
        assert_eq!(
            to_value(&restored).expect("serialize")["scalar_trace_rows"],
            encoded["scalar_trace_rows"]
        );

        let results = restored.into_results().expect("results");
        let encoded = to_value(&results).expect("serialize results");
        let restored: SimulationResultsBackend =
            from_value(encoded.clone()).expect("restore results");
        let profile = restored
            .triangulation
            .slab_triangle_profile_snapshot()
            .expect("profile");
        assert!(
            restored
                .scalar_trace_rows
                .iter()
                .all(|row| row.slab_triangle_profile.as_ptr() == profile.as_ptr())
        );
        assert!(
            restored
                .measurements
                .iter()
                .all(|measurement| measurement.slab_triangle_profile.as_ptr() == profile.as_ptr())
        );
        let roundtrip = to_value(&restored).expect("serialize");
        assert_eq!(roundtrip["scalar_trace_rows"], encoded["scalar_trace_rows"]);
        assert_eq!(roundtrip["measurements"], encoded["measurements"]);
    }

    fn metropolis_config(
        temperature: f64,
        steps: u32,
        thermalization_steps: u32,
        measurement_frequency: u32,
    ) -> MetropolisConfig {
        MetropolisConfig::new(
            temperature,
            steps,
            thermalization_steps,
            measurement_frequency,
        )
        .expect("test Metropolis config should be valid")
    }

    fn seeded_metropolis_config(
        temperature: f64,
        steps: u32,
        thermalization_steps: u32,
        measurement_frequency: u32,
        seed: u64,
    ) -> MetropolisConfig {
        MetropolisConfig::new(
            temperature,
            steps,
            thermalization_steps,
            measurement_frequency,
        )
        .expect("test Metropolis config should be valid")
        .with_seed(seed)
    }

    fn action_config(coupling_0: f64, coupling_2: f64, cosmological_constant: f64) -> ActionConfig {
        ActionConfig::new(coupling_0, coupling_2, cosmological_constant)
            .expect("test action config should be valid")
    }

    fn step_number(step: u32) -> NonZeroU32 {
        NonZeroU32::new(step).expect("test step number should be nonzero")
    }

    fn accepted_step(
        step: u32,
        move_type: MoveType,
        action_before: f64,
        action_after: f64,
    ) -> MonteCarloStep {
        MonteCarloStep::accepted_step(
            step_number(step),
            move_type,
            action_before,
            action_after,
            action_after - action_before,
        )
        .expect("test accepted step should satisfy action invariants")
    }

    fn rejected_proposal_step(
        step: u32,
        move_type: MoveType,
        action_before: f64,
        delta_action: Option<f64>,
    ) -> MonteCarloStep {
        MonteCarloStep::rejected_proposal(step_number(step), move_type, action_before, delta_action)
            .expect("test rejected step should satisfy action invariants")
    }

    fn no_proposal_step(step: u32, move_type: MoveType, action_before: f64) -> MonteCarloStep {
        MonteCarloStep::no_proposal(step_number(step), move_type, action_before)
            .expect("test no-proposal step should satisfy action invariants")
    }

    fn measurement(
        step: u32,
        action: f64,
        vertices: u32,
        edges: u32,
        triangles: u32,
    ) -> Measurement {
        Measurement::try_new(step, action, vertices, edges, triangles)
            .expect("test measurement should satisfy action and count invariants")
    }

    fn state_measurement(
        step: u32,
        action: f64,
        triangulation: &CdtTriangulation2D,
    ) -> Measurement {
        Measurement::try_from_simplex_counts(
            step,
            action,
            triangulation
                .simplex_counts()
                .expect("test triangulation should have positive simplex counts"),
        )
        .expect("test triangulation counts should fit measurement storage")
        .try_with_slab_triangle_profile(
            triangulation
                .slab_triangle_profile()
                .expect("test triangulation slab-triangle profile should build"),
        )
        .expect("test triangulation slab-triangle profile should fit its triangle count")
    }

    /// Builds a result container around deterministic geometry for summary-method tests.
    fn results_with(
        config: MetropolisConfig,
        steps: Vec<MonteCarloStep>,
        measurements: Vec<Measurement>,
        triangulation: CdtTriangulation2D,
    ) -> SimulationResultsBackend {
        SimulationResultsBackend {
            proposal_kernel: EmbeddedProposalKernel::MarginalEndpoint,
            config,
            action_config: ActionConfig::default(),
            move_stats: MoveStatistics::new(),
            proposal_stats: ProposalStatistics::new(),
            steps,
            measurements,
            scalar_trace_rows: Vec::new(),
            elapsed_time: Duration::from_millis(100),
            triangulation,
        }
    }

    fn valid_rejected_result(triangulation: CdtTriangulation2D) -> SimulationResultsBackend {
        let config = metropolis_config(1.0, 1, 0, 1);
        let action_config = ActionConfig::default();
        let counts = triangulation
            .simplex_counts()
            .expect("test triangulation should have positive simplex counts");
        let action = action_config.calculate_action(
            counts.vertex_count(),
            counts.edge_count(),
            counts.triangle_count(),
        );
        let mut move_stats = MoveStatistics::new();
        move_stats.record_attempt(MoveType::Move22);
        let initial_slab_triangle_profile = triangulation
            .slab_triangle_profile()
            .expect("initial slab-triangle profile should build");
        let scalar_trace_rows = vec![
            CdtScalarTraceRow::new(
                step_number(1),
                StepOutcome::NoProposal,
                -action / config.temperature(),
                action,
                &triangulation,
                MoveType::Move22,
                None,
                action,
                None,
                config.seed(),
            )
            .expect("trace row should build")
            .with_initial_slab_triangle_profile(initial_slab_triangle_profile),
        ];
        let measurements = vec![
            state_measurement(0, action, &triangulation),
            state_measurement(1, action, &triangulation),
        ];
        SimulationResultsBackend::new(
            config,
            action_config,
            move_stats,
            ProposalStatistics::from_validated_parts(1, 0, 1, 0, 0, 0, 0, 0, 0),
            vec![no_proposal_step(1, MoveType::Move22, action)],
            measurements,
            scalar_trace_rows,
            Duration::ZERO,
            triangulation,
        )
        .expect("valid rejected result should construct")
    }

    fn assert_checkpoint_resume_failure(error: &CdtError, expected: &CheckpointResumeFailure) {
        assert_matches!(
            error,
            CdtError::CheckpointResumeFailed {
                failure
            } if failure == expected
        );
    }

    #[test]
    fn simulation_history_is_a_lazy_exact_view_over_canonical_telemetry() {
        let triangulation = CdtTriangulation::from_cdt_strip(4, 3).expect("CDT strip should build");
        let initial_vertex_count = triangulation.metadata().initial_vertex_count();
        let results = valid_rejected_result(triangulation);
        let mut history = results.simulation_history();

        assert_eq!(history.len(), 4);
        assert_matches!(
            history.next(),
            Some(SimulationEvent::Created {
                vertex_count,
                time_slices: 3,
            }) if vertex_count == initial_vertex_count
        );
        assert_eq!(history.len(), 3);
        assert_matches!(
            history.next(),
            Some(SimulationEvent::MeasurementTaken { step: 0, .. })
        );
        assert_matches!(
            history.next(),
            Some(SimulationEvent::MoveAttempted {
                move_type: MoveType::Move22,
                step: 1,
            })
        );
        assert_matches!(
            history.next(),
            Some(SimulationEvent::MeasurementTaken { step: 1, .. })
        );
        assert_eq!(history.len(), 0);
        assert!(history.next().is_none());
        assert!(history.next().is_none(), "history must be fused");
    }

    #[test]
    fn simulation_history_exact_size_ignores_unreachable_measurements() {
        let triangulation = CdtTriangulation::from_cdt_strip(4, 3).expect("CDT strip should build");
        let counts = triangulation
            .simplex_counts()
            .expect("test triangulation should have positive simplex counts");
        let action = ActionConfig::default().calculate_action(
            counts.vertex_count(),
            counts.edge_count(),
            counts.triangle_count(),
        );
        let steps = vec![
            no_proposal_step(1, MoveType::Move22, action),
            no_proposal_step(2, MoveType::EdgeFlip, action),
        ];
        let measurements = vec![
            state_measurement(0, action, &triangulation),
            state_measurement(99, action, &triangulation),
            state_measurement(2, action, &triangulation),
        ];
        let history = SimulationHistory::new(&triangulation, &steps, &measurements);

        assert_eq!(history.len(), 4);
        assert_eq!(history.count(), 4);
    }

    #[test]
    fn simulation_event_move_type_serializes_as_enum_variant() {
        let event = SimulationEvent::MoveAccepted {
            move_type: MoveType::Move31Remove,
            step: 9,
            action_change: -1.25,
        };

        let value = to_value(&event).expect("event should serialize");

        assert_eq!(
            value,
            json!({
                "MoveAccepted": {
                    "move_type": "Move31Remove",
                    "step": 9,
                    "action_change": -1.25
                }
            })
        );

        let restored: SimulationEvent =
            from_value(value).expect("typed move event should deserialize");
        match restored {
            SimulationEvent::MoveAccepted {
                move_type,
                step,
                action_change,
            } => {
                assert_eq!(move_type, MoveType::Move31Remove);
                assert_eq!(step, 9);
                assert_relative_eq!(action_change, -1.25);
            }
            other => panic!("expected MoveAccepted event, got {other:?}"),
        }
    }

    #[test]
    fn simulation_event_rejects_free_form_move_type_strings() {
        let invalid_json = r#"{"MoveAttempted":{"move_type":"test_move","step":1}}"#;

        let error = from_str::<SimulationEvent>(invalid_json)
            .expect_err("move history should reject unsupported move strings");

        assert!(error.is_data());
        let message = error.to_string();
        assert!(message.contains("unknown variant `test_move`"));
        assert!(message.contains("Move22"));
    }

    #[test]
    fn result_serialization_does_not_duplicate_simulation_history() {
        let results = valid_rejected_result(
            CdtTriangulation::from_cdt_strip(4, 3).expect("CDT strip should build"),
        );
        let payload = to_value(&results).expect("result should serialize");
        let metadata = &payload["triangulation"]["metadata"];

        assert!(metadata.get("simulation_history").is_none());
        assert_eq!(
            metadata["initial_vertex_count"],
            results.triangulation().metadata().initial_vertex_count()
        );
    }

    /// Asserts two equal-length floating-point slices using relative tolerance.
    fn assert_slice_relative_eq(actual: &[f64], expected: &[f64]) {
        assert_eq!(actual.len(), expected.len());
        for (&actual, &expected) in actual.iter().zip(expected) {
            assert_relative_eq!(actual, expected, epsilon = 1e-12);
        }
    }

    /// Asserts two optional estimates match without exact floating-point comparison.
    fn assert_optional_relative_eq(actual: Option<f64>, expected: Option<f64>) {
        match (actual, expected) {
            (Some(actual), Some(expected)) => {
                assert_relative_eq!(actual, expected, epsilon = 1e-12);
            }
            (None, None) => {}
            other => panic!("expected matching optional estimates, got {other:?}"),
        }
    }

    /// Returns a unique temporary path for output-writer tests.
    fn temp_output_path(name: &str) -> PathBuf {
        let thread_name = safe_thread_name();
        env::temp_dir().join(format!(
            "causal-triangulations-{name}-{}-{}",
            process::id(),
            thread_name
        ))
    }

    /// Returns the current test thread name with path separators and
    /// reserved characters removed.
    fn safe_thread_name() -> String {
        thread::current()
            .name()
            .unwrap_or("test")
            .chars()
            .map(|ch| match ch {
                '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
                ch if ch.is_control() => '_',
                ch => ch,
            })
            .collect()
    }

    #[test]
    fn public_constructor_accepts_valid_components_and_preserves_accessors() {
        let config = seeded_metropolis_config(1.5, 1, 0, 1, 23);
        let action_config = action_config(1.0, 0.5, 0.25);
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let counts = triangulation
            .simplex_counts()
            .expect("test triangulation should have positive simplex counts");
        let action = action_config.calculate_action(
            counts.vertex_count(),
            counts.edge_count(),
            counts.triangle_count(),
        );
        let mut move_stats = MoveStatistics::new();
        move_stats.record_attempt(MoveType::Move22);
        move_stats.record_success(MoveType::Move22);
        let proposal_stats = ProposalStatistics::from_validated_parts(1, 7, 0, 0, 0, 0, 0, 1, 0);
        let step = accepted_step(1, MoveType::Move22, action, action);
        let measurements = vec![
            state_measurement(0, action, &triangulation),
            state_measurement(1, action, &triangulation),
        ];
        let elapsed = Duration::from_millis(42);
        let scalar_trace_rows = vec![
            CdtScalarTraceRow::new(
                step.step(),
                StepOutcome::Accepted,
                -action / config.temperature(),
                action,
                &triangulation,
                step.move_type(),
                step.delta_action(),
                step.action_before(),
                step.action_after(),
                config.seed(),
            )
            .expect("trace row should build"),
        ];

        let results = SimulationResultsBackend::new(
            config.clone(),
            action_config.clone(),
            move_stats,
            proposal_stats.clone(),
            vec![step],
            measurements,
            scalar_trace_rows,
            elapsed,
            triangulation,
        )
        .expect("valid result components should construct");

        assert_eq!(results.config(), &config);
        assert_eq!(results.action_config(), &action_config);
        assert_eq!(results.move_stats().total_attempted(), 1);
        assert_eq!(results.move_stats().total_accepted(), 1);
        assert_eq!(results.proposal_stats(), &proposal_stats);
        assert_eq!(results.steps()[0].step().get(), 1);
        assert_eq!(
            results.measurements()[0].slab_triangle_profile(),
            results
                .triangulation()
                .slab_triangle_profile()
                .expect("result triangulation profile should build")
        );
        assert_eq!(results.elapsed_time(), elapsed);
        assert_eq!(results.triangulation().slice_sizes(), &[4, 4, 4]);
    }

    #[test]
    fn public_constructor_rejects_pre_thermalization_measurement_stream() {
        let config = metropolis_config(1.0, 4, 2, 2);
        let mut move_stats = MoveStatistics::new();
        for _ in 0..4 {
            move_stats.record_attempt(MoveType::Move22);
        }
        let steps = (1..=4)
            .map(|step| no_proposal_step(step, MoveType::Move22, f64::from(step)))
            .collect::<Vec<_>>();
        let measurements = vec![
            measurement(0, 0.0, 12, 26, 12),
            measurement(4, 4.0, 12, 26, 12),
        ];
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");

        let error = SimulationResultsBackend::new(
            config,
            ActionConfig::default(),
            move_stats,
            ProposalStatistics::from_validated_parts(4, 0, 4, 0, 0, 0, 0, 0, 0),
            steps,
            measurements,
            Vec::new(),
            Duration::ZERO,
            triangulation,
        )
        .expect_err("pre-thermalization measurements should be rejected");

        assert_matches!(
            error,
            CdtError::CheckpointResumeFailed {
                failure: CheckpointResumeFailure::MeasurementStepMismatch {
                    actual: 0,
                    expected: 2
                }
            }
        );
    }

    #[test]
    fn public_constructor_rejects_missing_scheduled_measurement() {
        let config = metropolis_config(1.0, 4, 2, 2);
        let mut move_stats = MoveStatistics::new();
        for _ in 0..4 {
            move_stats.record_attempt(MoveType::Move22);
        }
        let steps = (1..=4)
            .map(|step| no_proposal_step(step, MoveType::Move22, f64::from(step)))
            .collect::<Vec<_>>();
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");

        let error = SimulationResultsBackend::new(
            config,
            ActionConfig::default(),
            move_stats,
            ProposalStatistics::from_validated_parts(4, 0, 4, 0, 0, 0, 0, 0, 0),
            steps,
            vec![measurement(2, 2.0, 12, 26, 12)],
            Vec::new(),
            Duration::ZERO,
            triangulation,
        )
        .expect_err("missing scheduled measurement should be rejected");

        assert_matches!(
            error,
            CdtError::CheckpointResumeFailed {
                failure: CheckpointResumeFailure::MeasurementCountMismatch {
                    actual: 1,
                    expected: 2
                }
            }
        );
    }

    #[test]
    fn public_constructor_rejects_hard_proposal_failures_with_count() {
        let mut move_stats = MoveStatistics::new();
        move_stats.record_attempt(MoveType::Move22);
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");

        let error = SimulationResultsBackend::new(
            metropolis_config(1.0, 1, 0, 1),
            ActionConfig::default(),
            move_stats,
            ProposalStatistics::from_validated_parts(1, 0, 0, 0, 0, 0, 0, 0, 1),
            vec![no_proposal_step(1, MoveType::Move22, 0.0)],
            vec![
                measurement(0, 0.0, 12, 26, 12),
                measurement(1, 0.0, 12, 26, 12),
            ],
            Vec::new(),
            Duration::ZERO,
            triangulation,
        )
        .expect_err("hard proposal failures cannot appear in completed results");

        assert_matches!(
            error,
            CdtError::CheckpointResumeFailed {
                failure: CheckpointResumeFailure::ProposalHardFailures { actual: 1 }
            }
        );
    }

    #[test]
    fn public_constructor_rejects_proposal_accepted_count_mismatch() {
        let mut move_stats = MoveStatistics::new();
        move_stats.record_attempt(MoveType::Move22);
        move_stats.record_success(MoveType::Move22);
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");

        let error = SimulationResultsBackend::new(
            metropolis_config(1.0, 1, 0, 1),
            ActionConfig::default(),
            move_stats,
            ProposalStatistics::from_validated_parts(1, 1, 1, 0, 0, 0, 0, 0, 0),
            vec![accepted_step(1, MoveType::Move22, 0.0, 0.0)],
            vec![
                measurement(0, 0.0, 12, 26, 12),
                measurement(1, 0.0, 12, 26, 12),
            ],
            Vec::new(),
            Duration::ZERO,
            triangulation,
        )
        .expect_err("accepted proposal totals must match accepted steps");

        assert_matches!(
            error,
            CdtError::CheckpointResumeFailed {
                failure: CheckpointResumeFailure::ProposalAcceptedCountMismatch {
                    actual: 0,
                    expected: 1
                }
            }
        );
    }

    #[test]
    fn public_constructor_rejects_proposal_rejected_count_mismatch() {
        let mut move_stats = MoveStatistics::new();
        move_stats.record_attempt(MoveType::Move22);
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");

        let error = SimulationResultsBackend::new(
            metropolis_config(1.0, 1, 0, 1),
            ActionConfig::default(),
            move_stats,
            ProposalStatistics::from_validated_parts(1, 0, 0, 0, 0, 0, 0, 0, 0),
            vec![no_proposal_step(1, MoveType::Move22, 0.0)],
            vec![
                measurement(0, 0.0, 12, 26, 12),
                measurement(1, 0.0, 12, 26, 12),
            ],
            Vec::new(),
            Duration::ZERO,
            triangulation,
        )
        .expect_err("rejected proposal totals must match rejected steps");

        assert_matches!(
            error,
            CdtError::CheckpointResumeFailed {
                failure: CheckpointResumeFailure::ProposalRejectedCountMismatch {
                    actual: 0,
                    expected: 1
                }
            }
        );
    }

    #[test]
    fn public_constructor_rejects_scalar_trace_length_mismatch() {
        let config = metropolis_config(1.0, 1, 0, 1);
        let mut move_stats = MoveStatistics::new();
        move_stats.record_attempt(MoveType::Move22);
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");

        let error = SimulationResultsBackend::new(
            config,
            ActionConfig::default(),
            move_stats,
            ProposalStatistics::from_validated_parts(1, 0, 1, 0, 0, 0, 0, 0, 0),
            vec![no_proposal_step(1, MoveType::Move22, 0.0)],
            vec![
                measurement(0, 0.0, 12, 26, 12),
                measurement(1, 0.0, 12, 26, 12),
            ],
            Vec::new(),
            Duration::ZERO,
            triangulation,
        )
        .expect_err("scalar trace rows must align with step telemetry");

        assert_checkpoint_resume_failure(
            &error,
            &CheckpointResumeFailure::ScalarTraceLengthMismatch {
                actual: 0,
                expected: 1,
            },
        );
    }

    #[test]
    fn public_constructor_rejects_scalar_trace_acceptance_mismatch() {
        let config = metropolis_config(1.0, 1, 0, 1);
        let mut move_stats = MoveStatistics::new();
        move_stats.record_attempt(MoveType::Move22);
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let scalar_trace_rows = vec![
            CdtScalarTraceRow::new(
                step_number(1),
                StepOutcome::Accepted,
                -0.0 / config.temperature(),
                0.0,
                &triangulation,
                MoveType::Move22,
                Some(0.0),
                0.0,
                Some(0.0),
                config.seed(),
            )
            .expect("trace row should build"),
        ];

        let error = SimulationResultsBackend::new(
            config,
            ActionConfig::default(),
            move_stats,
            ProposalStatistics::from_validated_parts(1, 0, 1, 0, 0, 0, 0, 0, 0),
            vec![no_proposal_step(1, MoveType::Move22, 0.0)],
            vec![
                measurement(0, 0.0, 12, 26, 12),
                measurement(1, 0.0, 12, 26, 12),
            ],
            scalar_trace_rows,
            Duration::ZERO,
            triangulation,
        )
        .expect_err("scalar trace outcomes must match step acceptance");

        assert_matches!(
            error,
            CdtError::CheckpointResumeFailed {
                failure: CheckpointResumeFailure::ScalarTraceOutcomeMismatch {
                    step: 1,
                    actual: StepOutcome::Accepted,
                    expected: StepOutcome::NoProposal
                }
            }
        );
    }

    #[test]
    fn accepted_trace_row_rejects_inconsistent_action_triples() {
        for (before, delta, after) in [(4.25, -0.5, 3.5), (4.0, -0.25, 3.5), (4.0, -0.5, 3.25)] {
            let error = trace_fixture_outcome(
                step_number(1),
                StepOutcome::Accepted,
                before,
                Some(delta),
                Some(after),
            )
            .expect_err("an accepted row must reconcile its action and delta");
            assert_checkpoint_resume_failure(
                &error,
                &CheckpointResumeFailure::StepActionAfterDeltaMismatch { step: 1 },
            );
        }
    }

    #[test]
    fn public_constructor_rejects_scalar_trace_action_mismatches() {
        let config = seeded_metropolis_config(1.5, 1, 0, 1, 23);
        let step = accepted_step(1, MoveType::Move22, 4.0, 3.5);
        // The comparison allows 8 epsilon times the action magnitude.
        // This offset fits the tolerance at 4.0 and exceeds it at 3.5.
        let offset = 32.0 * f64::EPSILON;
        let cases = [
            (
                -3.5 / config.temperature(),
                3.5,
                Some(-0.75),
                4.25,
                Some(3.5),
                CheckpointResumeFailure::ScalarTraceActionBeforeMismatch { step: 1 },
            ),
            (
                -3.75 / config.temperature(),
                3.75,
                Some(-0.25),
                4.0,
                Some(3.75),
                CheckpointResumeFailure::ScalarTraceDeltaActionMismatch { step: 1 },
            ),
            (
                -(3.5 + offset) / config.temperature(),
                3.5 + offset,
                Some(-0.5),
                4.0 + offset,
                Some(3.5 + offset),
                CheckpointResumeFailure::ScalarTraceActionAfterMismatch { step: 1 },
            ),
            (
                -3.25 / config.temperature(),
                3.25,
                Some(-0.5),
                4.0,
                Some(3.5),
                CheckpointResumeFailure::ScalarTraceActionMismatch { step: 1 },
            ),
            (
                -4.0 / config.temperature(),
                3.5,
                Some(-0.5),
                4.0,
                Some(3.5),
                CheckpointResumeFailure::ScalarTraceLogProbMismatch { step: 1 },
            ),
        ];

        for (log_prob, action, delta_action, action_before, action_after, expected) in cases {
            let mut move_stats = MoveStatistics::new();
            move_stats.record_attempt(MoveType::Move22);
            move_stats.record_success(MoveType::Move22);
            let triangulation =
                CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
            let row = CdtScalarTraceRow::new(
                step.step(),
                StepOutcome::Accepted,
                log_prob,
                action,
                &triangulation,
                step.move_type(),
                delta_action,
                action_before,
                action_after,
                config.seed(),
            )
            .expect("each row describes an internally consistent accepted transition");

            let error = SimulationResultsBackend::new(
                config.clone(),
                ActionConfig::default(),
                move_stats,
                ProposalStatistics::from_validated_parts(1, 7, 0, 0, 0, 0, 0, 1, 0),
                vec![step.clone()],
                vec![
                    measurement(0, 4.0, 12, 26, 12),
                    measurement(1, 3.5, 12, 26, 12),
                ],
                vec![row],
                Duration::ZERO,
                triangulation,
            )
            .expect_err("scalar trace action telemetry must match step telemetry");

            assert_checkpoint_resume_failure(&error, &expected);
        }
    }

    #[test]
    fn public_constructor_rejects_scalar_trace_seed_mismatch() {
        let config = seeded_metropolis_config(1.0, 1, 0, 1, 23);
        let step = no_proposal_step(1, MoveType::Move22, 0.0);
        let mut move_stats = MoveStatistics::new();
        move_stats.record_attempt(MoveType::Move22);
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let scalar_trace_rows = vec![
            CdtScalarTraceRow::new(
                step.step(),
                StepOutcome::NoProposal,
                -0.0 / config.temperature(),
                0.0,
                &triangulation,
                step.move_type(),
                None,
                0.0,
                None,
                Some(99),
            )
            .expect("row should build before cross-telemetry validation"),
        ];

        let error = SimulationResultsBackend::new(
            config,
            ActionConfig::default(),
            move_stats,
            ProposalStatistics::from_validated_parts(1, 0, 1, 0, 0, 0, 0, 0, 0),
            vec![step],
            vec![
                measurement(0, 0.0, 12, 26, 12),
                measurement(1, 0.0, 12, 26, 12),
            ],
            scalar_trace_rows,
            Duration::ZERO,
            triangulation,
        )
        .expect_err("scalar trace seed must match simulation config");

        assert_checkpoint_resume_failure(
            &error,
            &CheckpointResumeFailure::ScalarTraceSeedMismatch {
                step: 1,
                actual: Some(99),
                expected: Some(23),
            },
        );
    }

    #[test]
    fn scalar_trace_validation_rejects_step_and_move_mismatches() {
        let config = metropolis_config(1.0, 1, 0, 1);
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let step = no_proposal_step(1, MoveType::Move22, 0.0);
        let cases = [
            (
                CdtScalarTraceRow::new(
                    step_number(2),
                    StepOutcome::NoProposal,
                    -0.0 / config.temperature(),
                    0.0,
                    &triangulation,
                    MoveType::Move22,
                    None,
                    0.0,
                    None,
                    config.seed(),
                )
                .expect("trace row should build"),
                CheckpointResumeFailure::ScalarTraceStepMismatch {
                    actual: 2,
                    expected: 1,
                },
            ),
            (
                CdtScalarTraceRow::new(
                    step.step(),
                    StepOutcome::NoProposal,
                    -0.0 / config.temperature(),
                    0.0,
                    &triangulation,
                    MoveType::EdgeFlip,
                    None,
                    0.0,
                    None,
                    config.seed(),
                )
                .expect("trace row should build"),
                CheckpointResumeFailure::ScalarTraceMoveTypeMismatch {
                    step: 1,
                    actual: MoveType::EdgeFlip,
                    expected: MoveType::Move22,
                },
            ),
        ];

        for (row, expected) in cases {
            let error = validate_scalar_trace_rows(
                &config,
                &ProposalStatistics::from_validated_parts(1, 0, 1, 0, 0, 0, 0, 0, 0),
                &MoveStatistics::new(),
                std::slice::from_ref(&step),
                &[row],
            )
            .expect_err("scalar trace row identity must match step telemetry");

            assert_checkpoint_resume_failure(&error, &expected);
        }
    }

    #[test]
    fn scalar_trace_validation_rejects_optional_delta_action_presence_mismatch() {
        let config = metropolis_config(1.0, 1, 0, 1);
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let step = rejected_proposal_step(1, MoveType::Move22, 4.0, Some(0.5));
        let row = CdtScalarTraceRow::new(
            step.step(),
            StepOutcome::RejectedProposal,
            -4.0 / config.temperature(),
            4.0,
            &triangulation,
            step.move_type(),
            None,
            step.action_before(),
            step.action_after(),
            config.seed(),
        )
        .expect("row should build before cross-telemetry validation");

        let error = validate_scalar_trace_rows(
            &config,
            &ProposalStatistics::from_validated_parts(1, 7, 0, 0, 0, 0, 0, 1, 0),
            &MoveStatistics::new(),
            &[step],
            &[row],
        )
        .expect_err("optional delta_action presence must match step telemetry");

        assert_checkpoint_resume_failure(
            &error,
            &CheckpointResumeFailure::ScalarTraceDeltaActionMismatch { step: 1 },
        );
    }

    #[test]
    fn scalar_trace_validation_rejects_aggregate_counter_mismatches() {
        let config = metropolis_config(1.0, 1, 0, 1);
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let accepted_step = accepted_step(1, MoveType::Move22, 4.0, 3.5);
        let rejected_step = rejected_proposal_step(1, MoveType::Move22, 4.0, Some(0.5));
        let no_proposal_step = no_proposal_step(1, MoveType::Move22, 4.0);
        let accepted_row = CdtScalarTraceRow::new(
            accepted_step.step(),
            StepOutcome::Accepted,
            -3.5 / config.temperature(),
            3.5,
            &triangulation,
            accepted_step.move_type(),
            accepted_step.delta_action(),
            accepted_step.action_before(),
            accepted_step.action_after(),
            config.seed(),
        )
        .expect("accepted scalar trace row should build");
        let rejected_row = CdtScalarTraceRow::new(
            rejected_step.step(),
            StepOutcome::RejectedProposal,
            -4.0 / config.temperature(),
            4.0,
            &triangulation,
            rejected_step.move_type(),
            rejected_step.delta_action(),
            rejected_step.action_before(),
            rejected_step.action_after(),
            config.seed(),
        )
        .expect("rejected scalar trace row should build");
        let no_proposal_row = CdtScalarTraceRow::new(
            no_proposal_step.step(),
            StepOutcome::NoProposal,
            -4.0 / config.temperature(),
            4.0,
            &triangulation,
            no_proposal_step.move_type(),
            no_proposal_step.delta_action(),
            no_proposal_step.action_before(),
            no_proposal_step.action_after(),
            config.seed(),
        )
        .expect("no-proposal scalar trace row should build");
        let cases = [
            (
                accepted_step,
                accepted_row,
                ProposalStatistics::from_validated_parts(1, 7, 0, 0, 0, 0, 0, 0, 0),
                CheckpointResumeFailure::ScalarTraceAcceptedCountMismatch {
                    actual: 1,
                    expected: 0,
                },
            ),
            (
                rejected_step,
                rejected_row,
                ProposalStatistics::from_validated_parts(1, 7, 0, 0, 0, 0, 0, 0, 0),
                CheckpointResumeFailure::ScalarTraceRejectedProposalCountMismatch {
                    actual: 1,
                    expected: 0,
                },
            ),
            (
                no_proposal_step,
                no_proposal_row,
                ProposalStatistics::from_validated_parts(1, 0, 0, 0, 0, 0, 0, 0, 0),
                CheckpointResumeFailure::ScalarTraceNoProposalCountMismatch {
                    actual: 1,
                    expected: 0,
                },
            ),
        ];

        for (step, row, proposal_stats, expected) in cases {
            let error = validate_scalar_trace_rows(
                &config,
                &proposal_stats,
                &MoveStatistics::new(),
                &[step],
                &[row],
            )
            .expect_err("scalar trace aggregate counters must match proposal telemetry");

            assert_checkpoint_resume_failure(&error, &expected);
        }
    }

    #[test]
    fn scalar_trace_export_encodes_rejected_rows_and_absent_seed_observables() {
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let mut row = CdtScalarTraceRow::new(
            step_number(1),
            StepOutcome::RejectedProposal,
            -4.0,
            4.0,
            &triangulation,
            MoveType::Move22,
            Some(0.5),
            4.0,
            None,
            None,
        )
        .expect("rejected trace row should build");
        row.slab_triangle_profile =
            SlabTriangleProfile::try_new(vec![2, 4]).expect("valid profile");
        let mut results = results_with(
            metropolis_config(1.0, 1, 0, 1),
            Vec::new(),
            Vec::new(),
            triangulation,
        );
        results.scalar_trace_rows = vec![row];

        let trace = results.scalar_trace().expect("scalar trace should export");
        assert_eq!(trace.len(), 1);
        assert_eq!(
            trace.observable_names(),
            &[
                "action",
                "vertices",
                "edges",
                "triangles",
                "move_family",
                "delta_action",
                "delta_action_present",
                "action_before",
                "action_after",
                "action_after_present",
                "seed_low_u32",
                "seed_high_u32",
                "seed_present",
                "slab_triangle_profile_0",
                "slab_triangle_profile_1",
                "physical_action",
                "fixing_action",
            ]
        );
        let record = &trace.records()[0];
        assert_eq!(record.outcome(), TraceStepOutcome::rejected_proposal());
        assert_relative_eq!(record.log_prob(), -4.0);
        let expected = [
            4.0,
            12.0,
            23.0,
            12.0,
            22.0,
            0.5,
            1.0,
            4.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            2.0,
            4.0,
            23.0 * ActionConfig::default().cosmological_constant(),
            0.0,
        ];
        assert_eq!(record.observable_values().len(), expected.len());
        for (&actual, expected) in record.observable_values().iter().zip(expected) {
            assert_relative_eq!(actual, expected, epsilon = 0.0, max_relative = 0.0);
        }
    }

    #[test]
    fn scalar_trace_row_rejects_outcome_payload_mismatch_before_storage() {
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let cases = [
            (
                StepOutcome::Accepted,
                None,
                Some(4.0),
                CheckpointResumeFailure::ScalarTraceDeltaActionMismatch { step: 1 },
            ),
            (
                StepOutcome::Accepted,
                Some(0.0),
                None,
                CheckpointResumeFailure::ScalarTraceActionAfterMismatch { step: 1 },
            ),
            (
                StepOutcome::RejectedProposal,
                Some(0.0),
                Some(4.0),
                CheckpointResumeFailure::ScalarTraceActionAfterMismatch { step: 1 },
            ),
            (
                StepOutcome::NoProposal,
                Some(0.0),
                None,
                CheckpointResumeFailure::ScalarTraceDeltaActionMismatch { step: 1 },
            ),
            (
                StepOutcome::NoProposal,
                None,
                Some(4.0),
                CheckpointResumeFailure::ScalarTraceActionAfterMismatch { step: 1 },
            ),
        ];

        for (outcome, delta_action, action_after, expected) in cases {
            let error = CdtScalarTraceRow::new(
                step_number(1),
                outcome,
                -4.0,
                4.0,
                &triangulation,
                MoveType::Move22,
                delta_action,
                4.0,
                action_after,
                None,
            )
            .expect_err("scalar trace rows should reject mismatched outcome payloads");

            assert_checkpoint_resume_failure(&error, &expected);
        }
    }

    #[test]
    fn scalar_trace_row_rejects_nonfinite_numeric_fields_before_storage() {
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let cases = [
            (
                ScalarTraceField::LogProb,
                StepOutcome::RejectedProposal,
                f64::NAN,
                0.0,
                None,
                0.0,
                None,
            ),
            (
                ScalarTraceField::Action,
                StepOutcome::RejectedProposal,
                -0.0,
                f64::INFINITY,
                None,
                0.0,
                None,
            ),
            (
                ScalarTraceField::ActionBefore,
                StepOutcome::RejectedProposal,
                -0.0,
                0.0,
                None,
                f64::NEG_INFINITY,
                None,
            ),
            (
                ScalarTraceField::DeltaAction,
                StepOutcome::RejectedProposal,
                -0.0,
                0.0,
                Some(f64::NAN),
                0.0,
                None,
            ),
            (
                ScalarTraceField::ActionAfter,
                StepOutcome::Accepted,
                -0.0,
                0.0,
                Some(0.0),
                0.0,
                Some(f64::INFINITY),
            ),
        ];

        for (
            expected_field,
            outcome,
            log_prob,
            action,
            delta_action,
            action_before,
            action_after,
        ) in cases
        {
            let error = CdtScalarTraceRow::new(
                step_number(1),
                outcome,
                log_prob,
                action,
                &triangulation,
                MoveType::Move22,
                delta_action,
                action_before,
                action_after,
                None,
            )
            .expect_err("non-finite scalar trace fields should be rejected");

            assert_matches!(
                error,
                CdtError::CheckpointResumeFailed {
                    failure: CheckpointResumeFailure::NonFiniteScalarTraceValue {
                        step: 1,
                        field,
                    }
                } if field == expected_field
            );
        }
    }

    #[test]
    fn public_constructor_rejects_invalid_metropolis_config() {
        let error =
            MetropolisConfig::new(0.0, 1, 0, 1).expect_err("zero temperature should be rejected");

        assert_matches!(
            error,
            CdtError::InvalidSimulationConfiguration {
                setting: ConfigurationSetting::Temperature,
                provided_value: ObservedValue::Float(value),
                expected: ExpectedConstraint::PositiveFiniteReciprocal,
            } if value.to_bits() == 0.0_f64.to_bits()
        );
    }

    #[test]
    fn public_constructor_rejects_invalid_action_config() {
        let error = ActionConfig::new(f64::NAN, 0.0, 0.0)
            .expect_err("non-finite action coupling should be rejected");

        assert_matches!(
            error,
            CdtError::InvalidConfiguration {
                setting: ConfigurationSetting::Coupling0,
                provided_value: ObservedValue::Float(value),
                expected: ExpectedConstraint::Finite,
            } if value.is_nan()
        );
    }

    #[test]
    fn public_constructor_rejects_stale_final_foliation() {
        let mut triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let vertex = triangulation
            .geometry()
            .vertices()
            .next()
            .expect("strip should contain vertices");
        let label = triangulation
            .geometry()
            .vertex_data_by_key(vertex.vertex_key())
            .expect("strip vertices should be labeled");
        triangulation
            .set_vertex_data(&vertex, Some(label))
            .expect("rewriting an existing label should mark foliation stale");

        let error = SimulationResultsBackend::new(
            metropolis_config(1.0, 1, 0, 1),
            ActionConfig::default(),
            MoveStatistics::new(),
            ProposalStatistics::new(),
            vec![no_proposal_step(1, MoveType::Move22, 0.0)],
            vec![
                measurement(0, 0.0, 12, 26, 12),
                measurement(1, 0.0, 12, 26, 12),
            ],
            Vec::new(),
            Duration::ZERO,
            triangulation,
        )
        .expect_err("stale foliation should be rejected");

        assert_matches!(
            error,
            CdtError::Foliation(FoliationError::StaleBookkeeping { .. })
        );
    }

    #[test]
    fn deserialization_rejects_invalid_metropolis_config() {
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let results = valid_rejected_result(triangulation);
        let json = to_string(&results).expect("results should serialize");
        let roundtrip: SimulationResultsBackend =
            from_str(&json).expect("valid serialized results should load");
        assert_relative_eq!(roundtrip.config.temperature(), 1.0);

        let invalid_json = json.replacen("\"temperature\":1.0", "\"temperature\":0.0", 1);
        assert_ne!(invalid_json, json);

        let error = from_str::<SimulationResultsBackend>(&invalid_json)
            .expect_err("validated deserialization should reject zero temperature");
        let message = error.to_string();
        assert!(
            message.contains("temperature") && message.contains("finite and positive"),
            "serde error should preserve validation context, got {message}"
        );
    }

    #[test]
    fn deserialization_rejects_retired_parallel_step_stream() {
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let results = valid_rejected_result(triangulation);
        let mut payload = to_value(&results).expect("results should serialize");
        payload["steps"] = serde_json::json!([]);

        let error = from_str::<SimulationResultsBackend>(&payload.to_string())
            .expect_err("zero Monte Carlo step telemetry should fail while parsing");
        assert!(error.to_string().contains("unknown field `steps`"));
    }

    #[test]
    fn deserialization_rejects_action_history_detached_from_final_geometry() {
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let results = valid_rejected_result(triangulation);
        let mut payload = to_value(&results).expect("results should serialize");
        let tampered_action = results.steps()[0].action_before() + 1.0;
        payload["scalar_trace_rows"][0]["action_before"] =
            to_value(tampered_action).expect("action should serialize");
        payload["measurements"][1]["action"] =
            to_value(tampered_action).expect("action should serialize");
        // Keep the new redundant action component consistent with the forged
        // bare action so this still reaches the geometry/history boundary.
        payload["measurements"][1]["physical_action"] =
            to_value(tampered_action).expect("physical action should serialize");

        let error = from_str::<SimulationResultsBackend>(&payload.to_string())
            .expect_err("a self-consistent but detached action history should be rejected");

        assert!(
            error
                .to_string()
                .contains("action_before does not match the reconstructed state"),
            "unexpected serde error: {error}"
        );
    }

    #[test]
    fn deserialization_rejects_measurement_counts_detached_from_step_state() {
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let results = valid_rejected_result(triangulation);
        let mut payload = to_value(&results).expect("results should serialize");
        payload["measurements"][0]["vertices"] =
            to_value(results.measurements()[0].vertices().get() + 1)
                .expect("count should serialize");

        let error = from_str::<SimulationResultsBackend>(&payload.to_string())
            .expect_err("measurement counts must match the reconstructed state");

        assert!(
            error
                .to_string()
                .contains("measurement vertices count does not match the reconstructed state"),
            "unexpected serde error: {error}"
        );
    }

    #[test]
    fn deserialization_rejects_initial_measurement_profile_detached_from_step_zero() {
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let results = valid_rejected_result(triangulation);
        let mut payload = to_value(&results).expect("results should serialize");
        payload["measurements"][0]["slab_triangle_profile"] =
            to_value([3_u32, 4, 5]).expect("profile should serialize");

        let error = from_str::<SimulationResultsBackend>(&payload.to_string())
            .expect_err("the step-0 profile must match the retained initial state");

        assert!(
            error.to_string().contains(
                "measurement slab-triangle profile does not match the reconstructed state"
            ),
            "unexpected serde error: {error}"
        );
    }

    #[test]
    fn measured_rings_match_reconstructed_states_before_and_after_volume_changes() {
        for (move_type, before_profile, after_profile, forged_profile) in [
            (
                MoveType::Move13Add,
                [4, 4, 4, 4],
                [5, 4, 4, 4],
                [4, 5, 3, 5],
            ),
            (
                MoveType::Move31Remove,
                [5, 4, 4, 4],
                [4, 4, 4, 4],
                [3, 5, 3, 5],
            ),
        ] {
            let before =
                CdtTriangulation2D::from_toroidal_cdt_spatial_vertex_profile(&before_profile)
                    .expect("initial torus");
            let after =
                CdtTriangulation2D::from_toroidal_cdt_spatial_vertex_profile(&after_profile)
                    .expect("final torus");
            let initial = state_measurement(0, 0.0, &before)
                .try_with_spatial_loop_lengths(before_profile.to_vec())
                .expect("initial ring lengths");
            let at_change = state_measurement(1, 0.0, &after)
                .try_with_spatial_loop_lengths(after_profile.to_vec())
                .expect("post-change ring lengths");
            let after_flip = state_measurement(2, 0.0, &after)
                .try_with_spatial_loop_lengths(after_profile.to_vec())
                .expect("edge flip preserves ring lengths");
            let measurements = [initial, at_change, after_flip];
            let steps = [
                accepted_step(1, move_type, 0.0, 0.0),
                accepted_step(2, MoveType::Move22, 0.0, 0.0),
                rejected_proposal_step(3, MoveType::Move13Add, 0.0, Some(0.0)),
            ];
            let mut rows = steps.map(|step| {
                CdtScalarTraceRow::capture(&step, 0.0, 0.0, &after, None).expect("checked row")
            });
            rows[0].initial_slab_triangle_profile =
                Some(before.slab_triangle_profile().expect("initial slabs"));
            assert_eq!(
                periodic_start_from_history(&after, &rows, &measurements, None)
                    .expect("valid trajectory"),
                before_profile
            );

            let prefix = CdtScalarTraceRow::capture(
                &no_proposal_step(1, MoveType::Move22, 0.0),
                0.0,
                0.0,
                &before,
                None,
            )
            .expect("last validated prefix row");
            let suffix = CdtScalarTraceRow::capture(
                &accepted_step(2, move_type, 0.0, 0.0),
                0.0,
                0.0,
                &after,
                None,
            )
            .expect("first suffix row changes the seam ring");
            assert_eq!(
                periodic_start_from_history(&after, &[suffix], &[], Some(&prefix))
                    .expect("volume change across the checkpoint boundary"),
                before_profile
            );

            for index in [0, 1, 2] {
                let forged_profile = if index == 0 {
                    let [a, b, c, d] = before_profile;
                    [a - 1, b + 1, c - 1, d + 1]
                } else {
                    forged_profile
                };
                let mut forged = measurements.clone();
                forged[index] = forged[index]
                    .clone()
                    .try_with_spatial_loop_lengths(forged_profile.to_vec())
                    .expect("forged profile preserves total volume");
                assert_matches!(
                    periodic_start_from_history(&after, &rows, &forged, None),
                    Err(CdtError::SpatialLoop(SpatialLoopError::InvalidProfile { profile, .. }))
                        if profile == forged_profile
                );
            }
        }
    }

    #[test]
    fn deserialization_rejects_trace_counts_detached_from_step_state() {
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let results = valid_rejected_result(triangulation);
        let mut payload = to_value(&results).expect("results should serialize");
        payload["scalar_trace_rows"][0]["vertices"] =
            to_value(results.measurements()[1].vertices().get() + 1)
                .expect("count should serialize");

        let error = from_str::<SimulationResultsBackend>(&payload.to_string())
            .expect_err("trace counts must match the reconstructed state");

        assert!(
            error
                .to_string()
                .contains("scalar trace vertices count does not match the reconstructed state"),
            "unexpected serde error: {error}"
        );
    }

    #[test]
    fn deserialization_rejects_final_profiles_detached_from_final_geometry() {
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let results = valid_rejected_result(triangulation);
        let mut payload = to_value(&results).expect("results should serialize");
        let tampered_profile = to_value([3_u32, 4, 5]).expect("profile should serialize");
        payload["scalar_trace_rows"][0]["slab_triangle_profile"] = tampered_profile.clone();
        payload["measurements"][1]["slab_triangle_profile"] = tampered_profile;

        let error = from_str::<SimulationResultsBackend>(&payload.to_string())
            .expect_err("final profiles must match the restored triangulation");

        assert!(
            error.to_string().contains(
                "measurement slab-triangle profile does not match the reconstructed state"
            ),
            "unexpected serde error: {error}"
        );
    }

    #[test]
    fn construction_snapshot_rejects_measurement_detached_from_geometry() {
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let action_config = ActionConfig::default();
        let counts = triangulation
            .simplex_counts()
            .expect("test triangulation should have positive simplex counts");
        let action = action_config.calculate_action(
            counts.vertex_count(),
            counts.edge_count(),
            counts.triangle_count(),
        );
        let measurement = state_measurement(0, action + 1.0, &triangulation);

        let error = SimulationResultsBackend::new(
            metropolis_config(1.0, 1, 0, 1),
            action_config,
            MoveStatistics::new(),
            ProposalStatistics::new(),
            Vec::new(),
            vec![measurement],
            Vec::new(),
            Duration::ZERO,
            triangulation,
        )
        .expect_err("construction snapshots must bind their measurement to final geometry");

        assert_matches!(
            error,
            CdtError::CheckpointResumeFailed {
                failure: CheckpointResumeFailure::MeasurementActionStateMismatch { step: 0, .. }
            }
        );
    }

    #[test]
    fn deserialization_rejects_zero_scalar_trace_step() {
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let results = valid_rejected_result(triangulation);
        let mut payload = to_value(&results).expect("results should serialize");
        payload["scalar_trace_rows"][0]["step"] = to_value(0_u32).expect("step should serialize");

        let error = from_str::<SimulationResultsBackend>(&payload.to_string())
            .expect_err("zero scalar trace step should fail while parsing");
        assert!(
            error
                .to_string()
                .contains("scalar trace step must be nonzero"),
            "unexpected serde error: {error}"
        );
    }

    #[test]
    fn deserialization_rejects_zero_measurement_counts_by_field() {
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let results = valid_rejected_result(triangulation);

        for field in ["vertices", "edges", "triangles"] {
            let mut payload = to_value(&results).expect("results should serialize");
            payload["measurements"][0][field] = to_value(0_u32).expect("count should serialize");

            let error = from_str::<SimulationResultsBackend>(&payload.to_string())
                .expect_err("zero measurement count should fail while parsing");
            let message = error.to_string();
            assert!(
                message.contains("Invalid measurement count") && message.contains(field),
                "unexpected serde error for {field}: {message}"
            );
        }
    }

    #[test]
    fn deserialization_rejects_zero_scalar_trace_counts_by_field() {
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let results = valid_rejected_result(triangulation);

        for field in ["vertices", "edges", "triangles"] {
            let mut payload = to_value(&results).expect("results should serialize");
            payload["scalar_trace_rows"][0][field] =
                to_value(0_u32).expect("count should serialize");

            let error = from_str::<SimulationResultsBackend>(&payload.to_string())
                .expect_err("zero scalar trace count should fail while parsing");
            let message = error.to_string();
            assert!(
                message.contains("Invalid scalar trace count") && message.contains(field),
                "unexpected serde error for {field}: {message}"
            );
        }
    }

    #[test]
    fn deserialization_rejects_scalar_trace_slab_triangle_profile_above_triangle_count() {
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let results = valid_rejected_result(triangulation);
        let mut payload = to_value(&results).expect("results should serialize");
        payload["scalar_trace_rows"][0]["slab_triangle_profile"] =
            to_value([13_u32]).expect("slab-triangle profile should serialize");

        let error = from_str::<SimulationResultsBackend>(&payload.to_string())
            .expect_err("scalar trace slab-triangle profile cannot exceed stored triangle count");

        assert!(
            error
                .to_string()
                .contains("scalar trace slab-triangle profile total 13")
                && error.to_string().contains("triangle count 12"),
            "unexpected serde error: {error}"
        );
    }

    #[test]
    fn deserialization_rejects_tampered_initial_measurement_and_trace_profiles() {
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let results = valid_rejected_result(triangulation);
        let mut payload = to_value(&results).expect("results should serialize");
        let tampered_profile = to_value([13_u32]).expect("slab-triangle profile should serialize");
        payload["measurements"][0]["slab_triangle_profile"] = tampered_profile.clone();
        payload["scalar_trace_rows"][0]["initial_slab_triangle_profile"] = tampered_profile;

        let error = from_str::<SimulationResultsBackend>(&payload.to_string())
            .expect_err("oversized initial profiles must not reconstruct step zero");

        assert!(
            error.to_string().contains("slab-triangle profile")
                && error.to_string().contains("triangle count 12"),
            "unexpected serde error: {error}"
        );
    }

    #[test]
    fn deserialization_rejects_initial_trace_profile_above_triangle_count() {
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let results = valid_rejected_result(triangulation);
        let mut payload = to_value(&results).expect("results should serialize");
        payload["scalar_trace_rows"][0]["initial_slab_triangle_profile"] =
            to_value([13_u32]).expect("slab-triangle profile should serialize");

        let error = from_str::<SimulationResultsBackend>(&payload.to_string())
            .expect_err("the retained initial trace profile cannot exceed its triangle count");

        assert!(
            error
                .to_string()
                .contains("scalar trace slab-triangle profile total 13")
                && error.to_string().contains("triangle count 12"),
            "unexpected serde error: {error}"
        );
    }

    #[test]
    fn trajectory_validation_accepts_pre_step_profile_after_first_step_removal() {
        let mut triangulation =
            CdtTriangulation::from_toroidal_cdt(8, 8).expect("toroidal CDT should build");
        let mut moves = ErgodicsSystem::with_seed(0);
        assert_eq!(
            moves.attempt_13_move(&mut triangulation),
            MoveResult::Success,
            "fixture setup should expose an inverse removal site"
        );
        let config = seeded_metropolis_config(1.0, 1, 0, 1, 13);
        let action_config = ActionConfig::default();
        let action_before = action_config.calculate_action(
            triangulation.vertex_count(),
            triangulation.edge_count(),
            triangulation.face_count(),
        );
        let initial_measurement = state_measurement(0, action_before, &triangulation);
        let initial_profile = triangulation
            .slab_triangle_profile()
            .expect("initial profile");
        // This tests trajectory reconstruction, not a seed-specific acceptance
        // draw. Realize an actual inverse on the original geometry; the sampler
        // contract does not promise a particular first proposal is accepted.
        assert!((0..64).any(|_| {
            let result = moves.attempt_31_move(&mut triangulation);
            assert!(
                !matches!(result, MoveResult::HardFailure(_)),
                "inverse removal failed: {result:?}"
            );
            result == MoveResult::Success
        }));
        let action_after = action_config.calculate_action(
            triangulation.vertex_count(),
            triangulation.edge_count(),
            triangulation.face_count(),
        );
        let step = accepted_step(1, MoveType::Move31Remove, action_before, action_after);
        let row = CdtScalarTraceRow::new(
            step_number(1),
            StepOutcome::Accepted,
            -action_after / config.temperature(),
            action_after,
            &triangulation,
            step.move_type(),
            step.delta_action(),
            action_before,
            Some(action_after),
            config.seed(),
        )
        .expect("real removal trace")
        .with_initial_slab_triangle_profile(initial_profile);
        let measurements = vec![
            initial_measurement,
            state_measurement(1, action_after, &triangulation),
        ];
        let mut move_stats = MoveStatistics::new();
        move_stats.record_attempt(MoveType::Move31Remove);
        move_stats.record_success(MoveType::Move31Remove);
        let results = SimulationResultsBackend::new(
            config,
            action_config,
            move_stats,
            ProposalStatistics::from_validated_parts(1, 1, 0, 0, 0, 0, 0, 1, 0),
            vec![step],
            measurements,
            vec![row],
            Duration::ZERO,
            triangulation,
        )
        .expect("one-step real-removal trajectory should validate");

        assert!(results.steps()[0].accepted());
        assert_eq!(results.steps()[0].move_type(), MoveType::Move31Remove);
        let encoded = to_value(&results).expect("encode trajectory");
        let records = from_value(encoded["scalar_trace_rows"].clone()).expect("parse records");
        let row = restore_trajectory(records, &results.config)
            .expect("pre-step profile uses pre-step counts")
            .pop()
            .expect("one row");
        let initial_total = slab_triangle_profile_total(
            row.initial_slab_triangle_profile
                .as_deref()
                .expect("first scalar row should retain the initial profile"),
        )
        .expect("initial profile should be non-empty");
        assert!(initial_total > u64::from(row.triangles.get()));

        validate_trajectory_observables(
            &results.action_config,
            &results.steps,
            &results.measurements,
            std::slice::from_ref(&row),
            None,
            &results.triangulation,
        )
        .expect("pre-step profile should validate against reconstructed initial counts");
    }

    #[test]
    fn deserialization_rejects_measurement_slab_triangle_profile_above_triangle_count() {
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let results = valid_rejected_result(triangulation);
        let mut payload = to_value(&results).expect("results should serialize");
        payload["measurements"][0]["slab_triangle_profile"] =
            to_value([13_u32]).expect("slab-triangle profile should serialize");

        let error = from_str::<SimulationResultsBackend>(&payload.to_string())
            .expect_err("measurement slab-triangle profile cannot exceed stored triangle count");

        assert!(
            error
                .to_string()
                .contains("Invalid measurement slab-triangle profile at step 0: total 13")
                && error.to_string().contains("triangle count 12"),
            "unexpected serde error: {error}"
        );
    }

    #[test]
    fn deserialization_rejects_missing_proposal_stats() {
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let results = valid_rejected_result(triangulation);
        let mut payload = to_value(&results).expect("results should serialize");
        payload
            .as_object_mut()
            .expect("results payload should be an object")
            .remove("proposal_stats");

        let error = from_str::<SimulationResultsBackend>(&payload.to_string())
            .expect_err("missing proposal stats should fail result deserialization");
        assert!(
            error.to_string().contains("missing field `proposal_stats`"),
            "unexpected serde error: {error}"
        );
    }

    #[test]
    fn deserialization_rejects_result_without_proposal_kernel() {
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let results = valid_rejected_result(triangulation);
        let mut payload = to_value(&results).expect("results should serialize");
        assert_eq!(payload["proposal_kernel"], "marginal-endpoint");
        payload
            .as_object_mut()
            .expect("results payload should be an object")
            .remove("proposal_kernel");

        let error = serde_json::from_value::<SimulationResultsBackend>(payload)
            .expect_err("results with unspecified proposal semantics must be rejected");
        assert!(
            error
                .to_string()
                .contains("missing field `proposal_kernel`")
        );
    }

    #[test]
    fn deserialization_rejects_missing_scalar_trace_rows() {
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let results = valid_rejected_result(triangulation);
        let mut payload = to_value(&results).expect("results should serialize");
        payload
            .as_object_mut()
            .expect("results payload should be an object")
            .remove("scalar_trace_rows");

        let error = from_str::<SimulationResultsBackend>(&payload.to_string())
            .expect_err("missing scalar trace rows should fail result deserialization");
        assert!(
            error
                .to_string()
                .contains("missing field `scalar_trace_rows`"),
            "unexpected serde error: {error}"
        );
    }

    #[test]
    fn result_wire_validation_rejects_missing_trajectory_for_configured_steps() {
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let error = SimulationResultsBackend::try_from(SimulationResultsBackendWire {
            _proposal_kernel: EmbeddedProposalKernel::MarginalEndpoint,
            config: metropolis_config(1.0, 1, 0, 1),
            action_config: ActionConfig::default(),
            move_stats: MoveStatistics::new(),
            proposal_stats: ProposalStatistics::new(),
            measurements: vec![],
            scalar_trace_rows: vec![],
            elapsed_time: Duration::ZERO,
            triangulation,
        })
        .expect_err("invalid result telemetry should be rejected");

        assert_matches!(
            error,
            CdtError::CheckpointResumeFailed {
                failure: CheckpointResumeFailure::StepTelemetryLengthMismatch { .. }
            }
        );
    }

    #[test]
    fn measurement_builders_preserve_scalar_counts_and_profile() {
        let measurement = measurement(7, -3.5, 12, 26, 12)
            .try_with_slab_triangle_profile(vec![6, 6, 0])
            .expect("slab-triangle profile should fit triangle count");

        assert_eq!(measurement.step(), 7);
        assert_relative_eq!(measurement.action(), -3.5);
        assert_eq!(measurement.vertices().get(), 12);
        assert_eq!(measurement.edges().get(), 26);
        assert_eq!(measurement.triangles().get(), 12);
        assert_eq!(measurement.slab_triangle_profile(), &[6, 6, 0]);
    }

    #[test]
    fn measurement_builder_rejects_slab_triangle_profile_above_triangle_count() {
        let error = measurement(7, -3.5, 12, 26, 12)
            .try_with_slab_triangle_profile(vec![13])
            .expect_err("slab-triangle profile cannot exceed stored triangle count");

        assert_matches!(
            error,
            CdtError::InvalidMeasurementSlabTriangleProfile {
                step: 7,
                profile_total: 13,
                triangles: 12,
            }
        );
    }

    #[test]
    fn measurement_try_new_rejects_each_zero_count_with_field_context() {
        let cases = [
            (0, 26, 12, MeasurementCountField::Vertices),
            (12, 0, 12, MeasurementCountField::Edges),
            (12, 26, 0, MeasurementCountField::Triangles),
        ];

        for (vertices, edges, triangles, expected_field) in cases {
            let error = Measurement::try_new(7, -3.5, vertices, edges, triangles)
                .expect_err("zero measurement counts should be rejected");

            assert_matches!(
                error,
                CdtError::InvalidMeasurementCount {
                    field,
                    provided_value: 0,
                } if field == expected_field
            );
        }
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn measurement_from_simplex_counts_rejects_count_overflow() {
        let oversized = usize::try_from(u32::MAX).expect("u32::MAX should fit usize") + 1;
        let counts = CdtSimplexCounts::try_new(oversized, 26, 12)
            .expect("oversized live count should still be a positive CDT count");

        let error = Measurement::try_from_simplex_counts(7, -3.5, counts)
            .expect_err("measurement counts above u32::MAX should be rejected");

        assert_matches!(
            error,
            CdtError::MeasurementCountOverflow {
                field: MeasurementCountField::Vertices,
                provided_value,
                max: u32::MAX,
            } if provided_value == oversized
        );
    }

    #[test]
    fn measurement_try_new_rejects_nonfinite_action() {
        for action in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let error = Measurement::try_new(7, action, 12, 26, 12)
                .expect_err("non-finite measurement action should be rejected");

            assert_matches!(
                error,
                CdtError::InvalidMeasurementAction {
                    step: 7,
                    provided_value,
                } if provided_value.to_bits() == action.to_bits()
            );
        }
    }

    #[test]
    fn writes_trace_csv_with_upstream_step_metadata() {
        let results = MetropolisAlgorithm::new(
            seeded_metropolis_config(1.0, 2, 0, 1, 7),
            ActionConfig::default(),
        )
        .run(CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build"))
        .expect("short Metropolis run should complete");
        let trace = results
            .scalar_trace()
            .expect("CDT scalar trace columns should be valid");
        let path = temp_output_path("trace.csv");

        results
            .write_trace_csv(&path)
            .expect("trace CSV output should write");
        let csv = fs::read_to_string(&path).expect("CSV output should be readable");
        fs::remove_file(&path).expect("temporary CSV should be removable");

        assert_eq!(trace.len(), results.steps().len());
        assert_eq!(trace.records()[0].chain_id(), ChainId::new(0));
        assert!(trace.records()[0].outcome().has_proposal());
        assert!(
            trace
                .observable_names()
                .iter()
                .any(|name| name == "slab_triangle_profile_0")
        );
        assert!(csv.starts_with(
            "chain_id,step,accepted,proposed,log_prob,action,vertices,edges,triangles,move_family"
        ));
        assert_eq!(csv.lines().count().saturating_sub(1), results.steps().len());
    }

    #[test]
    fn writes_summary_json_with_config_and_aggregates() {
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let results = results_with(
            metropolis_config(1.0, 1, 0, 1),
            vec![accepted_step(1, MoveType::Move22, 3.0, 2.5)],
            vec![measurement(1, 2.5, 12, 26, 12)],
            triangulation,
        );
        let config = CdtConfig {
            steps: 1,
            thermalization_steps: 0,
            measurement_frequency: 1,
            simulate: true,
            ..CdtConfig::new(12, 3)
        }
        .into_validated()
        .expect("summary config should validate");
        let path = temp_output_path("summary.json");

        results
            .write_summary_json(&config, &path)
            .expect("JSON output should write");
        let json = fs::read_to_string(&path).expect("JSON output should be readable");
        fs::remove_file(&path).expect("temporary JSON should be removable");
        let parsed: Value = from_str(&json).expect("summary should be valid JSON");

        assert_eq!(parsed["config"]["vertices"], 12);
        assert_eq!(parsed["aggregate"]["measurement_count"], 1);
        assert_eq!(parsed["aggregate"]["step_count"], 1);
        assert_eq!(parsed["final_triangulation"]["time_slices"], 3);
        let mesh = &parsed["final_triangulation"]["mesh"];
        let mesh_export: DelaunayMeshExport<2> =
            from_value(mesh.clone()).expect("summary mesh should use Delaunay's export schema");
        mesh_export
            .validate()
            .expect("summary mesh should satisfy Delaunay's export invariants");
        assert_eq!(mesh_export.metadata.schema, "delaunay.simplicial_complex");
        // Published Delaunay 0.8.4 emits schema v2; the fixture remains unchanged.
        assert_eq!(mesh_export.metadata.schema_version, 2);
        assert!(
            mesh_export.periodic.is_none(),
            "the original fixture is an open strip"
        );
        assert_eq!(mesh_export.metadata.producer, env!("CARGO_PKG_NAME"));
        assert_eq!(mesh_export.metadata.dimension, 2);
        assert_eq!(mesh_export.metadata.vertex_count, 12);
        assert_eq!(mesh_export.metadata.simplex_count, 12);

        let vertex_ids: HashSet<_> = mesh_export
            .vertices
            .iter()
            .map(|vertex| vertex.id.to_string())
            .collect();
        assert_eq!(vertex_ids.len(), 12);
        for vertex in &mesh_export.vertices {
            assert_eq!(vertex.coordinates.len(), 2);
            assert!(
                vertex
                    .coordinates
                    .iter()
                    .all(|coordinate| coordinate.is_finite())
            );
        }
        for simplex in &mesh_export.simplices {
            assert_eq!(simplex.vertex_ids.len(), 3);
            assert!(
                simplex
                    .vertex_ids
                    .iter()
                    .all(|vertex_id| vertex_ids.contains(&vertex_id.to_string())),
                "simplex connectivity should use exported stable vertex ids: {simplex:?}"
            );
        }

        let time_labels = parsed["final_triangulation"]["vertex_time_labels"]
            .as_array()
            .expect("CDT vertex time labels should serialize as rows");
        assert_eq!(time_labels.len(), vertex_ids.len());
        for label in time_labels {
            assert!(
                label["vertex_id"]
                    .as_str()
                    .is_some_and(|vertex_id| vertex_ids.contains(vertex_id)),
                "CDT time labels should join to mesh vertices by stable id: {label}"
            );
            assert!(
                label["time"].as_u64().is_some_and(|time| time < 3),
                "CDT time labels should preserve the final foliation: {label}"
            );
        }
        assert_eq!(parsed["measurements"][0]["step"], 1);
    }

    #[test]
    fn output_writers_reject_file_parent() {
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let results = results_with(
            metropolis_config(1.0, 1, 0, 1),
            vec![],
            vec![],
            triangulation,
        );
        let parent_file = temp_output_path("not-a-directory");
        fs::write(&parent_file, b"not a directory").expect("parent fixture file should write");

        let csv_path = parent_file.join("trace.csv");
        let csv_error = results
            .write_trace_csv(&csv_path)
            .expect_err("CSV writer should reject a parent path that is a file");
        let CdtError::OutputWriteFailed {
            path,
            format,
            stage,
            detail,
        } = csv_error
        else {
            panic!("expected CSV output write failure, got {csv_error:?}");
        };
        assert_eq!(format, OutputFormat::Csv);
        assert_eq!(stage, OutputWriteStage::CreateParentDirectory);
        assert_eq!(path, csv_path.display().to_string());
        assert!(
            !detail.is_empty(),
            "CSV parent-directory failure should include I/O error detail"
        );

        let json_path = parent_file.join("summary.json");
        let config = CdtConfig::new(12, 3)
            .into_validated()
            .expect("summary config should validate");
        let json_error = results
            .write_summary_json(&config, &json_path)
            .expect_err("JSON writer should reject a parent path that is a file");
        let CdtError::OutputWriteFailed {
            path,
            format,
            stage,
            detail,
        } = json_error
        else {
            panic!("expected JSON output write failure, got {json_error:?}");
        };
        assert_eq!(format, OutputFormat::Json);
        assert_eq!(stage, OutputWriteStage::CreateParentDirectory);
        assert_eq!(path, json_path.display().to_string());
        assert!(
            !detail.is_empty(),
            "JSON parent-directory failure should include I/O error detail"
        );

        fs::remove_file(&parent_file).expect("parent fixture file should be removable");
    }

    #[test]
    fn summary_json_average_action_uses_post_thermalization_measurements() {
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let results = results_with(
            metropolis_config(1.0, 2, 1, 1),
            vec![],
            vec![
                measurement(0, 100.0, 12, 26, 12),
                measurement(1, 4.0, 12, 26, 12),
                measurement(2, 6.0, 12, 26, 12),
            ],
            triangulation,
        );
        let config = CdtConfig {
            steps: 2,
            thermalization_steps: 1,
            measurement_frequency: 1,
            simulate: true,
            ..CdtConfig::new(12, 3)
        }
        .into_validated()
        .expect("summary config should validate");
        let path = temp_output_path("post-thermalization-summary.json");

        results
            .write_summary_json(&config, &path)
            .expect("JSON output should write");
        let json = fs::read_to_string(&path).expect("JSON output should be readable");
        fs::remove_file(&path).expect("temporary JSON should be removable");
        let parsed: Value = from_str(&json).expect("summary should be valid JSON");

        assert_relative_eq!(
            parsed["aggregate"]["average_action"]
                .as_f64()
                .expect("average action should be numeric"),
            5.0
        );
    }

    #[test]
    fn mean_of_large_constant_slab_counts_survives_an_inexact_total() {
        let samples = 100_000_001;
        let total = 100_000_001_u128.pow(2);
        assert_eq!(
            mean_slab_count(total, samples).to_bits(),
            100_000_001.0_f64.to_bits()
        );
    }

    #[test]
    fn action_mean_remains_finite_when_a_naive_sum_would_overflow() {
        let same_sign = [
            measurement(0, f64::MAX, 3, 3, 1),
            measurement(1, f64::MAX, 3, 3, 1),
        ];
        assert_relative_eq!(mean_measurement_action(&same_sign), f64::MAX);

        let opposite_sign = [
            measurement(0, f64::MAX, 3, 3, 1),
            measurement(1, -f64::MAX, 3, 3, 1),
        ];
        assert_relative_eq!(mean_measurement_action(&opposite_sign), 0.0);

        let residual = [
            measurement(0, -1.0, 3, 3, 1),
            measurement(1, 1.0_f64.next_up(), 3, 3, 1),
        ];
        assert_eq!(
            mean_measurement_action(&residual).to_bits(),
            (f64::EPSILON / 2.0).to_bits()
        );
    }

    #[test]
    fn action_mean_preserves_three_term_cancellation() {
        let large = 2.0_f64.powi(53);
        for (actions, expected) in [
            ([large, large, -2.0 * large], 0.0_f64),
            ([f64::MAX, 1.0, -f64::MAX], 1.0 / 3.0),
            ([f64::MAX, -f64::MAX, 1.0], 1.0 / 3.0),
            (
                [f64::from_bits(1), f64::from_bits(1), 0.0],
                f64::from_bits(1),
            ),
        ] {
            let measurements = actions.map(|action| measurement(1, action, 3, 3, 1));
            assert_eq!(
                mean_measurement_action(&measurements).to_bits(),
                expected.to_bits()
            );
        }
    }

    #[test]
    fn summaries_use_post_thermalization_measurements() {
        let config = metropolis_config(1.0, 20, 10, 5);
        let steps = vec![
            accepted_step(1, MoveType::Move22, 3.0, 2.5),
            rejected_proposal_step(2, MoveType::Move13Add, 2.5, Some(0.8)),
            accepted_step(3, MoveType::Move31Remove, 2.5, 2.0),
        ];
        let measurements = vec![
            measurement(0, 1.0, 3, 3, 1)
                .try_with_slab_triangle_profile(vec![1, 0, 0])
                .expect("slab-triangle profile should fit triangle count"),
            measurement(10, 2.0, 4, 5, 2)
                .try_with_slab_triangle_profile(vec![1, 1, 0])
                .expect("slab-triangle profile should fit triangle count"),
            measurement(15, 3.0, 5, 7, 3)
                .try_with_slab_triangle_profile(vec![1, 2, 0])
                .expect("slab-triangle profile should fit triangle count"),
        ];
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let results = results_with(config, steps, measurements, triangulation);

        assert_relative_eq!(results.acceptance_rate(), 2.0 / 3.0);
        assert_relative_eq!(results.average_action(), 2.0);
        assert_slice_relative_eq(&results.average_slab_triangle_profile(), &[1.0, 1.5, 0.0]);
        assert_slice_relative_eq(
            &results.slab_triangle_fluctuations(),
            &[0.0, 0.5_f64.sqrt(), 0.0],
        );

        let post_thermalization = results.post_thermalization_measurements();
        assert_eq!(post_thermalization.len(), 2);
        assert_eq!(post_thermalization[0].step(), 10);
        assert_eq!(post_thermalization[1].step(), 15);
    }

    #[test]
    fn slab_triangle_observables_treat_missing_profile_entries_as_zero() {
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let results = results_with(
            metropolis_config(1.0, 20, 10, 5),
            vec![],
            vec![
                measurement(10, 2.0, 4, 5, 13)
                    .try_with_slab_triangle_profile(vec![4, 8, 1])
                    .expect("slab-triangle profile should fit triangle count"),
                measurement(15, 3.0, 5, 7, 6)
                    .try_with_slab_triangle_profile(vec![6])
                    .expect("slab-triangle profile should fit triangle count"),
            ],
            triangulation,
        );

        assert_slice_relative_eq(&results.average_slab_triangle_profile(), &[5.0, 4.0, 0.5]);
        assert_slice_relative_eq(
            &results.slab_triangle_fluctuations(),
            &[2.0_f64.sqrt(), 32.0_f64.sqrt(), 0.5_f64.sqrt()],
        );
    }

    #[test]
    fn slab_triangle_fluctuations_fuse_squared_deviation_accumulation() {
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let measurements = [(0, 1), (5, 1), (10, 2)]
            .into_iter()
            .map(|(step, volume)| {
                measurement(step, 0.0, 4, 5, volume)
                    .try_with_slab_triangle_profile(vec![volume])
                    .expect("slab-triangle profile should fit triangle count")
            })
            .collect();
        let results = results_with(
            metropolis_config(1.0, 20, 0, 5),
            vec![],
            measurements,
            triangulation,
        );

        let fluctuations = results.slab_triangle_fluctuations();
        assert_eq!(fluctuations.len(), 1);
        // The sample variance of [1, 1, 2] is exactly 1/3. Independent
        // 100-digit arithmetic gives these correctly rounded sqrt(1/3) bits;
        // separate squared-deviation multiplication and addition land one ULP higher.
        assert_eq!(fluctuations[0].to_bits(), 0x3fe2_79a7_4590_331c);
    }

    #[test]
    fn slab_triangle_observables_are_empty_when_profiles_are_empty() {
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let results = results_with(
            metropolis_config(1.0, 20, 10, 5),
            vec![],
            vec![measurement(10, 2.0, 4, 5, 2), measurement(15, 3.0, 5, 7, 3)],
            triangulation,
        );

        let profile = results.average_slab_triangle_profile();
        assert!(
            profile.is_empty(),
            "empty measurement profiles should yield no average profile, got {profile:?}"
        );
        let fluctuations = results.slab_triangle_fluctuations();
        assert!(
            fluctuations.is_empty(),
            "empty measurement profiles should yield no fluctuations, got {fluctuations:?}"
        );
    }

    #[test]
    fn slab_triangle_fluctuations_are_empty_for_single_post_thermalization_measurement() {
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let results = results_with(
            metropolis_config(1.0, 20, 10, 5),
            vec![],
            vec![
                measurement(0, 1.0, 3, 3, 1)
                    .try_with_slab_triangle_profile(vec![1])
                    .expect("slab-triangle profile should fit triangle count"),
                measurement(10, 2.0, 4, 5, 2)
                    .try_with_slab_triangle_profile(vec![2])
                    .expect("slab-triangle profile should fit triangle count"),
            ],
            triangulation,
        );

        assert_slice_relative_eq(&results.average_slab_triangle_profile(), &[2.0]);
        let fluctuations = results.slab_triangle_fluctuations();
        assert!(
            fluctuations.is_empty(),
            "one post-thermalization measurement should yield no fluctuations, got {fluctuations:?}"
        );
    }

    #[test]
    fn summaries_are_empty_for_no_steps_or_measurements() {
        let triangulation =
            CdtTriangulation::from_cdt_strip(4, 3).expect("Delaunay strip should build");
        let results = results_with(
            metropolis_config(1.0, 20, 10, 5),
            vec![],
            vec![],
            triangulation,
        );

        assert_relative_eq!(results.acceptance_rate(), 0.0);
        assert_relative_eq!(results.average_action(), 0.0);
        assert!(results.post_thermalization_measurements().is_empty());
        let profile = results.average_slab_triangle_profile();
        assert!(
            profile.is_empty(),
            "no measurements should yield no average profile, got {profile:?}"
        );
        let fluctuations = results.slab_triangle_fluctuations();
        assert!(
            fluctuations.is_empty(),
            "no measurements should yield no fluctuations, got {fluctuations:?}"
        );
    }

    #[test]
    fn dimension_estimates_delegate_to_final_triangulation() {
        let triangulation =
            CdtTriangulation::from_toroidal_cdt(6, 6).expect("periodic torus should build");
        let results = results_with(
            metropolis_config(1.0, 1, 0, 1),
            vec![],
            vec![],
            triangulation,
        );

        assert_optional_relative_eq(
            results
                .all_scale_effective_hausdorff_slope()
                .expect("result triangulation adjacency should be readable"),
            estimate_all_scale_effective_hausdorff_slope(results.triangulation())
                .expect("result triangulation adjacency should be readable"),
        );
        assert_optional_relative_eq(
            results
                .short_time_effective_spectral_dimension()
                .expect("result triangulation adjacency should be readable"),
            estimate_short_time_effective_spectral_dimension(results.triangulation())
                .expect("result triangulation adjacency should be readable"),
        );
    }

    #[test]
    fn dimension_estimates_return_none_for_tiny_final_triangulation() {
        let triangulation = CdtTriangulation::from_seeded_points(3, 1, 2, 53)
            .expect("seeded triangle should build");
        let results = results_with(
            metropolis_config(1.0, 1, 0, 1),
            vec![],
            vec![],
            triangulation,
        );

        assert!(
            results
                .all_scale_effective_hausdorff_slope()
                .expect("tiny triangulation adjacency should be readable")
                .is_none()
        );
        assert!(
            results
                .short_time_effective_spectral_dimension()
                .expect("tiny triangulation adjacency should be readable")
                .is_none()
        );
    }

    #[test]
    fn measurement_components_and_loop_adjacency_must_match_the_trajectory() {
        let triangulation = CdtTriangulation2D::from_toroidal_cdt(4, 4).expect("flat torus");
        let mut results = valid_rejected_result(triangulation);
        let action = results.measurements[0].action();
        results.measurements[0] = results.measurements[0]
            .clone()
            .try_with_action_components(action - 1.0, 1.0)
            .expect("components sum to the recorded action");
        assert_matches!(
            validate_trajectory_observables(
                &results.action_config,
                &results.steps,
                &results.measurements,
                &results.scalar_trace_rows,
                None,
                &results.triangulation,
            ),
            Err(CdtError::InvalidMeasurementActionComponents { step: 0, .. })
        );

        let measurement = measurement(0, 0.0, 16, 48, 32)
            .try_with_spatial_loop_lengths(vec![4, 4, 4, 4])
            .expect("closed ring profile");
        assert_matches!(
            validate_measurement_profile_matches(&measurement, &[7, 9, 8, 8]),
            Err(CdtError::SpatialLoop(SpatialLoopError::InvalidProfile { profile, triangles: 32 }))
                if profile == [4, 4, 4, 4]
        );
    }
}
