// A tiny text-only colony. No graphics yet: that comes in step 2.

const DEFAULT_POPULATION: u32 = 5;
const WATER_DRANK_PER_DAY: u32 = 1;
const FOOD_EATEN_PER_DAY: u32 = 1;

// An enum is a type that is exactly ONE of a fixed list of options.
// The derive line lets us print it ({:?}), copy it freely, and compare it with ==.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Resource {
    Food,
    Water,
    Ore,
    Energy,
}

enum Event {
    Quiet,
    Meteor { lost_ore: u32 },
    Trader { gives: Resource, amount: u32 },
}

// A struct groups named fields together.
#[derive(Debug)]
struct Building {
    name: String,
    produces: Resource,
    amount_per_day: u32,
}

impl Building {
    // An "associated function" (like a constructor). Called as Building::new(...).
    fn new(name: &str, produces: Resource, amount_per_day: u32) -> Building {
        Building {
            name: name.to_string(),
            produces,
            amount_per_day,
        }
    }
}

// How much of each resource the colony has stored.
#[derive(Debug, Default)]
struct Stockpile {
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
struct Colony {
    name: String,
    day: u32,
    buildings: Vec<Building>, // a growable list
    stock: Stockpile,
    population: u32,
}

impl Colony {
    fn new(name: &str) -> Colony {
        Colony {
            name: name.to_string(),
            day: 0,
            buildings: Vec::new(),
            stock: Stockpile::default(),
            population: DEFAULT_POPULATION,
        }
    }

    // Takes the Building by value: the colony now OWNS it.
    fn build(&mut self, building: Building) {
        println!("Built a {}", building.name);
        self.buildings.push(building);
    }

    // One day passes: every building produces its resource.
    fn tick(&mut self) {
        self.day += 1;
        for building in &self.buildings {
            self.stock.add(building.produces, building.amount_per_day);
        }
        let mut applied = false;
        self.feed_colonists();
        if self.day.is_multiple_of(3) {
            self.apply_event(Event::Trader {
                gives: Resource::Energy,
                amount: rand::random_range(0..100),
            });
            applied = true;
        }
        if self.day.is_multiple_of(5) {
            self.apply_event(Event::Meteor {
                lost_ore: rand::random_range(0..100),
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

    fn report(&self) {
        println!(
            "--- {} | day {} | pop {} | {} buildings ---",
            self.name,
            self.day,
            self.population,
            self.build_count()
        );
        for resource in [
            Resource::Food,
            Resource::Water,
            Resource::Ore,
            Resource::Energy,
        ] {
            println!("{:?}: {}", resource, self.stock.get(resource));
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

    fn demolish(&mut self, index: usize) {
        if index >= self.buildings.len() {
            eprintln!(
                "Attempted to demolish a building in {} but there are {} buildings",
                index,
                self.buildings.len()
            );
            return;
        }
        self.buildings.remove(index);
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
}

fn main() {
    let mut colony = Colony::new("New Hope");

    colony.build(Building::new("Farm", Resource::Food, 3));
    colony.build(Building::new("Water Pump", Resource::Water, 2));
    colony.build(Building::new("Solar Panel", Resource::Energy, 5));
    colony.build(Building::new("Ore Mine", Resource::Ore, 5));

    for _ in 0..15 {
        colony.tick();
        colony.report();
    }
    colony.report();
}
