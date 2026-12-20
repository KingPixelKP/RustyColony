mod colony;
mod map;
use std::ops::Add;

use colony::{Colony, Resource};

use macroquad::prelude::*;

use crate::{colony::Building, map::Map};

const TILE: f32 = 32.0;
const TILE_GAP: f32 = 1.0;
const BUILDING_SIZE: f32 = 20.0;

const CURSOR_TILE_OUTLINE_THICKNESS: f32 = 3.0;

const SLOW_CAMERA_SPEED: f32 = 300.0;
const FAST_CAMERA_SPEED: f32 = 600.0;

fn mouse_tile(cam: &Camera2D, map: &Map) -> Option<(usize, usize)> {
    let (fx, fy) = (cam.screen_to_world(mouse_position().into()) / TILE).into();

    if fx < 0.0 || fy < 0.0 {
        return None;
    }

    let (ux, uy) = (fx as usize, fy as usize);

    map.in_bounds(ux, uy).then_some((ux, uy))
}

#[macroquad::main("RustyColony")]
async fn main() {
    rand::srand(macroquad::miniquad::date::now() as u64);

    let map = Map::new(100, 100);
    let mut colony = Colony::new("New Colony 1");

    let mut zoom = 1.0;
    let mut target = vec2(0.0, 0.0);

    loop {
        let delta_time = get_frame_time();
        let camera_speed_multiplier = match is_key_down(KeyCode::LeftShift) {
            false => SLOW_CAMERA_SPEED / zoom,
            true => FAST_CAMERA_SPEED / zoom,
        } * delta_time;
        if is_key_down(KeyCode::W) {
            target += Vec2 {
                x: 0.0,
                y: -camera_speed_multiplier,
            };
        }
        if is_key_down(KeyCode::S) {
            target += Vec2 {
                x: 0.0,
                y: camera_speed_multiplier,
            };
        }
        if is_key_down(KeyCode::A) {
            target += Vec2 {
                x: -camera_speed_multiplier,
                y: 0.0,
            };
        }
        if is_key_down(KeyCode::D) {
            target += Vec2 {
                x: camera_speed_multiplier,
                y: 0.0,
            };
        }
        let (_, wheel) = mouse_wheel();
        //Multiply by zoom itself so that when zoom is small (far, and thus more sensitive) the steps remain equal
        //0.1 is the step size
        if wheel != 0.0 {
            zoom += wheel.signum() * zoom * 0.1;
            zoom = zoom.clamp(0.25, 4.0);
        }

        let cam = Camera2D {
            target: target,
            zoom: vec2(2.0 * zoom / screen_width(), 2.0 * zoom / screen_height()),
            ..Default::default()
        };

        if is_mouse_button_pressed(MouseButton::Left) {
            if let Some(pos) = mouse_tile(&cam, &map) {
                match colony.build(
                    &map,
                    Building::new(
                        format!("Building{}", rand::rand()),
                        Resource::Energy,
                        rand::gen_range(0, 100),
                        pos,
                    ),
                ) {
                    Ok(_) => println!("Built a building at x: {} y: {}", pos.0, pos.1),
                    Err(err) => println!("Failed to build, reason: {:?}", err),
                }
            };
        }

        clear_background(BLACK);
        set_camera(&cam);
        for (x, y, tile) in map.tiles() {
            draw_rectangle(
                x as f32 * TILE,
                y as f32 * TILE,
                TILE - TILE_GAP,
                TILE - TILE_GAP,
                tile.color(),
            );
        }
        for b in colony.buildings() {
            draw_rectangle(
                b.x() as f32 * TILE + (TILE - BUILDING_SIZE) / 2.0,
                b.y() as f32 * TILE + (TILE - BUILDING_SIZE) / 2.0,
                BUILDING_SIZE - TILE_GAP,
                BUILDING_SIZE - TILE_GAP,
                PURPLE,
            );
        }
        if let Some((x, y)) = mouse_tile(&cam, &map) {
            draw_rectangle_lines(
                x as f32 * TILE,
                y as f32 * TILE,
                TILE - TILE_GAP,
                TILE - TILE_GAP,
                CURSOR_TILE_OUTLINE_THICKNESS,
                WHITE,
            );
            if is_mouse_button_pressed(MouseButton::Left) {
                match colony.build(
                    &map,
                    Building::new(
                        format!("Building{}", rand::rand()),
                        Resource::Energy,
                        rand::gen_range(0, 100),
                        (x, y),
                    ),
                ) {
                    Ok(()) => println!("Built a building at x: {} y: {}", x, y),
                    Err(err) => println!("Failed to build, reason: {:?}", err),
                }
            };
            if is_mouse_button_pressed(MouseButton::Right) {
                colony.demolish(x, y);
            };
        }
        set_default_camera();

        draw_text("hello colony", 20.0, 40.0, 32.0, WHITE);

        next_frame().await
    }
}
