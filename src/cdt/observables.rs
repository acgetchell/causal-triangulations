#![forbid(unsafe_code)]

//! Observable estimators for CDT triangulations.
//!
//! This module contains user-facing analysis routines that measure fixed
//! triangulations or simulation outputs without owning the simulation loop.

use crate::cdt::triangulation::CdtTriangulation2D;
use crate::config::CdtTopology;
use crate::errors::{
    CdtError, CdtResult, CdtValidationCheck, CdtValidationFailure, ObservableQuantity,
};
use crate::geometry::traits::TriangulationQuery;
use crate::util::usize_to_f64;
use std::collections::{HashMap, VecDeque};
use std::fmt::Debug;
use std::hash::Hash;
use std::mem;
use std::num::NonZeroUsize;

const MIN_SPECTRAL_DIFFUSION_STEP: usize = 2;
const MAX_SPECTRAL_DIFFUSION_STEP: usize = 16;
const SPECTRAL_SELF_LOOP_PROBABILITY: f64 = 0.5;

/// Failure to measure a closed S¹ spatial-loop profile.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum SpatialLoopError {
    /// Open intervals are not the closed-loop observable.
    #[error("spatial loop lengths require circular slices and periodic time")]
    UnsupportedTopology,
    /// Missing or stale labels cannot establish a spatial loop.
    #[error("spatial loop lengths require a current foliation")]
    MissingFoliation,
    /// A slice length cannot fit the public integer representation.
    #[error("spatial loop length {length} at slice {slice} exceeds u32")]
    CountOverflow {
        /// Slice index.
        slice: usize,
        /// Rejected count.
        length: usize,
    },
    /// A raw profile violates the closed periodic 1+1 count identity.
    #[error("invalid loop profile for {triangles} triangles: {profile:?}")]
    InvalidProfile {
        /// Recorded profile.
        profile: Vec<u32>,
        /// Total triangle count.
        triangles: u32,
    },
}

/// Measures spacelike links per time slice for periodic 1+1 CDT with S¹ slices.
/// This is the discrete loop length used in [Ambjørn and Loll's transfer matrix](https://arxiv.org/pdf/hep-th/9805108#page=5).
///
/// The domain foliation validator establishes one connected degree-two ring
/// in each slice, hence its vertex and link counts agree. Open intervals and
/// absent foliation return typed errors rather than another observable.
///
/// # Errors
/// Returns a topology, foliation, or integer-range error.
///
/// # Examples
///
/// ```
/// use causal_triangulations::prelude::observables::*;
/// let state = CdtTriangulation::from_toroidal_cdt_spatial_vertex_profile(&[3, 5, 4, 4])?;
/// assert_eq!(spatial_loop_lengths(&state)?, vec![3, 5, 4, 4]);
/// # Ok::<(), causal_triangulations::CdtError>(())
/// ```
pub fn spatial_loop_lengths(triangulation: &CdtTriangulation2D) -> CdtResult<Vec<u32>> {
    if triangulation.metadata().topology() != CdtTopology::Toroidal {
        return Err(SpatialLoopError::UnsupportedTopology.into());
    }
    if !triangulation.has_foliation() {
        return Err(SpatialLoopError::MissingFoliation.into());
    }
    triangulation.validate_foliation()?;
    loop_lengths_from_validated_slices(triangulation)
}

/// Uses the ring invariant already established by construction and finalized moves.
pub(crate) fn loop_lengths_from_validated_slices(
    triangulation: &CdtTriangulation2D,
) -> CdtResult<Vec<u32>> {
    triangulation
        .slice_sizes()
        .iter()
        .enumerate()
        .map(|(slice, &length)| {
            u32::try_from(length)
                .map_err(|_| SpatialLoopError::CountOverflow { slice, length }.into())
        })
        .collect()
}

/// Estimates an all-scale effective Hausdorff slope from dual-graph ball growth.
///
/// The estimator computes average ball volumes `<V(r)>` on the dual graph of
/// the supplied [`CdtTriangulation2D`] and returns the slope of a simple log-log
/// least-squares fit to every usable radius. It is an effective finite-graph
/// slope, not evidence that a scale-independent Hausdorff dimension exists.
/// Here "dual graph" means the combinatorial face-adjacency graph of the
/// triangulation, not a geometric Voronoi tessellation or circumcenter dual.
///
/// Once a root's connected component is saturated, it continues to contribute
/// the full reachable volume at larger radii. The implementation precomputes
/// face adjacency once, then runs a
/// breadth-first search from every face, so its time complexity is
/// `O(F * (F + E_d))` for `F` faces and `E_d` dual edges.
///
/// Returns `Ok(None)` when the triangulation is too small or disconnected data
/// leaves fewer than two usable radii.
///
/// # Errors
///
/// Returns [`CdtError::ValidationFailed`] if backend face adjacency cannot be
/// resolved or if observable counters cannot be represented as finite fitting
/// inputs.
///
/// # References
///
/// This observable follows the CDT use of graph-geodesic dimensional
/// estimators discussed in:
///
/// - J. Ambjørn, J. Jurkiewicz, and R. Loll, "Reconstructing the Universe",
///   *Physical Review D* 72, 064014 (2005),
///   DOI: <https://doi.org/10.1103/PhysRevD.72.064014>.
/// - J. Ambjørn, T. Budd, and Y. Watabiki, "Scale-dependent Hausdorff
///   dimensions in 2d gravity", *Physics Letters B* 736, 339-343 (2014),
///   DOI: <https://doi.org/10.1016/j.physletb.2014.07.047>.
///
/// # Examples
///
/// ```
/// use causal_triangulations::prelude::errors::CdtResult;
/// use causal_triangulations::prelude::observables::*;
///
/// fn main() -> CdtResult<()> {
///     let tri = CdtTriangulation::from_cdt_strip(4, 3)?;
///     assert!(estimate_all_scale_effective_hausdorff_slope(&tri)?.is_some_and(f64::is_finite));
///     Ok(())
/// }
/// ```
pub fn estimate_all_scale_effective_hausdorff_slope(
    triangulation: &CdtTriangulation2D,
) -> CdtResult<Option<f64>> {
    let ball_volumes = average_dual_ball_volume_curve(triangulation)?;
    fit_log_log_slope(&ball_volumes)
}

/// Returns the average dual-graph ball volume at each graph radius.
///
/// Entry `r` is the number of dual faces reachable within at most `r` face
/// adjacency steps, averaged over every face chosen as the root. A root that
/// has reached its whole connected component continues contributing that
/// saturated component size at later radii. The returned curve has one entry
/// per face, including the root-only value at radius zero; triangulations with
/// fewer than two faces return an empty curve.
/// The ball volume accumulates graph-distance shells, the observable studied by
/// [Ambjørn, Budd, and Watabiki](https://doi.org/10.1016/j.physletb.2014.07.047).
/// Here the roots are triangles and distance counts steps on their dual graph.
///
/// # Errors
///
/// Returns [`CdtError::ValidationFailed`] if backend face adjacency cannot be
/// resolved or if a graph count cannot be represented as a finite `f64`.
///
/// # Examples
///
/// ```
/// use causal_triangulations::prelude::errors::CdtResult;
/// use causal_triangulations::prelude::observables::*;
///
/// fn main() -> CdtResult<()> {
///     let tri = CdtTriangulation::from_cdt_strip(4, 3)?;
///     let curve = average_dual_ball_volume_curve(&tri)?;
///     assert_eq!(curve.first(), Some(&1.0));
///     assert_eq!(curve.len(), tri.face_count());
///     Ok(())
/// }
/// ```
pub fn average_dual_ball_volume_curve(triangulation: &CdtTriangulation2D) -> CdtResult<Vec<f64>> {
    let adjacency = dual_adjacency(triangulation)?;
    average_dual_ball_volumes_from_adjacency(&adjacency)
}

/// Estimates a short-time effective spectral dimension from dual diffusion.
///
/// The estimator runs a discrete random walk on the combinatorial dual graph of
/// the supplied [`CdtTriangulation2D`], averages the probability of returning to
/// the starting face after diffusion time `sigma`, and fits the slope of
/// `log(P(sigma))` against `log(sigma)`. The returned value is `-2` times that
/// slope, matching the CDT convention `P(sigma) ~ sigma^(-d_s/2)`.
///
/// Here "dual graph" means the combinatorial face-adjacency graph of the
/// triangulation, not a geometric Voronoi tessellation or circumcenter dual.
/// The implementation precomputes face adjacency once, then evolves one
/// probability vector per root face up to a bounded diffusion time, so its time
/// complexity is `O(S * F * (F + E_d))` for `S` diffusion steps, `F` faces, and
/// `E_d` dual edges.
///
/// Returns `Ok(None)` when the triangulation is too small, fewer than two
/// positive return-probability samples are available for the fit, or the fitted
/// dimension is not positive.
///
/// # Errors
///
/// Returns [`CdtError::ValidationFailed`] if backend face adjacency cannot be
/// resolved or if observable counters cannot be represented as finite fitting
/// inputs.
///
/// # References
///
/// This observable follows the CDT diffusion-return estimator discussed in:
///
/// - J. Ambjørn, J. Jurkiewicz, and R. Loll, "The Spectral Dimension of the
///   Universe is Scale Dependent", *Physical Review Letters* 95, 171301 (2005),
///   DOI: <https://doi.org/10.1103/PhysRevLett.95.171301>.
///
/// # Examples
///
/// ```
/// use causal_triangulations::prelude::errors::CdtResult;
/// use causal_triangulations::prelude::observables::*;
///
/// fn main() -> CdtResult<()> {
///     let tri = CdtTriangulation::from_toroidal_cdt(6, 6)?;
///     assert!(estimate_short_time_effective_spectral_dimension(&tri)?.is_some_and(f64::is_finite));
///     Ok(())
/// }
/// ```
pub fn estimate_short_time_effective_spectral_dimension(
    triangulation: &CdtTriangulation2D,
) -> CdtResult<Option<f64>> {
    let adjacency = dual_adjacency(triangulation)?;
    estimate_short_time_effective_spectral_dimension_from_adjacency(&adjacency)
}

/// Returns average lazy-walk return probability through `max_step`.
///
/// Entry `sigma` is the probability that a walk started at a uniformly
/// averaged root face is back at that face after `sigma` steps. Each step stays
/// put with probability `1/2`; the remaining probability is divided uniformly
/// over live dual neighbors. The vector includes diffusion time zero and
/// therefore has `max_step + 1` entries. An empty dual graph returns an empty
/// curve.
///
/// [Ambjørn, Jurkiewicz, and Loll](https://doi.org/10.1103/PhysRevLett.95.171301)
/// define the root-averaged diffusion return probability. This implementation uses a lazy walk.
///
/// # Errors
///
/// Returns [`CdtError::ValidationFailed`] if backend face adjacency cannot be
/// resolved or if a graph count cannot be represented as a finite `f64`.
/// Returns [`CdtError::DiffusionHorizonTooLarge`] when the inclusive horizon
/// cannot fit a vector, or [`CdtError::DiffusionAllocationFailed`] if reserving
/// its samples fails.
///
/// # Examples
///
/// ```
/// use causal_triangulations::prelude::errors::CdtResult;
/// use causal_triangulations::prelude::observables::*;
/// use std::num::NonZeroUsize;
///
/// fn main() -> CdtResult<()> {
///     let tri = CdtTriangulation::from_toroidal_cdt(4, 4)?;
///     let max_step = NonZeroUsize::MIN.saturating_add(3);
///     let curve = average_dual_return_probability_curve(&tri, max_step)?;
///     assert_eq!(curve.len(), 5);
///     assert_eq!(curve[0], 1.0);
///     Ok(())
/// }
/// ```
pub fn average_dual_return_probability_curve(
    triangulation: &CdtTriangulation2D,
    max_step: NonZeroUsize,
) -> CdtResult<Vec<f64>> {
    let adjacency = dual_adjacency(triangulation)?;
    average_return_probabilities(&adjacency, max_step.get())
}

/// Builds the combinatorial face-adjacency graph for CDT dual observables.
fn dual_adjacency(triangulation: &CdtTriangulation2D) -> CdtResult<Vec<Vec<usize>>> {
    let faces: Vec<_> = triangulation.geometry().faces().collect();

    let face_indices: HashMap<_, _> = faces
        .iter()
        .enumerate()
        .map(|(index, face)| (face, index))
        .collect();

    faces
        .iter()
        .map(|face| {
            let neighbors = triangulation
                .geometry()
                .face_neighbors(face)
                .map_err(|err| CdtError::ValidationFailed {
                    check: CdtValidationCheck::Geometry,
                    failure: CdtValidationFailure::FaceNeighborsUnavailable {
                        face: format!("{:?}", face.simplex_key()),
                        detail: err.to_string(),
                    },
                })?;
            face_neighbor_indices(face, neighbors, &face_indices)
        })
        .collect()
}

/// Resolves backend-reported face neighbors without hiding stale adjacency handles.
fn face_neighbor_indices<Handle>(
    face: &Handle,
    neighbors: impl IntoIterator<Item = Handle>,
    face_indices: &HashMap<&Handle, usize>,
) -> CdtResult<Vec<usize>>
where
    Handle: Debug + Eq + Hash,
{
    neighbors
        .into_iter()
        .map(|neighbor| {
            face_indices
                .get(&neighbor)
                .copied()
                .ok_or_else(|| CdtError::ValidationFailed {
                    check: CdtValidationCheck::Geometry,
                    failure: CdtValidationFailure::BackendGeometry {
                        detail: format!(
                            "face {face:?} reported neighbor {neighbor:?}, which is not a live face"
                        ),
                    },
                })
        })
        .collect()
}

/// Computes saturated-root average ball volumes from a dual adjacency list.
/// It accumulates [graph-distance shells](https://doi.org/10.1016/j.physletb.2014.07.047) on the face-adjacency graph.
fn average_dual_ball_volumes_from_adjacency(adjacency: &[Vec<usize>]) -> CdtResult<Vec<f64>> {
    if adjacency.len() < 2 {
        return Ok(Vec::new());
    }

    let mut sums = vec![0.0; adjacency.len()];
    let mut distances = vec![None; adjacency.len()];
    let mut queue = VecDeque::new();
    let mut shell_counts = Vec::new();

    for root in 0..adjacency.len() {
        let Some(max_radius) = dual_graph_distances(adjacency, root, &mut distances, &mut queue)
        else {
            continue;
        };

        if shell_counts.len() <= max_radius {
            shell_counts.resize(max_radius + 1, 0);
        }
        shell_counts[..=max_radius].fill(0);
        for distance in distances.iter().flatten().copied() {
            shell_counts[distance] += 1;
        }

        let mut ball_volume = 0_usize;
        for (radius, shell_count) in shell_counts
            .iter()
            .copied()
            .enumerate()
            .take(max_radius + 1)
        {
            ball_volume += shell_count;
            sums[radius] += usize_to_f64(ball_volume).ok_or_else(|| {
                observable_numeric_error(ObservableQuantity::DualBallVolume, ball_volume)
            })?;
        }
        let saturated_volume = usize_to_f64(ball_volume).ok_or_else(|| {
            observable_numeric_error(ObservableQuantity::DualBallVolume, ball_volume)
        })?;
        for sum in sums.iter_mut().skip(max_radius + 1) {
            *sum += saturated_volume;
        }
    }

    // Every root contributes at every radius, including after its ball saturates.
    let sample_count = usize_to_f64(adjacency.len()).ok_or_else(|| {
        observable_numeric_error(ObservableQuantity::DualBallSampleCount, adjacency.len())
    })?;
    for sum in &mut sums {
        *sum /= sample_count;
    }
    Ok(sums)
}

/// Breadth-first face distances from one dual-graph root.
/// Each edge has unit cost, so [FIFO breadth-first search](https://algs4.cs.princeton.edu/41graph/) gives the radius of each face at first discovery.
fn dual_graph_distances(
    adjacency: &[Vec<usize>],
    root: usize,
    distances: &mut [Option<usize>],
    queue: &mut VecDeque<usize>,
) -> Option<usize> {
    if root >= adjacency.len() || distances.len() != adjacency.len() {
        return None;
    }

    distances.fill(None);
    queue.clear();
    distances[root] = Some(0);
    queue.push_back(root);

    let mut max_radius = 0;
    while let Some(index) = queue.pop_front() {
        let Some(distance) = distances[index] else {
            continue;
        };
        max_radius = max_radius.max(distance);
        for &neighbor in &adjacency[index] {
            if neighbor < distances.len() && distances[neighbor].is_none() {
                distances[neighbor] = Some(distance + 1);
                queue.push_back(neighbor);
            }
        }
    }

    Some(max_radius)
}

/// Fits the slope of `log(volume)` against `log(radius)`.
/// The [Hausdorff ball-growth relation](https://doi.org/10.1016/j.physletb.2014.07.047) motivates the slope.
/// Fitting all usable radii is the crate's finite-graph convention.
fn fit_log_log_slope(ball_volumes: &[f64]) -> CdtResult<Option<f64>> {
    // Exclude root-only samples: ln(1.0) = 0 biases the slope toward zero.
    let samples = ball_volumes
        .iter()
        .enumerate()
        .skip(1)
        .filter(|(_, volume)| **volume > 1.0 && volume.is_finite())
        .map(|(radius, &volume)| {
            usize_to_f64(radius)
                .map(|radius_f64| (radius_f64.ln(), volume.ln()))
                .ok_or_else(|| {
                    observable_numeric_error(ObservableQuantity::DualGraphRadius, radius)
                })
        });
    fit_linear_slope(samples)
}

/// Estimates the short-time effective spectral dimension from a dual adjacency list.
fn estimate_short_time_effective_spectral_dimension_from_adjacency(
    adjacency: &[Vec<usize>],
) -> CdtResult<Option<f64>> {
    if adjacency.len() < 3 {
        return Ok(None);
    }

    let max_step = MAX_SPECTRAL_DIFFUSION_STEP.min(adjacency.len().saturating_sub(1));
    if max_step < MIN_SPECTRAL_DIFFUSION_STEP {
        return Ok(None);
    }

    let return_probabilities = average_return_probabilities(adjacency, max_step)?;
    fit_short_time_effective_spectral_dimension(&return_probabilities)
}

/// Computes average random-walk return probabilities for diffusion steps.
/// It propagates the [lazy kernel](https://doi.org/10.1090/mbk/107) from each root and averages the diagonal return probabilities
/// used in the [CDT diffusion observable](https://doi.org/10.1103/PhysRevLett.95.171301).
fn average_return_probabilities(adjacency: &[Vec<usize>], max_step: usize) -> CdtResult<Vec<f64>> {
    let node_count = adjacency.len();
    if node_count == 0 {
        return Ok(Vec::new());
    }

    let sample_count = max_step
        .checked_add(1)
        .filter(|&count| count <= isize::MAX as usize / mem::size_of::<f64>())
        .ok_or(CdtError::DiffusionHorizonTooLarge { max_step })?;
    let mut sums = Vec::new();
    sums.try_reserve_exact(sample_count)
        .map_err(|source| CdtError::DiffusionAllocationFailed {
            sample_count,
            source,
        })?;
    sums.resize(sample_count, 0.0);
    let mut current = vec![0.0; node_count];
    let mut next = vec![0.0; node_count];
    let live_neighbor_counts = adjacency
        .iter()
        .map(|neighbors| {
            let live_neighbor_count = neighbors
                .iter()
                .filter(|&&neighbor| neighbor < node_count)
                .count();
            if live_neighbor_count == 0 {
                return Ok(None);
            }
            usize_to_f64(live_neighbor_count).map(Some).ok_or_else(|| {
                observable_numeric_error(
                    ObservableQuantity::LiveDualNeighborCount,
                    live_neighbor_count,
                )
            })
        })
        .collect::<CdtResult<Vec<_>>>()?;

    for root in 0..node_count {
        current.fill(0.0);
        current[root] = 1.0;
        sums[0] += 1.0;

        for sum in sums.iter_mut().skip(1) {
            next.fill(0.0);
            for (index, &probability) in current.iter().enumerate() {
                if probability <= 0.0 {
                    continue;
                }

                let stay = probability * SPECTRAL_SELF_LOOP_PROBABILITY;
                let move_probability =
                    probability.mul_add(-SPECTRAL_SELF_LOOP_PROBABILITY, probability);
                next[index] += stay;

                let Some(live_neighbor_count) = live_neighbor_counts[index] else {
                    next[index] += move_probability;
                    continue;
                };

                let share = move_probability / live_neighbor_count;
                for neighbor in adjacency[index]
                    .iter()
                    .copied()
                    .filter(|&neighbor| neighbor < node_count)
                {
                    next[neighbor] += share;
                }
            }

            mem::swap(&mut current, &mut next);
            *sum += current[root];
        }
    }

    let node_count_f64 = usize_to_f64(node_count).ok_or_else(|| {
        observable_numeric_error(ObservableQuantity::DualGraphNodeCount, node_count)
    })?;
    Ok(sums.into_iter().map(|sum| sum / node_count_f64).collect())
}

/// Fits `d_s = -2 d log(P(sigma)) / d log(sigma)` from return probabilities.
/// The [CDT spectral dimension](https://doi.org/10.1103/PhysRevLett.95.171301) uses a logarithmic derivative.
/// Here one fitted slope summarizes the selected diffusion-time window.
fn fit_short_time_effective_spectral_dimension(
    return_probabilities: &[f64],
) -> CdtResult<Option<f64>> {
    let samples = return_probabilities
        .iter()
        .enumerate()
        .skip(MIN_SPECTRAL_DIFFUSION_STEP)
        .filter(|(_, probability)| {
            **probability > 0.0 && **probability < 1.0 && probability.is_finite()
        })
        .map(|(step, &probability)| {
            usize_to_f64(step)
                .map(|step_f64| (step_f64.ln(), probability.ln()))
                .ok_or_else(|| observable_numeric_error(ObservableQuantity::DiffusionStep, step))
        });

    let Some(slope) = fit_linear_slope(samples)? else {
        return Ok(None);
    };

    let dimension = -2.0 * slope;
    Ok((dimension.is_finite() && dimension > 0.0).then_some(dimension))
}

/// Fits the slope of `y = a + bx` from streaming `(x, y)` samples.
/// It evaluates the [ordinary least-squares slope with an intercept](https://www.itl.nist.gov/div898/handbook/pmd/section4/pmd431.htm)
/// from the sums of `x`, `y`, `x²`, and `xy`.
fn fit_linear_slope(
    samples: impl IntoIterator<Item = CdtResult<(f64, f64)>>,
) -> CdtResult<Option<f64>> {
    let (count, x_total, y_total, square_total, product_total) = samples.into_iter().try_fold(
        (0_usize, 0.0, 0.0, 0.0, 0.0),
        |(count, x_total, y_total, square_total, product_total), sample| {
            let (x, y) = sample?;
            Ok::<_, CdtError>((
                count + 1,
                x_total + x,
                y_total + y,
                x.mul_add(x, square_total),
                x.mul_add(y, product_total),
            ))
        },
    )?;

    if count < 2 {
        return Ok(None);
    }

    let Some(count_f64) = usize_to_f64(count) else {
        return Ok(None);
    };
    let denominator = count_f64.mul_add(square_total, -x_total * x_total);
    if denominator <= f64::EPSILON {
        return Ok(None);
    }

    Ok(Some(
        count_f64.mul_add(product_total, -x_total * y_total) / denominator,
    ))
}

/// Maps impossible-sized observable counters into the public conversion error contract.
const fn observable_numeric_error(quantity: ObservableQuantity, value: usize) -> CdtError {
    CdtError::ObservableNumericConversionFailed { quantity, value }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cdt::triangulation::CdtTriangulation;
    use approx::assert_relative_eq;
    use std::assert_matches;

    #[test]
    fn face_neighbor_indices_rejects_neighbors_missing_from_live_faces() {
        let live_faces = [10, 11];
        let face_indices = live_faces
            .iter()
            .enumerate()
            .map(|(index, face)| (face, index))
            .collect();

        let error = face_neighbor_indices(&10, [11, 99], &face_indices)
            .expect_err("stale face adjacency should fail validation");

        assert_matches!(
            error,
            CdtError::ValidationFailed {
                check: CdtValidationCheck::Geometry,
                failure: CdtValidationFailure::BackendGeometry { detail },
            } if detail.contains("face 10") && detail.contains("neighbor 99")
        );
    }

    #[test]
    fn observable_numeric_errors_preserve_quantity_and_value() {
        assert_eq!(
            observable_numeric_error(ObservableQuantity::DualGraphRadius, usize::MAX),
            CdtError::ObservableNumericConversionFailed {
                quantity: ObservableQuantity::DualGraphRadius,
                value: usize::MAX,
            }
        );
    }

    #[test]
    fn all_scale_effective_hausdorff_slope_uses_dual_graph_ball_growth() {
        let triangulation = CdtTriangulation::from_cdt_strip(4, 3).expect("create Delaunay strip");
        let estimate = estimate_all_scale_effective_hausdorff_slope(&triangulation)
            .expect("strip dual graph adjacency should be readable")
            .expect("strip dual graph should have enough radii for a fit");

        assert!(estimate.is_finite());
        assert!(estimate > 0.0);
    }

    #[test]
    fn all_scale_effective_hausdorff_slope_returns_none_for_too_little_dual_growth() {
        let triangulation = CdtTriangulation::from_seeded_points(3, 1, 2, 0x000B_5E2A)
            .expect("create minimal triangulation");

        assert_eq!(
            estimate_all_scale_effective_hausdorff_slope(&triangulation)
                .expect("minimal triangulation adjacency should be readable"),
            None
        );
    }

    #[test]
    fn short_time_effective_spectral_dimension_uses_dual_graph_return_probability() {
        let triangulation =
            CdtTriangulation::from_toroidal_cdt(6, 6).expect("create periodic torus");
        let estimate = estimate_short_time_effective_spectral_dimension(&triangulation)
            .expect("torus dual graph adjacency should be readable")
            .expect("torus dual graph should have enough diffusion data");

        assert!(estimate.is_finite());
        assert!(estimate > 0.0);
    }

    #[test]
    fn short_time_effective_spectral_dimension_returns_none_for_too_little_diffusion_data() {
        let adjacency = vec![vec![1], vec![0]];

        assert_eq!(
            estimate_short_time_effective_spectral_dimension_from_adjacency(&adjacency)
                .expect("small adjacency should not fail numerically"),
            None
        );
    }

    #[test]
    fn dual_ball_averages_are_empty_for_too_small_graphs() {
        let empty_graph_volumes = average_dual_ball_volumes_from_adjacency(&[])
            .expect("empty adjacency should not fail numerically");
        assert!(
            empty_graph_volumes.is_empty(),
            "empty graph should yield no ball volumes, got {empty_graph_volumes:?}"
        );
        let single_node_volumes = average_dual_ball_volumes_from_adjacency(&[vec![]])
            .expect("single-node adjacency should not fail numerically");
        assert!(
            single_node_volumes.is_empty(),
            "single-node graph should yield no ball volumes, got {single_node_volumes:?}"
        );
    }

    #[test]
    fn return_probabilities_are_empty_for_empty_graph() {
        let probabilities = average_return_probabilities(&[], 4)
            .expect("empty adjacency should not fail numerically");

        assert!(
            probabilities.is_empty(),
            "empty graph should yield no return probabilities, got {probabilities:?}"
        );
    }

    #[test]
    fn maximum_diffusion_horizon_is_rejected_without_panicking() {
        let triangulation =
            CdtTriangulation::from_toroidal_cdt(4, 4).expect("unchanged valid small CDT");
        assert_matches!(
            average_dual_return_probability_curve(&triangulation, NonZeroUsize::MAX),
            Err(CdtError::DiffusionHorizonTooLarge {
                max_step: usize::MAX
            })
        );
    }

    #[test]
    fn spectral_fit_recovers_power_law_return_probability() {
        let probabilities = vec![1.0, 0.75, 0.5, 1.0 / 3.0, 0.25, 0.2];

        let estimate = fit_short_time_effective_spectral_dimension(&probabilities)
            .expect("small probability vector should not fail numerically")
            .expect("decreasing power-law return probabilities should fit");

        assert_relative_eq!(estimate, 2.0, epsilon = 1e-12);
    }

    #[test]
    fn spectral_fit_returns_none_for_non_positive_dimension() {
        let increasing_return_probabilities = vec![1.0, 0.1, 0.2, 0.3, 0.4];

        assert_eq!(
            fit_short_time_effective_spectral_dimension(&increasing_return_probabilities)
                .expect("finite return probabilities should not fail numerically"),
            None
        );
    }

    #[test]
    fn short_time_effective_spectral_dimension_returns_none_for_stationary_isolated_graph() {
        let adjacency = vec![vec![], vec![], vec![]];

        let probabilities = average_return_probabilities(&adjacency, 4)
            .expect("small isolated graph should not fail numerically");

        for probability in probabilities {
            assert_relative_eq!(probability, 1.0);
        }
        assert_eq!(
            estimate_short_time_effective_spectral_dimension_from_adjacency(&adjacency)
                .expect("isolated graph should not fail numerically"),
            None
        );
    }

    #[test]
    fn dual_ball_averages_include_saturated_roots() {
        let path_graph = vec![vec![1], vec![0, 2], vec![1]];

        let ball_volumes = average_dual_ball_volumes_from_adjacency(&path_graph)
            .expect("small graph ball-volume averages should convert to f64");

        assert_eq!(ball_volumes.len(), 3);
        assert_relative_eq!(ball_volumes[0], 1.0);
        assert_relative_eq!(ball_volumes[1], 7.0 / 3.0);
        assert_relative_eq!(ball_volumes[2], 3.0);
    }

    #[test]
    fn dual_ball_averages_include_disconnected_and_isolated_roots() {
        // A three-node path plus one isolated node: radius-one volumes are 2, 3, 2, 1;
        // saturated volumes are 3, 3, 3, 1. All four roots contribute at every radius.
        let adjacency = [vec![1], vec![0, 2], vec![1], vec![]];
        let ball_volumes = average_dual_ball_volumes_from_adjacency(&adjacency)
            .expect("disconnected graph ball volumes should be representable");
        assert_eq!(
            ball_volumes
                .into_iter()
                .map(f64::to_bits)
                .collect::<Vec<_>>(),
            [1.0_f64, 2.0, 2.5, 2.5].map(f64::to_bits),
        );

        let isolated = average_dual_ball_volumes_from_adjacency(&[vec![], vec![]])
            .expect("isolated graph ball volumes should be representable");
        assert_eq!(
            isolated.into_iter().map(f64::to_bits).collect::<Vec<_>>(),
            [1.0_f64, 1.0].map(f64::to_bits),
        );
    }

    #[test]
    fn known_cycle_curves_match_independent_combinatorics() {
        let node_count = 8;
        let cycle: Vec<Vec<usize>> = (0..node_count)
            .map(|node| {
                vec![
                    (node + node_count - 1) % node_count,
                    (node + 1) % node_count,
                ]
            })
            .collect();

        let ball_volumes = average_dual_ball_volumes_from_adjacency(&cycle)
            .expect("cycle ball volumes should be representable");
        assert_eq!(ball_volumes, vec![1.0, 3.0, 5.0, 7.0, 8.0, 8.0, 8.0, 8.0]);

        let return_probabilities = average_return_probabilities(&cycle, 2)
            .expect("cycle return probabilities should be representable");
        assert_relative_eq!(return_probabilities[0], 1.0, epsilon = 1e-12);
        assert_relative_eq!(return_probabilities[1], 0.5, epsilon = 1e-12);
        assert_relative_eq!(return_probabilities[2], 0.375, epsilon = 1e-12);
    }

    #[test]
    fn dual_graph_distances_ignore_out_of_bounds_neighbors() {
        let adjacency = vec![vec![1, 99], vec![0]];
        let mut distances = vec![None; adjacency.len()];
        let mut queue = VecDeque::new();

        let max_radius = dual_graph_distances(&adjacency, 0, &mut distances, &mut queue);

        assert_eq!(max_radius, Some(1));
        assert_eq!(distances, vec![Some(0), Some(1)]);
    }

    #[test]
    fn dual_graph_distances_reject_mismatched_buffers() {
        let adjacency = vec![vec![1], vec![0]];
        let mut distances = vec![None; adjacency.len() - 1];
        let mut queue = VecDeque::new();

        assert_eq!(
            dual_graph_distances(&adjacency, 0, &mut distances, &mut queue),
            None
        );
    }

    #[test]
    fn return_probabilities_follow_two_node_walk() {
        let adjacency = vec![vec![1], vec![0]];

        let probabilities = average_return_probabilities(&adjacency, 4)
            .expect("small two-node graph should not fail numerically");

        assert_relative_eq!(probabilities[0], 1.0);
        assert_relative_eq!(probabilities[1], 0.5);
        assert_relative_eq!(probabilities[2], 0.5);
        assert_relative_eq!(probabilities[3], 0.5);
        assert_relative_eq!(probabilities[4], 0.5);
    }

    #[test]
    fn return_probabilities_ignore_out_of_bounds_neighbors() {
        let adjacency = vec![vec![1, 99], vec![0]];

        let probabilities = average_return_probabilities(&adjacency, 4)
            .expect("out-of-bounds neighbors should be excluded from diffusion");

        assert_relative_eq!(probabilities[0], 1.0);
        assert_relative_eq!(probabilities[1], 0.5);
        assert_relative_eq!(probabilities[2], 0.5);
        assert_relative_eq!(probabilities[3], 0.5);
        assert_relative_eq!(probabilities[4], 0.5);
    }
}
