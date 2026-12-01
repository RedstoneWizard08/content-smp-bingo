/* eslint-disable @typescript-eslint/no-require-imports */

const tailwindcss = require("@tailwindcss/postcss");
const autoprefixer = require("autoprefixer");

const config = {
    map: true,

    plugins: [tailwindcss(), autoprefixer],
};

module.exports = config;
