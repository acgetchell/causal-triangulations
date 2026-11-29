#![forbid(unsafe_code)]

//! Find seeds that produce planar triangulated disks for the test fixtures.

use causal_triangulations::prelude::triangulation::*;

/// A planar triangulation of a point set with its hull boundary has χ = 1.
fn test_seed(seed: u64, vertices: u32, timeslices: u32) -> Option<(i128, usize, usize, usize)> {
    let tri = CdtTriangulation::from_seeded_points(vertices, timeslices, 2, seed).ok()?;
    let euler = tri.geometry().euler_characteristic();
    (euler == 1).then(|| {
        (
            euler,
            tri.vertex_count(),
            tri.edge_count(),
            tri.face_count(),
        )
    })
}

fn main() {
    println!("=== SEED VALIDATION FOR TRIANGULATION TESTS ===\n");

    // Match the sizes used by the geometry tests.
    let test_configs = [
        ("test_backend_vertex_and_edge_counting", 5, 1),
        ("test_edge_counting_consistency", 7, 3),
        ("test_topology_invariants", 6, 1),
    ];

    for (test_name, vertices, timeslices) in &test_configs {
        println!("Finding seeds for {test_name} (V={vertices}, T={timeslices}):");

        let mut good_seeds = Vec::new();

        for seed in 1..=1000 {
            if let Some((euler, v, e, f)) = test_seed(seed, *vertices, *timeslices) {
                good_seeds.push((seed, euler, v, e, f));

                println!("  Seed {seed}: V={v}, E={e}, F={f}, Euler={euler}");

                // Stop after finding 5 good seeds for each test
                if good_seeds.len() >= 5 {
                    break;
                }
            }
        }

        if good_seeds.is_empty() {
            println!("  ❌ No seeds with valid Euler characteristic found in range 1-1000");
        } else {
            println!("  ✅ Found {} valid seeds", good_seeds.len());
            println!("  Recommended seed: {}", good_seeds[0].0);
        }

        println!();
    }

    println!("=== ADDITIONAL SEED TESTING ===\n");

    // Test some known good seeds from the existing test
    let known_seeds = [42, 123, 456, 789];

    for &seed in &known_seeds {
        println!("Testing known seed {seed}:");
        for (test_name, vertices, timeslices) in &test_configs {
            if let Some((euler, v, e, f)) = test_seed(seed, *vertices, *timeslices) {
                println!("  {test_name}: V={v}, E={e}, F={f}, Euler={euler}");
            } else {
                println!("  {test_name}: ❌ Failed");
            }
        }
        println!();
    }
}
