import { defineCollection } from 'astro:content';
import { glob } from 'astro/loaders';

// The repository's docs/ directory is the single source of truth: it stays
// plain Markdown so it reads on GitHub, and the site renders the same files.
const docs = defineCollection({
  loader: glob({
    pattern: '*.md',
    base: new URL('../../docs/', import.meta.url),
    generateId: ({ entry }) =>
      entry === 'README.md' ? 'start' : entry.replace(/\.md$/, '').toLowerCase(),
  }),
});

export const collections = { docs };
