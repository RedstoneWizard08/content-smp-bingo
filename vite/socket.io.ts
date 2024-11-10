import type { Plugin } from "vite";
import { Server, Socket } from "socket.io";
import fs from "fs";

const fp = "/mnt/vol/rat/data.json";

const getAddress = (socket: Socket) =>
    "x-forwarded-for" in socket.request.headers
        ? (socket.request.headers["x-forwarded-for"] as string)
        : socket.handshake.address;

const shuffleArray = <T>(array: T[]): T[] => {
    for (let i = array.length - 1; i >= 0; i--) {
        const j = Math.floor(Math.random() * (i + 1));
        [array[i], array[j]] = [array[j], array[i]];
    }

    return array;
};

const fromEntries = <K, V>(ents: [K, V][]) => {
    const m: Map<K, V> = new Map();

    for (let i = 0; i < ents.length; i++) {
        const item = ents[i];
        m.set(item[0], item[1]);
    }

    return m;
};

const randomizeCards = (): number[] => {
    const all = [];

    for (let i = 0; i < 24; i++) {
        all.push(i + 1);
    }

    const shuffled = shuffleArray(all);
    const left = shuffled.slice(0, 12);
    const right = shuffled.slice(12);
    const data = [...left, 0, ...right];

    return data;
};

export const injectSocketIO = (io: Server, release = false) => {
    let data: Map<string, Record<number, boolean>> = new Map();
    let shuffles: Map<string, number[]> = new Map();
    const blankObj: Record<number, boolean> = {};

    for (let i = 0; i < 25; i++) {
        blankObj[i] = false;
    }

    if (fs.existsSync(fp)) {
        const raw = JSON.parse(fs.readFileSync(fp, "utf-8"));
        data = fromEntries(raw.data);
        shuffles = fromEntries(raw.shuffles);
    }

    const save = () => {
        fs.writeFileSync(fp, JSON.stringify({ data: [...data.entries()], shuffles: [...shuffles.entries()] }, null, 4));
    };

    const getShuffles = (): Record<string, number[]> => {
        return Object.fromEntries(shuffles.entries());
    };

    const getAll = () => {
        const all: Record<string, Record<number, boolean>> = {};

        for (const [user, cards] of shuffles.entries()) {
            all[user] = cards.map((v) => (v == 0 ? true : data.get(user)?.[v] || false));
        }

        return all;
    };

    const mask = (ip: string) => (release ? "(hidden)" : ip);

    io.on("connection", (socket) => {
        const ip = getAddress(socket);
        let name = "unset";

        console.log(`>> Got connection from ${mask(ip)}`);

        socket.on("name", (user) => {
            name = user;

            if (!data.has(user)) data.set(user, structuredClone(blankObj));
            if (!shuffles.has(user)) shuffles.set(user, randomizeCards());

            io.emit("allData", getAll());
            io.emit("allShuffles", getShuffles());
            
            socket.emit("state", data.get(user));
            socket.emit("shuffled", shuffles.get(user));
            socket.emit("handshake", user);

            console.log(`|>> ${mask(ip)} logged in with username ${user}!`);
            save();
        });

        socket.on("changeName", (user) => {
            if (data.has(user)) {
                socket.emit("error", "Cannot change username to an existing user!");
                return;
            }

            if (data.has(name)) data.set(user, data.get(name)!);
            else data.set(user, structuredClone(blankObj));

            if (shuffles.has(name)) shuffles.set(user, shuffles.get(name)!);
            else shuffles.set(user, randomizeCards());

            data.delete(name);
            shuffles.delete(name);

            name = user;

            io.emit("allData", getAll());
            io.emit("allShuffles", getShuffles());

            socket.emit("state", data.get(user));
            socket.emit("shuffled", shuffles.get(user));
            socket.emit("handshake", user);
            
            save();
        });

        socket.on("shuffle", () => {
            if (shuffles.has(name)) {
                socket.emit("shuffled", shuffles.get(name));
                return;
            }

            shuffles.set(name, randomizeCards());
            socket.emit("shuffled", shuffles.get(name));
            save();
        });

        socket.on("toggle", (id) => {
            const obj = data.get(name) || structuredClone(blankObj);

            obj[id] = !obj[id];
            data.set(name, obj);
            io.emit("allData", getAll());
            socket.emit("state", obj);
            save();
        });

        socket.on("disconnect", () => {
            console.log(`|>> User at ${mask(ip)} (username ${name}) disconnected!`);
        });
    });

    return io;
};

export const socketIOPlugin: Plugin = {
    name: "socket.io",
    configureServer(srv) {
        injectSocketIO(new Server(srv.httpServer!));
    },
};
