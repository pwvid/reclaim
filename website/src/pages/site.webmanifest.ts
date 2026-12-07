import type { APIRoute } from 'astro';
import { withBase } from '../i18n';

/**
 * Generated so the start URL and icon paths follow Astro's configured base on
 * GitHub Pages instead of pointing at the domain root.
 */
export const GET: APIRoute = () => {
  const manifest = {
    name: 'Reclaim',
    short_name: 'Reclaim',
    description: 'Free, open-source deleted file recovery for Windows, macOS and Linux.',
    start_url: withBase('/'),
    display: 'browser',
    background_color: '#f7f4ec',
    theme_color: '#101f4a',
    icons: [
      { src: withBase('/icon-192.png'), sizes: '192x192', type: 'image/png', purpose: 'any maskable' },
      { src: withBase('/icon-512.png'), sizes: '512x512', type: 'image/png', purpose: 'any maskable' },
    ],
  };

  return new Response(JSON.stringify(manifest, null, 2), {
    headers: { 'Content-Type': 'application/manifest+json' },
  });
};
