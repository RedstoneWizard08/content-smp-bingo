import { sveltekit } from "@sveltejs/kit/vite";
import { defineConfig } from "vite";
import { socketIOPlugin } from "./vite/socket.io";

export default defineConfig({
    plugins: [sveltekit(), socketIOPlugin],

    build: {
        sourcemap: true,
    },

    css: {
        postcss: {
            map: true,
        },
    },

    server: {
        port: 4000,
        strictPort: true,

        hmr: {
            port: 4000,
            clientPort: 443,
            protocol: "wss",
        },
    },
});
