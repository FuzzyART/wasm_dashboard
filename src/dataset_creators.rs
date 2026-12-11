// dataset_creator.rs
//use rand::prelude::*;

//#[wasm_bindgen]
//pub fn generate_random_number(min: i32, max: i32) -> i32 {
//    // thread_rng() will automatically use the browser's secure crypto API underneath
//    let mut rng = rand::thread_rng();
//    
//    // Generate a number within the provided range (inclusive of min, exclusive of max)
//    rng.gen_range(min..max)
//}
//
//#[wasm_bindgen]
//pub fn roll_dice() -> u8 {
//    let mut rng = rand::thread_rng();
//    // Generates a 1, 2, 3, 4, 5, or 6
//    rng.gen_range(1..=6)
//}

// Function to generate blobs (clusters of points) in multidimensional space
use rand::Rng;

use rand_distr::{Distribution, Normal};

pub fn make_blobs(
    n_samples: usize,
    n_features: usize,
    centers: usize,
    cluster_std: f64,
    _random_state: Option<u64>,
) -> Vec<f64> {
    let mut rng = rand::rng();
    let normal = Normal::new(0.0, cluster_std).unwrap();

    // Generate cluster centers
    let centers_vec: Vec<Vec<f64>> = (0..centers)
        .map(|_| {
            (0..n_features)
                .map(|_| rng.random_range(-10.0..10.0))
                .collect()
        })
        .collect();

    let mut points = Vec::with_capacity(n_samples * n_features);

    let base = n_samples / centers;
    let extra = n_samples % centers;

    for (i, center) in centers_vec.iter().enumerate() {
        let count = base + usize::from(i < extra);

        for _ in 0..count {
            for &coord in center {
                points.push(coord + normal.sample(&mut rng));
            }
        }
    }

    points
}

// Function to generate concentric circles in multidimensional space
pub fn make_circles(
    n_samples: usize,
    noise: Option<f64>,
    factor: f64,
    //random_state: Option<u64>,
) -> Vec<f64> {
    let mut rng = rand::rng() ;

    let mut points = Vec::with_capacity(n_samples * 2); // Only 2D for circles
    let n_samples_inner = n_samples / 2;
    let n_samples_outer = n_samples - n_samples_inner;

    // Generate inner circle (2D)
    for _ in 0..n_samples_inner {
        let angle = rng.random_range(0.0..2.0 * std::f64::consts::PI);
        let radius = rng.random_range(1.0..1.5);
        let x = radius * angle.cos();
        let y = radius * angle.sin();
        points.push(x);
        points.push(y);
    }

    // Generate outer circle (2D)
    for _ in 0..n_samples_outer {
        let angle = rng.random_range(0.0..2.0 * std::f64::consts::PI);
        let radius = rng.random_range(2.0..2.5) * factor;
        let x = radius * angle.cos();
        let y = radius * angle.sin();
        points.push(x);
        points.push(y);
    }

    // Add noise if specified
    if let Some(noise_level) = noise {
        for i in (0..points.len()).step_by(2) {
            points[i] += rng.random_range(-noise_level..noise_level);
            points[i + 1] += rng.random_range(-noise_level..noise_level);
        }
    }

    points
}
