import { defineConfig } from 'astro/config';
import mdx from '@astrojs/mdx';
import { satteri } from '@astrojs/markdown-satteri';
import { readFileSync } from 'node:fs';

import rewriteDocLinks from './src/lib/rewrite-doc-links.mjs';

const ond = JSON.parse(
  readFileSync(new URL('../editors/vscode/syntaxes/ond.tmLanguage.json', import.meta.url), 'utf8'),
);

// Project page: https://<owner>.github.io/Ondine/
export default defineConfig({
  site: 'https://YoannDev90.github.io',
  base: '/Ondine',
  trailingSlash: 'always',
  integrations: [mdx()],
  markdown: {
    processor: satteri({ hastPlugins: [rewriteDocLinks] }),
    shikiConfig: { theme: 'vitesse-dark', langs: [ond], wrap: false },
  },
});
