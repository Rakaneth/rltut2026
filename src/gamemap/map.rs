use crate::{gamemap::grid::Grid, util::point::Point};
use rand::prelude::*;

#[derive(Clone, Copy)]
pub enum Tile {
    None,
    Wall,
    Floor,
}

impl Default for Tile {
    fn default() -> Self {
        Tile::None
    }
}

pub struct GameMap {
    tiles: Grid<Tile>,
    explored: Grid<bool>,
}

impl GameMap {
    pub fn new(width: i32, height: i32) -> Self {
        let tiles = Grid::<Tile>::new(width, height);
        let explored = Grid::<bool>::new(width, height);
        Self { tiles, explored }
    }

    pub fn width(&self) -> i32 {
        self.tiles.width()
    }
    pub fn height(&self) -> i32 {
        self.tiles.height()
    }

    pub fn in_bounds(&self, pt: Point) -> bool {
        self.tiles.in_bounds(pt)
    }

    pub fn get_tile(&self, pt: Point) -> Tile {
        self.tiles.get(pt)
    }

    pub fn set_tile(&mut self, pt: Point, t: Tile) {
        self.tiles.set(pt, t);
    }

    pub fn walk(&self, pt: Point) -> bool {
        match self.get_tile(pt) {
            Tile::None => false,
            Tile::Wall => false,
            Tile::Floor => true,
        }
    }

    pub fn see(&self, pt: Point) -> bool {
        match self.get_tile(pt) {
            Tile::None => false,
            Tile::Wall => false,
            Tile::Floor => true,
        }
    }

    pub fn random_floor(&self) -> Point {
        let mut rng = rand::rng();
        let mut result: Point = (-1, -1).into();
        while !self.walk(result) {
            result.x = rng.random_range(1..self.width());
            result.y = rng.random_range(1..self.height());
        }
        result
    }
}

pub fn arena(width: i32, height: i32) -> GameMap {
    let mut m = GameMap::new(width, height);
    for y in 0..height {
        for x in 0..width {
            let to_set = if x == 0 || x == width - 1 || y == 0 || y == height - 1 {
                Tile::Wall
            } else {
                Tile::Floor
            };
            m.set_tile((x, y).into(), to_set);
        }
    }
    m
}
