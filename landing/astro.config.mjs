// @ts-check
import { defineConfig } from 'astro/config';
import tailwindcss from '@tailwindcss/vite';

export default defineConfig({
  site: 'https://markush0f.github.io',
  base: process.env.GITHUB_PAGES ? '/spotuify' : '/',
  vite: {
    plugins: [tailwindcss()],
    server: {
      proxy: {
        '/ws/tui': {
          target: 'ws://127.0.0.1:4322',
          ws: true,
        },
      },
    },
  },
});
