use hecs::{Entity, EntityBuilder, With, Without, World};
use sola_raylib::prelude::*;

mod atlas;
mod components;
mod gamemap;
mod swatch;
mod util;

use crate::{
    atlas::{Atlas, CELL_SIZE},
    gamemap::map::{GameMap, Tile, arena},
    util::{constants::*, math::lerp_vector, point::Point},
};

use crate::components::*;

fn main() {
    let scr_w = MAP_VIEW_W * CELL_SIZE as i32;
    let scr_h = MAP_VIEW_H * CELL_SIZE as i32;
    let (mut rl, thread) = sola_raylib::init()
        .highdpi()
        .title("Orcs 'n Goblins")
        .size(scr_w, scr_h)
        .build();

    let mut world = World::new();
    let atlas = Atlas::new("assets/orcs_n_goblins.png", 16, 2, &mut rl, &thread);
    let cur_map = arena(MAP_W, MAP_H);
    let (player, start_pos) = initial_entities_system(&mut world, &cur_map);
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

        input_system(&mut world, player, rl);

        let dt = rl.get_frame_time();
        try_move_system(&mut world, &cur_map);
        clear_map_moves_system(&mut world);
        update_moving_entities_system(&mut world, dt);

        let player_map_pos = world.get::<&MapPosition>(player).unwrap().0;
        let player_offset = world.get::<&Appearance>(player).unwrap().offset;
        let player_real_pos = to_screen(player_map_pos) + player_offset;
        //player.screen_pos();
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

                draw_dead_entity_system(&mut world, &atlas, &mut dd);
                draw_entity_system(&mut world, &atlas, &mut dd);

                let mouse_color = if mouse_map == player_map_pos {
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

fn to_screen(p: Point) -> Vector2 {
    (p * CELL_SIZE as i32).into()
}

fn to_map(rl: &mut RaylibHandle, v: Vector2, cam: &Camera2D) -> Point {
    let raw_vec = rl.get_screen_to_world2D(v, cam) / CELL_SIZE;
    raw_vec.into()
}

fn initial_entities_system(world: &mut World, cur_map: &GameMap) -> (Entity, Point) {
    let p_start_pos = cur_map.random_floor();
    let mut used_positions: Vec<Point> = vec![p_start_pos];

    let player = world.spawn(
        EntityBuilder::new()
            .add(Appearance {
                frame: 1,
                dead_frame: 2,
                ..Default::default()
            })
            .add(Creature {
                cur_hp: 10,
                max_hp: 10,
                mat: 2,
                mdf: 2,
                ..Default::default()
            })
            .add(Player)
            .add(Mobile)
            .add(MapPosition(p_start_pos))
            .build(),
    );

    let gobbos = (0..10).map(|_| {
        let mut pos = cur_map.random_floor();
        while used_positions.contains(&pos) {
            pos = cur_map.random_floor();
        }
        used_positions.push(pos);
        let app = Appearance {
            frame: 7,
            dead_frame: 8,
            ..Default::default()
        };
        let stats = Creature {
            cur_hp: 8,
            max_hp: 8,
            ..Default::default()
        };

        (MapPosition(pos), app, stats, Mobile)
    });
    world.spawn_batch(gobbos);

    let orcs = (0..5).map(|_| {
        let mut pos = cur_map.random_floor();
        while used_positions.contains(&pos) {
            pos = cur_map.random_floor();
        }
        used_positions.push(pos);
        let app = Appearance {
            frame: 5,
            dead_frame: 6,
            ..Default::default()
        };
        let stats = Creature {
            atk: 2,
            dfp: 2,
            cur_hp: 15,
            max_hp: 15,
            ..Default::default()
        };

        (MapPosition(pos), app, stats, Mobile)
    });
    world.spawn_batch(orcs);

    (player, p_start_pos)
}

fn input_system(world: &mut World, player: Entity, rl: &mut RaylibHandle) {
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

    if rl.is_key_pressed(KeyboardKey::KEY_SPACE) {
        world.insert_one(player, Dead).unwrap();
    }

    if dir != Point::ZERO {
        world.insert_one(player, MapMove(dir)).unwrap();
    }
}

fn try_move_system(world: &mut World, cur_map: &GameMap) {
    let to_move = world
        .query::<(Entity, &MapPosition, &MapMove)>()
        .without::<(&Moving, &Dead)>()
        .iter()
        .map(|(e, pos, delta)| (e, pos.0, delta.0))
        .collect::<Vec<_>>();

    for (e, start_pos, delta) in to_move {
        let new_pos = start_pos + delta;
        if !cur_map.walk(new_pos) {
            continue;
        }
        if let Some(m) = get_mobile_at(world, new_pos) {
            //TODO: interact
            interact(world, e, m);
            continue;
        }
        if let Ok(mut app) = world.get::<&mut Appearance>(e) {
            let off = to_screen(start_pos - new_pos);
            app.offset = off;
            app.offset_start = off;
        }
        if let Ok(mut pos) = world.get::<&mut MapPosition>(e) {
            pos.0 = new_pos;
        }
        world.insert_one(e, Moving { move_t: 0. }).unwrap();
    }
}

fn clear_map_moves_system(world: &mut World) {
    let entities = world
        .query::<With<Entity, &MapMove>>()
        .iter()
        .map(|e| e)
        .collect::<Vec<_>>();

    for e in entities {
        world.remove_one::<MapMove>(e).unwrap();
    }
}

fn update_moving_entities_system(world: &mut World, dt: f32) {
    let mut done: Vec<Entity> = Vec::new();
    world
        .query::<(Entity, &mut Appearance, &mut Moving)>()
        .iter()
        .for_each(|(e, app, moving)| {
            moving.move_t += dt;
            let t = (moving.move_t / MOVE_DURATION).min(1.0);
            app.offset = lerp_vector(app.offset_start, Vector2::zero(), t);
            if t == 1.0 {
                done.push(e);
            }
        });
    for ed in done {
        world.remove_one::<Moving>(ed).unwrap();
        let mut r = world.get::<&mut Appearance>(ed).unwrap();
        r.offset_start = Vector2::zero();
        r.offset = Vector2::zero();
    }
}

fn draw_entity_system(world: &mut World, atlas: &Atlas, dd: &mut RaylibDrawHandle) {
    world
        .query::<(&Appearance, &MapPosition)>()
        .without::<&Dead>()
        .iter()
        .for_each(|(app, pos)| {
            let v = to_screen(pos.0);
            atlas.draw_frame(dd, app.frame, v + app.offset, app.tint);
        });
}

fn draw_dead_entity_system(world: &mut World, atlas: &Atlas, dd: &mut RaylibDrawHandle) {
    world
        .query::<(&Appearance, &MapPosition)>()
        .with::<&Dead>()
        .iter()
        .for_each(|(app, pos)| {
            let v = to_screen(pos.0);
            atlas.draw_frame(dd, app.dead_frame, v + app.offset, app.tint);
        });
}

fn get_entities_at(world: &mut World, pos: Point) -> Vec<Entity> {
    world
        .query::<(Entity, &MapPosition)>()
        .without::<&Dead>()
        .iter()
        .filter(|(_, p)| p.0 == pos)
        .map(|(e, _)| e)
        .collect::<Vec<_>>()
}

fn get_mobile_at(world: &mut World, pos: Point) -> Option<Entity> {
    world
        .query::<(Entity, &MapPosition)>()
        .with::<&Mobile>()
        .without::<&Dead>()
        .iter()
        .find(|(_, p)| p.0 == pos)
        .map(|(e, _)| e)
}

fn interact(world: &mut World, a: Entity, b: Entity) {
    world.insert_one(b, Dead).unwrap();
}
