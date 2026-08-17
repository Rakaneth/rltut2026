use crate::util::point::Point;

#[derive(Debug, Eq, PartialEq, Clone, Copy)]
pub struct RectI {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
}

impl RectI {
    pub fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn x2(&self) -> i32 {
        self.x + self.width - 1
    }

    pub fn y2(&self) -> i32 {
        self.y + self.height - 1
    }

    pub fn center(&self) -> Point {
        Point {
            x: self.x + self.width / 2,
            y: self.y + self.height / 2,
        }
    }

    pub fn intersect(&self, other: RectI) -> bool {
        if self.x > other.x2() {
            return false;
        }
        if self.y > other.y2() {
            return false;
        }
        if self.x2() < other.x {
            return false;
        }
        if self.y2() < other.y {
            return false;
        }

        true
    }
}
