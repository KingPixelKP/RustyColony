mod colony;
mod map;
use std::ops::Add;

use colony::{Colony, Resource};

use macroquad::prelude::*;

use crate::map::Map;

const TILE: f32 = 32.0;
const TILE_GAP: f32 = 1.0;

const SLOW_CAMERA_SPEED: f32 = 4.0;
const FAST_CAMERA_SPEED: f32 = 8.0;

#[macroquad::main("RustyColony")]
async fn main() {
    rand::srand(macroquad::miniquad::date::now() as u64);

    let map = Map::new(100, 100);

    let mut zoom = 1.0;
    let mut target = vec2(0.0, 0.0);

    loop {
        let camera_speed_multiplier = match is_key_down(KeyCode::LeftShift) {
            false => SLOW_CAMERA_SPEED / zoom,
            true => FAST_CAMERA_SPEED / zoom,
        };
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
        if zoom + wheel * zoom * 0.1 > 0.0 {
            //Multiply by zoom itself so that when zoom is small (far, and thus more sensitive) the steps remain equal
            //0.1 is the step size
            zoom += wheel * zoom * 0.1
        }
        let cam = Camera2D {
            target: target,
            zoom: vec2(2.0 * zoom / screen_width(), 2.0 * zoom / screen_height()),
            ..Default::default()
        };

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
        set_default_camera();

        draw_text("hello colony", 20.0, 40.0, 32.0, WHITE);

        next_frame().await
    }
}
