// A tiny text-only colony. No graphics yet: that comes in step 2.

use macroquad::{miniquad::fs::Response, prelude::*};

use crate::{
    building::{BuildKind, Building},
    map::{Map, Tile, TilePos},
};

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

// How much of each resource the colony has stored.
#[derive(Debug)]
pub struct Stockpile {
    food: u32,
    water: u32,
    ore: u32,
    energy: u32,
}

impl Default for Stockpile {
    fn default() -> Self {
        Self {
            food: 50,
            water: 50,
            ore: 50,
            energy: 50,
        }
    }
}

enum StockPileError {
    InsufficientResources { missing: Vec<(Resource, u32)> },
}

impl Stockpile {
    /// Returns the `Stockpile` attribute for the desired `Resource`
    fn slot(&mut self, resource: Resource) -> &mut u32 {
        match resource {
            Resource::Food => &mut self.food,
            Resource::Water => &mut self.water,
            Resource::Ore => &mut self.ore,
            Resource::Energy => &mut self.energy,
        }
    }

    // &mut self: this method is allowed to CHANGE the stockpile.
    fn add(&mut self, resource: Resource, amount: u32) {
        let s = self.slot(resource);
        *s = s.saturating_add(amount)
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

    /// Remove `amount` from `resource`
    fn remove(&mut self, resource: Resource, amount: u32) {
        let s = self.slot(resource);
        *s = s.saturating_sub(amount);
    }

    /// Checks if the `Stockpile` has enough resources to "pay" for `bill`. Will return an error with the missing resources if the `Stockpile` can´t "pay".
    fn pay(&mut self, bill: &[(Resource, u32)]) -> Result<(), StockPileError> {
        let missing: Vec<(Resource, u32)> = bill
            .iter()
            .filter_map(|(resource, needed)| {
                let deficit = needed.saturating_sub(self.get(*resource));
                (deficit > 0).then_some((*resource, deficit))
            })
            .collect();

        if !missing.is_empty() {
            return Err(StockPileError::InsufficientResources { missing });
        }
        bill.iter().for_each(|(r, a)| self.remove(*r, *a));
        Ok(())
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
    InsufficientResources { missing: Vec<(Resource, u32)> },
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
        let tile = map.get(building.pos).ok_or(BuildError::OutOfBounds)?;
        if !building.kind.can_build_on(tile) {
            return Err(BuildError::BadTile { tile });
        }

        if self.build_at(building.pos).is_some() {
            return Err(BuildError::Occupied);
        }

        match self.stock.pay(building.kind.cost()) {
            Ok(_) => Ok(()),
            Err(StockPileError::InsufficientResources { missing }) => {
                Err(BuildError::InsufficientResources { missing })
            }
        }?;

        self.buildings.push(building);
        Ok(())
    }

    /// Returns an iterator over the buildings in the `Colony`
    pub fn buildings(&self) -> impl Iterator<Item = &Building> {
        self.buildings.iter()
    }

    // One day passes: every building produces its resource.
    pub fn tick(&mut self) {
        self.day += 1;
        for building in &mut self.buildings {
            let inputs = building.kind.input();
            if let Some(outputs) = building.tick()
                && self.stock.pay(inputs).is_ok()
            {
                //Only ran if colony can supply building and building is built
                for (resource, amount) in inputs {
                    self.stock.remove(*resource, *amount);
                }
                for (resource, amount) in outputs {
                    self.stock.add(*resource, *amount);
                }
            }
        }
        let mut applied = false;
        self.feed_colonists();
        if self.day.is_multiple_of(3) {
            self.apply_event(Event::Trader {
                gives: RESOURCES[rand::gen_range(0, RESOURCES.len())],
                amount: rand::gen_range(0, 100),
            });
            applied = true;
        }
        if self.day.is_multiple_of(5) {
            self.apply_event(Event::Meteor {
                lost_ore: rand::gen_range(0, 10),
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

    /// Removes any building in `pos`
    pub fn demolish(&mut self, pos: TilePos) -> Option<Building> {
        let i = self.buildings.iter().position(|b| b.pos == pos)?;
        Some(self.buildings.swap_remove(i))
    }

    fn feed_colonists(&mut self) {
        let food_eat_today = self.population * FOOD_EATEN_PER_DAY;
        let water_drink_today = self.population * WATER_DRANK_PER_DAY;

        if self.stock.food < food_eat_today {
            println!(
                "Warning: Not enough food, missing {}",
                food_eat_today - self.stock.food
            );
        }
        if self.stock.water < water_drink_today {
            println!(
                "Warning: Not enough water, missing {}",
                water_drink_today - self.stock.water
            );
        }

        self.stock.remove(Resource::Food, food_eat_today);
        self.stock.remove(Resource::Water, water_drink_today);
    }

    /// Returns the building that is at (`x`,`y`) or None if no such building exists
    pub fn build_at(&self, pos: TilePos) -> Option<&Building> {
        self.buildings.iter().find(|b| b.pos == pos)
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
mod tests {

    use super::*;

    fn full_stocks(colony: &mut Colony) {
        for resource in RESOURCES {
            colony.stock.add(resource, u32::MAX);
        }
    }
    fn zero_stocks(colony: &mut Colony) {
        for resource in RESOURCES {
            *colony.stock.slot(resource) = 0;
        }
    }
    #[derive(Debug)]
    struct TestHut;

    impl BuildKind for TestHut {
        fn name(&self) -> &'static str {
            "TestHut"
        }

        fn cost(&self) -> &'static [(Resource, u32)] {
            &[(Resource::Ore, 10)]
        }

        fn output(&self) -> &'static [(Resource, u32)] {
            &[(Resource::Ore, 10)]
        }

        fn input(&self) -> &'static [(Resource, u32)] {
            &[(Resource::Energy, 10)]
        }
    }

    #[derive(Debug)]
    struct NoInputNoCostTestHut;

    impl BuildKind for NoInputNoCostTestHut {
        fn name(&self) -> &'static str {
            "NoInputTestHut"
        }

        fn cost(&self) -> &'static [(Resource, u32)] {
            &[]
        }

        fn output(&self) -> &'static [(Resource, u32)] {
            &[(Resource::Ore, 10)]
        }

        fn input(&self) -> &'static [(Resource, u32)] {
            &[]
        }
    }

    #[test]
    fn builds_only_on_ground() {
        let mut colony = Colony::new("Test");
        full_stocks(&mut colony);
        let mut map = Map::new(10, 5);

        *map.get_mut(TilePos { x: 2, y: 2 }).expect("No tile") = Tile::Rock;
        assert!(matches!(
            colony.build(&map, Building::new(&TestHut, TilePos { x: 2, y: 2 })),
            Err(BuildError::BadTile { tile: Tile::Rock })
        ));

        *map.get_mut(TilePos { x: 2, y: 2 }).expect("No tile") = Tile::Water;
        assert!(matches!(
            colony.build(&map, Building::new(&TestHut, TilePos { x: 2, y: 2 })),
            Err(BuildError::BadTile { tile: Tile::Water })
        ));

        *map.get_mut(TilePos { x: 2, y: 2 }).expect("No tile") = Tile::Ground;
        colony
            .build(&map, Building::new(&TestHut, TilePos { x: 2, y: 2 }))
            .expect("Buildings can be placed on ground");

        assert_eq!(colony.build_count(), 1);
        assert_eq!(colony.buildings().count(), 1)
    }

    #[test]
    fn build_at() {
        let mut colony = Colony::new("Test");
        full_stocks(&mut colony);
        let mut map = Map::new(10, 5);

        *map.get_mut(TilePos { x: 2, y: 2 }).expect("No tile") = Tile::Ground;
        colony
            .build(&map, Building::new(&TestHut, TilePos { x: 2, y: 2 }))
            .expect("Buildings can be placed on ground");

        assert_eq!(
            colony
                .build_at(TilePos { x: 2, y: 2 })
                .expect("Should have building")
                .kind
                .name(),
            "TestHut"
        );

        assert!(colony.build_at(TilePos { x: 3, y: 3 }).is_none());
    }

    #[test]
    fn demolish() {
        let mut colony = Colony::new("Test");
        full_stocks(&mut colony);
        let mut map = Map::new(10, 5);

        *map.get_mut(TilePos { x: 2, y: 2 }).expect("No tile") = Tile::Ground;
        colony
            .build(&map, Building::new(&TestHut, TilePos { x: 2, y: 2 }))
            .expect("Buildings can be placed on ground");

        assert_eq!(colony.build_count(), 1);

        let b = colony
            .demolish(TilePos { x: 2, y: 2 })
            .expect("This should return the building");

        assert_eq!(b.kind.name(), "TestHut");

        assert_eq!(colony.build_count(), 0);
        assert!(colony.build_at(TilePos { x: 2, y: 2 }).is_none());

        assert!(colony.demolish(TilePos { x: 2, y: 2 }).is_none());
    }

    fn add_building_cost(colony: &mut Colony, kind: &'static dyn BuildKind) {
        for (r, a) in kind.cost() {
            colony.stock.add(*r, *a);
        }
    }
    fn add_building_input(colony: &mut Colony, kind: &'static dyn BuildKind) {
        for (r, a) in kind.input() {
            colony.stock.add(*r, *a);
        }
    }

    #[test]
    fn building_cost_applies() {
        let mut colony = Colony::new("Test");
        let map = Map::fill(10, 5, Tile::Ground);
        zero_stocks(&mut colony);

        assert!(matches!(
            colony.build(&map, Building::new(&TestHut, (2, 2).into())),
            Err(BuildError::InsufficientResources { missing: _ })
        ));

        add_building_cost(&mut colony, &TestHut);

        colony
            .build(&map, Building::new(&TestHut, (2, 2).into()))
            .expect("Expected building to be built with enough resources");

        for (r, _) in TestHut.cost() {
            assert!(colony.stock.get(*r) == 0);
        }
    }

    #[test]
    fn building_output_adds_on_tick() {
        let mut colony = Colony::new("Test");
        let map = Map::fill(10, 5, Tile::Ground);
        zero_stocks(&mut colony);

        add_building_cost(&mut colony, &TestHut);
        add_building_input(&mut colony, &TestHut);

        colony
            .build(&map, Building::new(&TestHut, (2, 2).into()))
            .expect("Expected building to be built with enough resources");

        colony.tick(); //First tick to build the building
        colony.tick();

        for (r, a) in TestHut.output() {
            assert!(colony.stock.get(*r) == *a);
        }
    }

    #[test]
    fn no_input_no_consume() {
        let mut colony = Colony::new("Test");
        let map = Map::fill(10, 5, Tile::Ground);
        zero_stocks(&mut colony);

        colony
            .build(&map, Building::new(&NoInputNoCostTestHut, (2, 2).into()))
            .expect("Expected building to be built with enough resources");

        colony.tick(); //First tick to build the building
        colony.tick();

        for (r, a) in NoInputNoCostTestHut.output() {
            assert!(colony.stock.get(*r) == *a);
        }
    }

    #[test]
    fn build_tick_when_no_inpuy() {
        let mut colony = Colony::new("Test");
        let map = Map::fill(10, 5, Tile::Ground);
        zero_stocks(&mut colony);

        add_building_cost(&mut colony, &TestHut);

        colony
            .build(&map, Building::new(&TestHut, (2, 2).into()))
            .expect("Expected building to be built with enough resources");

        colony.tick(); //First tick to build the building even with no input

        add_building_input(&mut colony, &TestHut);

        colony.tick();
        for (r, a) in TestHut.output() {
            assert!(colony.stock.get(*r) == *a);
        }
    }

    //TODO: build(), can_build_on tests
}
