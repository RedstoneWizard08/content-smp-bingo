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
        "Carpenter Brut.",
        "This isn't a freebird situation, now, is it?",
        "Charter lore expanded",
        "Lux tries to save RAT",
        "Somebody gets charter-banned",
        "Unlikely alliance",
        "Lux & Nox moment",
        "Nox disappears",
        "RAT canonically dies",
        "Some of the less active members show up for the finale",
        "ClownPierce speaks French",
        "Nox fuses back with Lux",
        "Lady el appearance",
        "RAT visits the freebird",
        "Gitaly gets destroyed",
        "Winsweep canonically dies",
        "This video is sponsored by HOYOVERSE (or something else)",
        "Nox dies before RAT",
        "MoriyaShiine lore...",
        "Folly lore",
        "Folly & RAT interaction",
        "French cursing at some point",
        "Mouthpiece :(",
        "Oceana fully disbands",
        "It was all there from the start",
        "Modding session silliness",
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
