
# VoiceGecko website

The Next.js website builds to static files in `out/`.

- From the repository root, run `pnpm --filter @acme/web dev` to develop.
- Run `pnpm --filter @acme/web build` to export the website.
- The Vercel project uses `apps/web`. Its redirect sends older desktop updater requests to the public GitHub release manifest.
