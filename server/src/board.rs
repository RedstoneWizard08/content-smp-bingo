use crate::{
    cards::{CardData, CardRef},
    util::Indices,
};
use anyhow::{anyhow, Result};
use itertools::Itertools;
use rand::{seq::SliceRandom, thread_rng};
use serde::{Deserialize, Serialize};

pub const BINGO_SIZE: usize = 5 * 5;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BingoBoard {
    pub cards: [CardRef; BINGO_SIZE],
    pub states: [bool; BINGO_SIZE],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FullBingoBoard {
    pub cards: [CardData; BINGO_SIZE],
    pub states: [bool; BINGO_SIZE],
}

impl BingoBoard {
    pub fn randomized(data: impl Into<Vec<CardData>>) -> Result<Self> {
        let data: Vec<CardData> = data.into();

        Ok(Self {
            cards: data
                .indices()
                .choose_multiple(&mut thread_rng(), BINGO_SIZE)
                .copied()
                .map_into()
                .collect_vec()
                .try_into()
                .map_err(|it: Vec<_>| {
                    anyhow!(
                        "Could not collect {} cards into a slice of length {}!",
                        it.len(),
                        BINGO_SIZE
                    )
                })?,

            states: [false; BINGO_SIZE],
        })
    }
}

impl From<BingoBoard> for FullBingoBoard {
    fn from(value: BingoBoard) -> Self {
        Self {
            cards: value
                .cards
                .iter()
                .copied()
                .map_into()
                .collect_vec()
                .try_into()
                .unwrap(),

            states: value.states,
        }
    }
}

impl From<FullBingoBoard> for BingoBoard {
    fn from(value: FullBingoBoard) -> Self {
        Self {
            cards: value
                .cards
                .iter()
                .cloned()
                .map_into()
                .collect_vec()
                .try_into()
                .unwrap(),

            states: value.states,
        }
    }
}
