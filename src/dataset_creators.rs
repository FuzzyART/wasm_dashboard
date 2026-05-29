// dataset_creator.rs
use rand::prelude::*;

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
pub fn make_blobs(
    n_samples: usize,
    n_features: usize,
    centers: usize,
    cluster_std: f64,
    random_state: Option<u64>,
) -> Vec<f64> {
    //let mut rng = if let Some(seed) = random_state {
    //    StdRng::seed_from_u64(seed)
    //} else {
    //    StdRng::from_entropy()
    //};
    let mut rng = rand::rng() ;

    let mut points = Vec::with_capacity(n_samples * n_features);
    let n_samples_per_center = n_samples / centers;

    for _center_idx in 0..centers {
        // Generate random center coordinates
        let mut center = Vec::with_capacity(n_features);
        for _ in 0..n_features {
            center.push(rng.random_range(-10.0..10.0));
        }

        // Generate points around this center
        for _ in 0..n_samples_per_center {
            for &coord in &center {
                let point_coord = coord + rng.random_range(-cluster_std..cluster_std);
                points.push(point_coord);
            }
        }
    }

    // Distribute remaining points
    let remaining = n_samples - (points.len() / n_features);
    for _ in 0..remaining {
        let mut center = Vec::with_capacity(n_features);
        for _ in 0..n_features {
            center.push(rng.random_range(-10.0..10.0));
        }
        for &coord in &center {
            let point_coord = coord + rng.random_range(-cluster_std..cluster_std);
            points.push(point_coord);
        }
    }

    points
}

// Function to generate concentric circles in multidimensional space
pub fn make_circles(
    n_samples: usize,
    noise: Option<f64>,
    factor: f64,
    random_state: Option<u64>,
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
