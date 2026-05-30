// Renders every `latex: r#"..."#` found in src/equations/data.rs to a self-
// contained SVG under assets/eq/<fnv1a-hash>.svg, using MathJax (pure JS — no
// TeX install needed). The Rust runtime hashes the same LaTeX with the same
// FNV-1a (see src/equations/eqsvg.rs) to find the file, and build.rs embeds it.
//
// Run from the `tools/` dir:  npm install && npm run gen
//
// Re-run whenever you add or change a `latex:` field. Existing files are kept;
// stale ones (no longer referenced) are reported so you can delete them.

import { readFileSync, writeFileSync, mkdirSync, readdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import { mathjax } from 'mathjax-full/js/mathjax.js';
import { TeX } from 'mathjax-full/js/input/tex.js';
import { SVG } from 'mathjax-full/js/output/svg.js';
import { liteAdaptor } from 'mathjax-full/js/adaptors/liteAdaptor.js';
import { RegisterHTMLHandler } from 'mathjax-full/js/handlers/html.js';
import { AllPackages } from 'mathjax-full/js/input/tex/AllPackages.js';

const HERE = dirname(fileURLToPath(import.meta.url));
const DATA = resolve(HERE, '../src/equations/data.rs');
const OUT = resolve(HERE, '../assets/eq');

// Text colour baked into the SVG (matches the equation-card colour in egui).
const COLOR = '#f0ecff';

// FNV-1a (32-bit) — must match key_for() in src/equations/eqsvg.rs.
function fnv1a(s) {
  let h = 0x811c9dc5 >>> 0;
  for (const b of Buffer.from(s, 'utf8')) {
    h ^= b;
    h = Math.imul(h, 0x01000193) >>> 0;
  }
  return h.toString(16).padStart(8, '0');
}

// Pull out every `latex: r#"..."#` literal. (Empty `latex: ""` fields are skipped.)
function extractLatex(src) {
  const re = /latex:\s*r#"([\s\S]*?)"#/g;
  const out = new Set();
  let m;
  while ((m = re.exec(src)) !== null) {
    if (m[1].length > 0) out.add(m[1]);
  }
  return [...out];
}

const adaptor = liteAdaptor();
RegisterHTMLHandler(adaptor);
const texInput = new TeX({ packages: AllPackages });
const svgOutput = new SVG({ fontCache: 'none' }); // self-contained per file
const doc = mathjax.document('', { InputJax: texInput, OutputJax: svgOutput });

function toSvg(latex) {
  const node = doc.convert(latex, { display: true });
  let svg = adaptor.innerHTML(node); // the <svg>…</svg>

  // Ensure the SVG namespace (liteAdaptor renders in an HTML context).
  if (!/xmlns=/.test(svg)) {
    svg = svg.replace('<svg ', '<svg xmlns="http://www.w3.org/2000/svg" ');
  }
  // Bake the colour in (MathJax uses currentColor, which resvg renders black).
  svg = svg.replaceAll('currentColor', COLOR);
  // Drop the `ex`-unit width/height on the root tag; keep the viewBox so resvg
  // sizes from it (aspect-correct; absolute size doesn't matter, we scale).
  svg = svg.replace(/(<svg\b[^>]*?)\s+width="[^"]*"/, '$1');
  svg = svg.replace(/(<svg\b[^>]*?)\s+height="[^"]*"/, '$1');
  return svg;
}

const src = readFileSync(DATA, 'utf8');
const latexes = extractLatex(src);
mkdirSync(OUT, { recursive: true });

const wanted = new Set();
let written = 0;
for (const latex of latexes) {
  const key = fnv1a(latex);
  wanted.add(key + '.svg');
  writeFileSync(resolve(OUT, key + '.svg'), toSvg(latex), 'utf8');
  written++;
  console.log(`  ${key}.svg  <-  ${latex}`);
}

const stale = readdirSync(OUT).filter((f) => f.endsWith('.svg') && !wanted.has(f));
console.log(`\nRendered ${written} equation(s) to assets/eq/.`);
if (stale.length) {
  console.log(`Stale (no longer referenced), consider deleting: ${stale.join(', ')}`);
}
