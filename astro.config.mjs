// @ts-check
import { defineConfig } from 'astro/config';
import preact from '@astrojs/preact';

// Shiki's github-dark comment color is 3:1 on its background; this one meets WCAG AA (5.3:1).
const COMMENT = '#6A737D';
const COMMENT_AA = '#959DA5';

export default defineConfig({
  site: 'https://ferrisquest.pages.dev',
  integrations: [preact()],
  markdown: {
    shikiConfig: {
      transformers: [
        {
          span(node) {
            const style = node.properties.style;
            if (typeof style === 'string') node.properties.style = style.replaceAll(COMMENT, COMMENT_AA);
          },
        },
      ],
    },
  },
  i18n: {
    locales: ['es', 'en'],
    defaultLocale: 'es',
    routing: { prefixDefaultLocale: true, redirectToDefaultLocale: false },
  },
});
