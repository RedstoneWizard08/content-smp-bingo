use crate::board::BingoBoard;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, env::current_dir, fs, io::Cursor, path::PathBuf};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppState {
    pub users: HashMap<String, Uuid>,
    pub boards: HashMap<Uuid, BingoBoard>,
}

impl AppState {
    pub fn read(file_path: Option<PathBuf>) -> Result<Self> {
        let file_path = file_path.unwrap_or(current_dir()?.join("bingo_state.bin"));

        if file_path.exists() {
            match pot::from_reader(Cursor::new(fs::read(file_path)?)) {
                Ok(it) => Ok(it),
                Err(err) => {
                    error!("Could not deserialize data, using default (empty) data!");
                    error!("Error: {}", err);
                    Ok(Self::default())
                }
            }
        } else {
            Ok(Self::default())
        }
    }

    pub fn save(&self, file_path: Option<PathBuf>) -> Result<()> {
        let file_path = file_path.unwrap_or(current_dir()?.join("bingo_state.bin"));

        if let Some(parent) = file_path.parent() {
            if !parent.exists() {
                fs::create_dir_all(parent)?;
            }
        }

        fs::write(file_path, pot::to_vec(self)?)?;

        Ok(())
    }
}
