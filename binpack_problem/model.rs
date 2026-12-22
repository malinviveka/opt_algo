/// Axis-aligned rectangle with integer side lengths in its unrotated orientation.
///
/// Implements `Copy` because it contains only two `u32` values and is cheap to duplicate by value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    /// Width of the unrotated rectangle.
    pub w: u32,
    /// Height of the unrotated rectangle.
    pub h: u32,
}

/// Packing problem instance consisting of a set of rectangles and a square box dimension.
///
/// Does not implement `Copy` because `rects` holds a heap-allocated `Vec` that can be
/// expensive to duplicate; call `.clone()` explicitly when an owned copy is needed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Instance {
    /// Rectangles to be packed into boxes.
    pub rects: Vec<Rect>,
    /// Side length of each square box.
    pub box_len: u32,
}

/// Position and orientation of a single rectangle placed inside a box.
///
/// Box coordinates use `(0, 0)` as the bottom-left corner, with `x` increasing to the right
/// and `y` increasing upward. A placed rectangle occupies the half-open intervals
/// `x..(x + width)` horizontally and `y..(y + height)` vertically, where `width` and
/// `height` are the effective dimensions after applying `rotated`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placement {
    /// Index of the placed rectangle in [`Instance::rects`].
    pub rect_id: usize,
    /// X-coordinate of the placed rectangle's bottom-left corner within the box.
    pub x: u32,
    /// Y-coordinate of the placed rectangle's bottom-left corner within the box.
    pub y: u32,
    /// Whether the rectangle is rotated 90 degrees (`true` swaps `w` and `h`).
    pub rotated: bool,
}

impl Placement {
    /// Returns the effective `(width, height)` occupied inside the box for this placement.
    ///
    /// Swaps the referenced [`Rect`]'s `w` and `h` when `self.rotated` is `true`.
    pub fn size(&self, inst: &Instance) -> (u32, u32) {
        //TODO rename
        let rect = inst.rects[self.rect_id];
        if self.rotated {
            (rect.h, rect.w)
        } else {
            (rect.w, rect.h)
        }
    }
}

/// Complete packing solution represented as a list of placements for each box.
#[derive(Clone, Debug, Default)]
pub struct Solution {
    /// Placements grouped by box, where each inner `Vec<Placement>` holds the items in one box.
    pub boxes: Vec<Vec<Placement>>,
}
