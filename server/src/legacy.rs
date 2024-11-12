use anyhow::Result;
use itertools::Itertools;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashMap},
    fs,
    path::PathBuf,
};
use uuid::Uuid;

use crate::{
    board::{BingoBoard, BINGO_SIZE},
    cards::{CardRef, AVAIL_CARDS},
    state::AppState,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct LegacyState {
    pub data: HashMap<String, HashMap<usize, bool>>,
    pub shuffles: HashMap<String, Vec<usize>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RawLegacyState {
    pub data: Vec<(String, HashMap<String, bool>)>,
    pub shuffles: Vec<(String, Vec<usize>)>,
}

impl LegacyState {
    pub fn read(path: PathBuf) -> Result<Self> {
        let raw = serde_json::from_str::<RawLegacyState>(&fs::read_to_string(path)?)?;
        let mut me = Self::default();

        for (user, data) in raw.data {
            let data = data.iter().map(|(k, v)| (k.parse().unwrap(), *v)).collect();

            me.data.insert(user, data);
        }

        for (user, data) in raw.shuffles {
            me.shuffles.insert(user, data);
        }

        Ok(me)
    }

    pub fn to_state(self, file_path: PathBuf) -> Result<AppState> {
        let mut boards = HashMap::new();
        let mut users = HashMap::new();

        for (user, data) in self.data {
            let shuffle = self.shuffles.get(&user).cloned().unwrap_or_default();

            let cards: [CardRef; BINGO_SIZE] = shuffle
                .iter()
                .copied()
                .map_into()
                .collect_vec()
                .try_into()
                .map(|v| Ok(v))
                .unwrap_or_else(|_| BingoBoard::randomized(AVAIL_CARDS.clone()).map(|v| v.cards))?;

            let data = data
                .iter()
                .map(|(i, v)| (*i, *v))
                .collect::<BTreeMap<_, _>>();

            let states: [bool; BINGO_SIZE] = data
                .values()
                .copied()
                .collect_vec()
                .try_into()
                .unwrap_or_default();

            let board = BingoBoard { cards, states };
            let uuid = Uuid::new_v4();

            users.insert(user, uuid);
            boards.insert(uuid, board);
        }

        let state = AppState {
            file_path,
            users,
            boards,
        };

        state.save()?;

        Ok(state)
    }

    pub fn read_to_state(path: PathBuf, new_path: PathBuf) -> Result<AppState> {
        Self::read(path)?.to_state(new_path)
    }
}
