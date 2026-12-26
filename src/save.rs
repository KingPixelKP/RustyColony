use std::fs;

use serde::{Deserialize, Serialize};

use crate::{colony::Colony, map::Map};

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Game {
    pub map: Map,
    pub colony: Colony,
}

#[derive(Debug)]
pub enum SaveError {
    Io(std::io::Error),
    Json(serde_json::Error),
}

impl From<std::io::Error> for SaveError {
    fn from(value: std::io::Error) -> Self {
        SaveError::Io(value)
    }
}

impl From<serde_json::Error> for SaveError {
    fn from(value: serde_json::Error) -> Self {
        SaveError::Json(value)
    }
}

impl Game {
    pub fn to_json(&self) -> Result<String, SaveError> {
        let json = serde_json::to_string(self)?;
        Ok(json)
    }

    pub fn from_json(json: &str) -> Result<Game, SaveError> {
        let game = serde_json::from_str::<Game>(json)?;
        Ok(game)
    }

    pub fn save(&self, file: &std::path::Path) -> Result<(), SaveError> {
        let json = self.to_json()?;
        fs::write(file, json)?;
        Ok(())
    }

    pub fn load(file: &std::path::Path) -> Result<Game, SaveError> {
        let json = fs::read_to_string(file)?;
        Game::from_json(&json)
    }
}

#[cfg(test)]
mod tests {

    use std::path::Path;

    use tempfile::NamedTempFile;

    use super::*;

    #[test]
    fn to_from_json() {
        let game = Game {
            map: Map::new(100, 100),
            colony: Colony::new("New Colony 1"),
        };

        let json = game.to_json().expect("This should work");
        let copy = Game::from_json(&json).expect("This should work");

        assert_eq!(game, copy)
    }

    #[test]
    fn save_load() {
        let file = NamedTempFile::new().expect("Failed to create temp file");

        let game = Game {
            map: Map::new(100, 100),
            colony: Colony::new("New Colony 1"),
        };

        game.save(file.path()).expect("This should work");
        let copy = Game::load(file.path()).expect("This should work");

        assert_eq!(game, copy)
    }

    #[test]
    fn load_fails_on_missing_file() {
        assert!(matches!(
            Game::load(Path::new("nofile.json")),
            Err(SaveError::Io(_))
        ))
    }

    #[test]
    fn load_fails_on_bad_json() {
        let json = r#"{bad : bad}"#;

        assert!(matches!(Game::from_json(json), Err(SaveError::Json(_))))
    }
}
