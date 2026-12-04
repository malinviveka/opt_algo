use crate::binpack_problem::model::{Instance, Rect};
use rand::{Rng, RngExt, SeedableRng, rngs::StdRng};

/// Generates a random rectangle-packing instance.
///
/// Each rectangle gets a width uniformly drawn from `w_min..=w_max` and a
/// height uniformly drawn from `h_min..=h_max`. Both bounds are inclusive, and
/// all draws are independent. The box length is stored unchanged in the
/// returned [`Instance`].
///
/// The random number generator is passed in by the caller. Reusing one
/// generator across several calls yields different instances, while
/// recreating it from the same seed reproduces the same sequence of instances.
/// For a single reproducible instance see [`random_instance_with_seed`].
///
/// `num_rect == 0` is allowed and yields an empty instance.
///
/// # Arguments
/// * `num_rect` - number of rectangles to generate
/// * `w_min`, `w_max` - inclusive bounds for the width
/// * `h_min`, `h_max` - inclusive bounds for the height
/// * `box_len` - side length `L` of the square boxes
/// * `rng` - random number generator, advanced by this call
///
/// # Errors
/// Returns an error message if
/// * `w_min` or `h_min` is 0,
/// * `w_min > w_max` or `h_min > h_max`,
/// * `w_max > box_len` or `h_max > box_len`.
///
/// # Example
/// ```ignore
/// let mut rng = StdRng::seed_from_u64(42);
/// let a = random_instance(10, 1, 20, 1, 20, 50, &mut rng)?;
/// let b = random_instance(10, 1, 20, 1, 20, 50, &mut rng)?; // differs from `a`
/// ```
pub fn random_instance(
    num_rect: u32,
    w_min: u32,
    w_max: u32,
    h_min: u32,
    h_max: u32,
    box_len: u32,
    rng: &mut impl Rng, //random number generator, s.t. different instances can be
                        //generated in a loop (would not be possible with single seed),
                        //for reproducability: call with same seed (s. wrapper below)
) -> Result<Instance, String> {
    if w_min == 0 {
        return Err(format!("Minimal width must be greater than 0!"));
    }
    if h_min == 0 {
        return Err(format!("Minimal height must be greater than 0!"));
    }
    if w_min > w_max {
        return Err(format!(
            "Minimal width {w_min} must be less than the maximal width {w_max}!"
        ));
    }

    if h_min > h_max {
        return Err(format!(
            "Minimal height {h_min} must be less than the maximal height {h_max}!"
        ));
    }

    if w_max > box_len {
        return Err(format!(
            "Maximal width {w_max} must be less than the box length {box_len}!"
        ));
    }

    if h_max > box_len {
        return Err(format!(
            "Maximal height {h_max} must be less than the box length {box_len}!"
        ));
    }

    let mut rects = Vec::with_capacity(num_rect as usize);

    for _ in 0..num_rect {
        let width = rng.random_range(w_min..=w_max);
        let height = rng.random_range(h_min..=h_max);
        rects.push(Rect {
            w: width,
            h: height,
        });
    }
    return Ok((Instance {
        rects: rects,
        box_len,
    }));
}

/// Like [`random_instance`], but creates its own generator from `seed`.
///
/// The same arguments and the same seed always produce the same instance.
/// Useful for reproducing a single instance, e.g. when debugging.
/// To generate many different instances in a row, use [`random_instance`]
/// with one shared generator instead, because calling this function repeatedly
/// with the same seed returns identical instances.
///
/// # Errors
/// Same conditions as [`random_instance`].
pub fn random_instance_with_seed(
    num_rect: u32,
    w_min: u32,
    w_max: u32,
    h_min: u32,
    h_max: u32,
    box_len: u32,
    seed: u64,
) -> Result<Instance, String> {
    let mut rng = StdRng::seed_from_u64(seed);
    return random_instance(num_rect, w_min, w_max, h_min, h_max, box_len, &mut rng);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn side_lengths_are_within_bounds_and_box() {
        let inst = random_instance_with_seed(500, 3, 20, 5, 30, 40, 1).unwrap();
        for r in &inst.rects {
            assert!((3..=20).contains(&r.w), "width {} out of bounds", r.w);
            assert!((5..=30).contains(&r.h), "height {} out of bounds", r.h);
            assert!(r.w <= inst.box_len && r.h <= inst.box_len);
        }
    }

    #[test]
    fn count_and_box_len_match() {
        let inst = random_instance_with_seed(123, 1, 10, 1, 10, 10, 7).unwrap();
        assert_eq!(inst.rects.len(), 123);
        assert_eq!(inst.box_len, 10);
    }

    #[test]
    fn zero_rectangles_gives_empty_instance() {
        let inst = random_instance_with_seed(0, 1, 10, 1, 10, 10, 7).unwrap();
        assert!(inst.rects.is_empty());
    }

    #[test]
    fn min_equals_max_is_allowed() {
        let inst = random_instance_with_seed(20, 5, 5, 8, 8, 10, 3).unwrap();
        assert!(inst.rects.iter().all(|r| r.w == 5 && r.h == 8));
    }

    #[test]
    fn same_seed_gives_same_instance() {
        let a = random_instance_with_seed(50, 1, 100, 1, 100, 100, 42).unwrap();
        let b = random_instance_with_seed(50, 1, 100, 1, 100, 100, 42).unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn different_seeds_give_different_instances() {
        let a = random_instance_with_seed(50, 1, 100, 1, 100, 100, 1).unwrap();
        let b = random_instance_with_seed(50, 1, 100, 1, 100, 100, 2).unwrap();
        assert_ne!(a, b);
    }

    #[test]
    fn shared_rng_gives_different_but_reproducible_instances() {
        let mut rng1 = StdRng::seed_from_u64(42);
        let a1 = random_instance(50, 1, 100, 1, 100, 100, &mut rng1).unwrap();
        let a2 = random_instance(50, 1, 100, 1, 100, 100, &mut rng1).unwrap();
        assert_ne!(a1, a2); // different within one run

        let mut rng2 = StdRng::seed_from_u64(42);
        let b1 = random_instance(50, 1, 100, 1, 100, 100, &mut rng2).unwrap();
        let b2 = random_instance(50, 1, 100, 1, 100, 100, &mut rng2).unwrap();
        assert_eq!((a1, a2), (b1, b2)); // identical across runs
    }

    #[test]
    fn invalid_input_is_rejected() {
        // (w_min, w_max, h_min, h_max, box_len)
        let bad = [
            (0, 10, 1, 10, 10),  // w_min == 0
            (1, 10, 0, 10, 10),  // h_min == 0
            (11, 10, 1, 10, 20), // w_min > w_max
            (1, 10, 11, 10, 20), // h_min > h_max
            (1, 11, 1, 10, 10),  // w_max > box_len
            (1, 10, 1, 11, 10),  // h_max > box_len
        ];
        for (i, &(wmin, wmax, hmin, hmax, l)) in bad.iter().enumerate() {
            let res = random_instance_with_seed(5, wmin, wmax, hmin, hmax, l, 0);
            assert!(res.is_err(), "case {i} should have been rejected");
        }
    }

    #[test]
    fn values_are_roughly_uniform() {
        // rough sanity check, not a statistical test
        let inst = random_instance_with_seed(10_000, 1, 10, 1, 10, 10, 5).unwrap();
        let mut counts = [0u32; 10];
        for r in &inst.rects {
            counts[(r.w - 1) as usize] += 1;
        }
        // expected about 1000 per value
        assert!(
            counts.iter().all(|&c| (800..=1200).contains(&c)),
            "{counts:?}"
        );
    }
}
