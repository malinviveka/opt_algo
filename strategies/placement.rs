use crate::algos::greedy::Placement as PlacementRule;
use crate::binpack_problem::model::{Instance, Placement, Solution};
use crate::binpack_problem::validate::overlap;

/// First Fit placement for greedy.
///
/// Each rectangle goes into the first existing box (in opening order) where it
/// fits, at the lowest-leftmost feasible position and in either orientation.
/// If no box has room, a new box is opened. Items are rectangle ids, i.e.
/// indices into Instance::rects.
///
/// The strategy only borrows the instance, so it cannot outlive it.
pub struct FirstFit<'a> {
    pub inst: &'a Instance,
}

impl<'a> PlacementRule<usize, Solution> for FirstFit<'a> {
    /// Returns a solution without any boxes.
    fn empty_sol(&self) -> Solution {
        return Solution::default();
    }

    /// Adds rectangle item to solution using First Fit.
    ///
    /// A new box is always valid, because every side is at most box_len
    /// (guaranteed by the instance generator).
    fn add_to_sol(&self, solution: &mut Solution, item: usize) {
        // First Fit strategy
        // test existing boxes in order
        for box_i in solution.boxes.iter_mut() {
            if let Some(p) = find_position(box_i, item, self.inst) {
                box_i.push(p);
                return;
            }
        }
        // no box fit -> create new
        let new_box = vec![Placement {
            rect_id: item,
            x: 0,
            y: 0,
            rotated: false,
        }];
        solution.boxes.push(new_box);
    }
}

/// Checks whether candidate can be added to a box without violating the
/// packing rules.
///
/// The candidate is a hypothetical placement -> It is only tested, never stored.
/// A placement fits if
/// 1. the rectangle lies completely inside the box (taking rotated into
///    account), and
/// 2. it has no inner points in common with any placement already in the box.
///    Touching along an edge or corner is allowed.
///
/// Only the orientation stored in candidate.rotated is tested. To try both
/// orientations, the caller builds two candidates.
///
/// # Arguments
/// * candidate - rectangle id, position of its bottom-left corner in the box,
///   and rotation to test
/// * box_content - placements already in the box (read-only)
/// * inst - the instance, needed for rectangle sizes and the box length
///
/// # Returns
/// true if the candidate can be placed, false otherwise.
fn fits_at(candidate: Placement, box_content: &[Placement], inst: &Instance) -> bool {
    let (w, h) = candidate.size(inst);

    if candidate.x + w > inst.box_len || candidate.y + h > inst.box_len {
        return false;
    }

    let has_overlap = box_content
        .iter()
        .any(|existing| overlap(&candidate, existing, inst));

    if has_overlap {
        return false;
    }
    return true;
}

/// Finds the lowest-leftmost feasible position for a rectangle in **one** box.
///
/// Both orientations are tried. Among all feasible placements the one with the
/// smallest `(y, x)` is returned; on a tie the unrotated one wins. Returns
/// `None` if the rectangle fits in neither orientation.
///
/// Only "corner" positions are tested: `x` is 0 or the right edge of a placed
/// rectangle, `y` is 0 or the top edge of one. A rectangle pushed as far left
/// and down as possible always touches the wall or another rectangle there, so
/// no better position is missed.
///
/// # Arguments
/// * `box_content` - placements already in the box (read-only)
/// * `rect_id` - index of the rectangle in `inst.rects`
/// * `inst` - the instance (rectangle sizes and box length)
fn find_position(box_content: &[Placement], rect_id: usize, inst: &Instance) -> Option<Placement> {
    // possible starting points for candidate
    let mut xs = vec![0];
    let mut ys = vec![0];

    for p in box_content {
        let (width, height) = p.size(inst);
        xs.push(p.x + width);
        ys.push(p.y + height);
    }

    xs.sort_unstable();
    xs.dedup();
    ys.sort_unstable();
    ys.dedup();

    let mut best: Option<Placement> = None;

    for rotated in [false, true] {
        // x and y are irrelevant here, `size` only reads rect_id and rotated
        let probe = Placement {
            rect_id,
            x: 0,
            y: 0,
            rotated,
        };
        let (w, h) = probe.size(inst);
        //TODO consider adding a oriented fn to Rect, which takes a boolean `rotated` and returns the width, height tuple -> use it then in Placement::size

        for &y in &ys {
            if y + h > inst.box_len {
                break; // all further y are bigger
            }
            if best.is_some_and(|b| y > b.y) {
                break; // the other orientation already found a lower row
            }

            for &x in &xs {
                if x + w > inst.box_len {
                    break; // all further y are bigger
                }
                let candidate = Placement {
                    rect_id,
                    x,
                    y,
                    rotated,
                };
                if fits_at(candidate, box_content, inst) {
                    if best.is_none_or(|b| (y, x) < (b.y, b.x)) {
                        best = Some(candidate);
                    }
                    break; // later x in this row are worse
                }
            }
        }
    }
    return best;
}

#[cfg(test)]
mod end_to_end_tests {
    use super::*;
    use crate::algos::greedy::greedy;
    use crate::binpack_problem::model::Rect;
    use crate::binpack_problem::validate::{lower_bound, objective, validate};
    use crate::generator::random_instance_with_seed;
    use crate::strategies::orderings::{ByArea, ByLongestSide};

    /// Runs greedy with both orderings and checks the result independently.
    fn check_both_orderings(inst: &Instance, label: &str) {
        let pl = FirstFit { inst };

        let sol = greedy(&ByArea { inst }, &pl);
        // correctness check, returns the concret failure
        assert_eq!(validate(&sol, inst), Ok(()), "{label}: ByArea invalid");
        // sanity check in other direction -> No valid solution ca use fewer boxes than area bound
        assert!(
            objective(&sol) >= lower_bound(inst),
            "{label}: ByArea below bound"
        );

        let sol = greedy(&ByLongestSide { inst }, &pl);
        assert_eq!(
            validate(&sol, inst),
            Ok(()),
            "{label}: ByLongestSide invalid"
        );
        assert!(
            objective(&sol) >= lower_bound(inst),
            "{label}: ByLongestSide below bound"
        );
    }

    #[test]
    fn random_instances_give_valid_solutions() {
        // (n, w_min, w_max, h_min, h_max, box_len)
        let configs = [
            (50, 1, 30, 1, 30, 100),    // mixed sizes
            (100, 10, 50, 10, 50, 100), // large pieces
            (100, 1, 5, 1, 5, 20),      // many small pieces
            (80, 1, 3, 20, 60, 60),     // thin, tall strips
            (30, 60, 60, 60, 60, 60),   // every rectangle fills a box
        ];
        for (ci, &(n, wmin, wmax, hmin, hmax, l)) in configs.iter().enumerate() {
            for seed in 0..5 {
                let inst = random_instance_with_seed(n, wmin, wmax, hmin, hmax, l, seed).unwrap();
                check_both_orderings(&inst, &format!("config {ci}, seed {seed}"));
            }
        }
    }

    #[test]
    fn four_quarters_fit_in_one_box() {
        let inst = Instance {
            rects: vec![Rect { w: 50, h: 50 }; 4],
            box_len: 100,
        };
        let sol = greedy(&ByArea { inst: &inst }, &FirstFit { inst: &inst });
        assert_eq!(validate(&sol, &inst), Ok(()));
        assert_eq!(objective(&sol), 1);
    }

    #[test]
    fn rotation_is_used_when_needed() {
        // 100x10 strips are placed first; the 10x90 piece only fits rotated
        // is NOT needed here, but 90x10 next to a 10x100 column is:
        let inst = Instance {
            rects: vec![Rect { w: 10, h: 100 }, Rect { w: 90, h: 10 }],
            box_len: 100,
        };
        let sol = greedy(&ByLongestSide { inst: &inst }, &FirstFit { inst: &inst });
        assert_eq!(validate(&sol, &inst), Ok(()));
        assert_eq!(objective(&sol), 1);
    }

    #[test]
    fn empty_instance_gives_empty_solution() {
        let inst = Instance {
            rects: vec![],
            box_len: 10,
        };
        let sol = greedy(&ByArea { inst: &inst }, &FirstFit { inst: &inst });
        assert_eq!(validate(&sol, &inst), Ok(()));
        assert_eq!(objective(&sol), 0);
    }
}

// -----------Timing test-------------------------------------------------------------------
#[cfg(test)]
mod timing {
    use super::*;
    use crate::algos::greedy::greedy;
    use crate::binpack_problem::validate::{lower_bound, objective, validate};
    use crate::generator::random_instance_with_seed;
    use crate::strategies::orderings::{ByArea, ByLongestSide};
    use cpu_time::ThreadTime;

    #[test]
    #[ignore]
    fn greedy_on_1000_rectangles() {
        // mixed sizes, plus a thin-strip config as a harder case
        let configs = [(1000, 20, 60, 20, 60, 100), (1000, 10, 70, 10, 70, 100)];
        for &(n, wmin, wmax, hmin, hmax, l) in &configs {
            let inst = random_instance_with_seed(n, wmin, wmax, hmin, hmax, l, 1).unwrap();
            let pl = FirstFit { inst: &inst };

            let t = ThreadTime::now();
            let sol = greedy(&ByArea { inst: &inst }, &pl);
            let secs = t.elapsed().as_secs_f64();

            validate(&sol, &inst).unwrap();
            println!(
                "ByArea: n={n}, boxes={}, lower bound={}, time={secs:.3}s",
                objective(&sol),
                lower_bound(&inst)
            );
            let t = ThreadTime::now();
            let sol = greedy(&ByLongestSide { inst: &inst }, &pl); // 1. Änderung
            let secs = t.elapsed().as_secs_f64();

            validate(&sol, &inst).unwrap();
            println!(
                "ByLongestSide: n={n}, boxes={}, lower bound={}, time={secs:.3}s", // 2. Änderung
                objective(&sol),
                lower_bound(&inst)
            );
        }
    }
}
