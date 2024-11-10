import http from "node:http";
import path from "node:path";
import express from "express";
import { injectSocketIO } from "./vite/socket.io.ts";
import { Server } from "socket.io";
import { fileURLToPath } from "node:url";

const main = async () => {
    console.log("[Service] Main called");

    if (!process.env.SVELTE_BASE_DIR)
        process.env.SVELTE_BASE_DIR = path.join(
            path.dirname(fileURLToPath(import.meta.url)),
            "build",
        );

    // const release = process.env.RELEASE == "1";
    const release = true;

    console.log("[Service] Init handler");

    const { handler, init } = await import("./build/handler.js");

    await init();

    console.log("[Service] Init app");

    const app = express();
    const port = process.env.PORT ? parseInt(process.env.PORT) : 4000;
    const host = process.env.HOST || "0.0.0.0";
    const server = http.createServer(app);

    console.log("[Service] Setup socket.io & handler");

    injectSocketIO(new Server(server), release);
    app.use(handler);

    console.log("[Service] Listening");

    server.listen(port, host, 511, () => {
        console.log(`Running on http://localhost:${port}`);
    });
};

main();
