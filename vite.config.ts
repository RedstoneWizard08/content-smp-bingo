import { sveltekit } from "@sveltejs/kit/vite";
import { defineConfig } from "vite";

export default defineConfig({
    plugins: [sveltekit()],
    clearScreen: false,

    build: {
        sourcemap: true,
    },

    server: {
        port: 4001,
        strictPort: true,
        cors: true,

        hmr: {
            port: 4001,
            clientPort: 443,
            protocol: "wss",
            path: "/vite-hmr",
        },
    },
});
