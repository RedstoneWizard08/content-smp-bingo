export interface CardData {
    name: string;
    free?: boolean;
    id: number;
}

export const availableCards: CardData[] = [
    { name: "Carpenter Brut.", free: true, id: 0 },
    { name: "This isn't a freebird situation, now, is it?", id: 1 },
    { name: "Charter lore expanded", id: 2 },
    { name: "Lux tries to save RAT", id: 3 },
    { name: "Somebody gets charter-banned", id: 4 },
    { name: "Unlikely alliance", id: 5 },
    { name: "Lux & Nox moment", id: 6 },
    { name: "Nox disappears", id: 7 },
    { name: "RAT canonically dies", id: 8 },
    { name: "Some of the less active members show up for the finale", id: 9 },
    { name: "ClownPierce speaks French", id: 10 },
    { name: "Nox fuses back with Lux", id: 11 },
    { name: "Lady el appearance", id: 12 },
    { name: "RAT visits the freebird", id: 13 },
    { name: "Gitaly gets destroyed", id: 14 },
    { name: "Winsweep canonically dies", id: 15 },
    { name: "This video is sponsored by HOYOVERSE (or something else)", id: 16 },
    { name: "Nox dies before RAT", id: 17 },
    { name: "MoriyaShiine lore...", id: 18 },
    { name: "Folly lore", id: 19 },
    { name: "Folly & RAT interaction", id: 20 },
    { name: "French cursing at some point", id: 21 },
    { name: "Mouthpiece :(", id: 22 },
    { name: "Oceana fully disbands", id: 23 },
    { name: "It was all there from the start", id: 24 },
];

export const cardsToStateObject = () => {
    const obj = [];

    for (const item of availableCards) {
        obj[item.id] = false;
    }

    return obj;
};

export const potentialRows = [
    [0, 1, 2, 3, 4],
    [5, 6, 7, 8, 9],
    [10, 11, 12, 13, 14],
    [15, 16, 17, 18, 19],
    [20, 21, 22, 23, 24],
];

export const potentialCols = [
    [0, 5, 10, 15, 20],
    [1, 6, 11, 16, 21],
    [2, 7, 12, 17, 22],
    [3, 8, 13, 18, 23],
    [4, 9, 14, 19, 24],
];

export const potentialDiags = [
    [0, 6, 12, 18, 24],
    [4, 8, 12, 16, 20],
];

export const getPoints = (data: boolean[]) => {
    return (
        potentialRows.filter((needs) => needs.every((v) => data[v])).length +
        potentialCols.filter((needs) => needs.every((v) => data[v])).length +
        potentialDiags.filter((needs) => needs.every((v) => data[v])).length +
        (checkAmogus(data) ? 1 : 0)
    );
};

export const checkAmogus = (data: boolean[]) => {
    const needs = [7, 8, 12, 13, 14, 17, 18, 19, 22, 23];
    return data.every((v, i) => (needs.includes(i) ? v : !v));
};
