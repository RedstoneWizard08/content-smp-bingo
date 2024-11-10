import client, { Socket } from "socket.io-client";
import { availableCards, cardsToStateObject, getPoints, type CardData } from "./cards";
import { writable } from "svelte/store";

export const cardStates = writable(cardsToStateObject());
export const io = writable<Socket>();
export const cards = writable<CardData[]>();
export const scores = writable<Record<string, [boolean[], number]>>({});
export const boards = writable<Record<string, CardData[]>>({});
export const states = writable<Record<string, boolean[]>>({});
export const errorStore = writable<string | undefined>();
export const user = writable<string>("unset");

export const initClient = () => {
    const it = client();

    io.set(it);

    it.on("state", (state) => {
        cardStates.set(state);
        console.log(state);
    });

    it.on("allData", (data: Record<string, boolean[]>) => {
        states.set(data);

        const obj: Record<string, [boolean[], number]> = {};
        const entries = Object.entries(data);

        for (const [k, v] of entries) {
            obj[k] = [v, getPoints(Object.values(v))];
        }

        scores.set(obj);
    });

    it.on("allShuffles", (data: Record<string, number[]>) => {
        const all: Record<string, CardData[]> = {};

        for (const [user, cards] of Object.entries(data)) {
            const items: CardData[] = [];

            for (const id of cards) {
                items.push(availableCards.find((v) => v.id == id)!);
            }

            all[user] = items;
        }

        boards.set(all);
    });

    it.on("error", (err) => {
        errorStore.set(err);
    });

    it.on("shuffled", (data: number[]) => {
        const items: CardData[] = [];

        for (const id of data) {
            items.push(availableCards.find((v) => v.id == id)!);
        }

        cards.set(items);
    });

    it.on("handshake", (data) => {
        user.set(data);
    });
};
