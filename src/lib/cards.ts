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
        potentialRows.filter((needs) => needs.every((v) => data[v] || v == 12)).length +
        potentialCols.filter((needs) => needs.every((v) => data[v] || v == 12)).length +
        potentialDiags.filter((needs) => needs.every((v) => data[v] || v == 12)).length +
        (data.every((it, idx) => it || idx == 12) ? 1 : 0) +
        (checkAmogus(data) ? 1 : 0)
    );
};

export const checkAmogus = (data: boolean[]) => {
    const needs = [7, 8, 12, 13, 14, 17, 18, 19, 22, 23];
    return data.every((v, i) => (needs.includes(i) ? v : !v));
};
