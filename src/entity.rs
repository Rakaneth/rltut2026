use crate::Atlas;
use crate::atlas::CELL_SIZE;
use crate::util::math::lerp;
use crate::util::point::Point;
use sola_raylib::prelude::{RaylibDrawHandle, Vector2, ffi};

const MOVE_DURATION: f32 = 0.15;
#[derive(Clone, Debug)]
pub enum EntityType {
    Creature {
        cur_hp: i32,
        max_hp: i32,
        atk: i32,
        dfp: i32,
        mat: i32,
        mdf: i32,
        dead_frame: usize,
    },
    Weapon {
        damage: i32,
    },
    Armor {
        protection: i32,
        durability: i32,
    },
    Shield {
        durability: i32,
    },
    StamPotion {
        uses: i32,
    },
    HealthPotion {
        uses: i32,
    },
    FireScroll {
        uses: i32,
    },
    IceScroll {
        uses: i32,
    },
    LitScroll {
        uses: i32,
    },
}

pub struct Entity {
    frame: usize,
    name: String,
    pos: Point,
    offset: Vector2,
    offset_start: Vector2,
    pub moving: bool,
    move_t: f32,
    e_type: EntityType,
}

impl Entity {
    pub fn new(name: &str, frame: usize, pos: Point, e_type: EntityType) -> Self {
        Self {
            frame,
            name: name.into(),
            pos,
            offset: Vector2::zero(),
            offset_start: Vector2::zero(),
            moving: false,
            move_t: 0.,
            e_type,
        }
    }

    pub fn move_to(&mut self, pt: Point) {
        self.pos = pt;
    }

    pub fn pos(&self) -> Point {
        self.pos
    }

    pub fn draw(&self, atlas: &Atlas, d: &mut RaylibDrawHandle, tint: impl Into<ffi::Color>) {
        let to_draw = if let EntityType::Creature { dead_frame, .. } = self.e_type {
            if self.is_dead() {
                dead_frame
            } else {
                self.frame
            }
        } else {
            self.frame
        };
        atlas.draw_frame(d, to_draw, self.screen_pos(), tint);
    }

    pub fn offset(&mut self, off: Vector2) {
        self.offset = off;
        self.offset_start = off;
    }

    pub fn screen_pos(&self) -> Vector2 {
        let raw_pos = self.pos * CELL_SIZE as i32;
        let screen_pos: Vector2 = raw_pos.into();
        screen_pos + self.offset
    }

    pub fn update(&mut self, dt: f32) {
        if self.moving {
            self.move_t += dt;
            let t = (self.move_t / MOVE_DURATION).min(1.0);
            self.offset.x = lerp(self.offset_start.x, 0., t);
            self.offset.y = lerp(self.offset_start.y, 0., t);
            if t == 1.0 {
                self.moving = false;
                self.move_t = 0.;
            }
        }
    }

    pub fn is_dead(&self) -> bool {
        if let EntityType::Creature { cur_hp, .. } = self.e_type {
            cur_hp <= 0
        } else {
            false
        }
    }
}
