use sola_raylib::prelude::*;
use std::fmt::Write;

mod atlas;
mod entity;
mod gamemap;
mod swatch;
mod util;

use crate::{
    atlas::{Atlas, CELL_SIZE},
    entity::{Entity, EntityType},
    gamemap::map::{GameMap, Tile, arena},
    util::constants::*,
    util::point::Point,
};

fn main() {
    let scr_w = MAP_VIEW_W * CELL_SIZE as i32;
    let scr_h = MAP_VIEW_H * CELL_SIZE as i32;
    let (mut rl, thread) = sola_raylib::init()
        .highdpi()
        .title("Orcs 'n Goblins")
        .size(scr_w, scr_h)
        .build();

    let atlas = Atlas::new("assets/orcs_n_goblins.png", 16, 2, &mut rl, &thread);
    let cur_map = arena(MAP_W, MAP_H);
    let start_pos = cur_map.random_floor();
    let mut player = Entity::new(
        "Player",
        1,
        start_pos,
        EntityType::Creature {
            cur_hp: 10,
            max_hp: 10,
            atk: 1,
            dfp: 1,
            mat: 2,
            mdf: 2,
            dead_frame: 2,
        },
    );
    let wall_frame: usize = 11;
    let floor_frame: usize = 12;
    let mut cam = Camera2D {
        target: to_screen(start_pos),
        offset: Vector2 {
            x: (scr_w / 2) as f32,
            y: (scr_h / 2) as f32,
        },
        zoom: 1.0,
        rotation: 0.0,
    };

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

            if rl.is_key_pressed(KeyboardKey::KEY_SPACE) {}

            if dir != Point::ZERO {
                player.moving = try_move_by(&mut player, &cur_map, dir);
            }
        }

        let dt = rl.get_frame_time();

        player.update(dt);
        let player_real_pos = player.screen_pos();
        cam.target.x = player_real_pos
            .x
            .clamp(cam.offset.x, MAP_W as f32 * CELL_SIZE - cam.offset.x);

        cam.target.y = player_real_pos
            .y
            .clamp(cam.offset.y, MAP_H as f32 * CELL_SIZE - cam.offset.y);

        let mouse_pos = rl.get_mouse_position();
        let mouse_map = to_map(rl, mouse_pos, &cam);
        let mouse_world_raw = rl.get_screen_to_world2D(mouse_pos, cam);
        let mouse_world = Vector2 {
            x: (mouse_world_raw.x / CELL_SIZE).floor() * CELL_SIZE,
            y: (mouse_world_raw.y / CELL_SIZE).floor() * CELL_SIZE,
        };

        let select_rect = Rectangle {
            x: mouse_world.x,
            y: mouse_world.y,
            width: CELL_SIZE,
            height: CELL_SIZE,
        };

        rl.draw(&thread, |mut d| {
            d.clear_background(swatch::BLACK);
            d.draw_mode2D(cam, |mut dd, _cam| {
                for y in 0..MAP_H {
                    for x in 0..MAP_W {
                        let pt = (x, y).into();
                        let t = cur_map.get_tile(pt);
                        let frame = match t {
                            Tile::None => continue,
                            Tile::Wall => wall_frame,
                            Tile::Floor => floor_frame,
                        };
                        let s = to_screen(pt);
                        atlas.draw_frame(&mut dd, frame, s, Color::WHITE);
                    }
                }

                player.draw(&atlas, &mut dd, Color::WHITE);

                let mouse_color = if mouse_map == player.pos() {
                    Color::BLUE
                } else {
                    Color::WHITE
                };
                dd.draw_rectangle_lines_ex(select_rect, 2.0, mouse_color);
            });
            d.draw_fps(0, scr_h - 24);
        });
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

fn to_map(rl: &mut RaylibHandle, v: Vector2, cam: &Camera2D) -> Point {
    let raw_vec = rl.get_screen_to_world2D(v, cam) / CELL_SIZE;
    raw_vec.into()
}
