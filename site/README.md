[Русский](README.ru.md) · [Modivi](../README.md)

# Modivi website

The website is not published yet. Its address will be https://modivi.me/. To preview it, in a local copy of the repository, open [index.html](index.html) in a browser. GitHub’s file viewer shows the HTML source. Keep `site/`, `docs/` and `news/` together. There is no server to start.

[![Modivi desktop preview](assets/home-en.jpg)](index.html)

[What’s new](updates-en.html) · [Guides](guides/en.html) · [First version in development](../news/0.1.0/en.md)

## Maintenance

The site reads its videos, illustrations and Ko-fi button from local files. GitHub and Ko-fi open only when selected. For credits and media licenses, see [the project README](../README.md).

After editing the Markdown guides or bundled news, run `node site/build-pages.cjs` from the repository root with Node.js 24 and `marked` 17 available. This refreshes the English and Russian HTML pages.

`node site/publish.cjs` builds the published site in `_site/`: the pages, the pictures they use from `docs/` and `news/`, `robots.txt` and `sitemap.xml`. It needs Node.js only. It follows every link and button and stops at the first link or picture that leads nowhere. Links to the project’s other files go to GitHub.

`assets/og.jpg` (1200×630) is the picture in link previews, made from `docs/readme/cover-en.webp`.

## Publishing for the first time

The order matters: GitHub asks to add the domain to the repository before its DNS records are created, and the workflow fails until Pages is turned on.

1. **Verify the domain.** In the GitHub account settings (not the repository’s), open **Pages → Add a domain** and enter `modivi.me`. Create the TXT record GitHub shows, press **Verify** and keep the record.
2. **Turn on Pages.** In the repository, open **Settings → Pages**. Under **Build and deployment**, set **Source: GitHub Actions**. Under **Custom domain**, enter `modivi.me` and press **Save**. No `CNAME` file is needed.
3. **Create the DNS records** in Cloudflare, each with **DNS only**. Remove any other A, AAAA or CNAME records for these two names.

   | Type | Name | Value |
   | --- | --- | --- |
   | A | `@` | `185.199.108.153` |
   | A | `@` | `185.199.109.153` |
   | A | `@` | `185.199.110.153` |
   | A | `@` | `185.199.111.153` |
   | AAAA | `@` | `2606:50c0:8000::153` |
   | AAAA | `@` | `2606:50c0:8001::153` |
   | AAAA | `@` | `2606:50c0:8002::153` |
   | AAAA | `@` | `2606:50c0:8003::153` |
   | CNAME | `www` | `reoptima.github.io` |

4. **Publish.** Open **Actions → Website → Run workflow** on the `main` branch.
5. **Turn on HTTPS.** When the DNS check in **Settings → Pages** passes and the certificate is ready, select **Enforce HTTPS**. DNS changes can take up to 24 hours.

The values come from the GitHub documentation: [custom domain](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/managing-a-custom-domain-for-your-github-pages-site), [domain verification](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/verifying-your-custom-domain-for-github-pages).

## After a change

Commit it to `main` and run the **Website** workflow again. Nothing is published on its own.

## After a Modivi release

The buttons download the files of the latest release from GitHub. Until the first one is published, the site says that it is in preparation.

1. Publish the release on GitHub and check that it has `Modivi.exe`, `modivi-linux-x86_64.tar.gz`, `Modivi-macos.dmg`, `Modivi-macos.zip` and `SHA256SUMS.txt`.
2. Write its version in [release.js](release.js): `version:'0.1.0'`. The buttons and the marks in “What’s new” follow this line.
3. Run `node site/build-pages.cjs` and `node site/publish.cjs`, update the release lines in the project README, commit and run the **Website** workflow.
4. Try the download on the published site.
