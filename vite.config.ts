import { sveltekit } from "@sveltejs/kit/vite";
import { defineConfig } from "vite";
import { vitePreprocess } from "@sveltejs/vite-plugin-svelte";
import adapter from "@sveltejs/adapter-static";

export default defineConfig({
    plugins: [
        sveltekit({
            preprocess: vitePreprocess(),
            adapter: adapter({
                fallback: "index.html",
            }),
        }),
    ],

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
            clientPort: 80,
            protocol: "ws",
            path: "/vite-hmr",
        },
    },
});
