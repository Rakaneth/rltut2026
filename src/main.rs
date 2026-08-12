use sola_raylib::prelude::*;

mod atlas;
use atlas::Atlas;

use crate::{atlas::CELL_SIZE, entity::Entity};

mod entity;
mod swatch;
mod util;

use util::point::Point;

const MAP_VIEW_W: i32 = 32;
const MAP_VIEW_H: i32 = 24;

fn main() {
    let (mut rl, thread) = sola_raylib::init()
        .highdpi()
        .title("Orcs 'n Goblins")
        .size(MAP_VIEW_W * CELL_SIZE as i32, MAP_VIEW_H * CELL_SIZE as i32)
        .build();

    let atlas = Atlas::new("assets/orcs_n_goblins.png", 16, 2, &mut rl, &thread);
    let mut player = Entity::new("Player", 1, (3, 2).into());

    game_loop::run(rl, thread, 60, move |rl, thread| {
        if rl.is_key_pressed(KeyboardKey::KEY_Q) {
            rl.request_quit();
        }

        if !player.moving {
            if rl.is_key_pressed(KeyboardKey::KEY_W) {
                player.moving = try_move_by(&mut player, Point::UP);
            }

            if rl.is_key_pressed(KeyboardKey::KEY_A) {
                player.moving = try_move_by(&mut player, Point::LEFT);
            }

            if rl.is_key_pressed(KeyboardKey::KEY_S) {
                player.moving = try_move_by(&mut player, Point::DOWN);
            }

            if rl.is_key_pressed(KeyboardKey::KEY_D) {
                player.moving = try_move_by(&mut player, Point::RIGHT);
            }
        }

        let dt = rl.get_frame_time();

        player.update(dt);

        let mut d = rl.begin_drawing(&thread);
        d.clear_background(swatch::BLACK);
        player.draw(&atlas, &mut d, Color::WHITE);
    });
}

fn try_move_by(e: &mut Entity, delta: Point) -> bool {
    let new_pos = e.pos() + delta;
    if new_pos.x < 0 || new_pos.x >= MAP_VIEW_W || new_pos.y < 0 || new_pos.y >= MAP_VIEW_H {
        return false;
    }
    e.offset(to_screen(e.pos() - new_pos));
    e.move_to(new_pos);

    true
}

fn to_screen(p: Point) -> Vector2 {
    (p * CELL_SIZE as i32).into()
}
