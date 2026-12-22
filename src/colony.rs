// A tiny text-only colony. No graphics yet: that comes in step 2.

use std::fmt::write;

use macroquad::prelude::*;

use crate::map::{Map, Tile};

const DEFAULT_POPULATION: u32 = 5;
const WATER_DRANK_PER_DAY: u32 = 1;
const FOOD_EATEN_PER_DAY: u32 = 1;

// An enum is a type that is exactly ONE of a fixed list of options.
// The derive line lets us print it ({:?}), copy it freely, and compare it with ==.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Resource {
    Food,
    Water,
    Ore,
    Energy,
}

const RESOURCES: [Resource; 4] = [
    Resource::Energy,
    Resource::Food,
    Resource::Ore,
    Resource::Water,
];

pub enum Event {
    Quiet,
    Meteor { lost_ore: u32 },
    Trader { gives: Resource, amount: u32 },
}

// A struct groups named fields together.
#[derive(Debug)]
pub struct Building {
    name: String,
    produces: Resource,
    amount_per_day: u32,
    pos: (usize, usize),
}

impl Building {
    // An "associated function" (like a constructor). Called as Building::new(...).
    pub fn new(
        name: impl Into<String>,
        produces: Resource,
        amount_per_day: u32,
        pos: (usize, usize),
    ) -> Building {
        Building {
            name: name.into(),
            produces,
            amount_per_day,
            pos: pos,
        }
    }

    pub fn x(&self) -> usize {
        self.pos.0
    }

    pub fn y(&self) -> usize {
        self.pos.1
    }
}

// How much of each resource the colony has stored.
#[derive(Debug, Default)]
pub struct Stockpile {
    food: u32,
    water: u32,
    ore: u32,
    energy: u32,
}

impl Stockpile {
    // &mut self: this method is allowed to CHANGE the stockpile.
    fn add(&mut self, resource: Resource, amount: u32) {
        match resource {
            Resource::Food => self.food += amount,
            Resource::Water => self.water += amount,
            Resource::Ore => self.ore += amount,
            Resource::Energy => self.energy += amount,
        }
    }

    // &self: this method only READS the stockpile.
    fn get(&self, resource: Resource) -> u32 {
        match resource {
            Resource::Food => self.food,
            Resource::Water => self.water,
            Resource::Ore => self.ore,
            Resource::Energy => self.energy,
        }
    }

    fn remove(&mut self, resource: Resource, amount: u32) {
        match resource {
            Resource::Energy => self.energy = self.energy.saturating_sub(amount),
            Resource::Food => self.food = self.food.saturating_sub(amount),
            Resource::Ore => self.ore = self.ore.saturating_sub(amount),
            Resource::Water => self.water = self.water.saturating_sub(amount),
        }
    }
}

#[derive(Debug)]
pub struct Colony {
    name: String,
    day: u32,
    buildings: Vec<Building>, // a growable list
    stock: Stockpile,
    population: u32,
}

#[derive(Debug)]
pub enum BuildError {
    OutOfBounds,
    BadTile { tile: Tile },
    Occupied,
}

impl Colony {
    pub fn new(name: &str) -> Colony {
        Colony {
            name: name.to_string(),
            day: 0,
            buildings: Vec::new(),
            stock: Stockpile::default(),
            population: DEFAULT_POPULATION,
        }
    }

    /// Takes the Building by value: the colony now OWNS it.
    pub fn build(&mut self, map: &Map, building: Building) -> Result<(), BuildError> {
        match map
            .get(building.x(), building.y())
            .ok_or(BuildError::OutOfBounds)?
        {
            Tile::Ground => (),
            tile => return Err(BuildError::BadTile { tile }),
        }

        if self.build_at(building.x(), building.y()).is_some() {
            return Err(BuildError::Occupied);
        }

        self.buildings.push(building);
        Ok(())
    }

    /// Returns an iterator over the buildings in the Colony
    pub fn buildings(&self) -> impl Iterator<Item = &Building> {
        self.buildings.iter()
    }

    // One day passes: every building produces its resource.
    pub fn tick(&mut self) {
        self.day += 1;
        for building in &self.buildings {
            self.stock.add(building.produces, building.amount_per_day);
        }
        let mut applied = false;
        self.feed_colonists();
        if self.day.is_multiple_of(3) {
            self.apply_event(Event::Trader {
                gives: Resource::Energy,
                amount: rand::gen_range(0, 100),
            });
            applied = true;
        }
        if self.day.is_multiple_of(5) {
            self.apply_event(Event::Meteor {
                lost_ore: rand::gen_range(0, 100),
            });
            applied = true;
        }
        if !applied {
            self.apply_event(Event::Quiet);
        }
    }

    fn build_count(&self) -> usize {
        self.buildings.len()
    }

    pub fn report(&self) {
        draw_text(
            &format!(
                "--- {} | day {} | pop {} | {} buildings ---",
                self.name,
                self.day,
                self.population,
                self.build_count()
            ),
            20.0,
            15.0 * 2.0,
            22.0,
            WHITE,
        );
        for (i, resource) in RESOURCES.into_iter().enumerate() {
            draw_text(
                &format!("{:?}: {}", resource, self.stock.get(resource)),
                20.0,
                i as f32 * 15.0 + 15.0 * 4.0,
                22.0,
                WHITE,
            );
        }
    }

    fn apply_event(&mut self, event: Event) {
        match event {
            Event::Meteor { lost_ore } => {
                println!("A Meteor hit the colony {} ore was lost", lost_ore);
                self.stock.remove(Resource::Ore, lost_ore)
            }
            Event::Quiet => println!("Nothing happened today"),
            Event::Trader { gives, amount } => {
                println!("A trader appeared and gave {} of {:?}", amount, gives);
                self.stock.add(gives, amount);
            }
        }
    }

    fn count_producing(&self, resource: Resource) -> usize {
        self.buildings
            .iter()
            .filter(|x| x.produces == resource)
            .count()
    }

    fn total_producing(&self, resource: Resource) -> u32 {
        self.buildings
            .iter()
            .filter(|x| x.produces == resource)
            .fold(0, |acc, x| acc + x.amount_per_day)
    }

    /// Removes any building in `x`, `y`
    pub fn demolish(&mut self, x: usize, y: usize) -> Option<Building> {
        let i = self.buildings.iter().position(|b| b.pos == (x, y))?;
        Some(self.buildings.swap_remove(i))
    }

    fn feed_colonists(&mut self) {
        let food_eat_today = self.population * FOOD_EATEN_PER_DAY;
        let water_drink_today = self.population * WATER_DRANK_PER_DAY;

        if self.stock.food < food_eat_today {
            println!(
                "Warning: Not enough food, missing {}",
                food_eat_today - self.stock.food
            )
        }
        if self.stock.water < water_drink_today {
            println!(
                "Warning: Not enough water, missing {}",
                water_drink_today - self.stock.water
            )
        }

        self.stock.remove(Resource::Food, food_eat_today);
        self.stock.remove(Resource::Water, water_drink_today);
    }

    /// Returns the building that is at (`x`,`y`) or None if no such building exists
    pub fn build_at(&self, x: usize, y: usize) -> Option<&Building> {
        self.buildings.iter().find(|b| b.pos == (x, y))
    }

    /// Returns an iterator of `Resource`s mapped to their stock
    pub fn stock(&self) -> impl Iterator<Item = (Resource, u32)> {
        RESOURCES.into_iter().map(|r| (r, self.stock.get(r)))
    }
}

impl std::fmt::Display for Colony {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} | day {} | pop {}",
            self.name, self.day, self.population,
        )
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn builds_only_on_ground() {
        let mut colony = Colony::new("Test");
        let mut map = Map::new(10, 5);

        *map.get_mut(2, 2).expect("No tile") = Tile::Rock;
        assert!(matches!(
            colony.build(&map, Building::new("B1", Resource::Energy, 10, (2, 2))),
            Err(BuildError::BadTile { tile: Tile::Rock })
        ));

        *map.get_mut(2, 2).expect("No tile") = Tile::Water;
        assert!(matches!(
            colony.build(&map, Building::new("B1", Resource::Energy, 10, (2, 2))),
            Err(BuildError::BadTile { tile: Tile::Water })
        ));

        *map.get_mut(2, 2).expect("No tile") = Tile::Ground;
        colony
            .build(&map, Building::new("B1", Resource::Energy, 10, (2, 2)))
            .expect("Buildings can be placed on ground");

        assert_eq!(colony.build_count(), 1);
        assert_eq!(colony.buildings().count(), 1)
    }

    #[test]
    fn build_at() {
        let mut colony = Colony::new("Test");
        let mut map = Map::new(10, 5);

        *map.get_mut(2, 2).expect("No tile") = Tile::Ground;
        colony
            .build(&map, Building::new("B1", Resource::Energy, 10, (2, 2)))
            .expect("Buildings can be placed on ground");

        assert_eq!(
            colony.build_at(2, 2).expect("Should have building").name,
            "B1"
        );

        assert!(colony.build_at(3, 3).is_none());
    }

    #[test]
    fn demolish() {
        let mut colony = Colony::new("Test");
        let mut map = Map::new(10, 5);

        *map.get_mut(2, 2).expect("No tile") = Tile::Ground;
        colony
            .build(&map, Building::new("B1", Resource::Energy, 10, (2, 2)))
            .expect("Buildings can be placed on ground");

        assert_eq!(colony.build_count(), 1);

        let b = colony
            .demolish(2, 2)
            .expect("This should return the building");

        assert_eq!(b.name, "B1");

        assert_eq!(colony.build_count(), 0);
        assert!(colony.build_at(2, 2).is_none());

        assert!(colony.demolish(2, 2).is_none());
    }
}
