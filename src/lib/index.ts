export const clampString = (str: string, max: number) => {
    if (str.length <= max) return str;

    return str.substring(0, max - 3) + "...";
};

export const unique = <T>(arr: T[]): T[] => {
    const out: T[] = [];

    for (const item of arr) {
        if (!out.includes(item)) {
            out.push(item);
        }
    }

    return out;
};

export const counts = <T extends keyof any>(arr: T[]): Record<T, number> => {
    const data = {} as Record<T, number>;

    for (const item of arr) {
        data[item] = (data[item] ?? 0) + 1;
    }

    return data;
};
