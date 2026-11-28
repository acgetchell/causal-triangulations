#![forbid(unsafe_code)]

//! Foliation assignment, queries, and CDT simplex classification.

use super::{CdtSimplexCounts, CdtTriangulation};
use crate::cdt::foliation::{
    EdgeType, Foliation, FoliationError, FoliationVertexDelta, SimplexType, classify_simplex,
};
use crate::config::CdtTopology;
use crate::errors::{
    BackendMutationOperation, BackendRollbackFailure, BackendRollbackFailures, CdtError, CdtResult,
    CdtValidationCheck, CdtValidationFailure, ExpectedConstraint, SimplexCountField,
    TriangulationMetadataField,
};
use crate::geometry::backends::delaunay::{
    DelaunayEdgeHandle, DelaunayError, DelaunayFaceHandle, DelaunayVertexHandle,
};
use crate::geometry::traits::{TriangulationQuery, exactly_three};
use crate::geometry::{DelaunayBackend2D, SpacetimeCoordinate};
use crate::util::f64_band_to_u32;
use la_stack::{BigInt, BigRational, Interval, ToPrimitive};
use serde::{Serialize, Serializer};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::num::NonZeroU32;
use std::ops::Deref;
use std::sync::Arc;

/// Immutable profile snapshot with a checked total, shared by geometry and telemetry.
///
/// Empty profiles need no allocation. Local edits copy only when a slab count
/// actually changes and another state or historical row retains the snapshot.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SlabTriangleProfile {
    counts: Option<Arc<[u32]>>,
    total: u64,
}

impl SlabTriangleProfile {
    /// Parses counts once so consumers can compare the total without rescanning.
    pub(crate) fn try_new(counts: Vec<u32>) -> CdtResult<Self> {
        if counts.is_empty() {
            return Ok(Self::default());
        }
        let total = counts.iter().try_fold(0_u64, |total, &count| {
            total
                .checked_add(u64::from(count))
                .ok_or(CdtError::SlabTriangleProfileTotalOverflow)
        })?;
        Ok(Self {
            counts: Some(counts.into()),
            total,
        })
    }

    /// Borrows the unchanged public sequence representation.
    pub(crate) fn as_slice(&self) -> &[u32] {
        self.counts.as_deref().unwrap_or_default()
    }

    /// Returns the sum established at construction and maintained by local edits.
    pub(crate) const fn total(&self) -> u64 {
        self.total
    }

    /// Applies the complete per-slab receipts, leaving unchanged snapshots shared.
    fn apply_changes(&mut self, changes: &[LocalProfileChange]) -> CdtResult<()> {
        for &LocalProfileChange {
            slice,
            removed,
            added,
        } in changes
        {
            let index = slice as usize;
            let old = self.get(index).copied().ok_or_else(|| {
                local_move_validation_error(CdtValidationFailure::SlabProfileIndexOutOfRange {
                    slice,
                    profile_len: self.len(),
                })
            })?;
            let next = old
                .checked_sub(removed)
                .ok_or_else(|| {
                    local_move_validation_error(
                        CdtValidationFailure::SlabProfileRemovalExceedsCount {
                            slice,
                            available: old,
                            removed,
                        },
                    )
                })?
                .checked_add(added)
                .ok_or_else(|| {
                    slab_triangle_profile_count_overflow(
                        slice,
                        u64::from(old - removed) + u64::from(added),
                    )
                })?;
            let total = self
                .total
                .checked_sub(u64::from(removed))
                .ok_or_else(|| {
                    local_move_validation_error(
                        CdtValidationFailure::SlabProfileRemovalExceedsTotal {
                            total: self.total,
                            removed,
                        },
                    )
                })?
                .checked_add(u64::from(added))
                .ok_or(CdtError::SlabTriangleProfileTotalOverflow)?;
            if old != next
                && let Some(counts) = &mut self.counts
            {
                // A successful indexed read above proves the nonempty snapshot.
                Arc::make_mut(counts)[index] = next;
            }
            self.total = total;
        }
        Ok(())
    }
}

impl Deref for SlabTriangleProfile {
    type Target = [u32];

    fn deref(&self) -> &Self::Target {
        self.as_slice()
    }
}

impl Serialize for SlabTriangleProfile {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.as_slice().serialize(serializer)
    }
}

/// Local face receipts aggregated by slab before copying a shared profile.
struct LocalProfileChange {
    slice: u32,
    removed: u32,
    added: u32,
}

/// Records a removed or replacement face without touching unrelated slab counts.
fn record_profile_change(
    changes: &mut Vec<LocalProfileChange>,
    slice: u32,
    removed: bool,
) -> CdtResult<()> {
    if let Some(change) = changes.iter_mut().find(|change| change.slice == slice) {
        let count = if removed {
            &mut change.removed
        } else {
            &mut change.added
        };
        *count = count
            .checked_add(1)
            .ok_or_else(|| slab_triangle_profile_count_overflow(slice, u64::from(*count) + 1))?;
    } else {
        changes.push(LocalProfileChange {
            slice,
            removed: u32::from(removed),
            added: u32::from(!removed),
        });
    }
    Ok(())
}

/// Pre-mutation derived state needed to prove and cache one local CDT edit.
pub struct LocalMoveBaseline {
    counts: CdtSimplexCounts,
    slab_triangle_profile: SlabTriangleProfile,
    profile_changes: Vec<LocalProfileChange>,
}

/// Count and foliation delta guaranteed by a concrete 2D bistellar edit.
#[derive(Debug, Clone, Copy)]
pub enum LocalMoveDelta {
    Flip,
    Insert { label: Option<u32> },
    Remove { label: Option<u32> },
}

#[derive(Debug, Clone, Copy)]
struct LocalExpectedCounts {
    vertices: usize,
    edges: usize,
    faces: usize,
}

impl CdtTriangulation<DelaunayBackend2D> {
    /// Validate foliation consistency.
    ///
    /// If no foliation is present, succeeds vacuously.
    /// Otherwise checks:
    /// 1. The stored labeled-vertex count matches the geometry vertex count
    /// 2. Every stored time slice is non-empty
    /// 3. Live backend labels match stored per-slice bookkeeping
    ///
    /// # Errors
    ///
    /// Returns [`FoliationError::StaleBookkeeping`] if stored foliation
    /// bookkeeping belongs to an older geometry revision. Returns the relevant
    /// [`FoliationError`] variant if live vertex labels are missing, out of
    /// range, inconsistent with stored slice sizes, violate open-boundary
    /// interval/order invariants, or violate toroidal spacelike-ring invariants.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::triangulation::*;
    ///
    /// fn main() -> CdtResult<()> {
    ///     let tri = CdtTriangulation::from_cdt_strip(4, 3)?;
    ///     tri.validate_foliation()?;
    ///     Ok(())
    /// }
    /// ```
    pub fn validate_foliation(&self) -> CdtResult<()> {
        let Some(foliation) = &self.foliation else {
            return Ok(());
        };
        if !self.has_current_foliation() {
            return Err(self.stale_foliation_error());
        }

        let vertex_count = self.geometry.vertex_count();
        if foliation.labeled_vertex_count() != vertex_count {
            return Err(FoliationError::LabelCountMismatch {
                labeled: foliation.labeled_vertex_count(),
                expected: vertex_count,
            }
            .into());
        }

        for (t, &size) in foliation.slice_sizes().iter().enumerate() {
            if size == 0 {
                return Err(FoliationError::EmptySlice { slice: t }.into());
            }
        }

        let mut live_slice_sizes = vec![0usize; foliation.slice_sizes().len()];

        for (vertex, vh) in self.geometry.vertices().enumerate() {
            let Some(label) = self.geometry.vertex_data_by_key(vh.vertex_key()) else {
                return Err(FoliationError::MissingVertexLabel { vertex }.into());
            };

            let slice = label as usize;
            if slice >= live_slice_sizes.len() {
                return Err(FoliationError::OutOfRangeVertexLabel {
                    vertex,
                    label,
                    expected_range_end: live_slice_sizes.len(),
                }
                .into());
            }

            live_slice_sizes[slice] += 1;
        }

        for (slice, (&expected, &actual)) in foliation
            .slice_sizes()
            .iter()
            .zip(live_slice_sizes.iter())
            .enumerate()
        {
            if expected != actual {
                return Err(FoliationError::LabelMismatch {
                    slice,
                    expected,
                    actual,
                }
                .into());
            }
        }

        match self.metadata.topology {
            CdtTopology::OpenBoundary => {
                self.validate_open_boundary_spatial_intervals()?;
            }
            CdtTopology::Toroidal => {
                self.validate_toroidal_spatial_rings()?;
                self.validate_toroidal_temporal_wraparound()?;
            }
        }

        Ok(())
    }

    /// Validates that the time direction wraps for toroidal topology.
    fn validate_toroidal_temporal_wraparound(&self) -> CdtResult<()> {
        let total = self.metadata.time_slices.get();
        if total < 2 {
            return Ok(());
        }
        let Ok(num_slices) = usize::try_from(total) else {
            return Err(CdtError::InvalidTriangulationMetadata {
                field: TriangulationMetadataField::Timeslices,
                topology: self.metadata.topology,
                provided_value: total.into(),
                expected: ExpectedConstraint::FitsUsize,
            });
        };

        let mut neighbor_slices: Vec<HashSet<usize>> = vec![HashSet::new(); num_slices];
        for edge in self.geometry.edges() {
            let (v0, v1) = self.geometry.edge_endpoints(&edge).map_err(|error| {
                geometry_query_error("toroidal temporal wraparound edge", &error)
            })?;
            let Some(t0) = self.geometry.vertex_data_by_key(v0.vertex_key()) else {
                continue;
            };
            let Some(t1) = self.geometry.vertex_data_by_key(v1.vertex_key()) else {
                continue;
            };
            if t0 >= total || t1 >= total {
                continue;
            }
            if self.time_step_distance(t0, t1) != 1 {
                continue;
            }
            let s0 = t0 as usize;
            let s1 = t1 as usize;
            neighbor_slices[s0].insert(s1);
            neighbor_slices[s1].insert(s0);
        }

        for (slice, neighbors) in neighbor_slices.iter().enumerate() {
            let prev = if slice == 0 {
                num_slices - 1
            } else {
                slice - 1
            };
            let next = (slice + 1) % num_slices;
            if !neighbors.contains(&prev) {
                return Err(FoliationError::MissingTemporalWrapAround {
                    slice,
                    missing_neighbor: prev,
                }
                .into());
            }
            if !neighbors.contains(&next) {
                return Err(FoliationError::MissingTemporalWrapAround {
                    slice,
                    missing_neighbor: next,
                }
                .into());
            }
        }

        Ok(())
    }

    /// Collects the spacelike subgraph for each live time slice.
    ///
    /// Both open-boundary interval validation and toroidal ring validation use
    /// this shared adjacency view so they enforce the same label and edge
    /// interpretation before applying topology-specific shape checks.
    fn spacelike_adjacency_by_slice(
        &self,
        num_slices: usize,
    ) -> CdtResult<Vec<HashMap<DelaunayVertexHandle, Vec<DelaunayVertexHandle>>>> {
        let mut spacelike_neighbors: Vec<HashMap<DelaunayVertexHandle, Vec<DelaunayVertexHandle>>> =
            vec![HashMap::new(); num_slices];

        for vertex in self.geometry.vertices() {
            let Some(label) = self.geometry.vertex_data_by_key(vertex.vertex_key()) else {
                continue;
            };
            let slice = label as usize;
            if slice < num_slices {
                spacelike_neighbors[slice].entry(vertex).or_default();
            }
        }

        for edge in self.geometry.edges() {
            let (v0, v1) = self
                .geometry
                .edge_endpoints(&edge)
                .map_err(|error| geometry_query_error("spacelike adjacency edge", &error))?;
            let Some(t0) = self.geometry.vertex_data_by_key(v0.vertex_key()) else {
                continue;
            };
            let Some(t1) = self.geometry.vertex_data_by_key(v1.vertex_key()) else {
                continue;
            };
            if t0 != t1 {
                continue;
            }
            let slice = t0 as usize;
            if slice >= num_slices {
                continue;
            }
            spacelike_neighbors[slice]
                .entry(v0.clone())
                .or_default()
                .push(v1.clone());
            spacelike_neighbors[slice].entry(v1).or_default().push(v0);
        }

        Ok(spacelike_neighbors)
    }

    /// Validates that every open-boundary spatial slice forms one interval.
    ///
    /// This topology-specific pass underpins [`Self::validate_foliation`]. It
    /// always checks spacelike degrees and path connectivity. Coordinate order
    /// and adjacent-slab crossings validate only the initial drawing; evolved
    /// CDT states are abstract combinatorial triangulations whose backend
    /// coordinates are not a sampled physical constraint.
    #[expect(
        clippy::too_many_lines,
        reason = "open-boundary interval validation keeps slice-degree, path-order, and initial-embedding diagnostics in one invariant pass"
    )]
    fn validate_open_boundary_spatial_intervals(&self) -> CdtResult<()> {
        let Some(foliation) = &self.foliation else {
            return Ok(());
        };

        let num_slices = foliation.slice_sizes().len();
        let spacelike_neighbors = self.spacelike_adjacency_by_slice(num_slices)?;
        let validate_initial_embedding = self.metadata.modification_count() == 0;
        let mut slice_orders = Vec::with_capacity(num_slices);

        for (slice, adjacency) in spacelike_neighbors.into_iter().enumerate() {
            let expected_size = foliation.slice_sizes()[slice];
            if adjacency.len() != expected_size {
                return Err(FoliationError::SpacelikeSubgraphSizeMismatch {
                    slice,
                    observed: adjacency.len(),
                    expected: expected_size,
                }
                .into());
            }

            if expected_size == 1 {
                if let Some((vertex, neighbors)) = adjacency
                    .iter()
                    .find(|(_, neighbors)| !neighbors.is_empty())
                {
                    return Err(FoliationError::SpacelikeOpenSliceDegreeViolation {
                        slice,
                        vertex: format!("{:?}", vertex.vertex_key()),
                        observed_degree: neighbors.len(),
                    }
                    .into());
                }
                let Some(single_vertex) = adjacency.keys().next().cloned() else {
                    return Err(FoliationError::SpacelikeSubgraphSizeMismatch {
                        slice,
                        observed: 0,
                        expected: expected_size,
                    }
                    .into());
                };
                if validate_initial_embedding {
                    let coordinate_order = self.open_boundary_coordinate_order(&[single_vertex])?;
                    slice_orders.push(coordinate_order);
                }
                continue;
            }

            let mut endpoints = Vec::with_capacity(2);
            for (vertex, neighbors) in &adjacency {
                match neighbors.len() {
                    1 => endpoints.push(vertex.clone()),
                    2 => {}
                    observed_degree => {
                        return Err(FoliationError::SpacelikeOpenSliceDegreeViolation {
                            slice,
                            vertex: format!("{:?}", vertex.vertex_key()),
                            observed_degree,
                        }
                        .into());
                    }
                }
            }

            let [start, target] = endpoints.as_slice() else {
                return Err(FoliationError::SpacelikeOpenSliceEndpointCount {
                    slice,
                    observed: endpoints.len(),
                    expected: 2,
                }
                .into());
            };

            let target = target.clone();
            let mut visited: HashSet<DelaunayVertexHandle> = HashSet::new();
            let mut ordered_vertices = Vec::with_capacity(expected_size);
            let mut previous: Option<DelaunayVertexHandle> = None;
            let mut current = start.clone();

            loop {
                if !visited.insert(current.clone()) {
                    return Err(FoliationError::SpacelikeNonOpenInterval {
                        slice,
                        walked: visited.len(),
                        expected: expected_size,
                    }
                    .into());
                }
                ordered_vertices.push(current.clone());

                let Some(neighbors) = adjacency.get(&current) else {
                    return Err(FoliationError::SpacelikeNonOpenInterval {
                        slice,
                        walked: visited.len(),
                        expected: expected_size,
                    }
                    .into());
                };
                let Some(next) = neighbors
                    .iter()
                    .find(|neighbor| previous.as_ref() != Some(*neighbor))
                    .cloned()
                else {
                    break;
                };
                previous = Some(current);
                current = next;
            }

            if current != target || visited.len() != expected_size {
                return Err(FoliationError::SpacelikeNonOpenInterval {
                    slice,
                    walked: visited.len(),
                    expected: expected_size,
                }
                .into());
            }
            if validate_initial_embedding {
                let coordinate_order =
                    self.open_boundary_coordinate_order(ordered_vertices.as_slice())?;
                if !orders_match_with_orientation(ordered_vertices.as_slice(), &coordinate_order) {
                    return Err(FoliationError::OpenBoundarySpatialOrderMismatch {
                        slice,
                        path_vertices: ordered_vertices.len(),
                        coordinate_vertices: coordinate_order.len(),
                    }
                    .into());
                }
                slice_orders.push(coordinate_order);
            }
        }

        if validate_initial_embedding {
            self.validate_open_boundary_slab_embedding(&slice_orders)?;
        }

        Ok(())
    }

    /// Returns the backend x-coordinate order for one open-boundary slice.
    ///
    /// Open strips use this during initial-state validation to ensure the
    /// combinatorial spacelike interval and displayed spatial embedding describe
    /// the same spatial ordering. Evolved CDT moves are abstract bistellar edits,
    /// so their labels and connectivity are authoritative instead.
    fn open_boundary_coordinate_order(
        &self,
        vertices: &[DelaunayVertexHandle],
    ) -> CdtResult<Vec<DelaunayVertexHandle>> {
        let mut keyed_vertices = Vec::with_capacity(vertices.len());
        for vertex in vertices {
            let raw_coordinates = self.geometry.vertex_coordinates(vertex).map_err(|err| {
                CdtError::ValidationFailed {
                    check: CdtValidationCheck::Geometry,
                    failure: CdtValidationFailure::VertexCoordinateReadFailed {
                        vertex: format!("{:?}", vertex.vertex_key()),
                        detail: err.to_string(),
                    },
                }
            })?;
            let coordinate = SpacetimeCoordinate::try_from_space_time_slice(raw_coordinates)
                .map_err(|err| CdtError::ValidationFailed {
                    check: CdtValidationCheck::Geometry,
                    failure: CdtValidationFailure::from_spacetime_coordinate_error(
                        format!("{:?}", vertex.vertex_key()),
                        err,
                    ),
                })?;
            let Some(label) = self.geometry.vertex_data_by_key(vertex.vertex_key()) else {
                return Err(CdtError::ValidationFailed {
                    check: CdtValidationCheck::FoliationAssignment,
                    failure: CdtValidationFailure::MissingVertexTimeLabel {
                        vertex: format!("{:?}", vertex.vertex_key()),
                    },
                });
            };
            if (coordinate.time() - f64::from(label)).abs() > OPEN_BOUNDARY_TIME_COORDINATE_EPSILON
            {
                return Err(FoliationError::OpenBoundaryTimeCoordinateMismatch {
                    label,
                    vertex: format!("{:?}", vertex.vertex_key()),
                    y: coordinate.time().to_string(),
                }
                .into());
            }
            keyed_vertices.push((
                vertex.clone(),
                coordinate.space(),
                coordinate.time(),
                format!("{:?}", vertex.vertex_key()),
            ));
        }

        keyed_vertices.sort_by(|left, right| {
            left.1
                .total_cmp(&right.1)
                .then_with(|| left.2.total_cmp(&right.2))
                .then_with(|| left.3.cmp(&right.3))
        });
        Ok(keyed_vertices
            .into_iter()
            .map(|(vertex, _, _, _)| vertex)
            .collect())
    }

    /// Validates that adjacent open-boundary slices form noncrossing slabs.
    fn validate_open_boundary_slab_embedding(
        &self,
        slice_orders: &[Vec<DelaunayVertexHandle>],
    ) -> CdtResult<()> {
        if slice_orders.len() < 2 {
            return Ok(());
        }

        let mut slab_edges: Vec<Vec<SlabEdge>> = vec![Vec::new(); slice_orders.len() - 1];
        for edge in self.geometry.edges() {
            let (v0, v1) = self
                .geometry
                .edge_endpoints(&edge)
                .map_err(|error| geometry_query_error("open-boundary slab edge", &error))?;
            let Some(t0) = self.geometry.vertex_data_by_key(v0.vertex_key()) else {
                continue;
            };
            let Some(t1) = self.geometry.vertex_data_by_key(v1.vertex_key()) else {
                continue;
            };
            if t0.abs_diff(t1) != 1 {
                continue;
            }
            let lower_slice = t0.min(t1) as usize;
            if lower_slice >= slab_edges.len() {
                continue;
            }
            let (lower, upper) = if t0 < t1 { (v0, v1) } else { (v1, v0) };
            slab_edges[lower_slice].push((lower, upper));
        }

        let slice_positions: Vec<HashMap<&DelaunayVertexHandle, usize>> = slice_orders
            .iter()
            .map(|order| {
                order
                    .iter()
                    .enumerate()
                    .map(|(position, vertex)| (vertex, position))
                    .collect()
            })
            .collect();

        for (lower_slice, edges) in slab_edges.iter().enumerate() {
            if let Some((first, second)) = first_slab_crossing(
                edges,
                &slice_positions[lower_slice],
                &slice_positions[lower_slice + 1],
            ) {
                return Err(FoliationError::OpenBoundarySlabEdgeCrossing {
                    lower_slice,
                    first_edge: open_slab_edge_label(first),
                    second_edge: open_slab_edge_label(second),
                }
                .into());
            }
        }

        Ok(())
    }

    /// Validates that every spatial slice forms a closed S¹.
    fn validate_toroidal_spatial_rings(&self) -> CdtResult<()> {
        let Some(foliation) = &self.foliation else {
            return Ok(());
        };

        let num_slices = foliation.slice_sizes().len();
        let spacelike_neighbors = self.spacelike_adjacency_by_slice(num_slices)?;

        for (slice, adjacency) in spacelike_neighbors.iter().enumerate() {
            let expected_size = foliation.slice_sizes()[slice];
            if adjacency.len() != expected_size {
                return Err(FoliationError::SpacelikeSubgraphSizeMismatch {
                    slice,
                    observed: adjacency.len(),
                    expected: expected_size,
                }
                .into());
            }
            for (vertex, neighbors) in adjacency {
                if neighbors.len() != 2 {
                    return Err(FoliationError::SpacelikeDegreeViolation {
                        slice,
                        vertex: format!("{:?}", vertex.vertex_key()),
                        observed_degree: neighbors.len(),
                    }
                    .into());
                }
            }

            let Some(start) = adjacency.keys().next() else {
                continue;
            };
            let mut visited: HashSet<DelaunayVertexHandle> = HashSet::new();
            visited.insert(start.clone());
            let mut prev = start.clone();
            let mut current = adjacency[start][0].clone();
            while current != *start {
                if !visited.insert(current.clone()) {
                    return Err(FoliationError::SpacelikeNonClosedRing {
                        slice,
                        walked: visited.len(),
                        expected: expected_size,
                    }
                    .into());
                }
                let neighbors = &adjacency[&current];
                let next = if neighbors[0] == prev {
                    neighbors[1].clone()
                } else {
                    neighbors[0].clone()
                };
                prev = current;
                current = next;
            }
            if visited.len() != expected_size {
                return Err(FoliationError::SpacelikeNonClosedRing {
                    slice,
                    walked: visited.len(),
                    expected: expected_size,
                }
                .into());
            }
        }

        Ok(())
    }

    /// Assign a foliation to an existing triangulation by binning vertices
    /// by their y-coordinate into `num_slices` equal bands.
    ///
    /// The y-coordinate range is determined from the actual vertex coordinates.
    /// Bands include their lower endpoint. The last band also includes the maximum.
    /// Classification uses the exact values of the supplied binary64 coordinates.
    /// A constant coordinate maps to band zero. Time labels are written to vertex data.
    ///
    /// Coordinate binning can produce a foliation that fails causal validation.
    ///
    /// # Errors
    ///
    /// Returns error if vertex coordinates cannot be read, if y-bucket
    /// assignment would leave any time slice empty, if the requested slice count
    /// violates the triangulation topology, or if writing vertex labels or
    /// clearing stale simplex labels in the backend fails.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::triangulation::*;
    /// use std::num::NonZeroU32;
    ///
    /// fn main() -> CdtResult<()> {
    ///     let mut tri = CdtTriangulation::from_seeded_points(12, 3, 2, 42)?;
    ///     let Some(num_slices) = NonZeroU32::new(3) else {
    ///         return Ok(());
    ///     };
    ///     tri.assign_foliation_by_y(num_slices)?;
    ///
    ///     assert!(tri.has_foliation());
    ///     assert_eq!(tri.slice_sizes().iter().sum::<usize>(), tri.vertex_count());
    ///     Ok(())
    /// }
    /// ```
    #[expect(
        clippy::too_many_lines,
        reason = "foliation assignment stages labels, writes backend payloads, and rolls back on failure to preserve atomic metadata/foliation invariants"
    )]
    pub fn assign_foliation_by_y(&mut self, num_slices: NonZeroU32) -> CdtResult<()> {
        let raw_num_slices = num_slices.get();
        Self::check_time_slices(self.metadata.topology, raw_num_slices)?;
        let y_coords: Vec<(DelaunayVertexHandle, f64)> =
            self.geometry
                .vertices()
                .map(|vh| {
                    let coords = self.geometry.vertex_coordinates(&vh).map_err(|e| {
                        CdtError::ValidationFailed {
                            check: CdtValidationCheck::FoliationAssignment,
                            failure: CdtValidationFailure::VertexCoordinateReadFailed {
                                vertex: format!("{:?}", vh.vertex_key()),
                                detail: e.to_string(),
                            },
                        }
                    })?;
                    if coords.len() < 2 {
                        return Err(CdtError::ValidationFailed {
                            check: CdtValidationCheck::FoliationAssignment,
                            failure: CdtValidationFailure::VertexCoordinateDimension {
                                vertex: format!("{:?}", vh.vertex_key()),
                                actual: coords.len(),
                                expected_minimum: 2,
                            },
                        });
                    }
                    let coordinate = SpacetimeCoordinate::try_from_space_time_slice(coords)
                        .map_err(|error| CdtError::ValidationFailed {
                            check: CdtValidationCheck::FoliationAssignment,
                            failure: CdtValidationFailure::from_spacetime_coordinate_error(
                                format!("{:?}", vh.vertex_key()),
                                error,
                            ),
                        })?;
                    Ok((vh, coordinate.time()))
                })
                .collect::<CdtResult<Vec<_>>>()?;

        let y_min = y_coords
            .iter()
            .map(|(_, y)| *y)
            .fold(f64::INFINITY, f64::min);
        let y_max = y_coords
            .iter()
            .map(|(_, y)| *y)
            .fold(f64::NEG_INFINITY, f64::max);

        let assignments: Vec<_> = y_coords
            .into_iter()
            .map(|(vertex, y)| (vertex.vertex_key(), time_band(y, y_min, y_max, num_slices)))
            .collect();
        let foliation = Foliation::from_vertex_labels(
            num_slices,
            assignments.len(),
            assignments.iter().map(|&(_, label)| Some(label)),
        )?;

        let face_keys: Vec<_> = self.geometry.faces().map(|f| f.simplex_key()).collect();
        let previous_simplex_data: Vec<_> = face_keys
            .iter()
            .map(|&key| (key, self.geometry.simplex_data_by_key(key)))
            .collect();
        let previous_vertex_data: Vec<_> = assignments
            .iter()
            .map(|&(key, _)| (key, self.geometry.vertex_data_by_key(key)))
            .collect();

        let rollback_payloads = |geometry: &mut DelaunayBackend2D| {
            let mut rollback_failures = Vec::new();

            for &(key, data) in &previous_simplex_data {
                if let Err(err) = geometry.set_simplex_data_by_key(key, data) {
                    rollback_failures.push(BackendRollbackFailure {
                        operation: BackendMutationOperation::SetSimplexDataByKey,
                        target: format!("face {key:?}"),
                        detail: err.to_string(),
                    });
                }
            }

            for &(key, data) in &previous_vertex_data {
                if let Err(err) = geometry.set_vertex_data_by_key(key, data) {
                    rollback_failures.push(BackendRollbackFailure {
                        operation: BackendMutationOperation::SetVertexDataByKey,
                        target: format!("vertex {key:?}"),
                        detail: err.to_string(),
                    });
                }
            }

            BackendRollbackFailures::new(rollback_failures)
        };

        for &key in &face_keys {
            if let Err(err) = self.geometry.set_simplex_data_by_key(key, None) {
                let operation = BackendMutationOperation::SetSimplexDataByKey;
                let target = format!("face {key:?}");
                let detail = err.to_string();
                let rollback_failures = rollback_payloads(&mut self.geometry);
                return Err(backend_mutation_error(
                    operation,
                    target,
                    detail,
                    rollback_failures,
                ));
            }
        }

        for (vertex_key, t) in assignments {
            if let Err(err) = self.geometry.set_vertex_data_by_key(vertex_key, Some(t)) {
                let operation = BackendMutationOperation::SetVertexDataByKey;
                let target = format!("vertex {vertex_key:?}");
                let detail = format!("failed while assigning time label {t}: {err}");
                let rollback_failures = rollback_payloads(&mut self.geometry);
                return Err(backend_mutation_error(
                    operation,
                    target,
                    detail,
                    rollback_failures,
                ));
            }
        }

        self.metadata.time_slices = num_slices;
        self.bump_modification_count();
        self.foliation = Some(foliation);
        self.mark_foliation_synchronized();
        Ok(())
    }

    /// Returns `true` if this triangulation has current foliation bookkeeping.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::triangulation::*;
    ///
    /// fn main() -> CdtResult<()> {
    ///     let tri = CdtTriangulation::from_cdt_strip(4, 2)?;
    ///     assert!(tri.has_foliation());
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    pub fn has_foliation(&self) -> bool {
        self.has_current_foliation()
    }

    /// Returns a reference to the foliation, if present.
    ///
    /// A triangulation can still contain backend vertex labels while stored
    /// foliation bookkeeping is stale; this method returns `None` in that case.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::triangulation::*;
    ///
    /// fn main() -> CdtResult<()> {
    ///     let tri = CdtTriangulation::from_cdt_strip(4, 2)?;
    ///     assert_eq!(tri.foliation().map(|foliation| foliation.num_slices().get()), Some(2));
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    pub fn foliation(&self) -> Option<&Foliation> {
        if self.has_current_foliation() {
            self.foliation.as_ref()
        } else {
            None
        }
    }

    /// Returns the time slice label for a vertex, or `None` if no current
    /// foliation is present, the stored foliation is stale, or the vertex is
    /// unlabeled.
    ///
    /// # Errors
    ///
    /// Returns [`CdtError::ValidationFailed`] when `vertex` is foreign, stale,
    /// or absent from the current backend topology.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::triangulation::*;
    ///
    /// fn main() -> CdtResult<()> {
    ///     let tri = CdtTriangulation::from_cdt_strip(4, 2)?;
    ///     assert!(tri.geometry().vertices().all(|vertex| {
    ///         tri.time_label(&vertex).is_ok_and(|label| label.is_some())
    ///     }));
    ///     Ok(())
    /// }
    /// ```
    pub fn time_label(&self, vertex: &DelaunayVertexHandle) -> CdtResult<Option<u32>> {
        let label = self
            .geometry
            .vertex_data(vertex)
            .map_err(|error| geometry_query_error("time label", &error))?;
        Ok(self.foliation().and(label))
    }

    /// Iterates over all vertex handles that belong to time slice `t`.
    ///
    /// Returns an empty iterator when no current foliation exists. That includes
    /// the stale-bookkeeping case after geometry mutation but before foliation
    /// resynchronization. Backend label-read failures caused by inconsistent
    /// live geometry are silently excluded, so a short result is not
    /// authoritative slice membership; use [`Self::time_label`] when callers
    /// must surface backend errors.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::triangulation::*;
    ///
    /// fn main() -> CdtResult<()> {
    ///     let tri = CdtTriangulation::from_cdt_strip(4, 3)?;
    ///     assert_eq!(tri.vertices_at_time(0).count(), 4);
    ///     assert!(tri.vertices_at_time(99).next().is_none());
    ///     Ok(())
    /// }
    /// ```
    pub fn vertices_at_time(&self, t: u32) -> impl Iterator<Item = DelaunayVertexHandle> + '_ {
        let has_current_foliation = self.has_current_foliation();
        self.geometry.vertices().filter(move |vertex| {
            has_current_foliation
                && self
                    .geometry
                    .vertex_data(vertex)
                    .is_ok_and(|label| label == Some(t))
        })
    }

    /// Returns per-slice vertex counts, or an empty slice if no foliation.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::triangulation::*;
    ///
    /// fn main() -> CdtResult<()> {
    ///     let tri = CdtTriangulation::from_cdt_strip(4, 3)?;
    ///     assert_eq!(tri.slice_sizes(), &[4, 4, 4]);
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    pub fn slice_sizes(&self) -> &[usize] {
        self.foliation().map_or(&[], Foliation::slice_sizes)
    }

    /// Counts strict CDT triangles by the time slab of their lower slice.
    ///
    /// The returned vector has one entry per time slice. For open-boundary
    /// strips, the final slice usually has zero lower-slab triangles because no
    /// future slice exists; toroidal triangulations wrap the last slab back to
    /// slice zero.
    ///
    /// # Errors
    ///
    /// Returns [`CdtError::SlabTriangleCountOverflow`] if any per-slice triangle
    /// count exceeds the compact `u32` storage used by measurements and scalar
    /// traces. Returns [`CdtError::ValidationFailed`] if a backend face query
    /// fails while reconstructing the profile.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::triangulation::*;
    ///
    /// fn main() -> CdtResult<()> {
    ///     let tri = CdtTriangulation::from_cdt_strip(4, 3)?;
    ///     assert_eq!(tri.slab_triangle_profile()?, vec![6, 6, 0]);
    ///     Ok(())
    /// }
    /// ```
    pub fn slab_triangle_profile(&self) -> CdtResult<Vec<u32>> {
        Ok(self.slab_triangle_profile_snapshot()?.to_vec())
    }

    /// Shares the current immutable profile with telemetry and speculative owners.
    pub(crate) fn slab_triangle_profile_snapshot(&self) -> CdtResult<SlabTriangleProfile> {
        if let Some(profile) = self.cached_slab_triangle_profile() {
            return Ok(profile);
        }
        if !self.has_current_foliation() {
            let profile = SlabTriangleProfile::default();
            self.cache_slab_triangle_profile(profile.clone());
            return Ok(profile);
        }

        let Ok(slice_count) = usize::try_from(self.metadata.time_slices.get()) else {
            return Ok(SlabTriangleProfile::default());
        };
        let mut profile = vec![0_u32; slice_count];

        for face in self.geometry.faces() {
            let Some(slice) = self.live_face_time_slice(&face)? else {
                continue;
            };
            let Ok(index) = usize::try_from(slice) else {
                continue;
            };
            if let Some(count) = profile.get_mut(index) {
                *count = count.checked_add(1).ok_or_else(|| {
                    slab_triangle_profile_count_overflow(slice, u64::from(*count) + 1)
                })?;
            }
        }

        let profile = SlabTriangleProfile::try_new(profile)?;
        self.cache_slab_triangle_profile(profile.clone());
        Ok(profile)
    }

    /// Computes the temporal step distance between two time labels.
    #[must_use]
    pub(super) fn time_step_distance(&self, t0: u32, t1: u32) -> u32 {
        let raw = t0.abs_diff(t1);
        if matches!(self.metadata.topology, CdtTopology::Toroidal) {
            let total = self.metadata.time_slices.get();
            if t0 < total && t1 < total {
                return raw.min(total - raw);
            }
        }
        raw
    }

    /// Topology-aware variant of [`crate::cdt::foliation::classify_simplex`].
    /// It applies the [two oriented CDT triangle types](https://arxiv.org/pdf/hep-th/9805108#page=4) across the periodic seam as well.
    fn classify_simplex_with_topology(&self, t0: u32, t1: u32, t2: u32) -> Option<SimplexType> {
        let mut dists = [
            self.time_step_distance(t0, t1),
            self.time_step_distance(t1, t2),
            self.time_step_distance(t0, t2),
        ];
        dists.sort_unstable();
        if dists != [0, 1, 1] {
            return None;
        }

        let (base_slice, apex_slice) = if t0 == t1 {
            (t0, t2)
        } else if t1 == t2 {
            (t1, t0)
        } else if t0 == t2 {
            (t0, t1)
        } else {
            return None;
        };

        let total = self.metadata.time_slices.get();
        let toroidal = matches!(self.metadata.topology, CdtTopology::Toroidal);
        let up_apex = if toroidal {
            (base_slice + 1) % total
        } else {
            base_slice.checked_add(1)?
        };
        if apex_slice == up_apex {
            return Some(SimplexType::Up);
        }
        let down_apex = if toroidal {
            if base_slice == 0 {
                total - 1
            } else {
                base_slice - 1
            }
        } else {
            base_slice.checked_sub(1)?
        };
        (apex_slice == down_apex).then_some(SimplexType::Down)
    }

    /// Returns a topology-aware simplex type and its lower time slab.
    fn classify_simplex_with_slab(&self, t0: u32, t1: u32, t2: u32) -> Option<(SimplexType, u32)> {
        if matches!(self.metadata.topology, CdtTopology::OpenBoundary) {
            let simplex_type = classify_simplex(Some(t0), Some(t1), Some(t2))?;
            return Some((simplex_type, t0.min(t1).min(t2)));
        }

        let simplex_type = self.classify_simplex_with_topology(t0, t1, t2)?;
        let (base_slice, apex_slice) = if t0 == t1 {
            (t0, t2)
        } else if t1 == t2 {
            (t1, t0)
        } else if t0 == t2 {
            (t0, t1)
        } else {
            return None;
        };
        let lower_slab = match simplex_type {
            SimplexType::Up => base_slice,
            SimplexType::Down => apex_slice,
        };
        Some((simplex_type, lower_slab))
    }

    /// Reads and classifies one face from live vertex labels in a single backend query.
    fn live_face_classification(
        &self,
        face: &DelaunayFaceHandle,
    ) -> CdtResult<Option<(SimplexType, u32)>> {
        let vertices = self
            .geometry
            .face_vertices(face)
            .map_err(|error| geometry_query_error("simplex classification", &error))?;
        let Some([v0, v1, v2]) = exactly_three(vertices) else {
            return Ok(None);
        };
        if self.foliation.is_none() {
            return Ok(None);
        }
        let labels = [v0, v1, v2].map(|vertex| self.geometry.vertex_data(&vertex));
        let [t0, t1, t2] = labels.map(|label| {
            label.map_err(|error| geometry_query_error("simplex vertex label", &error))
        });
        let (Some(t0), Some(t1), Some(t2)) = (t0?, t1?, t2?) else {
            return Ok(None);
        };
        Ok(self.classify_simplex_with_slab(t0, t1, t2))
    }

    /// Returns a face's lower slab from live labels even while aggregate bookkeeping is stale.
    fn live_face_time_slice(&self, face: &DelaunayFaceHandle) -> CdtResult<Option<u32>> {
        Ok(self
            .live_face_classification(face)?
            .map(|(_, lower_slab)| lower_slab))
    }

    /// Returns the causal classification of an edge from endpoint time labels.
    /// The [1+1 CDT strip construction](https://arxiv.org/pdf/hep-th/9805108#page=4) distinguishes within-slice and between-slice edges.
    ///
    /// # Errors
    ///
    /// Returns [`CdtError::ValidationFailed`] when `edge` is foreign, stale, or
    /// absent, or when either live endpoint payload cannot be read.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::triangulation::*;
    ///
    /// fn main() -> CdtResult<()> {
    ///     let tri = CdtTriangulation::from_cdt_strip(4, 2)?;
    ///     assert!(tri.geometry().edges().any(|edge| {
    ///         tri.edge_type(&edge).is_ok_and(|edge_type| edge_type.is_some())
    ///     }));
    ///     Ok(())
    /// }
    /// ```
    pub fn edge_type(&self, edge: &DelaunayEdgeHandle) -> CdtResult<Option<EdgeType>> {
        let (v0, v1) = self
            .geometry
            .edge_endpoints(edge)
            .map_err(|error| geometry_query_error("edge classification", &error))?;
        if self.foliation().is_none() {
            return Ok(None);
        }
        let Some(t0) = self
            .geometry
            .vertex_data(&v0)
            .map_err(|error| geometry_query_error("edge endpoint label", &error))?
        else {
            return Ok(None);
        };
        let Some(t1) = self
            .geometry
            .vertex_data(&v1)
            .map_err(|error| geometry_query_error("edge endpoint label", &error))?
        else {
            return Ok(None);
        };

        Ok(Some(match self.time_step_distance(t0, t1) {
            0 => EdgeType::Spacelike,
            1 => EdgeType::Timelike,
            _ => EdgeType::Acausal,
        }))
    }

    /// Classifies a triangle as Up (2,1) or Down (1,2) from vertex time labels.
    /// These are the two triangle orientations in the [1+1 CDT strip](https://arxiv.org/pdf/hep-th/9805108#page=4).
    ///
    /// # Errors
    ///
    /// Returns [`CdtError::ValidationFailed`] when `face` is foreign, stale, or
    /// absent, or when a live vertex payload cannot be read.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::triangulation::*;
    ///
    /// fn main() -> CdtResult<()> {
    ///     let tri = CdtTriangulation::from_cdt_strip(4, 2)?;
    ///     assert!(tri.geometry().faces().all(|face| {
    ///         tri.simplex_type(&face).is_ok_and(|simplex_type| simplex_type.is_some())
    ///     }));
    ///     Ok(())
    /// }
    /// ```
    pub fn simplex_type(&self, face: &DelaunayFaceHandle) -> CdtResult<Option<SimplexType>> {
        let verts = self
            .geometry
            .face_vertices(face)
            .map_err(|error| geometry_query_error("simplex classification", &error))?;
        let Some([v0, v1, v2]) = exactly_three(verts) else {
            return Ok(None);
        };
        if self.foliation().is_none() {
            return Ok(None);
        }
        let labels = [v0, v1, v2].map(|vertex| self.geometry.vertex_data(&vertex));
        let [t0, t1, t2] = labels.map(|label| {
            label.map_err(|error| geometry_query_error("simplex vertex label", &error))
        });
        let (Some(t0), Some(t1), Some(t2)) = (t0?, t1?, t2?) else {
            return Ok(None);
        };
        Ok(match self.metadata.topology {
            CdtTopology::Toroidal => self.classify_simplex_with_topology(t0, t1, t2),
            CdtTopology::OpenBoundary => classify_simplex(Some(t0), Some(t1), Some(t2)),
        })
    }

    /// Reads the stored simplex type from simplex data, if previously classified.
    ///
    /// # Errors
    ///
    /// Returns [`CdtError::ValidationFailed`] when `face` is foreign, stale, or
    /// absent from the current backend topology.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::triangulation::*;
    ///
    /// fn main() -> CdtResult<()> {
    ///     let tri = CdtTriangulation::from_cdt_strip(4, 2)?;
    ///     assert!(tri.geometry().faces().all(|face| {
    ///         tri.simplex_type_from_data(&face).is_ok_and(|simplex_type| simplex_type.is_some())
    ///     }));
    ///     Ok(())
    /// }
    /// ```
    pub fn simplex_type_from_data(
        &self,
        face: &DelaunayFaceHandle,
    ) -> CdtResult<Option<SimplexType>> {
        let raw = self
            .geometry
            .simplex_data(face)
            .map_err(|error| geometry_query_error("stored simplex classification", &error))?;
        Ok(self
            .foliation()
            .and_then(|_| raw.and_then(SimplexType::from_i32)))
    }

    /// Returns the edge classification for a triangular face.
    ///
    /// # Errors
    ///
    /// Returns [`CdtError::ValidationFailed`] when `face` is foreign, stale, or
    /// absent, or when a live vertex payload cannot be read.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::triangulation::*;
    ///
    /// fn main() -> CdtResult<()> {
    ///     let tri = CdtTriangulation::from_cdt_strip(4, 2)?;
    ///     assert!(tri.geometry().faces().all(|face| {
    ///         tri.face_edge_types(&face).is_ok_and(|edges| edges.is_some_and(|edges| {
    ///             edges.iter().filter(|&&edge| edge == EdgeType::Spacelike).count() == 1
    ///                 && edges.iter().filter(|&&edge| edge == EdgeType::Timelike).count() == 2
    ///         }))
    ///     }));
    ///     Ok(())
    /// }
    /// ```
    pub fn face_edge_types(&self, face: &DelaunayFaceHandle) -> CdtResult<Option<[EdgeType; 3]>> {
        let verts = self
            .geometry
            .face_vertices(face)
            .map_err(|error| geometry_query_error("face edge classification", &error))?;
        let Some([v0, v1, v2]) = exactly_three(verts) else {
            return Ok(None);
        };
        if self.foliation().is_none() {
            return Ok(None);
        }

        let labels = [v0, v1, v2].map(|vertex| self.geometry.vertex_data(&vertex));
        let [t0, t1, t2] = labels
            .map(|label| label.map_err(|error| geometry_query_error("face vertex label", &error)));
        let (Some(t0), Some(t1), Some(t2)) = (t0?, t1?, t2?) else {
            return Ok(None);
        };
        let t = [t0, t1, t2];

        let edge_classify = |a: u32, b: u32| -> EdgeType {
            match self.time_step_distance(a, b) {
                0 => EdgeType::Spacelike,
                1 => EdgeType::Timelike,
                _ => EdgeType::Acausal,
            }
        };

        Ok(Some([
            edge_classify(t[0], t[1]),
            edge_classify(t[1], t[2]),
            edge_classify(t[2], t[0]),
        ]))
    }

    /// Validates that every finite face has a strict CDT simplex classification.
    ///
    /// # Errors
    ///
    /// Returns [`FoliationError::StaleBookkeeping`] if stored foliation
    /// bookkeeping belongs to an older geometry revision. Returns
    /// [`CdtError::ValidationFailed`] if any face in a current foliated
    /// triangulation cannot be classified as a strict Up or Down CDT simplex.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::triangulation::*;
    ///
    /// fn main() -> CdtResult<()> {
    ///     let tri = CdtTriangulation::from_cdt_strip(4, 2)?;
    ///     tri.validate_simplex_classification()?;
    ///     Ok(())
    /// }
    /// ```
    pub fn validate_simplex_classification(&self) -> CdtResult<()> {
        if self.foliation.is_none() {
            return Ok(());
        }
        if !self.has_current_foliation() {
            return Err(self.stale_foliation_error());
        }

        for face in self.geometry.faces() {
            if self.simplex_type(&face)?.is_none() {
                return Err(CdtError::ValidationFailed {
                    check: CdtValidationCheck::SimplexClassification,
                    failure: CdtValidationFailure::NonStrictSimplex {
                        face: format!("{:?}", face.simplex_key()),
                    },
                });
            }
        }

        Ok(())
    }

    /// Counts top-dimensional simplices that are not strict causal CDT simplices.
    ///
    /// In the current 1+1 implementation, the top-dimensional simplices are
    /// triangle faces, and a strict causal CDT triangle must classify as
    /// [`SimplexType::Up`] `(2,1)` or [`SimplexType::Down`] `(1,2)`. Purely
    /// spacelike faces, purely
    /// timelike/non-spacelike faces, multi-slice faces, missing-label faces,
    /// and malformed faces all contribute to this count. A valid foliated CDT
    /// initial state has count zero.
    ///
    /// # Errors
    ///
    /// Returns [`FoliationError::MissingBookkeeping`] if the triangulation has
    /// no stored foliation to classify against.
    ///
    /// Returns [`FoliationError::StaleBookkeeping`] if stored foliation
    /// bookkeeping belongs to an older geometry revision.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::triangulation::*;
    ///
    /// fn main() -> CdtResult<()> {
    ///     let tri = CdtTriangulation::from_cdt_strip(4, 2)?;
    ///     assert_eq!(tri.strict_causal_simplex_violation_count()?, 0);
    ///     Ok(())
    /// }
    /// ```
    pub fn strict_causal_simplex_violation_count(&self) -> CdtResult<usize> {
        if self.foliation.is_none() {
            return Err(FoliationError::MissingBookkeeping.into());
        }
        if !self.has_current_foliation() {
            return Err(self.stale_foliation_error());
        }

        self.geometry.faces().try_fold(0_usize, |count, face| {
            self.simplex_type(&face)
                .map(|simplex_type| count + usize::from(simplex_type.is_none()))
        })
    }

    /// Classifies every triangle and stores the result as simplex data.
    ///
    /// # Errors
    ///
    /// Returns [`FoliationError::StaleBookkeeping`] if stored foliation
    /// bookkeeping belongs to an older geometry revision. Returns
    /// [`CdtError::ValidationFailed`] if a current foliated face is not an Up or
    /// Down CDT simplex. Returns [`CdtError::BackendMutationFailed`] if writing simplex
    /// payloads fails, or [`CdtError::BackendRollbackFailed`] if restoring
    /// previous payloads also fails.
    ///
    /// # Examples
    ///
    /// ```
    /// use causal_triangulations::prelude::triangulation::*;
    ///
    /// fn main() -> CdtResult<()> {
    ///     let mut tri = CdtTriangulation::from_cdt_strip(4, 2)?;
    ///     assert_eq!(tri.classify_all_simplices()?, Some(tri.face_count()));
    ///     Ok(())
    /// }
    /// ```
    pub fn classify_all_simplices(&mut self) -> CdtResult<Option<usize>> {
        if self.foliation.is_none() {
            self.cache_slab_triangle_profile(SlabTriangleProfile::default());
            return Ok(None);
        }
        if !self.has_current_foliation() {
            return Err(self.stale_foliation_error());
        }

        let faces: Vec<_> = self.geometry.faces().collect();
        let mut classifications = Vec::with_capacity(faces.len());
        let mut slab_triangle_profile = vec![0_u32; self.metadata.time_slices.get() as usize];
        for face in &faces {
            let Some((ct, slice)) = self.live_face_classification(face)? else {
                return Err(CdtError::ValidationFailed {
                    check: CdtValidationCheck::SimplexClassification,
                    failure: CdtValidationFailure::NonStrictSimplex {
                        face: format!("{:?}", face.simplex_key()),
                    },
                });
            };
            classifications.push((face.simplex_key(), ct));
            let count = profile_count_mut(&mut slab_triangle_profile, slice)?;
            *count = count.checked_add(1).ok_or_else(|| {
                slab_triangle_profile_count_overflow(slice, u64::from(*count) + 1)
            })?;
        }

        let count = classifications.len();
        let previous_simplex_data: Vec<_> = faces
            .iter()
            .map(|face| {
                let key = face.simplex_key();
                (key, self.geometry.simplex_data_by_key(key))
            })
            .collect();
        let rollback_simplex_payloads = |geometry: &mut DelaunayBackend2D| {
            let mut rollback_failures = Vec::new();

            for &(key, data) in &previous_simplex_data {
                if let Err(err) = geometry.set_simplex_data_by_key(key, data) {
                    rollback_failures.push(BackendRollbackFailure {
                        operation: BackendMutationOperation::SetSimplexDataByKey,
                        target: format!("face {key:?}"),
                        detail: err.to_string(),
                    });
                }
            }

            BackendRollbackFailures::new(rollback_failures)
        };

        for face in &faces {
            let key = face.simplex_key();
            if let Err(err) = self.geometry.set_simplex_data_by_key(key, None) {
                let operation = BackendMutationOperation::SetSimplexDataByKey;
                let target = format!("face {key:?}");
                let detail = format!(
                    "failed to clear existing simplex payload before classification: {err}"
                );
                let rollback_failures = rollback_simplex_payloads(&mut self.geometry);
                return Err(backend_mutation_error(
                    operation,
                    target,
                    detail,
                    rollback_failures,
                ));
            }
        }
        for (key, ct) in classifications {
            if let Err(err) = self
                .geometry
                .set_simplex_data_by_key(key, Some(ct.to_i32()))
            {
                let operation = BackendMutationOperation::SetSimplexDataByKey;
                let target = format!("face {key:?}");
                let detail = format!(
                    "failed to store classified simplex payload {}: {err}",
                    ct.to_i32()
                );
                let rollback_failures = rollback_simplex_payloads(&mut self.geometry);
                return Err(backend_mutation_error(
                    operation,
                    target,
                    detail,
                    rollback_failures,
                ));
            }
        }
        self.cache_slab_triangle_profile(SlabTriangleProfile::try_new(slab_triangle_profile)?);
        Ok(Some(count))
    }

    /// Rebuilds foliation bookkeeping from live backend vertex labels after a topology edit.
    #[cfg(test)]
    pub(crate) fn synchronize_foliation_from_live_labels(&mut self) -> CdtResult<()> {
        if self.foliation.is_none() {
            return Ok(());
        }

        let foliation =
            Self::foliation_from_live_labels(&self.geometry, self.metadata.time_slices)?;

        self.foliation = Some(foliation);
        self.mark_foliation_synchronized();
        match self.classify_all_simplices() {
            Ok(_) => Ok(()),
            Err(err) => {
                self.foliation = None;
                self.foliation_synced_at_modification = None;
                Err(err)
            }
        }
    }

    /// Captures the trusted derived state that a local bistellar edit will update.
    pub(crate) fn begin_local_move(&mut self) -> CdtResult<LocalMoveBaseline> {
        let counts = self.simplex_counts()?;
        let slab_triangle_profile = self.slab_triangle_profile_snapshot()?;
        // Transfer the cache's ownership into the transaction. The caller owns
        // rollback/discard on failure; finalized edits publish a new revision.
        self.cache.slab_triangle_profile.take();
        Ok(LocalMoveBaseline {
            counts,
            slab_triangle_profile,
            profile_changes: Vec::with_capacity(4),
        })
    }

    /// Records the slab contributions removed by the next primitive edit.
    ///
    /// Composite toroidal moves call this before each primitive. Intermediate
    /// faces therefore cancel naturally against the surviving final-face set.
    pub(crate) fn record_locally_removed_faces(
        &self,
        baseline: &mut LocalMoveBaseline,
        faces: &[DelaunayFaceHandle],
    ) -> CdtResult<()> {
        if self.foliation.is_none() {
            return Ok(());
        }
        for face in faces {
            let Some(slice) = self.live_face_time_slice(face)? else {
                return Err(local_move_validation_error(
                    CdtValidationFailure::NonStrictSimplex {
                        face: format!("{:?}", face.simplex_key()),
                    },
                ));
            };
            record_profile_change(&mut baseline.profile_changes, slice, true)?;
        }
        Ok(())
    }

    /// Records strict faces removed by a later primitive in a composite move.
    ///
    /// A toroidal link split/collapse may create a deliberately non-CDT face
    /// between its two primitives. Such an intermediate face never contributed
    /// to the baseline profile and is therefore ignored here; strict surviving
    /// baseline faces are still subtracted normally.
    pub(crate) fn record_intermediate_removed_faces(
        &self,
        baseline: &mut LocalMoveBaseline,
        faces: &[DelaunayFaceHandle],
    ) -> CdtResult<()> {
        if self.foliation.is_none() {
            return Ok(());
        }
        for face in faces {
            if let Some(slice) = self.live_face_time_slice(face)? {
                record_profile_change(&mut baseline.profile_changes, slice, true)?;
            }
        }
        Ok(())
    }

    /// Finalizes one local move from its mutation receipt.
    ///
    /// The backend has already established structural and embedding validity,
    /// including the Euler topology check.
    /// This method proves the CDT delta by checking live vertex/face counts,
    /// updating the one changed foliation count, classifying only newly created
    /// faces, and reconciling the incremental slab-triangle profile. Debug builds then
    /// run the global validator as a differential oracle.
    pub(crate) fn finish_local_move(
        &mut self,
        mut baseline: LocalMoveBaseline,
        affected_faces: &[DelaunayFaceHandle],
        delta: LocalMoveDelta,
    ) -> CdtResult<()> {
        let expected = local_expected_counts(baseline.counts, delta)?;
        if self.vertex_count() != expected.vertices || self.face_count() != expected.faces {
            return Err(local_move_validation_error(
                CdtValidationFailure::LocalMoveCountMismatch {
                    expected_vertices: expected.vertices,
                    expected_faces: expected.faces,
                    actual_vertices: self.vertex_count(),
                    actual_faces: self.face_count(),
                },
            ));
        }

        self.apply_local_foliation_delta(delta)?;
        self.validate_touched_spatial_degrees(affected_faces)?;
        self.classify_local_faces(&mut baseline.profile_changes, affected_faces)?;
        let mut slab_triangle_profile = baseline.slab_triangle_profile;
        slab_triangle_profile.apply_changes(&baseline.profile_changes)?;
        self.validate_local_derived_totals(&slab_triangle_profile, expected)?;

        self.cache_edge_count(expected.edges);
        self.cache_slab_triangle_profile(slab_triangle_profile);

        #[cfg(debug_assertions)]
        self.validate_after_realized_mutation()?;

        Ok(())
    }

    /// Validates the spatial-link degrees changed by one local edit.
    ///
    /// The pre-mutation state already proved the complete interval or ring. A
    /// bistellar edit can change degrees only at vertices of its replacement
    /// faces, so checking this touched set preserves that spatial shape.
    fn validate_touched_spatial_degrees(
        &self,
        affected_faces: &[DelaunayFaceHandle],
    ) -> CdtResult<()> {
        let Some(foliation) = &self.foliation else {
            return Ok(());
        };
        let mut touched_vertices = HashSet::with_capacity(affected_faces.len().saturating_mul(3));
        for face in affected_faces {
            touched_vertices.extend(
                self.geometry
                    .face_vertices(face)
                    .map_err(|err| geometry_query_error("local face vertices", &err))?,
            );
        }
        for vertex in touched_vertices {
            let Some(label) = self.geometry.vertex_data_by_key(vertex.vertex_key()) else {
                return Err(CdtError::ValidationFailed {
                    check: CdtValidationCheck::FoliationAssignment,
                    failure: CdtValidationFailure::MissingVertexTimeLabel {
                        vertex: format!("{:?}", vertex.vertex_key()),
                    },
                });
            };
            let spatial_degree = self
                .geometry
                .incident_edges(&vertex)
                .map_err(|err| geometry_query_error("local spatial degree", &err))?
                .try_fold(0_usize, |degree, edge| {
                    let (first, second) = self.geometry.edge_endpoints(&edge).map_err(|err| {
                        geometry_query_error("local spatial degree endpoints", &err)
                    })?;
                    let neighbor = if first == vertex { second } else { first };
                    Ok::<_, CdtError>(
                        degree
                            + usize::from(
                                self.geometry.vertex_data_by_key(neighbor.vertex_key())
                                    == Some(label),
                            ),
                    )
                })?;
            let slice =
                usize::try_from(label).map_err(|_| FoliationError::SliceIndexOutOfRange {
                    slice: label,
                    num_slices: foliation.slice_sizes().len(),
                })?;
            let expected_size = foliation.slice_sizes().get(slice).copied().ok_or_else(|| {
                FoliationError::SliceIndexOutOfRange {
                    slice: label,
                    num_slices: foliation.slice_sizes().len(),
                }
            })?;
            match self.metadata.topology {
                CdtTopology::Toroidal if spatial_degree != 2 => {
                    return Err(FoliationError::SpacelikeDegreeViolation {
                        slice,
                        vertex: format!("{:?}", vertex.vertex_key()),
                        observed_degree: spatial_degree,
                    }
                    .into());
                }
                CdtTopology::OpenBoundary
                    if (expected_size == 1 && spatial_degree != 0)
                        || (expected_size > 1 && !matches!(spatial_degree, 1 | 2)) =>
                {
                    return Err(FoliationError::SpacelikeOpenSliceDegreeViolation {
                        slice,
                        vertex: format!("{:?}", vertex.vertex_key()),
                        observed_degree: spatial_degree,
                    }
                    .into());
                }
                CdtTopology::OpenBoundary | CdtTopology::Toroidal => {}
            }
        }
        Ok(())
    }

    /// Applies the move's single-slice vertex delta and marks foliation state current.
    fn apply_local_foliation_delta(&mut self, delta: LocalMoveDelta) -> CdtResult<()> {
        if let Some(foliation) = self.foliation.as_mut() {
            match delta {
                LocalMoveDelta::Flip => {}
                LocalMoveDelta::Insert { label: Some(label) } => {
                    foliation.apply_local_vertex_delta(label, FoliationVertexDelta::Insert)?;
                }
                LocalMoveDelta::Remove { label: Some(label) } => {
                    foliation.apply_local_vertex_delta(label, FoliationVertexDelta::Remove)?;
                }
                LocalMoveDelta::Insert { label: None } | LocalMoveDelta::Remove { label: None } => {
                    return Err(local_move_validation_error(
                        CdtValidationFailure::MissingLocalMoveTimeLabel,
                    ));
                }
            }
        }
        self.mark_foliation_synchronized();
        Ok(())
    }

    /// Classifies each unique replacement face and adds it to the affected slab count.
    fn classify_local_faces(
        &mut self,
        profile_changes: &mut Vec<LocalProfileChange>,
        affected_faces: &[DelaunayFaceHandle],
    ) -> CdtResult<()> {
        let mut seen_faces = HashSet::with_capacity(affected_faces.len());
        for face in affected_faces {
            let key = face.simplex_key();
            if !seen_faces.insert(key) || self.foliation.is_none() {
                continue;
            }
            let Some((simplex_type, slice)) = self.live_face_classification(face)? else {
                return Err(CdtError::ValidationFailed {
                    check: CdtValidationCheck::SimplexClassification,
                    failure: CdtValidationFailure::NonStrictSimplex {
                        face: format!("{key:?}"),
                    },
                });
            };
            if let Err(err) = self
                .geometry
                .set_simplex_data_by_key(key, Some(simplex_type.to_i32()))
            {
                return Err(CdtError::BackendMutationFailed {
                    operation: BackendMutationOperation::SetSimplexDataByKey,
                    target: format!("face {key:?}"),
                    detail: err.to_string(),
                });
            }
            record_profile_change(profile_changes, slice, false)?;
        }
        Ok(())
    }

    /// Verifies the CDT-owned incremental profile and foliation-size invariants.
    fn validate_local_derived_totals(
        &self,
        slab_triangle_profile: &SlabTriangleProfile,
        expected: LocalExpectedCounts,
    ) -> CdtResult<()> {
        if self.foliation.is_some() {
            let profile_total = slab_triangle_profile.total();
            if usize::try_from(profile_total) != Ok(expected.faces) {
                return Err(local_move_validation_error(
                    CdtValidationFailure::SlabProfileTotalMismatch {
                        actual: profile_total,
                        expected: expected.faces,
                    },
                ));
            }
            let labeled_vertices = self
                .foliation
                .as_ref()
                .map_or(0, Foliation::labeled_vertex_count);
            if labeled_vertices != expected.vertices {
                return Err(FoliationError::SliceSizeSumMismatch {
                    sum: labeled_vertices,
                    labeled: expected.vertices,
                }
                .into());
            }
        }

        Ok(())
    }
}

/// Computes the exact nonzero simplex-count result required by one local move family.
fn local_expected_counts(
    counts: CdtSimplexCounts,
    delta: LocalMoveDelta,
) -> CdtResult<LocalExpectedCounts> {
    match delta {
        LocalMoveDelta::Flip => Ok(LocalExpectedCounts {
            vertices: counts.vertex_count(),
            edges: counts.edge_count(),
            faces: counts.triangle_count(),
        }),
        LocalMoveDelta::Insert { .. } => Ok(LocalExpectedCounts {
            vertices: checked_local_count_add(
                counts.vertex_count(),
                1,
                SimplexCountField::Vertices,
            )?,
            edges: checked_local_count_add(counts.edge_count(), 3, SimplexCountField::Edges)?,
            faces: checked_local_count_add(
                counts.triangle_count(),
                2,
                SimplexCountField::Triangles,
            )?,
        }),
        LocalMoveDelta::Remove { .. } => Ok(LocalExpectedCounts {
            vertices: checked_local_count_sub(
                counts.vertex_count(),
                1,
                SimplexCountField::Vertices,
            )?,
            edges: checked_local_count_sub(counts.edge_count(), 3, SimplexCountField::Edges)?,
            faces: checked_local_count_sub(
                counts.triangle_count(),
                2,
                SimplexCountField::Triangles,
            )?,
        }),
    }
}

/// Applies an expected local count increase without permitting overflow.
fn checked_local_count_add(
    value: usize,
    delta: usize,
    field: SimplexCountField,
) -> CdtResult<usize> {
    value.checked_add(delta).ok_or_else(|| {
        local_move_validation_error(CdtValidationFailure::LocalCountTransition {
            field,
            previous: value,
            removed: 0,
            added: delta,
        })
    })
}

/// Applies an expected local count decrease while preserving nonzero CDT counts.
fn checked_local_count_sub(
    value: usize,
    delta: usize,
    field: SimplexCountField,
) -> CdtResult<usize> {
    value
        .checked_sub(delta)
        .filter(|&count| count != 0)
        .ok_or_else(|| {
            local_move_validation_error(CdtValidationFailure::LocalCountTransition {
                field,
                previous: value,
                removed: delta,
                added: 0,
            })
        })
}

/// Resolves a mutable slab count while retaining typed out-of-range diagnostics.
fn profile_count_mut(profile: &mut [u32], slice: u32) -> CdtResult<&mut u32> {
    let profile_len = profile.len();
    usize::try_from(slice)
        .ok()
        .and_then(|index| profile.get_mut(index))
        .ok_or_else(|| {
            local_move_validation_error(CdtValidationFailure::SlabProfileIndexOutOfRange {
                slice,
                profile_len,
            })
        })
}

/// Classifies a failed local proof as an ergodic-move candidate geometry error.
const fn local_move_validation_error(failure: CdtValidationFailure) -> CdtError {
    CdtError::ValidationFailed {
        check: CdtValidationCheck::ErgodicMoveCandidateGeometry,
        failure,
    }
}

/// Retains the affected slab and exact attempted count when its u32 representation overflows.
const fn slab_triangle_profile_count_overflow(slice: u32, value: u64) -> CdtError {
    CdtError::SlabTriangleCountOverflow { slice, value }
}

const OPEN_BOUNDARY_TIME_COORDINATE_EPSILON: f64 = 1e-9;

/// Assigns a finite coordinate to an equal-width band, including the top endpoint.
/// The [interval filter](https://doi.org/10.1016/S0166-218X(00)00231-6) accepts an assignment when both endpoints
/// select the same band. A straddled boundary triggers exact evaluation of the original coordinates.
fn time_band(y: f64, min: f64, max: f64, slices: NonZeroU32) -> u32 {
    if y <= min {
        return 0;
    }
    let last = slices.get() - 1;
    if y >= max {
        return last;
    }
    let enclosure = || {
        let offset = Interval::try_from_subtraction(y, min)?;
        let width = Interval::try_from_subtraction(max, min)?;
        offset
            .try_div(&width)?
            .try_mul(&Interval::point(f64::from(slices.get()))?)
    };
    if let Ok(bounds) = enclosure() {
        let lower = f64_band_to_u32(bounds.lower(), last);
        if lower == f64_band_to_u32(bounds.upper(), last) {
            return lower;
        }
    }
    // A boundary crossing or exhausted interval range needs the original dyadics.
    // The caller parsed finite coordinates and the endpoints above bound the quotient.
    let exact = |coordinate| BigRational::from_float(coordinate).expect("finite coordinate");
    let start = exact(min);
    let index = (exact(y) - &start) * BigInt::from(slices.get()) / (exact(max) - start);
    index
        .to_integer()
        .to_u32()
        .expect("interior band fits in u32")
}

fn geometry_query_error(context: &str, error: &DelaunayError) -> CdtError {
    let failure = match error {
        DelaunayError::ForeignHandle {
            kind,
            handle_owner,
            backend_owner,
        } => CdtValidationFailure::ForeignGeometryHandle {
            context: context.to_string(),
            kind: *kind,
            handle_owner: handle_owner.as_u128(),
            backend_owner: backend_owner.as_u128(),
        },
        DelaunayError::StaleHandle {
            kind,
            handle_generation,
            current_generation,
        } => CdtValidationFailure::StaleGeometryHandle {
            context: context.to_string(),
            kind: *kind,
            handle_generation: *handle_generation,
            current_generation: *current_generation,
        },
        _ => CdtValidationFailure::BackendGeometry {
            detail: format!("{context} query failed: {error}"),
        },
    };
    CdtError::ValidationFailed {
        check: CdtValidationCheck::Geometry,
        failure,
    }
}

/// Preserves an original backend failure and any failures observed while rolling it back.
fn backend_mutation_error(
    operation: BackendMutationOperation,
    target: String,
    detail: String,
    rollback_failures: BackendRollbackFailures,
) -> CdtError {
    if rollback_failures.is_empty() {
        CdtError::BackendMutationFailed {
            operation,
            target,
            detail,
        }
    } else {
        CdtError::BackendRollbackFailed {
            operation,
            target,
            detail,
            rollback_failures,
        }
    }
}

type SlabEdge = (DelaunayVertexHandle, DelaunayVertexHandle);
type SlabCrossing<'a> = (&'a SlabEdge, &'a SlabEdge);

/// Reports whether two slab edges share either endpoint.
fn slab_edges_share_endpoint(first: &SlabEdge, second: &SlabEdge) -> bool {
    let first_endpoints = [&first.0, &first.1];
    let second_endpoints = [&second.0, &second.1];
    first_endpoints
        .iter()
        .any(|endpoint| second_endpoints.contains(endpoint))
}

/// Checks whether two slice orders match up to reversal.
fn orders_match_with_orientation(
    path_order: &[DelaunayVertexHandle],
    coordinate_order: &[DelaunayVertexHandle],
) -> bool {
    path_order == coordinate_order || path_order.iter().eq(coordinate_order.iter().rev())
}

/// Finds the first pair of non-incident timelike slab edges that cross.
///
/// Open-boundary validation calls this while enforcing that adjacent spatial
/// intervals embed as a noncrossing slab. Edges missing position data are
/// ignored because earlier foliation checks own missing-label diagnostics, and
/// incident edges are allowed to meet at shared vertices. The ordered scan keeps
/// the validation path practical for evolved triangulations with many timelike
/// edges while preserving the crossing pair used in public diagnostics.
fn first_slab_crossing<'a>(
    edges: &'a [SlabEdge],
    lower_positions: &HashMap<&DelaunayVertexHandle, usize>,
    upper_positions: &HashMap<&DelaunayVertexHandle, usize>,
) -> Option<SlabCrossing<'a>> {
    let mut positioned_edges = Vec::with_capacity(edges.len());
    for edge in edges {
        let Some(&lower_index) = lower_positions.get(&edge.0) else {
            continue;
        };
        let Some(&upper_index) = upper_positions.get(&edge.1) else {
            continue;
        };
        positioned_edges.push((lower_index, upper_index, edge));
    }
    positioned_edges.sort_by(|left, right| left.0.cmp(&right.0).then_with(|| left.1.cmp(&right.1)));

    let mut seen_by_upper: BTreeMap<usize, Vec<&SlabEdge>> = BTreeMap::new();
    let mut index = 0;
    while index < positioned_edges.len() {
        let lower_index = positioned_edges[index].0;
        let mut group_end = index + 1;
        while group_end < positioned_edges.len() && positioned_edges[group_end].0 == lower_index {
            group_end += 1;
        }

        for &(_, current_upper, current_edge) in &positioned_edges[index..group_end] {
            let Some(first_larger_upper) = current_upper.checked_add(1) else {
                continue;
            };
            let Some((&max_seen_upper, _)) = seen_by_upper.last_key_value() else {
                continue;
            };
            if current_upper >= max_seen_upper {
                continue;
            }
            for (_, earlier_edges) in seen_by_upper.range(first_larger_upper..) {
                if let Some(earlier_edge) = earlier_edges
                    .iter()
                    .copied()
                    .find(|earlier_edge| !slab_edges_share_endpoint(earlier_edge, current_edge))
                {
                    return Some((earlier_edge, current_edge));
                }
            }
        }

        for &(_, upper_index, edge) in &positioned_edges[index..group_end] {
            seen_by_upper.entry(upper_index).or_default().push(edge);
        }
        index = group_end;
    }
    None
}

/// Formats an open-slab edge for topology validation diagnostics.
fn open_slab_edge_label(edge: &SlabEdge) -> String {
    format!("{:?}->{:?}", edge.0.vertex_key(), edge.1.vertex_key())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::ObservedValue;
    use crate::geometry::backends::delaunay::DelaunayHandleKind;
    use crate::geometry::generators::build_delaunay2_with_data;
    use std::assert_matches;
    use std::time::Duration;

    const TEST_POINT_SEED: u64 = 0xF011_A710;

    #[test]
    fn profile_receipts_preserve_shared_history_and_checked_totals() {
        let history = SlabTriangleProfile::try_new(vec![6, 6, 0]).expect("valid profile");
        let mut draft = history.clone();
        draft
            .apply_changes(&[LocalProfileChange {
                slice: 0,
                removed: 2,
                added: 2,
            }])
            .expect("flip preserves slab mass");
        assert_eq!(
            draft.as_ptr(),
            history.as_ptr(),
            "unchanged profiles stay shared"
        );
        draft
            .apply_changes(&[LocalProfileChange {
                slice: 1,
                removed: 1,
                added: 3,
            }])
            .expect("insertion adds two triangles");
        assert_eq!(history.as_slice(), &[6, 6, 0]);
        assert_eq!(history.total(), 12);
        assert_eq!(draft.as_slice(), &[6, 8, 0]);
        assert_eq!(draft.total(), 14);
        assert_ne!(draft.as_ptr(), history.as_ptr());
        draft
            .apply_changes(&[LocalProfileChange {
                slice: 1,
                removed: 3,
                added: 1,
            }])
            .expect("inverse move restores mass");
        assert_eq!(draft, history);
    }

    #[test]
    fn profile_receipts_reject_underflow_overflow_and_invalid_slabs() {
        for (counts, change, expected) in [
            (
                vec![1],
                LocalProfileChange {
                    slice: 0,
                    removed: 2,
                    added: 2,
                },
                local_move_validation_error(CdtValidationFailure::SlabProfileRemovalExceedsCount {
                    slice: 0,
                    available: 1,
                    removed: 2,
                }),
            ),
            (
                vec![u32::MAX],
                LocalProfileChange {
                    slice: 0,
                    removed: 0,
                    added: 1,
                },
                CdtError::SlabTriangleCountOverflow {
                    slice: 0,
                    value: u64::from(u32::MAX) + 1,
                },
            ),
            (
                vec![1],
                LocalProfileChange {
                    slice: 1,
                    removed: 0,
                    added: 1,
                },
                local_move_validation_error(CdtValidationFailure::SlabProfileIndexOutOfRange {
                    slice: 1,
                    profile_len: 1,
                }),
            ),
        ] {
            let history = SlabTriangleProfile::try_new(counts).expect("valid profile");
            let mut draft = history.clone();
            assert_eq!(draft.apply_changes(&[change]), Err(expected));
            assert_eq!(draft, history);
        }
    }

    #[test]
    fn local_count_errors_retain_operands_for_overflow_underflow_and_zero() {
        assert_matches!(
            checked_local_count_add(usize::MAX, 1, SimplexCountField::Vertices),
            Err(CdtError::ValidationFailed {
                failure: CdtValidationFailure::LocalCountTransition {
                    field: SimplexCountField::Vertices,
                    previous: usize::MAX,
                    removed: 0,
                    added: 1
                },
                ..
            })
        );
        for value in [1, 2] {
            assert_matches!(checked_local_count_sub(value, 2, SimplexCountField::Triangles),
                Err(CdtError::ValidationFailed { failure: CdtValidationFailure::LocalCountTransition {
                    field: SimplexCountField::Triangles, previous, removed: 2, added: 0 }, .. }) if previous == value);
        }
    }

    #[test]
    fn local_finalization_errors_preserve_expected_counts_labels_and_profile_totals() {
        let mut tri = CdtTriangulation::from_cdt_strip(4, 3).expect("valid strip");
        let baseline = tri.begin_local_move().expect("valid baseline");
        let expected =
            local_expected_counts(baseline.counts, LocalMoveDelta::Flip).expect("valid counts");
        let (vertices, faces) = (tri.vertex_count(), tri.face_count());
        assert_matches!(tri.finish_local_move(baseline, &[], LocalMoveDelta::Insert { label: Some(1) }),
            Err(CdtError::ValidationFailed { failure: CdtValidationFailure::LocalMoveCountMismatch { actual_vertices, expected_vertices, actual_faces, expected_faces }, .. })
                if actual_vertices == vertices && expected_vertices == vertices + 1 && actual_faces == faces && expected_faces == faces + 2);
        assert_matches!(
            tri.apply_local_foliation_delta(LocalMoveDelta::Insert { label: None }),
            Err(CdtError::ValidationFailed {
                failure: CdtValidationFailure::MissingLocalMoveTimeLabel,
                ..
            })
        );
        let profile = SlabTriangleProfile::try_new(vec![1]).expect("valid profile");
        assert_matches!(tri.validate_local_derived_totals(&profile, expected),
            Err(CdtError::ValidationFailed { failure: CdtValidationFailure::SlabProfileTotalMismatch { actual: 1, expected }, .. }) if expected == faces);
    }

    fn slice_count(value: u32) -> NonZeroU32 {
        NonZeroU32::new(value).expect("test slice count should be nonzero")
    }

    /// Builds a minimal labeled Delaunay backend for foliation tests.
    fn labeled_triangle_backend(labels: [u32; 3]) -> DelaunayBackend2D {
        let dt = build_delaunay2_with_data(&[
            ([0.0, 0.0], labels[0]),
            ([1.0, 0.0], labels[1]),
            ([0.5, 1.0], labels[2]),
        ])
        .expect("Should build labeled triangle");
        DelaunayBackend2D::from_triangulation(dt).expect("test Delaunay triangle should validate")
    }

    /// Builds a Delaunay strip and verifies it is a strict CDT mesh.
    fn strict_strip(
        vertices_per_slice: u32,
        num_slices: u32,
    ) -> CdtTriangulation<DelaunayBackend2D> {
        let tri = CdtTriangulation::from_cdt_strip(vertices_per_slice, num_slices)
            .expect("Delaunay strip construction should succeed");
        assert_eq!(
            tri.vertex_count(),
            vertices_per_slice as usize * num_slices as usize
        );
        assert_eq!(
            tri.face_count(),
            2 * (vertices_per_slice as usize - 1) * (num_slices as usize - 1)
        );
        assert_eq!(
            tri.slice_sizes(),
            vec![vertices_per_slice as usize; num_slices as usize].as_slice()
        );
        tri.validate_foliation()
            .expect("Delaunay strip foliation should validate");
        tri.validate_causality_delaunay()
            .expect("Delaunay strip causality should validate");
        tri.validate_simplex_classification()
            .expect("all Delaunay strip simplices should classify");
        assert_eq!(
            tri.strict_causal_simplex_violation_count()
                .expect("strict strip count should succeed"),
            0
        );
        tri
    }

    #[test]
    fn slice_order_matching_accepts_only_coordinate_order_or_reversal() {
        let tri = strict_strip(4, 2);
        let path_order = tri.vertices_at_time(0).collect::<Vec<_>>();
        let reversed_order = path_order.iter().rev().cloned().collect::<Vec<_>>();
        let mut rotated_order = path_order.clone();
        rotated_order.rotate_left(1);

        assert!(orders_match_with_orientation(&path_order, &path_order));
        assert!(orders_match_with_orientation(&path_order, &reversed_order));
        assert!(
            !orders_match_with_orientation(&path_order, &rotated_order),
            "cyclic rotations are not valid for open-boundary interval slices"
        );
    }

    #[test]
    fn open_boundary_coordinate_order_rejects_mismatched_time_coordinate() {
        let dt = build_delaunay2_with_data(&[
            ([0.0, 0.0], 0),
            ([1.0, 0.0], 0),
            ([0.0, 1.25], 1),
            ([1.0, 1.0], 1),
        ])
        .expect("mismatched-y fixture should build as Delaunay data");
        let backend =
            DelaunayBackend2D::from_triangulation(dt).expect("mismatched-y backend should wrap");

        assert_matches!(
            CdtTriangulation::from_labeled_delaunay(backend, 2, 2),
            Err(CdtError::Foliation(
                FoliationError::OpenBoundaryTimeCoordinateMismatch {
                    label: 1,
                    vertex: _,
                    y,
                }
            )) if y == "1.25"
        );
    }

    #[test]
    fn first_slab_crossing_ignores_incident_edges_and_reports_inversion() {
        let tri = strict_strip(4, 2);
        let lower = tri.vertices_at_time(0).collect::<Vec<_>>();
        let upper = tri.vertices_at_time(1).collect::<Vec<_>>();
        let lower_positions = lower
            .iter()
            .enumerate()
            .map(|(index, vertex)| (vertex, index))
            .collect::<HashMap<_, _>>();
        let upper_positions = upper
            .iter()
            .enumerate()
            .map(|(index, vertex)| (vertex, index))
            .collect::<HashMap<_, _>>();
        let incident_edges = [
            (lower[0].clone(), upper[3].clone()),
            (lower[0].clone(), upper[0].clone()),
        ];
        let crossing_edges = [
            (lower[0].clone(), upper[3].clone()),
            (lower[1].clone(), upper[1].clone()),
        ];

        assert!(
            first_slab_crossing(&incident_edges, &lower_positions, &upper_positions).is_none(),
            "edges sharing a vertex are incident and should not be reported as crossings"
        );
        let Some((first, second)) =
            first_slab_crossing(&crossing_edges, &lower_positions, &upper_positions)
        else {
            panic!("expected an inverted non-incident edge pair to be reported");
        };
        assert_eq!(first, &crossing_edges[0]);
        assert_eq!(second, &crossing_edges[1]);
    }

    #[test]
    fn slab_crossing_skips_missing_positions_and_ties() {
        let tri = strict_strip(4, 2);
        let lower = tri.vertices_at_time(0).collect::<Vec<_>>();
        let upper = tri.vertices_at_time(1).collect::<Vec<_>>();
        let mut lower_positions = lower
            .iter()
            .enumerate()
            .map(|(index, vertex)| (vertex, index))
            .collect::<HashMap<_, _>>();
        let mut upper_positions = upper
            .iter()
            .enumerate()
            .map(|(index, vertex)| (vertex, index))
            .collect::<HashMap<_, _>>();
        let crossing_edges = [
            (lower[0].clone(), upper[3].clone()),
            (lower[1].clone(), upper[1].clone()),
        ];

        assert!(
            first_slab_crossing(&crossing_edges, &lower_positions, &upper_positions).is_some(),
            "fixture should contain an inverted non-incident pair before position data is removed"
        );

        lower_positions.remove(&lower[1]);
        assert!(
            first_slab_crossing(&crossing_edges, &lower_positions, &upper_positions).is_none(),
            "edges missing lower position data should be skipped rather than reported"
        );

        lower_positions.insert(&lower[1], 0);
        assert!(
            first_slab_crossing(&crossing_edges, &lower_positions, &upper_positions).is_none(),
            "edges with the same lower rank are not ordered crossings"
        );

        lower_positions.insert(&lower[1], 1);
        upper_positions.remove(&upper[3]);
        assert!(
            first_slab_crossing(&crossing_edges, &lower_positions, &upper_positions).is_none(),
            "edges missing upper position data should be skipped rather than reported"
        );
    }

    #[test]
    fn validate_foliation_is_vacuous_without_foliation() {
        let triangulation = CdtTriangulation::from_seeded_points(5, 3, 2, TEST_POINT_SEED)
            .expect("Failed to create triangulation");

        triangulation
            .validate_foliation()
            .expect("missing foliation should validate vacuously");
    }

    #[test]
    fn validate_foliation_rejects_stale_bookkeeping_before_live_labels() {
        let backend = labeled_triangle_backend([0, 0, 1]);
        let mut tri = CdtTriangulation::from_labeled_delaunay(backend, 2, 2)
            .expect("Should preserve labels as foliation");
        let first_vertex = tri
            .geometry()
            .vertices()
            .next()
            .expect("Triangle should contain a vertex");

        tri.set_vertex_data(&first_vertex, None)
            .expect("Expected valid vertex handle while clearing label");
        assert_matches!(
            tri.validate_foliation(),
            Err(CdtError::Foliation(FoliationError::StaleBookkeeping { .. }))
        );
    }

    #[test]
    fn synchronizing_foliation_detects_missing_and_out_of_range_live_labels() {
        let backend = labeled_triangle_backend([0, 0, 1]);
        let mut tri = CdtTriangulation::from_labeled_delaunay(backend, 2, 2)
            .expect("Should preserve labels as foliation");
        let first_vertex = tri
            .geometry()
            .vertices()
            .next()
            .expect("Triangle should contain a vertex");

        tri.set_vertex_data(&first_vertex, None)
            .expect("Expected valid vertex handle while clearing label");
        assert_matches!(
            tri.synchronize_foliation_from_live_labels(),
            Err(CdtError::Foliation(FoliationError::MissingVertexLabel {
                vertex: 0
            }))
        );

        let backend = labeled_triangle_backend([0, 0, 1]);
        let mut tri = CdtTriangulation::from_labeled_delaunay(backend, 2, 2)
            .expect("Should preserve labels as foliation");
        let first_vertex = tri
            .geometry()
            .vertices()
            .next()
            .expect("Triangle should contain a vertex");

        tri.set_vertex_data(&first_vertex, Some(7))
            .expect("Expected valid vertex handle while mutating label");
        assert_matches!(
            tri.synchronize_foliation_from_live_labels(),
            Err(CdtError::Foliation(FoliationError::OutOfRangeVertexLabel {
                vertex: 0,
                label: 7,
                expected_range_end: 2,
            }))
        );
    }

    #[test]
    fn validate_foliation_rejects_stored_label_count_mismatch() {
        let backend = labeled_triangle_backend([0, 0, 1]);
        let mut tri = CdtTriangulation::from_labeled_delaunay(backend, 2, 2)
            .expect("Should preserve labels as foliation");
        tri.foliation = Some(
            Foliation::from_slice_sizes(
                vec![1, 1],
                NonZeroU32::new(2).expect("test slice count should be nonzero"),
            )
            .expect("non-empty mismatched bookkeeping is constructible"),
        );

        assert_matches!(
            tri.validate_foliation(),
            Err(CdtError::Foliation(FoliationError::LabelCountMismatch {
                labeled: 2,
                expected: 3,
            }))
        );
    }

    #[test]
    fn assign_foliation_by_y_updates_metadata_invalidates_cache_and_writes_labels() {
        let mut tri = CdtTriangulation::from_seeded_points(15, 3, 2, 42)
            .expect("Failed to create deterministic triangulation");
        let initial_modification_count = tri.metadata().modification_count;
        let initial_edge_count = tri.edge_count();
        tri.refresh_cache();
        assert!(tri.cache.edge_count.get().is_some());

        let old_last_modified = tri
            .metadata()
            .last_modified
            .checked_sub(Duration::from_secs(1))
            .expect("test timestamp should permit a one-second offset");
        tri.metadata.last_modified = old_last_modified;
        let before_assignment = std::time::Instant::now();
        tri.assign_foliation_by_y(slice_count(3))
            .expect("Should assign foliation");

        assert!(tri.has_foliation());
        assert_eq!(tri.time_slices().get(), 3);
        assert_eq!(tri.slice_sizes().iter().sum::<usize>(), tri.vertex_count());
        assert!(tri.metadata().last_modified >= before_assignment);
        assert_eq!(
            tri.metadata().modification_count,
            initial_modification_count + 1
        );
        assert!(tri.cache.edge_count.get().is_none());
        assert_eq!(tri.edge_count(), initial_edge_count);
        for vh in tri.geometry().vertices() {
            assert!(tri.time_label(&vh).is_ok_and(|label| label.is_some()));
        }
    }

    #[test]
    fn time_bands_preserve_boundaries_across_coordinate_scales() {
        let slices = slice_count(4);
        for width in [f64::from_bits(1), 2.0_f64.powi(-70), 1.0] {
            for i in 0..=4 {
                assert_eq!(
                    time_band(f64::from(i) * width, 0.0, 4.0 * width, slices),
                    i.min(3)
                );
            }
        }
        // For these stored floats the exact index is 3 - 1/6646139978924579.
        // The ordinary binary64 quotient rounds to 3.
        assert_eq!(time_band(3.0 * 1e-20, 0.0, 4.0 * 1e-20, slices), 2);
        assert_eq!(time_band(0.0, -f64::MAX, f64::MAX, slices), 2);
        assert_eq!(
            time_band(-f64::from_bits(1), -f64::MAX, f64::MAX, slices),
            1
        );
        assert_eq!(time_band(0.5_f64.next_down(), 0.0, 1.0, slices), 1);
        assert_eq!(time_band(f64::MAX, -f64::MAX, f64::MAX, slices), 3);
        assert_eq!(time_band(9.0, 9.0, 9.0, slices), 0);
    }

    #[test]
    fn assign_foliation_by_y_error_paths_preserve_state() {
        let mut tri = CdtTriangulation::from_seeded_points(6, 2, 2, TEST_POINT_SEED)
            .expect("Failed to create triangulation");
        let initial_time_slices = tri.time_slices();
        let initial_modification_count = tri.metadata().modification_count;
        let vertex_keys: Vec<_> = tri
            .geometry()
            .vertices()
            .map(|vh| vh.vertex_key())
            .collect();

        assert!(NonZeroU32::new(0).is_none());
        assert_eq!(tri.time_slices(), initial_time_slices);
        assert_eq!(
            tri.metadata().modification_count,
            initial_modification_count
        );

        let requested_slices = u32::try_from(tri.vertex_count())
            .expect("vertex count should fit into u32 for this test")
            .saturating_add(1);
        let result = tri.assign_foliation_by_y(slice_count(requested_slices));

        assert_matches!(
            result,
            Err(CdtError::Foliation(FoliationError::EmptySlice { .. }))
        );
        assert_matches!(
            tri.assign_foliation_by_y(NonZeroU32::MAX),
            Err(CdtError::Foliation(FoliationError::EmptySlice { slice })) if slice <= tri.vertex_count()
        );
        assert_eq!(tri.time_slices(), initial_time_slices);
        assert_eq!(
            tri.metadata().modification_count,
            initial_modification_count
        );
        assert!(!tri.has_foliation());
        for key in vertex_keys {
            assert_eq!(tri.geometry().vertex_data_by_key(key), None);
        }
    }

    #[test]
    fn assign_foliation_by_y_rejects_invalid_toroidal_slice_count() {
        let mut tri = CdtTriangulation::from_toroidal_cdt(4, 3).expect("build toroidal CDT");
        let initial_slice_sizes = tri.slice_sizes().to_vec();

        let result = tri.assign_foliation_by_y(slice_count(2));

        assert_matches!(
            result,
            Err(CdtError::InvalidTriangulationMetadata {
                field: TriangulationMetadataField::Timeslices,
                topology: CdtTopology::Toroidal,
                provided_value: ObservedValue::Count(2),
                expected: ExpectedConstraint::AtLeast { minimum: 3 },
            })
        );
        assert_eq!(tri.time_slices().get(), 3);
        assert_eq!(tri.slice_sizes(), initial_slice_sizes.as_slice());
        assert!(tri.has_foliation());
    }

    #[test]
    fn foliation_queries_report_current_labels_only() {
        let mut tri = CdtTriangulation::from_seeded_points(6, 1, 2, TEST_POINT_SEED)
            .expect("Failed to create triangulation");
        assert!(!tri.has_foliation());
        assert!(tri.foliation().is_none());
        assert_eq!(tri.slice_sizes(), [] as [usize; 0]);
        assert!(tri.vertices_at_time(0).next().is_none());

        tri.assign_foliation_by_y(slice_count(1))
            .expect("Should assign single-slice foliation");

        assert!(tri.has_foliation());
        assert_eq!(tri.slice_sizes(), &[tri.vertex_count()]);
        assert_eq!(tri.vertices_at_time(0).count(), tri.vertex_count());
        assert!(tri.vertices_at_time(999).next().is_none());
        for vh in tri.geometry().vertices() {
            assert_eq!(tri.time_label(&vh), Ok(Some(0)));
        }
    }

    #[test]
    fn classification_queries_reject_foreign_handles_with_context() {
        let source = strict_strip(4, 2);
        let vertex = source
            .geometry()
            .vertices()
            .next()
            .expect("strip should contain vertices");
        let edge = source
            .geometry()
            .edges()
            .next()
            .expect("strip should contain edges");
        let face = source
            .geometry()
            .faces()
            .next()
            .expect("strip should contain faces");
        let foreign = source.clone();
        assert!(
            source
                .time_label(&vertex)
                .expect("the source owner should accept its own vertex handle")
                .is_some()
        );

        let errors = [
            (
                "time label",
                DelaunayHandleKind::Vertex,
                foreign
                    .time_label(&vertex)
                    .expect_err("a clone must reject the source owner's vertex handle"),
            ),
            (
                "edge classification",
                DelaunayHandleKind::Edge,
                foreign
                    .edge_type(&edge)
                    .expect_err("a clone must reject the source owner's edge handle"),
            ),
            (
                "simplex classification",
                DelaunayHandleKind::Face,
                foreign
                    .simplex_type(&face)
                    .expect_err("a clone must reject the source owner's face handle"),
            ),
            (
                "stored simplex classification",
                DelaunayHandleKind::Face,
                foreign
                    .simplex_type_from_data(&face)
                    .expect_err("a clone must reject the source owner's face payload handle"),
            ),
            (
                "face edge classification",
                DelaunayHandleKind::Face,
                foreign
                    .face_edge_types(&face)
                    .expect_err("a clone must reject the source owner's face handle"),
            ),
        ];

        let mut owners = None;
        for (context, kind, error) in errors {
            let CdtError::ValidationFailed { check, failure } = error else {
                panic!("expected a geometry validation error, received {error:?}");
            };
            assert_eq!(check, CdtValidationCheck::Geometry);
            let CdtValidationFailure::ForeignGeometryHandle {
                context: actual_context,
                kind: actual_kind,
                handle_owner,
                backend_owner,
            } = failure
            else {
                panic!("expected structured foreign handle failure, received {failure:?}");
            };
            assert_eq!(actual_context, context);
            assert_eq!(actual_kind, kind);
            assert_ne!(handle_owner, backend_owner);
            let pair = (handle_owner, backend_owner);
            assert_eq!(
                *owners.get_or_insert(pair),
                pair,
                "all handles retain the same source and destination owners"
            );
        }
    }

    #[test]
    fn query_error_retains_stale_generation_fields() {
        let error = geometry_query_error(
            "time label",
            &DelaunayError::StaleHandle {
                kind: DelaunayHandleKind::Vertex,
                handle_generation: 7,
                current_generation: 11,
            },
        );
        assert_matches!(
            error,
            CdtError::ValidationFailed {
                check: CdtValidationCheck::Geometry,
                failure: CdtValidationFailure::StaleGeometryHandle {
                    kind: DelaunayHandleKind::Vertex,
                    handle_generation: 7,
                    current_generation: 11,
                    ..
                }
            }
        );
    }

    #[test]
    fn stale_foliation_hides_public_queries_and_fails_validation() {
        let mut tri = strict_strip(4, 2);
        let vertex = tri
            .geometry()
            .vertices()
            .next()
            .expect("strip should contain vertices");
        let label = tri
            .geometry()
            .vertex_data_by_key(vertex.vertex_key())
            .expect("strip vertices should be labeled");
        let edge = tri
            .geometry()
            .edges()
            .next()
            .expect("strip should contain edges");
        let face = tri
            .geometry()
            .faces()
            .next()
            .expect("strip should contain faces");

        tri.set_vertex_data(&vertex, Some(label))
            .expect("label rewrite should stale foliation bookkeeping");

        assert!(!tri.has_foliation());
        assert!(tri.foliation().is_none());
        assert_eq!(tri.time_label(&vertex), Ok(None));
        assert!(tri.vertices_at_time(label).next().is_none());
        assert_eq!(tri.edge_type(&edge), Ok(None));
        assert_eq!(tri.simplex_type(&face), Ok(None));
        assert_eq!(tri.face_edge_types(&face), Ok(None));
        assert_eq!(tri.simplex_type_from_data(&face), Ok(None));
        assert_matches!(
            tri.strict_causal_simplex_violation_count(),
            Err(CdtError::Foliation(FoliationError::StaleBookkeeping { .. }))
        );

        for result in [
            tri.validate_foliation(),
            tri.validate_causality(),
            tri.validate_simplex_classification(),
        ] {
            assert_matches!(
                result,
                Err(CdtError::Foliation(FoliationError::StaleBookkeeping { .. }))
            );
        }
    }

    #[test]
    fn face_and_simplex_classification_cover_foliated_and_unfoliated_states() {
        let tri = CdtTriangulation::from_seeded_points(5, 2, 2, TEST_POINT_SEED)
            .expect("create triangulation without foliation");
        for face in tri.geometry().faces() {
            assert_eq!(tri.face_edge_types(&face), Ok(None));
            assert_eq!(tri.simplex_type(&face), Ok(None));
        }
        tri.validate_simplex_classification()
            .expect("missing foliation should validate vacuously");
        assert_matches!(
            tri.strict_causal_simplex_violation_count(),
            Err(CdtError::Foliation(FoliationError::MissingBookkeeping))
        );

        let mut tri = strict_strip(5, 3);
        for face in tri.geometry().faces() {
            let edge_types = tri
                .face_edge_types(&face)
                .expect("Delaunay strip face query should succeed")
                .expect("Delaunay strip face should expose edge types");
            assert_eq!(
                edge_types
                    .iter()
                    .filter(|edge_type| matches!(edge_type, EdgeType::Spacelike))
                    .count(),
                1
            );
            assert_eq!(
                edge_types
                    .iter()
                    .filter(|edge_type| matches!(edge_type, EdgeType::Timelike))
                    .count(),
                2
            );
        }

        let classified = tri
            .classify_all_simplices()
            .expect("strict strip simplices should classify")
            .expect("foliation is present");
        assert_eq!(classified, tri.face_count());
    }

    #[test]
    fn classification_payloads_are_cleared_when_foliation_becomes_stale() {
        let backend = labeled_triangle_backend([0, 0, 1]);
        let mut tri = CdtTriangulation::from_labeled_delaunay(backend, 2, 2)
            .expect("Should preserve labels as foliation");
        let face = tri
            .geometry()
            .faces()
            .next()
            .expect("Triangle should contain a face");
        assert_eq!(tri.simplex_type_from_data(&face), tri.simplex_type(&face));
        let live_ct = tri
            .simplex_type(&face)
            .expect("single face query should succeed")
            .expect("Single face should be classifiable");
        assert_matches!(live_ct, SimplexType::Up | SimplexType::Down);

        tri.classify_all_simplices()
            .expect("Should classify simplices with foliation")
            .expect("Foliation is present");
        assert_eq!(tri.simplex_type_from_data(&face), Ok(Some(live_ct)));

        let vertex_to_mutate = tri
            .geometry()
            .vertices()
            .next()
            .expect("Triangle should contain a vertex");
        tri.set_vertex_data(&vertex_to_mutate, Some(7))
            .expect("Expected valid vertex handle while mutating label");

        assert_eq!(tri.simplex_type_from_data(&face), Ok(None));
    }

    #[test]
    fn classification_rejects_same_slice_triangle() {
        let backend = labeled_triangle_backend([0, 0, 0]);

        assert_matches!(
            CdtTriangulation::from_labeled_delaunay(backend, 1, 2),
            Err(CdtError::Foliation(
                FoliationError::SpacelikeOpenSliceEndpointCount {
                    slice: 0,
                    observed: 0,
                    expected: 2,
                }
            ))
        );
    }

    #[test]
    fn strict_causal_simplex_violation_count_reports_non_strict_faces() {
        let backend = labeled_triangle_backend([0, 0, 0]);
        let mut tri = CdtTriangulation::try_new(backend, 1, 2)
            .expect("single Delaunay triangle should satisfy bare topology");
        tri.foliation = Some(
            Foliation::from_slice_sizes(vec![3], slice_count(1))
                .expect("single nonempty slice should be constructible"),
        );
        tri.mark_foliation_synchronized();

        assert_eq!(
            tri.strict_causal_simplex_violation_count()
                .expect("current foliation should count non-strict faces"),
            1
        );
        assert_matches!(
            tri.validate_simplex_classification(),
            Err(CdtError::ValidationFailed {
                check: CdtValidationCheck::SimplexClassification,
                failure: CdtValidationFailure::NonStrictSimplex { .. },
            })
        );
    }

    #[test]
    fn reassigning_foliation_clears_stale_simplex_payloads() {
        let mut tri =
            CdtTriangulation::from_cdt_strip(5, 3).expect("Failed to create deterministic strip");

        tri.assign_foliation_by_y(slice_count(3))
            .expect("First foliation assignment should succeed");
        tri.classify_all_simplices()
            .expect("classify_all_simplices should succeed")
            .expect("foliation is present");

        tri.assign_foliation_by_y(slice_count(2))
            .expect("Re-assignment with different slice count should succeed");

        assert_eq!(tri.time_slices().get(), 2);
        assert_eq!(tri.slice_sizes().len(), 2);
        assert_eq!(tri.slice_sizes().iter().sum::<usize>(), tri.vertex_count());
        for face in tri.geometry().faces() {
            assert_eq!(tri.simplex_type_from_data(&face), Ok(None));
        }
        assert_matches!(
            tri.validate_foliation(),
            Err(CdtError::Foliation(
                FoliationError::SpacelikeNonOpenInterval { .. }
                    | FoliationError::OpenBoundarySpatialOrderMismatch { .. }
                    | FoliationError::SpacelikeOpenSliceDegreeViolation { .. }
            ))
        );
    }

    #[test]
    fn slab_triangle_profile_counts_temporal_wrap_slab() {
        let tri = CdtTriangulation::from_toroidal_cdt(4, 3).expect("build toroidal CDT");

        let profile = tri
            .slab_triangle_profile()
            .expect("toroidal CDT should have a valid slab-triangle profile");

        assert_eq!(profile, vec![8, 8, 8]);
        assert_eq!(profile.iter().sum::<u32>(), 24);
    }

    #[test]
    fn slab_triangle_profile_is_empty_without_current_foliation() {
        let triangulation = CdtTriangulation::from_seeded_points(5, 3, 2, TEST_POINT_SEED)
            .expect("create unfoliated triangulation");

        assert_eq!(
            triangulation
                .slab_triangle_profile()
                .expect("missing foliation should not fail"),
            [] as [u32; 0]
        );

        let mut triangulation = strict_strip(4, 2);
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
            .expect("label rewrite should stale foliation bookkeeping");

        assert_eq!(
            triangulation
                .slab_triangle_profile()
                .expect("stale foliation should not fail"),
            [] as [u32; 0]
        );
    }
}
