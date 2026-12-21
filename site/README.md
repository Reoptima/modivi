[Русский](README.ru.md) · [Modivi](../README.md)

# Modivi website

The website is available as a local preview. In a local copy of the repository, open [index.html](index.html) in a browser. GitHub’s file viewer shows the HTML source. Keep `site/`, `docs/` and `news/` together. There is no server to start.

[![Modivi desktop preview](assets/home-en.jpg)](index.html)

[What’s new](updates-en.html) · [Guides](guides/en.html) · [First version in development](../news/0.1.0/en.md)

## Maintenance

The site reads its videos, illustrations and Ko-fi button from local files. GitHub and Ko-fi open only when selected. For credits and media licenses, see [the project README](../README.md).

After editing the Markdown guides or bundled news, run `node site/build-pages.cjs` from the repository root with Node.js 24 and `marked` available. This refreshes the English and Russian HTML pages. When publishing a version, remove it from the draft list in the generator, update the site and README release labels and verify the actual downloads. The site has no public URL configured yet.
