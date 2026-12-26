mod building;
mod colony;
mod map;
mod save;

use std::path::Path;

use colony::Colony;

use macroquad::prelude::*;

use crate::building::{BUILD_KIND_CATALOG, Building, BuildingState};
use crate::map::{Map, TilePos};
use crate::save::{Game, SaveError};

const TILE: f32 = 32.0;
const TILE_GAP: f32 = 1.0;
const BUILDING_SIZE: f32 = 20.0;

const CURSOR_TILE_OUTLINE_THICKNESS: f32 = 3.0;

const SLOW_CAMERA_SPEED: f32 = 300.0;
const FAST_CAMERA_SPEED: f32 = 600.0;

const FONT_SIZE: f32 = 22.0;
const LINE_HEIGHT: f32 = FONT_SIZE + 1.0;

const DAY_DURATION_SECONDS: f32 = 1.0;

const COLONY_INFO_LINE: f32 = 1.0;
const COLONY_STOCK_LINE_START: f32 = COLONY_INFO_LINE + 1.0;

const STATUS_LINE: f32 = 8.0;

const TEXT_LEFT_PAD: f32 = 20.0;

const SAVE_PATH: &str = "game.json";

fn tile_to_world(pos: &TilePos) -> Vec2 {
    Vec2 {
        x: pos.x as f32 * TILE,
        y: pos.y as f32 * TILE,
    }
}

fn worl_to_tile(vec: &Vec2) -> Option<TilePos> {
    if vec.x < 0.0 || vec.y < 0.0 {
        return None;
    }

    let (fx, fy) = (vec.x / TILE, vec.y / TILE);

    Some((fx as usize, fy as usize).into())
}

fn mouse_tile(cam: &Camera2D, map: &Map) -> Option<TilePos> {
    let pos = worl_to_tile(&cam.screen_to_world(mouse_position().into()))?;

    map.in_bounds(pos).then_some(pos)
}

fn draw_colony_info(colony: &Colony) {
    draw_text(
        format!("{}", colony),
        TEXT_LEFT_PAD,
        LINE_HEIGHT * COLONY_INFO_LINE,
        FONT_SIZE,
        WHITE,
    );
}

fn draw_string_list(vec: Vec<&str>) {
    for (i, string) in vec.iter().enumerate() {
        draw_text(
            string,
            TEXT_LEFT_PAD * 20.0,
            i as f32 * LINE_HEIGHT + LINE_HEIGHT * COLONY_STOCK_LINE_START,
            FONT_SIZE,
            WHITE,
        );
    }
}
fn draw_selectable_string_list(vec: &[&str], selected: usize) {
    for (i, string) in vec.iter().enumerate() {
        draw_text(
            string,
            TEXT_LEFT_PAD * 20.0,
            i as f32 * LINE_HEIGHT + LINE_HEIGHT * COLONY_STOCK_LINE_START,
            FONT_SIZE,
            if selected == i { RED } else { WHITE },
        );
    }
}

fn draw_colony_stock(colony: &Colony) {
    for (i, (resource, stock)) in colony.stock().enumerate() {
        draw_text(
            format!("{:?}: {}", resource, stock),
            TEXT_LEFT_PAD,
            i as f32 * LINE_HEIGHT + LINE_HEIGHT * COLONY_STOCK_LINE_START,
            FONT_SIZE,
            WHITE,
        );
    }
}

#[macroquad::main("RustyColony")]
async fn main() {
    rand::srand(macroquad::miniquad::date::now() as u64);

    let mut status = String::new();

    let mut game = match Game::load(Path::new(SAVE_PATH)) {
        Ok(game) => game,
        Err(err) => {
            let first_run =
                matches!(&err, SaveError::Io(e) if e.kind() == std::io::ErrorKind::NotFound);
            if !first_run {
                eprintln!("Can't load {SAVE_PATH}: {err:?}");
                return;
            }
            Game {
                map: Map::new(100, 100),
                colony: Colony::new("New Colony 1"),
            }
        }
    };

    let mut zoom = 1.0;
    let mut target = vec2(0.0, 0.0);
    let mut timer = 0.0;
    let mut selected = 0;

    let kind_names: Vec<&str> = BUILD_KIND_CATALOG.iter().map(|k| k.name()).collect();

    loop {
        if is_quit_requested() || is_key_pressed(KeyCode::Escape) {
            match game.save(Path::new(SAVE_PATH)) {
                Ok(()) => println!("Game saved"),
                Err(err) => eprintln!("Failed to save game: {:?}", err),
            }
            break;
        }
        let delta_time = get_frame_time();
        timer += delta_time;
        while timer >= DAY_DURATION_SECONDS {
            timer -= DAY_DURATION_SECONDS;
            game.colony.tick();
        }
        let camera_speed_multiplier = if is_key_down(KeyCode::LeftShift) {
            FAST_CAMERA_SPEED / zoom
        } else {
            SLOW_CAMERA_SPEED / zoom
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
        if is_key_down(KeyCode::Key1) {
            selected = 0;
        }
        if is_key_down(KeyCode::Key2) {
            selected = 1;
        }
        if is_key_down(KeyCode::Key3) {
            selected = 2;
        }
        if is_key_down(KeyCode::Key4) {
            selected = 3;
        }
        if is_key_pressed(KeyCode::F5) {
            match game.save(Path::new(SAVE_PATH)) {
                Ok(()) => {
                    status = "Game saved".to_owned();
                    println!("{}", status);
                }
                Err(err) => {
                    status = format!("Failed to save game: {:?}", err);
                    eprintln!("{}", status);
                }
            }
        }
        if is_key_pressed(KeyCode::F9) {
            match Game::load(Path::new(SAVE_PATH)) {
                Ok(loaded) => {
                    game = loaded;
                    timer = 0.0;
                    status = "Game loaded".to_owned();
                    println!("{}", status);
                }
                Err(err) => {
                    status = format!("Failed to load game: {:?}", err);
                    eprintln!("{}", status);
                }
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
            target,
            zoom: vec2(2.0 * zoom / screen_width(), 2.0 * zoom / screen_height()),
            ..Default::default()
        };

        clear_background(BLACK);
        set_camera(&cam);
        for (pos, tile) in game.map.tiles() {
            draw_rectangle(
                pos.x as f32 * TILE,
                pos.y as f32 * TILE,
                TILE - TILE_GAP,
                TILE - TILE_GAP,
                tile.color(),
            );
        }
        for b in game.colony.buildings() {
            draw_rectangle(
                b.pos.x as f32 * TILE + (TILE - BUILDING_SIZE) / 2.0,
                b.pos.y as f32 * TILE + (TILE - BUILDING_SIZE) / 2.0,
                BUILDING_SIZE - TILE_GAP,
                BUILDING_SIZE - TILE_GAP,
                match b.state {
                    BuildingState::Active => PURPLE,
                    _ => DARKGRAY,
                },
            );
        }
        if let Some(pos) = mouse_tile(&cam, &game.map) {
            draw_rectangle_lines(
                pos.x as f32 * TILE,
                pos.y as f32 * TILE,
                TILE - TILE_GAP,
                TILE - TILE_GAP,
                CURSOR_TILE_OUTLINE_THICKNESS,
                WHITE,
            );
            if is_mouse_button_pressed(MouseButton::Left) {
                match game
                    .colony
                    .build(&game.map, Building::new(BUILD_KIND_CATALOG[selected], pos))
                {
                    Ok(()) => println!("Built a {:?} at {:?}", BUILD_KIND_CATALOG[selected], pos),
                    Err(err) => println!("Failed to build at {:?}, reason: {:?}", pos, err),
                }
            };
            if is_mouse_button_pressed(MouseButton::Right) {
                game.colony.demolish(pos);
            };
        }
        set_default_camera();

        draw_text(
            &status,
            TEXT_LEFT_PAD,
            LINE_HEIGHT * STATUS_LINE,
            FONT_SIZE,
            WHITE,
        );
        draw_colony_info(&game.colony);
        draw_colony_stock(&game.colony);
        draw_selectable_string_list(&kind_names, selected);

        next_frame().await
    }
}
