use crate::cards::CardData;
use anyhow::{anyhow, Result};
use itertools::Itertools;
use rand::{seq::SliceRandom, thread_rng};
use serde::{Deserialize, Serialize};

pub const BINGO_SIZE: usize = 5 * 5;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BingoBoard {
    pub cards: [CardData; BINGO_SIZE],
    pub states: [bool; BINGO_SIZE],
}

impl BingoBoard {
    pub fn randomized(data: impl Into<Vec<CardData>>) -> Result<Self> {
        let data: Vec<CardData> = data.into();

        Ok(Self {
            cards: data
                .choose_multiple(&mut thread_rng(), BINGO_SIZE)
                .cloned()
                .collect_vec()
                .try_into()
                .map_err(|it: Vec<CardData>| {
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
