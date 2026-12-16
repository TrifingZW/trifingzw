import { build } from "esbuild";
import { copyFile, mkdir } from "node:fs/promises";
import { resolve } from "node:path";

const outDir = resolve("../public/editor");
await mkdir(outDir, { recursive: true });

await build({
  entryPoints: ["src/index.js"],
  bundle: true,
  minify: true,
  format: "esm",
  target: ["es2020"],
  outfile: resolve(outDir, "markdown-editor.js"),
  legalComments: "eof",
});

await copyFile("src/loader.js", resolve(outDir, "loader.js"));
await copyFile("src/editor.css", resolve(outDir, "markdown-editor.css"));
