use crate::Point;

pub struct Grid<T>
where
    T: Default + Clone + Copy,
{
    data: Vec<T>,
    width: i32,
    height: i32,
}

impl<T> Grid<T>
where
    T: Default + Clone + Copy,
{
    pub fn new(width: i32, height: i32) -> Self {
        let data = vec![T::default(); (width * height) as usize];
        Self {
            data,
            width,
            height,
        }
    }

    pub fn width(&self) -> i32 {
        self.width
    }

    pub fn height(&self) -> i32 {
        self.height
    }

    pub fn in_bounds(&self, pt: Point) -> bool {
        pt.x >= 0 && pt.x < self.width && pt.y >= 0 && pt.y < self.height
    }

    pub fn get(&self, pt: Point) -> T {
        if !self.in_bounds(pt) {
            T::default()
        } else {
            self.data[(pt.y * self.width + pt.x) as usize]
        }
    }

    pub fn set(&mut self, pt: Point, val: T) {
        if !self.in_bounds(pt) {
            return;
        }

        self.data[(pt.y * self.width + pt.x) as usize] = val;
    }

    pub fn fill(&mut self, val: T) {
        self.data.fill(val);
    }
}
