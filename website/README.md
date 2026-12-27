# Ossia website

Run these commands from the repository root with Node.js 24 and pnpm.

```sh
pnpm install --frozen-lockfile
pnpm dev:website
pnpm build:website
pnpm preview:website
```

The production build writes a self-contained site to `website/dist`.
Serve that directory with a static file server. Each score URL has its own
`index.html` so direct links and reloads work on GitHub Pages. Building the
website only requires Node.js and the checked-in assets and viewer protocol.

## Navigation

The overview (`/`), use cases (`/cases/`), catalog (`/scores/`), downloads (`/download/`)
and help (`/faq/`) share the header and footer in `partials/`.
Vite inserts them before it resolves assets and marks the current link
with `aria-current="page"`. The download page includes the installation
guide at `/download/#guide`. The overview and download page share the
agent prompt in `partials/setup.html`.

## Languages and indexing

Each page has an English URL and a Simplified Chinese URL under `/zh/`.
Only direct and external visits to `/` select a language automatically.
The homepage uses a saved manual choice from the site or viewer, then
the browser's first language. Chinese visitors go to `/zh/` before
analytics starts. Internal links and all other paths keep their language.
Switching language preserves query parameters and fragments.
Use the `/zh/` addresses when sharing Chinese links.

`seo.mjs` renders translations, social metadata, canonical and alternate
links, and JSON-LD during the build. The production sitemap and robots.txt
are generated from the same page list and published score collection.
Both languages share the score files under `/scores/<slug>/` and audio
under `/audio/`. The viewer replaces the static score summary and first
page preview when it mounts. Score JSON-LD references matching articles via
each guide's `score` field. Case links in the UI go from article to score only.
Register verified sibling editions in `editions` in `seo.mjs` and add confirmed
composer names to `composers` for titles and structured data. Other author
labels remain credits.

## Case articles and support

Register bilingual articles in `guides/catalog.mjs` and link them from
`cases/index.html`. Vite renders both `/cases/<slug>/` and `/zh/cases/<slug>/`.
Use localized dialogue and expandable tool summaries for each round.
Label illustrative calls and check names against the MCP contract.
Set `score` to a published slug to preview the opening system from the
first SVG page and link to the full score in a new tab. Leave it unset for
dialogue-only examples. A final image block marked `result` supplies its
own preview, as in the Für Elise case. Keep figures and the transcript
readable without scripts. Each exchange has a stable fragment link.
Redirects for the `/guides/` paths stay outside the sitemap.

Installation and connection checks live under `/download/#guide`. Link
model settings directly at `/faq/#omr` and `/faq/#audio-transcription`.
Use matching faq.*Question and faq.*Answer translation keys for visible
questions and FAQPage metadata.

## Score collection

Follow the [score publishing guide](../docs/publishing-website-scores.md) to add,
update or remove a score. Refresh the browser after changes. The
development server watches the score directory and refreshes the catalog,
viewer routes and audio banks together.
The catalog and each score have a static entry in each language.
The catalog uses the first engraved page as a preview. The single-score
page loads the React viewer, score data and samples independently of the
marketing pages. Only the audio banks used by published scores ship.

`index.html` links to the score collection.

## Verification

Run `pnpm exec vp test run tests/scripts/website/ tests/scripts/website-*.test.mjs` to verify the
site entries, score links, audio resources, translations and setup guide.
Run `pnpm test:website` with Google Chrome installed to build the website and
exercise the viewer in Playwright. Check both languages and the catalog at
wide and narrow viewport sizes in the production preview.
