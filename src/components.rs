use sola_raylib::prelude::{Color, Vector2};

use crate::util::point::Point;
#[derive(Debug)]
pub struct Appearance {
    pub frame: usize,
    pub dead_frame: usize,
    pub tint: Color,
    pub offset: Vector2,
    pub offset_start: Vector2,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            frame: 0,
            dead_frame: 0,
            tint: Color::WHITE,
            offset: Vector2::zero(),
            offset_start: Vector2::zero(),
        }
    }
}

pub struct MapPosition(pub Point);

pub struct Player;
pub struct Mobile;
pub struct Dead;
pub struct Moving {
    pub move_t: f32,
}
pub struct MapMove(pub Point);

#[derive(Debug)]
pub struct Creature {
    pub dead_frame: usize,
    pub cur_hp: i32,
    pub max_hp: i32,
    pub atk: i32,
    pub dfp: i32,
    pub mat: i32,
    pub mdf: i32,
}

impl Default for Creature {
    fn default() -> Self {
        Self {
            dead_frame: 0,
            cur_hp: 0,
            max_hp: 0,
            atk: 1,
            dfp: 1,
            mat: 0,
            mdf: 0,
        }
    }
}
