use crate::{
    colony::Resource,
    map::{Tile, TilePos},
};

pub trait BuildKind: std::fmt::Debug {
    /// Returns the name of this building
    fn name(&self) -> &'static str;
    /// Returns an array of the resources needed to build this building and in which amount
    fn cost(&self) -> &'static [(Resource, u32)];
    /// Returns an array of the resources this building produces per day and in which amount
    fn output(&self) -> &'static [(Resource, u32)];
    /// Returns the amount of `Resource` this building produces
    fn output_off(&self, resource: Resource) -> u32 {
        for (res, am) in self.output() {
            if *res == resource {
                return *am;
            }
        }
        0
    }
    /// Returns an array of the resources this building consumes per day and in which amount
    fn input(&self) -> &'static [(Resource, u32)];
    /// Returns the amount of `Resource` this building consumes
    fn input_off(&self, resource: Resource) -> u32 {
        for (res, am) in self.input() {
            if *res == resource {
                return *am;
            }                                                                                                                                                                                         
        }
        0
    }
    /// Returns the number of days this building takes to build
    fn build_days(&self) -> u32 {
        1
    }
    /// Asks if this building can be built in `tile`
    fn can_build_on(&self, tile: Tile) -> bool {
        tile == Tile::Ground
    }
    // TODO: Add a refund function that by default returns cost * some factor
}

#[derive(Debug)]
pub struct Farm;

impl BuildKind for Farm {
    fn name(&self) -> &'static str {
        "Farm"
    }

    fn cost(&self) -> &'static [(Resource, u32)] {
        &[(Resource::Ore, 10), (Resource::Water, 5)]
    }

    fn output(&self) -> &'static [(Resource, u32)] {
        &[(Resource::Food, 6)]
    }

    fn input(&self) -> &'static [(Resource, u32)] {
        &[(Resource::Water, 1)]
    }

    fn build_days(&self) -> u32 {
        2
    }
}

#[derive(Debug)]
pub struct WaterPump;

impl BuildKind for WaterPump {
    fn name(&self) -> &'static str {
        "WaterPump"
    }

    fn cost(&self) -> &'static [(Resource, u32)] {
        &[(Resource::Ore, 10)]
    }

    fn output(&self) -> &'static [(Resource, u32)] {
        &[(Resource::Water, 8)]
    }

    fn input(&self) -> &'static [(Resource, u32)] {
        &[]
    }

    fn can_build_on(&self, tile: Tile) -> bool {
        tile == Tile::Water
    }
}

#[derive(Debug)]
pub struct OreMine;

impl BuildKind for OreMine {
    fn name(&self) -> &'static str {
        "OreMine"
    }

    fn cost(&self) -> &'static [(Resource, u32)] {
        &[(Resource::Ore, 15), (Resource::Energy, 5)]
    }

    fn output(&self) -> &'static [(Resource, u32)] {
        &[(Resource::Ore, 5)]
    }

    fn input(&self) -> &'static [(Resource, u32)] {
        &[(Resource::Energy, 2)]
    }

    fn build_days(&self) -> u32 {
        3
    }

    fn can_build_on(&self, tile: Tile) -> bool {
        tile == Tile::Rock
    }
}

#[derive(Debug)]
pub struct SolarPanel;

impl BuildKind for SolarPanel {
    fn name(&self) -> &'static str {
        "SolarPanel"
    }

    fn cost(&self) -> &'static [(Resource, u32)] {
        &[(Resource::Ore, 20)]
    }

    fn output(&self) -> &'static [(Resource, u32)] {
        &[(Resource::Energy, 5)]
    }

    fn input(&self) -> &'static [(Resource, u32)] {
        &[]
    }
}

/// Array of all the available `BuildKind`s
pub const BUILD_KIND_CATALOG: [&dyn BuildKind; 4] = [&Farm, &WaterPump, &OreMine, &SolarPanel];

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BuildingState {
    UnderConstruction { days_left: u32 },
    Active,
}

// A struct groups named fields together.
#[derive(Debug)]
pub struct Building {
    pub pos: TilePos,
    pub kind: &'static dyn BuildKind,
    pub state: BuildingState,
}

impl Building {
    // An "associated function" (like a constructor). Called as Building::new(...).
    pub fn new(kind: &'static dyn BuildKind, pos: TilePos) -> Building {
        Building {
            pos,
            kind,
            state: BuildingState::UnderConstruction {
                days_left: kind.build_days(),
            },
        }
    }

    pub fn tick(&mut self) -> Option<&[(Resource, u32)]> {
        match self.state {
            BuildingState::UnderConstruction { mut days_left } => {
                days_left = days_left.saturating_sub(1);
                if days_left == 0 {
                    self.state = BuildingState::Active;
                } else {
                    self.state = BuildingState::UnderConstruction { days_left }
                }
                None
            }
            BuildingState::Active => Some(self.kind.output()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ore_mine_build_only_rock() {
        assert!(OreMine.can_build_on(Tile::Rock));
        assert!(!OreMine.can_build_on(Tile::Ground));
        assert!(!OreMine.can_build_on(Tile::Water));
    }

    #[test]
    fn water_pump_build_only_water() {
        assert!(!WaterPump.can_build_on(Tile::Rock));
        assert!(!WaterPump.can_build_on(Tile::Ground));
        assert!(WaterPump.can_build_on(Tile::Water));
    }

    #[test]
    fn farm_build_only_ground() {
        assert!(!Farm.can_build_on(Tile::Rock));
        assert!(Farm.can_build_on(Tile::Ground));
        assert!(!Farm.can_build_on(Tile::Water));
    }

    #[test]
    fn ore_mine_build_time() {
        let mut building = Building::new(&OreMine, (2, 2).into());
        assert!(building.tick().is_none());
        assert!(building.tick().is_none());
        assert!(building.tick().is_none());
        assert_eq!(
            building.tick().expect("This should have worked"),
            OreMine.output()
        );
    }
}
