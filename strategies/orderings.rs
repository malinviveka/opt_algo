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
