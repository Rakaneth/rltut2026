use crate::Atlas;
use crate::atlas::CELL_SIZE;
use crate::util::math::lerp;
use crate::util::point::Point;
use sola_raylib::prelude::{RaylibDrawHandle, Vector2, ffi};

const MOVE_DURATION: f32 = 0.15;

pub struct Entity {
    frame: usize,
    name: String,
    pos: Point,
    offset: Vector2,
    pub moving: bool,
    move_t: f32,
}

impl Entity {
    pub fn new(name: &str, frame: usize, pos: Point) -> Self {
        Self {
            frame,
            name: name.into(),
            pos,
            offset: Vector2::zero(),
            moving: false,
            move_t: 0.,
        }
    }

    pub fn move_to(&mut self, pt: Point) {
        self.pos = pt;
    }

    pub fn pos(&self) -> Point {
        self.pos
    }

    pub fn draw(&self, atlas: &Atlas, d: &mut RaylibDrawHandle, tint: impl Into<ffi::Color>) {
        atlas.draw_frame(d, self.frame, self.screen_pos(), tint);
    }

    pub fn offset(&mut self, off: Vector2) {
        self.offset = off;
    }

    pub fn screen_pos(&self) -> Vector2 {
        let raw_pos = self.pos * CELL_SIZE as i32;
        let screen_pos: Vector2 = raw_pos.into();
        screen_pos + self.offset
    }

    pub fn update(&mut self, dt: f32) {
        if self.moving {
            // self.offset.x -= (self.offset.x.signum() * dt * MOVE_SPD).floor();
            // self.offset.y -= (self.offset.y.signum() * dt * MOVE_SPD).floor();
            self.move_t += dt;
            let t = (self.move_t / MOVE_DURATION).min(1.0);
            self.offset.x = lerp(self.offset.x, 0., t);
            self.offset.y = lerp(self.offset.y, 0., t);
            if t == 1.0 {
                self.moving = false;
                self.move_t = 0.;
            }
        }
    }
}
