# Reclaim website

The public site for Reclaim: a static [Astro](https://astro.build) site in seven
languages, deployed on GitHub Pages at
`https://pwvid.github.io/reclaim/`.

```sh
cd website
npm install
npm run dev      # http://localhost:4321/reclaim/
npm run build    # static output in dist/
npm run check    # type-check .astro and .ts files
```

The visual direction and the reasons behind it are in
[`../DESIGN.md`](../DESIGN.md). The anti-slop ruleset is a filter on that
direction, not a template.

## Deploying on GitHub Pages

The site is a project site, so it is served from `/reclaim/`, not from the domain
root. `astro.config.mjs` defaults to that base, and every internal link and public
asset goes through `localePath()` or `withBase()` in `src/i18n/index.ts`.

1. The repository owner opens **Settings → Pages** and sets **Source** to
   **GitHub Actions**. This is a one-time setting and needs admin access; a
   collaborator with only push access cannot enable it.
2. The **Website** workflow (`.github/workflows/pages.yml`) builds the site and
   deploys it. It runs on pushes that touch `website/**`, when a release is
   published, when the release workflow dispatches it, or from
   **Actions → Website → Run workflow**.
3. The workflow derives the target from the repository: `SITE_URL` is
   `https://<owner>.github.io` and `BASE_PATH` is `/<repository>`. If the site
   moves, update those two env values in `.github/workflows/pages.yml`. The
   built-in `GITHUB_TOKEN` is passed so the release lookup is not rate-limited.
4. Submit `https://pwvid.github.io/reclaim/sitemap-index.xml` in Google Search
   Console.

There is no Vercel configuration and no deploy hook. GitHub Pages has no server
redirects, so the old `/dl/*`, `/github` and `/releases` short links are retired;
the download page and the repository links are the canonical destinations.

## How download links stay current

- Windows and macOS buttons use GitHub's `/releases/latest/download/<asset>` URLs,
  so they always serve the newest release.
- The Debian package name includes the version. The build reads the latest
  release from the GitHub API. A build newer than 24 hours skips the browser
  check; after that, the page re-checks once per session and updates the `.deb`
  link, the install command and the version labels if a newer release exists.
- Publishing a release dispatches the Website workflow, so the built page catches
  up without a deploy hook.

Asset names must stay in sync with `.github/workflows/release.yml` and
`src/updater.rs`.

## Translations

Copy lives in `src/i18n/<locale>.ts`. TypeScript requires every locale to match
`en.ts`, so a missing string fails `npm run check`. English is served at `/`;
other languages are served at `/<locale>/`. Hebrew and Arabic render right to
left.

To add a language, create its file, register it in `src/i18n/index.ts` and in the
sitemap `i18n.locales` map in `astro.config.mjs`.

## SEO checklist

- One `<h1>` per page, with the main search phrase for each language in the
  title, description and headings.
- `rel=canonical`, `hreflang` for every language plus `x-default`, and a localized
  sitemap with alternates.
- JSON-LD: `SoftwareApplication`, `WebSite`, `FAQPage` (home) and
  `BreadcrumbList` (download).
- Open Graph and Twitter cards (`public/og.png`, 1200×630).
- Static HTML, inlined CSS, AVIF/WebP screenshots with explicit sizes, and only a
  few kilobytes of JavaScript to keep the page light.
