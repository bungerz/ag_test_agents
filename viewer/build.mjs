// Puts the page, the code and the world itself into one file that opens with a double click.
import { build } from 'esbuild';
import { readFileSync, writeFileSync } from 'node:fs';

const made = await build({
  entryPoints: ['src/main.js'], bundle: true, minify: true, write: false, format: 'iife', target: 'es2022', legalComments: 'inline',
  loader: { '.worker.js': 'text', '.wasm': 'binary' },
});
const page = readFileSync('src/index.html', 'utf8').replace('<!--CODE-->', () => `<script>${made.outputFiles[0].text}</script>`);
writeFileSync('nobody-told-them.html', page);
console.log(`viewer/nobody-told-them.html, ${(page.length / 1e6).toFixed(1)} MB`);
