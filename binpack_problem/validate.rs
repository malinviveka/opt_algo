use super::model::{Instance, Placement, Solution};

/// Computes the objective value of a solution, defined as the total number of boxes used.
///
/// Lower values are better.
pub fn objective(sol: &Solution) -> usize {
    sol.boxes.len()
}

/// Computes an area-based lower bound on the minimum number of square boxes
/// required to pack all rectangles in `inst`.
///
/// Each box has area $L^2$, where $L$ is `inst.box_len`, and all rectangles
/// combined have total area $A = \sum_i (w_i \cdot h_i)$. Because no solution can
/// pack more area than the capacity of its boxes, any valid solution requires at
/// least $\lceil A / L^2 \rceil$ boxes.
///
/// # Panics
///
/// Panics if `inst.box_len` is `0` (division by zero) or if `total_area + l_squared - 1`
/// overflows `u64`.
pub fn lower_bound(inst: &Instance) -> usize {
    let total_area: u64 = inst.rects.iter().map(|r| r.w as u64 * r.h as u64).sum();
    let l_squared = inst.box_len as u64 * inst.box_len as u64;
    return ((total_area + l_squared - 1) / l_squared) as usize;
}

/// Returns `true` if two placements `a` and `b` share interior (2D) area.
///
/// Rectangles that only touch along an edge or corner—or are completely
/// separated along either the x- or y-axis—do not overlap in their interiors
/// and return `false`.
pub fn overlap(a: &Placement, b: &Placement, inst: &Instance) -> bool {
    let (aw, ah) = a.size(inst);
    let (bw, bh) = b.size(inst);

    // openly disjunct if they only touch in x OR y or are separate
    // split the 2D problem into two 1D problems, one per axis
    // x-axis: formulate opposite -> when are they separated? if a.x >= b-length OR b.x >= a.length -> negate: a.x < b-length AND b.x < a-length
    // y-axis: same here
    // total check: separated on x OR separated on y -> overlapping on x AND overlapping on y (if they are separated on just one axis, there is a gap/touching edge between them, so they cannot share inner points)
    return a.x < b.x + bw && b.x < a.x + aw && a.y < b.y + bh && b.y < a.y + ah;
}

/// Validates whether `sol` is a feasible solution for `inst`.
///
/// Checks that:
/// 1. Every placement references a valid `rect_id` within `0..inst.rects.len()`.
/// 2. Each placement fits completely within a square box of side length `inst.box_len`.
/// 3. No two placements within the same box have overlapping interiors.
/// 4. Every rectangle in `inst.rects` is placed **exactly once** across all boxes.
///
/// Intended as a correctness/verification check on solver output rather than an
/// inner-loop operation.
///
/// # Errors
///
/// Returns `Err(String)` describing the first constraint violation encountered.
pub fn validate(sol: &Solution, inst: &Instance) -> Result<(), String> {
    let box_len = inst.box_len;
    let mut seen = vec![false; inst.rects.len()];

    for (bi, b) in sol.boxes.iter().enumerate() {
        //bi: index of the box, b: the vector of rectangle placements in this box

        for p in b {
            // 1. every rectangle is placed exactly once
            if p.rect_id >= inst.rects.len() {
                return Err(format!("Box {bi}: Invalid rect_id {}.", p.rect_id));
            }
            if seen[p.rect_id] {
                return Err(format!(
                    "Rectangle with rect_id {} has been placed multiple times.",
                    p.rect_id
                ));
            }
            seen[p.rect_id] = true;

            // 2. rectangles are completely inside a box
            let (w, h) = p.size(inst);
            if p.x + w > box_len || p.y + h > box_len {
                return Err(format!(
                    "Box {bi}: Rectangle {} is partly outside of the box.",
                    p.rect_id
                ));
            }
        }
        // 3. no inner overlap between rectangles in a box
        for i in 0..b.len() {
            for j in (i + 1)..b.len() {
                if overlap(&b[i], &b[j], inst) {
                    return Err(format!(
                        "Box {bi}: Rectangles {} and {} have an overlap.",
                        b[i].rect_id, b[j].rect_id
                    ));
                }
            }
        }
    }

    // 4. every rectangle is placed
    if let Some(missing) = seen.iter().position(|&s| !s) {
        return Err(format!("Rectangle {missing} is missing in the solution"));
    }

    return Ok(());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::binpack_problem::model::*;

    #[test]
    fn touching_is_ok_overlap_is_not() {
        let inst = Instance {
            rects: vec![Rect { w: 5, h: 5 }, Rect { w: 5, h: 5 }],
            box_len: 10,
        };
        let p = |id, x, y| Placement {
            rect_id: id,
            x,
            y,
            rotated: false,
        };

        let ok = Solution {
            boxes: vec![vec![p(0, 0, 0), p(1, 5, 0)]],
        };
        assert!(validate(&ok, &inst).is_ok());

        let bad = Solution {
            boxes: vec![vec![p(0, 0, 0), p(1, 4, 0)]],
        };
        assert!(validate(&bad, &inst).is_err());
    }
}
