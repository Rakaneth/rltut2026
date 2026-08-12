use sola_raylib::prelude::*;

mod atlas;
use atlas::Atlas;

use crate::{
    atlas::CELL_SIZE,
    entity::Entity,
    gamemap::map::{GameMap, Tile, arena},
};

mod entity;
mod gamemap;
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
    let cur_map = arena(MAP_VIEW_W, MAP_VIEW_H);
    let wall_frame: usize = 11;
    let floor_frame: usize = 12;

    game_loop::run(rl, thread, 60, move |rl, thread| {
        if rl.is_key_pressed(KeyboardKey::KEY_Q) {
            rl.request_quit();
        }

        if !player.moving {
            let mut dir = Point::ZERO;
            if rl.is_key_pressed(KeyboardKey::KEY_W) {
                dir = Point::UP;
            }

            if rl.is_key_pressed(KeyboardKey::KEY_A) {
                dir = Point::LEFT;
            }

            if rl.is_key_pressed(KeyboardKey::KEY_S) {
                dir = Point::DOWN;
            }

            if rl.is_key_pressed(KeyboardKey::KEY_D) {
                dir = Point::RIGHT;
            }

            if dir != Point::ZERO {
                player.moving = try_move_by(&mut player, &cur_map, dir);
            }
        }

        let dt = rl.get_frame_time();

        player.update(dt);

        let mut d = rl.begin_drawing(&thread);
        d.clear_background(swatch::BLACK);
        for y in 0..MAP_VIEW_H {
            for x in 0..MAP_VIEW_W {
                let pt = (x, y).into();
                let t = cur_map.get_tile(pt);
                let frame = match t {
                    Tile::None => continue,
                    Tile::Wall => wall_frame,
                    Tile::Floor => floor_frame,
                };
                let s = to_screen(pt);
                atlas.draw_frame(&mut d, frame, s, Color::WHITE);
            }
        }
        player.draw(&atlas, &mut d, Color::WHITE);
    });
}

fn try_move_by(e: &mut Entity, cur_map: &GameMap, delta: Point) -> bool {
    let new_pos = e.pos() + delta;
    if !cur_map.walk(new_pos) {
        return false;
    }
    e.offset(to_screen(e.pos() - new_pos));
    e.move_to(new_pos);

    true
}

fn to_screen(p: Point) -> Vector2 {
    (p * CELL_SIZE as i32).into()
}
