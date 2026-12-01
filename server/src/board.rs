use crate::{
    cards::{CardData, CardRef},
    util::Indices,
};
use eyre::{anyhow, Result};
use itertools::Itertools;
use rand::{rng, seq::IndexedRandom};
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

        let mut cards = data.indices()[..data.len() - 1]
            .sample(&mut rng(), BINGO_SIZE)
            .copied()
            .map_into()
            .collect_vec();

        cards.insert(BINGO_SIZE / 2, data.last().unwrap().clone().into());

        Ok(Self {
            cards: cards.try_into().map_err(|it: Vec<_>| {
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
