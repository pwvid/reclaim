// @ts-check
import { defineConfig } from 'astro/config';
import sitemap from '@astrojs/sitemap';

/**
 * GitHub Pages project site: https://pwvid.github.io/reclaim/
 *
 * SITE_URL and BASE_PATH are overridden by the Pages workflow when the
 * deployment target changes. The defaults keep local builds and previews on the
 * same project path the public site uses.
 */
function siteUrl() {
  return (process.env.SITE_URL ?? 'https://pwvid.github.io').replace(/\/+$/, '');
}

function basePath() {
  const raw = process.env.BASE_PATH ?? '/reclaim';
  if (!raw || raw === '/') return '/';
  return `/${raw.replace(/^\/+|\/+$/g, '')}`;
}

export default defineConfig({
  site: siteUrl(),
  base: basePath(),
  trailingSlash: 'always',
  build: { format: 'directory', inlineStylesheets: 'always' },
  compressHTML: true,
  prefetch: { prefetchAll: false, defaultStrategy: 'hover' },
  integrations: [
    sitemap({
      filter: (page) => !page.includes('/404'),
      i18n: {
        defaultLocale: 'en',
        locales: {
          en: 'en',
          he: 'he',
          ar: 'ar',
          es: 'es',
          fr: 'fr',
          de: 'de',
          ru: 'ru',
        },
      },
    }),
  ],
});
