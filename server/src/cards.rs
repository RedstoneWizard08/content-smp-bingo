use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};

pub const AVAIL_CARDS: Lazy<Vec<CardData>> = Lazy::new(avail_cards_map);

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct CardData {
    pub id: usize,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct CardRef(pub usize);

impl CardRef {
    pub fn of(card: CardData) -> Self {
        Self(card.id)
    }

    pub fn resolve(&self) -> CardData {
        AVAIL_CARDS.iter().find(|c| c.id == self.0).unwrap().clone()
    }
}

impl Into<CardData> for CardRef {
    fn into(self) -> CardData {
        self.resolve()
    }
}

impl From<CardData> for CardRef {
    fn from(value: CardData) -> Self {
        Self::of(value)
    }
}

impl Into<usize> for CardRef {
    fn into(self) -> usize {
        self.0
    }
}

impl From<usize> for CardRef {
    fn from(value: usize) -> Self {
        Self(value)
    }
}

fn avail_cards_map() -> Vec<CardData> {
    let all = [
        "Lux dies of fall damage",
        "Someone runs out of oxygen",
        "Marquise flashback sequence",
        "Someone breaks character to make a joke",
        "Lux tries to save RAT",
        "Unlikely alliance",
        "This video is sponsored by HOYOVERSE (or something else)",
        "French cursing",
        "Modding session tomfoolery",
        "RAT breaks the game",
        "ClownPierce speaks french",
        "Ryan rendering shenanigans",
        "Merch ad",
        "Ichor shortage",
        "La Sirène casette",
        "People get left behind",
        "Fundy steals something",
        "Someone gets locked out of an airlock",
        "Big meeting",
        "Pilot doing tricks with a ship",
        "'This is not Content SMP, why is everyone yelling at me?!'",
        "Ship breaks down",
        "Among us character appearance",
        "New character",
        // free space
        "Someone makes a plan to kill everyone else",
    ];

    let mut data = Vec::new();

    for (i, item) in all.iter().enumerate() {
        data.push(CardData {
            id: i,
            name: item.to_string(),
        });
    }

    data
}
