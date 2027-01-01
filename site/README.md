# The documentation site

The site is a thin shell over [`docs/`](../docs). Those Markdown files stay the
single source of truth: they are written for GitHub, and the site renders the
same files through a content collection, so a change to a document is a change
to the site, with nothing to keep in sync.

What the shell adds: a landing page, a navigation sidebar, a table of contents
built from the headings, previous/next links, and syntax highlighting for `ond`
through a TextMate grammar (`src/shiki/ond.tmLanguage.json`).

## Running it

```sh
npm ci
npm run dev      # http://localhost:4321/Ondine/
npm run build    # static output in dist/
npm run preview  # serve the build
```

The site is built with `base: '/Ondine'` because it is served from
`https://yoanndev90.github.io/Ondine/`; `npm run dev` uses the same prefix.

## Adding a page

1. Write `docs/<name>.md` as usual, starting with a `# Title`.
2. Add it to `src/nav.ts` — that list drives the sidebar, the header and the
   landing page's cards.
3. Nothing else: `[...slug].astro` renders every entry of the collection, and a
   page's route is its file name, lowercased (`README.md` is served as `start`).

The link and heading fix-up lives in `src/lib/rewrite-doc-links.mjs`: it turns
`language.md` into `../language/`, drops the document's own `# Title` (the layout
prints it) and wraps tables so a wide one scrolls.

## Deployment

`.github/workflows/pages.yml` builds on every push to `main` that touches
`docs/` or `site/`, and publishes with `actions/deploy-pages`. Enable GitHub
Pages once, with **Source: GitHub Actions**, in the repository settings.
