//! Known answers for cosine similarity.
//!
//! DBris has no similarity code yet. These tests check the answers against a plain
//! textbook formula, so later DBris code can be tested against the same answers.

const TOLERANCE: f64 = 1e-5;

/// Each case is a name, two vectors and their expected score.
const CASES: &[(&str, &[f32], &[f32], f64)] = &[
    ("same vector", &[1.0, 0.0], &[1.0, 0.0], 1.0),
    ("right angle", &[1.0, 0.0], &[0.0, 1.0], 0.0),
    ("opposite", &[1.0, 0.0], &[-1.0, 0.0], -1.0),
    // 1*3 + 2*6 = 15, and the lengths multiply to sqrt(5) * sqrt(45) = 15.
    ("same direction", &[1.0, 2.0], &[3.0, 6.0], 1.0),
    // 3*4 + 4*3 = 24, and both lengths are 5, so 24 / 25.
    ("close", &[3.0, 4.0], &[4.0, 3.0], 0.96),
    // 3*3 + 4*(-4) = -7, and both lengths are 5, so -7 / 25.
    ("facing away", &[3.0, 4.0], &[3.0, -4.0], -0.28),
    // From the Python prototype: 0.625 / sqrt(0.69 * 0.575).
    ("similar", &[0.8, 0.2, 0.1], &[0.7, 0.25, 0.15], 0.99225),
];

/// Returns `None` if either vector has no length, because it then has no direction.
fn reference_cosine(a: &[f32], b: &[f32]) -> Option<f64> {
    assert_eq!(a.len(), b.len());

    let mut dot = 0.0;
    let mut a_squared = 0.0;
    let mut b_squared = 0.0;
    for i in 0..a.len() {
        let x = f64::from(a[i]);
        let y = f64::from(b[i]);
        dot += x * y;
        a_squared += x * x;
        b_squared += y * y;
    }

    if a_squared == 0.0 || b_squared == 0.0 {
        return None;
    }
    Some(dot / (a_squared.sqrt() * b_squared.sqrt()))
}

#[test]
fn reference_matches_the_known_answers() {
    for (name, a, b, expected) in CASES {
        let actual = reference_cosine(a, b).unwrap();
        assert!(
            (actual - expected).abs() <= TOLERANCE,
            "{name}: expected {expected}, got {actual}"
        );
    }
}

#[test]
fn swapping_the_vectors_gives_the_same_score() {
    for (name, a, b, _) in CASES {
        assert_eq!(reference_cosine(a, b), reference_cosine(b, a), "{name}");
    }
}

/// The Python prototype returned 0 here, which looks the same as a right angle.
/// The plan has DBris reject zero vectors instead.
#[test]
fn zero_vector_has_no_score() {
    let zero = [0.0, 0.0];
    let other = [1.0, 0.0];

    assert_eq!(reference_cosine(&zero, &other), None);
    assert_eq!(reference_cosine(&other, &zero), None);
    assert_eq!(reference_cosine(&zero, &zero), None);
}
