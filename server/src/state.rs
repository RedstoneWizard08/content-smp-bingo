use crate::board::BingoBoard;
use eyre::Result;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, env::current_dir, fs, io::Cursor, path::PathBuf};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppState {
    #[serde(skip)]
    pub file_path: PathBuf,
    pub users: HashMap<Uuid, String>,
    pub user_names: HashMap<String, String>, // map user ids to usernames
    pub boards: HashMap<String, BingoBoard>,
}

impl AppState {
    pub fn read(file_path: Option<PathBuf>) -> Result<Self> {
        let file_path = file_path.unwrap_or(current_dir()?.join("data/data.pot"));

        if file_path.exists() {
            match pot::from_reader(Cursor::new(fs::read(&file_path)?)) {
                Ok(it) => Ok(AppState { file_path, ..it }),
                Err(err) => {
                    error!("Could not deserialize data, using default (empty) data!");
                    error!("Error: {}", err);
                    Ok(Self::default())
                }
            }
        } else {
            Ok(Self {
                file_path,
                ..Self::default()
            })
        }
    }

    pub fn save(&self) -> Result<()> {
        if let Some(parent) = self.file_path.parent() {
            if !parent.exists() {
                fs::create_dir_all(parent)?;
            }
        }

        fs::write(&self.file_path, pot::to_vec(self)?)?;

        Ok(())
    }
}
