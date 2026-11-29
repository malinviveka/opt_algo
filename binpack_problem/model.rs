/// rectangle with whole-numbered sides, unrotated
#[derive(Clone, Copy, Debug, PartialEq, Eq)] // copy because copying a rect is just copying two numbers -> cheap!
pub struct Rect {
    pub w: u32,
    pub h: u32,
}

/// problem instance (rectangles and box length)
#[derive(Clone, Debug)] // no copy because, e.g. copying all 1000 rects when passing rects around is very expensive; if really needed -> .clone()
pub struct Instance {
    pub rects: Vec<Rect>,
    pub box_len: u32,
}

/// placed rectangle, `rect_id` is the index in Instance::rects
/// (x,y) is lower left corner of the rectangle
/// the origin is the bottom-left corner of a box (0,0)
/// a rectangle occupies x..x + width, y..y + height, where wifth and height are the effective ones after rotation
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placement {
    pub rect_id: usize,
    pub x: u32,
    pub y: u32,
    pub rotated: bool,
}

impl Placement {
    /// returns the width and height that occupy the box, depending on the rotation -> if rotation: switch height and width
    pub fn size(&self, inst: &Instance) -> (u32, u32) {
        let rect = inst.rects[self.rect_id];
        if self.rotated {
            (rect.h, rect.w)
        } else {
            (rect.w, rect.h)
        }
    }
}

/// solution = one list of placements per box
#[derive(Clone, Debug, Default)]
pub struct Solution {
    pub boxes: Vec<Vec<Placement>>,
}
