import * as fs from "fs/promises";

const content = (await fs.readFile("build/handler.js", "utf-8")).split("\n");
const line = content.indexOf("const dir = path.dirname(fileURLToPath(import.meta.url));");

if (line == -1) {
    console.log("build/handler.js has already been patched! Not adding!");
} else {
    console.log(`Found "dir" declaration at line ${line}!`);

    content[line] = `const dir = process.env.SVELTE_BASE_DIR ? process.env.SVELTE_BASE_DIR : path.dirname(fileURLToPath(import.meta.url));`;
}

const initLine = content.indexOf("await server.init({");

if (initLine == -1) {
    console.log("build/handler.js has already had the init patched! Not adding!");
} else {
    console.log(`Found init call at line ${initLine}!`);

    content[initLine] = `export const init = async () => { await server.init({`;
    content[initLine + 3] = `}); };`;
}

await fs.writeFile("build/handler.js", content.join("\n"));
