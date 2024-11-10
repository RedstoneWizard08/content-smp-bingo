export const clampString = (str: string, max: number) => {
    if (str.length <= max) return str;

    return str.substring(0, max - 3) + "...";
};
