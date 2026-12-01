import { getPoints } from "./cards";
import { get, writable } from "svelte/store";
import type { BingoBoard, CardData, Message, SentMessage } from "./types";
import type { ReadonlyURL } from "$app/state";
import type { ResolvedPathname } from "$app/types";

export const socket = writable<WebSocket | undefined>();
export const socketOpen = writable<boolean>(false);
export const scores = writable<Record<string, [boolean[], number]>>({});
export const boards = writable<Record<string, CardData[]>>({});
export const board = writable<BingoBoard | undefined>(undefined);
export const errorStore = writable<string | undefined>(undefined);
export const user = writable<string>("unset");

const ERROR_DURATION = 5000;
let errorTimeout: number | undefined;

export const sendSocketData = (data: SentMessage) => {
    get(socket)?.send(JSON.stringify(data));
};

export const updateBoardsAndScores = (data: Record<string, BingoBoard>) => {
    const scoreObj: Record<string, [boolean[], number]> = {};
    const cardObj: Record<string, CardData[]> = {};

    for (const [user, board] of Object.entries(data)) {
        const states2 = [...board.states];

        states2[12] = true;
        scoreObj[user] = [states2, getPoints(states2)];
        cardObj[user] = board.cards;
    }

    scores.set(scoreObj);
    boards.set(cardObj);
};

export const initClient = (
    pageUrl: ReadonlyURL & { readonly pathname: ResolvedPathname | (string & {}) },
) => {
    const proto = pageUrl.protocol.startsWith("https") ? "wss" : "ws";

    const port =
        pageUrl.port != ""
            ? pageUrl.port
            : pageUrl.protocol.startsWith("https")
              ? 443
              : pageUrl.protocol.startsWith("https")
                ? 443
                : 80;

    const url = `${proto}://${pageUrl.hostname}:${port}/api/v1/ws`;

    console.log(`[Bingo Socket] Initiating socket connection at: ${url}`);

    const it = new WebSocket(url);

    socket.set(it);

    it.addEventListener("open", () => {
        console.log("[Bingo Socket] Socket connected!");
        socketOpen.set(true);
    });

    it.addEventListener("message", (ev) => {
        const data: Message = JSON.parse(ev.data);

        switch (data.type) {
            case "Handshake":
                console.log("[Bingo Socket] Handshake received!");
                user.set(data.data);
                sendSocketData({ type: "GetCards" });
                break;
            case "Error":
                console.log("[Bingo Socket] Got an error!");
                errorStore.set(data.data);
                if (errorTimeout) clearTimeout(errorTimeout);
                errorTimeout = setTimeout(() => errorStore.set(undefined), ERROR_DURATION) as any;
                break;
            case "Board":
                console.log("[Bingo Socket] Got the board!");
                board.set(data.data);
                break;
            case "AllData":
                console.log("[Bingo Socket] Got all data!");
                updateBoardsAndScores(data.data);
                break;
            case "LogInRequired":
                console.log("[Bingo Socket] Redirecting to login!");
                location.replace("/auth/login");
                break;
        }
    });

    it.addEventListener("close", (ev) => {
        console.log(`[Bingo Socket] Socket closed: ${ev.reason}`);
        socketOpen.set(false);
    });

    it.addEventListener("error", () => {
        location.replace("/auth/login");
    });
};
