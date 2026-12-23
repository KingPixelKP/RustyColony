use macroquad::{
    color::{BLUE, Color, DARKGREEN, GRAY},
    rand,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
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
        ..70 => Tile::Ground,
        70..90 => Tile::Water,
        90.. => Tile::Rock,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TilePos {
    pub x: usize,
    pub y: usize,
}

impl From<(usize, usize)> for TilePos {
    fn from(value: (usize, usize)) -> Self {
        TilePos {
            x: value.0,
            y: value.1,
        }
    }
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Map {
    map: Vec<Tile>,
    width: usize,
    height: usize,
}

impl Map {
    /// Creates a randomly generated `Map`
    pub fn new(width: usize, height: usize) -> Map {
        let map = (0..width * height).map(|_| rand_tile()).collect();

        Map { map, width, height }
    }

    /// Creates a `Map` filled with `filler`
    pub fn fill(width: usize, height: usize, filler: Tile) -> Map {
        let map = (0..width * height).map(|_| filler).collect();

        Map { map, width, height }
    }

    pub fn in_bounds_tup(&self, x: usize, y: usize) -> bool {
        if y >= self.height || x >= self.width {
            return false;
        }
        true
    }

    pub fn in_bounds(&self, pos: TilePos) -> bool {
        self.in_bounds_tup(pos.x, pos.y)
    }

    pub fn idx(&self, x: usize, y: usize) -> Option<usize> {
        if !self.in_bounds_tup(x, y) {
            return None;
        }
        Some(y * self.width + x)
    }

    pub fn idx_pos(&self, pos: TilePos) -> Option<usize> {
        self.idx(pos.x, pos.y)
    }

    pub fn get(&self, pos: TilePos) -> Option<Tile> {
        self.idx_pos(pos).map(|i| self.map[i])
    }

    pub fn get_mut(&mut self, pos: TilePos) -> Option<&mut Tile> {
        // let i = self.idx(x, y)?;
        // Some(&mut self.map[i])
        self.idx_pos(pos).map(|i| &mut self.map[i])
    }

    pub fn tiles(&self) -> impl Iterator<Item = (TilePos, Tile)> {
        self.map.iter().enumerate().map(|(i, &t)| {
            (
                TilePos {
                    x: i % self.width,
                    y: i / self.width,
                },
                t,
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_bounds() {
        let map = Map::new(10, 5);

        for i in 0..10 {
            for j in 0..5 {
                assert!(map.in_bounds_tup(i, j));
            }
        }

        assert!(!map.in_bounds_tup(100, 100));
        assert!(!map.in_bounds_tup(0, 100));
        assert!(!map.in_bounds_tup(100, 0));
        assert!(!map.in_bounds_tup(1000, 1000));
    }

    #[test]
    fn idx() {
        let map = Map::new(10, 5);

        for i in 0..10 {
            for j in 0..5 {
                let idx = map.idx(i, j).expect("Expected in bounds");
                assert_eq!(idx, j * 10 + i);
            }
        }

        assert!(map.idx(100, 100).is_none());
        assert!(map.idx(100, 0).is_none());
        assert!(map.idx(0, 100).is_none());
        assert!(map.idx(1000, 1000).is_none());
    }

    #[test]
    fn get() {
        let map = Map::new(10, 5);

        for i in 0..10 {
            for j in 0..5 {
                map.get(TilePos { x: i, y: j }).expect("Expected in bounds");
            }
        }

        assert!(map.get(TilePos { x: 100, y: 100 }).is_none());
        assert!(map.get(TilePos { x: 100, y: 0 }).is_none());
        assert!(map.get(TilePos { x: 0, y: 100 }).is_none());
        assert!(map.get(TilePos { x: 1000, y: 1000 }).is_none());
    }

    #[test]
    fn get_mut() {
        let mut map = Map::new(10, 5);

        for i in 0..10 {
            for j in 0..5 {
                map.get_mut(TilePos { x: i, y: j })
                    .expect("Expected in bounds");
            }
        }

        assert!(map.get_mut(TilePos { x: 100, y: 100 }).is_none());
        assert!(map.get_mut(TilePos { x: 100, y: 0 }).is_none());
        assert!(map.get_mut(TilePos { x: 0, y: 100 }).is_none());
        assert!(map.get_mut(TilePos { x: 1000, y: 1000 }).is_none());
    }

    #[test]
    fn tiles() {
        let map = Map::new(10, 5);

        assert_eq!(map.tiles().count(), 10 * 5);
    }

    #[test]
    fn tile_pos_from() {
        {
            let p: (usize, usize) = (0, 0);
            let pos: TilePos = p.into();
            assert_eq!(pos, TilePos { x: 0, y: 0 })
        }
        {
            let p: (usize, usize) = (0, 123);
            let pos: TilePos = p.into();
            assert_eq!(pos, TilePos { x: 0, y: 123 })
        }
        {
            let p: (usize, usize) = (123, 123);
            let pos: TilePos = p.into();
            assert_eq!(pos, TilePos { x: 123, y: 123 })
        }
        {
            let p: (usize, usize) = (123, 222);
            let pos: TilePos = p.into();
            assert_eq!(pos, TilePos { x: 123, y: 222 })
        }
    }

    #[test]
    fn serialize_map() {
        let map = Map::new(10, 22);
        let json = serde_json::to_string(&map).expect("A Map should serialize");
        let loaded: Map = serde_json::from_str(&json).expect("This should work");
        assert_eq!(map, loaded)
    }
}
