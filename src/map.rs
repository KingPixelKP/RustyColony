use std::usize;

use macroquad::{
    color::{BLUE, Color, DARKGREEN, GRAY},
    rand,
    ui::widgets::Group,
};

#[derive(Debug, Clone, Copy)]
pub enum Tile {
    Ground,
    Water,
    Rock,
}

impl Tile {
    pub fn color(self) -> Color {
        match self {
            Tile::Ground => DARKGREEN,
            Tile::Rock => GRAY,
            Tile::Water => BLUE,
        }
    }
}

fn rand_tile() -> Tile {
    match rand::gen_range(0, 100) {
        0..70 => Tile::Ground,
        70..90 => Tile::Water,
        90..100 => Tile::Rock,
        _ => Tile::Ground,
    }
}

#[derive(Debug)]
pub struct Map {
    map: Vec<Tile>,
    width: usize,
    height: usize,
}

impl Map {
    pub fn new(width: usize, height: usize) -> Map {
        let mut vec = Vec::new();
        vec.reserve(width * height);

        for _ in 0..width * height {
            vec.push(rand_tile());
        }

        Map {
            map: vec,
            width: width,
            height: height,
        }
    }

    pub fn in_bounds(&self, x: usize, y: usize) -> bool {
        if y >= self.height || x >= self.width {
            return false;
        }
        true
    }

    pub fn idx(&self, x: usize, y: usize) -> Option<usize> {
        if !self.in_bounds(x, y) {
            return None;
        }
        Some(y * self.width + x)
    }

    pub fn get(&self, x: usize, y: usize) -> Option<Tile> {
        self.idx(x, y).map(|i| self.map[i])
    }

    pub fn get_mut(&mut self, x: usize, y: usize) -> Option<&mut Tile> {
        // let i = self.idx(x, y)?;
        // Some(&mut self.map[i])
        self.idx(x, y).map(|i| &mut self.map[i])
    }

    pub fn tiles(&self) -> impl Iterator<Item = (usize, usize, Tile)> {
        self.map
            .iter()
            .enumerate()
            .map(|(i, &t)| (i % self.width, i / self.width, t))
    }
}
