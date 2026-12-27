use crate::algos::greedy::Selection;
use crate::binpack_problem::model::Instance;
use std::cmp::Reverse;

/// Order rectangles by area in descending order
/// Puts big rectangles first, fits smaller in later

/// Selection strategy for greedy. Rectangles by area, largest first.
///
/// Big rectangles are placed first, smaller ones fill the remaining space later.
/// Ties are broken by rectangle id (lower id first), so the order is deterministic.
///
/// The strategy only borrows the instance, so it cannot outlive it (therefore, the lifetime parameter is needed).
pub struct ByArea<'a> {
    pub inst: &'a Instance,
}

/// Selection strategy for greedy. Rectangles by longest side, longest first.
///
/// Hard-to-place shapes (long, thin ones) go first, and small pieces fill the
/// gaps afterwards. Unlike ByArea, e.g. a thin 1x90 strip comes before a 30x30
/// square. Ties are broken by rectangle id (lower id first).
///
/// The strategy only borrows the instance, so it cannot outlive it.
pub struct ByLongestSide<'a> {
    pub inst: &'a Instance,
}

// items are rec ids
impl<'a> Selection<usize> for ByArea<'a> {
    /// Returns all rectangle ids (indices into Instance::rects), sorted by area descending,
    /// then by id ascending.
    fn order_items(&self) -> Vec<usize> {
        let n = self.inst.rects.len();
        let mut ids: Vec<usize> = (0..n).collect(); // new vector, owned by this function
        ids.sort_by_key(|&i| {
            let r = self.inst.rects[i];
            let area = r.h as u64 * r.w as u64; // calculate area
            (Reverse(area), i) // sorting criteria: first entry = primary criterion, second = secondary criterion
        }); // in-place sort of that vector
        return ids;
    }
}

impl<'a> Selection<usize> for ByLongestSide<'a> {
    /// Returns all rectangle ids (indices into Instance::rects), sorted by
    /// longest side descending, then by id ascending.
    fn order_items(&self) -> Vec<usize> {
        let n = self.inst.rects.len();
        let mut ids: Vec<usize> = (0..n).collect(); // new vector, owned by this function
        ids.sort_by_key(|&i| {
            let r = self.inst.rects[i];
            let longest_side = std::cmp::max(r.h, r.w); // calculate longest side
            (Reverse(longest_side), i)
        }); // in-place sort of that vector
        return ids;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::binpack_problem::model::Rect;

    fn instance(rects: &[(u32, u32)]) -> Instance {
        Instance {
            rects: rects.iter().map(|&(w, h)| Rect { w, h }).collect(),
            box_len: 100,
        }
    }

    #[test]
    fn orderings_disagree_on_thin_strip() {
        // id 0: 1x90 (area 90, longest side 90), id 1: 30x30 (area 900, longest side 30)
        let inst = instance(&[(1, 90), (30, 30)]);
        assert_eq!(ByArea { inst: &inst }.order_items(), vec![1, 0]);
        assert_eq!(ByLongestSide { inst: &inst }.order_items(), vec![0, 1]);
    }

    #[test]
    fn ties_are_broken_by_lower_id() {
        // identical rectangles: both keys are equal for every strategy
        let inst = instance(&[(5, 5), (5, 5), (5, 5)]);
        assert_eq!(ByArea { inst: &inst }.order_items(), vec![0, 1, 2]);
        assert_eq!(ByLongestSide { inst: &inst }.order_items(), vec![0, 1, 2]);
    }

    #[test]
    fn rotation_does_not_change_longest_side_key() {
        // 10x40 and 40x10 have the same longest side and the same area -> id decides
        let inst = instance(&[(40, 10), (10, 40)]);
        assert_eq!(ByLongestSide { inst: &inst }.order_items(), vec![0, 1]);
        assert_eq!(ByArea { inst: &inst }.order_items(), vec![0, 1]);
    }
}
