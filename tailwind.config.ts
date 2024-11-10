import type { Config } from "tailwindcss";
import forms from "@tailwindcss/forms";

export default {
    content: ["./src/**/*.{html,js,svelte,ts}"],
    darkMode: "selector",

    theme: {
        extend: {
            fontFamily: {
                ubuntu: "Ubuntu",
            },
        },
    },

    plugins: [forms],
} satisfies Config;
