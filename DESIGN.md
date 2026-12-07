# Reclaim website design direction

Reading this as: a product landing page for people who just lost files, in an archival ledger style, dial ENERGY 2 / RHYTHM 3 / MOTION 1.

This file is the direction for `website/`. It is not a template. It gives the site an identity, and the anti-slop rules filter the result.

## Product identity

Reclaim is a careful desktop utility. It reads a drive without writing to it, shows what it finds, and saves the files the visitor chooses to another drive. The site should feel like a trustworthy recovery desk: paper, labels, a clear hand, and no theatrics.

The audience is not only developers. Someone arriving here may be frightened about a lost photo or a work document. The page has to explain the risk first, then the product. Confidence comes from specificity, not from glow, gradients, or invented proof.

## Visual language: the recovery ledger

The page borrows from an archive or a repair log:

- warm paper instead of pure white;
- near-black navy ink;
- a mint marker that marks the safe, read-only path;
- serif display type for document-like authority;
- hairline rules that separate sections like ruled paper;
- monospace only for file names, versions, formats, and sizes;
- a single elevated surface, the real app screenshot, because it is the evidence.

The identity motif is the ruled section line with a short mint segment. It appears at the start of each major section. It is a reading cue, not decoration: it tells the eye where a new part of the argument begins.

The app icon supplies the core colors. Its deep navy and mint arc are the brand, so the site does not use the old generic blue accent. The app's own screenshots keep their native blue controls; that is the product, not the site chrome.

## Palette

Light theme:

| Token | Value | Use |
| --- | --- | --- |
| Paper | `#f7f4ec` | page background |
| Paper 2 | `#efeae0` | quiet bands, code, table fills |
| Card | `#fffdf8` | screenshot frame, raised notes |
| Ink | `#141b2c` | headings and body |
| Ink 2 | `#35415a` | secondary body |
| Muted | `#5b6475` | captions and metadata (5.4:1 on paper) |
| Line | `#d8d2c4` | hairline rules |
| Navy | `#1b3577` | links and focus |
| Navy deep | `#101f4a` | primary text on mint, dark band |
| Mint | `#63e6b8` | primary action and the read-only marker |
| Amber | `#8a5300` | warning text only |
| Amber soft | `#fbf0d8` | warning band |

Dark theme:

| Token | Value | Use |
| --- | --- | --- |
| Paper | `#0e1422` | page background |
| Paper 2 | `#141c2d` | quiet bands |
| Card | `#182238` | screenshot frame |
| Ink | `#f2efe6` | headings and body |
| Ink 2 | `#cdc9bd` | secondary body |
| Muted | `#a6abb8` | captions and metadata (8:1 on paper) |
| Line | `#28324a` | hairline rules |
| Link | `#a9c2ff` | links and focus |
| Mint | `#63e6b8` | primary action and the read-only marker |
| Amber | `#f0b45a` | warning text only |
| Amber soft | `#2a2113` | warning band |

The active palette is navy, mint, and the paper neutrals, plus amber for warnings. That is three core colors and one semantic accent. The mint is used at the key moment only: the primary download action, the read-only marker, and the section rule. It is not spread across every icon and border.

## Typography

- Display: `Iowan Old Style`, `Palatino Linotype`, `Palatino`, `Book Antiqua`, `Georgia`, serif.
  Reason: recovery is about documents and archives. A sturdy serif gives the page the authority of a repair record and separates it from the default sans landing page.
- Body: the system UI sans stack.
  Reason: long explanatory text and seven scripts stay readable, and the page ships no font request.
- Mono: the system monospace stack, for versions, file formats, and checksums only.
  Reason: those values are literal strings the visitor may compare or copy, not a decorative terminal costume.
- Hebrew and Arabic use the sans stack for headings.
  Reason: the available serif fallbacks are weaker for those scripts, and readability outranks the motif.

## Dials

- ENERGY 2. Confident, not loud. One large serif headline, one mint action, and real screenshots. No glow, no gradient, no floating card cloud.
- RHYTHM 3. Sections change composition: asymmetric hero, full-width warning, stepper with screenshot, flagship feature plus list, index table plus screenshot, dark limits band, two-column FAQ, closing note.
- MOTION 1. Hover and focus states, the step highlight, and the lightbox open state only. No scroll reveal, no auto-playing tour, no entrance animations. This keeps the page calm and removes motion that only exists to fill space.

## Section order and reasons

1. **Header.** Solid paper, compact, sticky. The visitor can always reach the download page. No glass, because blur would flatten the header into the page and add nothing.
2. **Hero.** The promise and the evidence. Headline, short lead, one primary download action, a plain "All downloads" link, then the real Sources screenshot. The screenshot is the only elevated surface.
3. **Warning.** The first thing after the hero is the thing a frightened visitor needs: stop writing to the drive. This is not a marketing section, so it gets a full-width amber band and the two real cases from the app's guidance.
4. **How it works.** Four steps, because the product has four steps. A static stepper, not an auto-playing tour. Clicking a step moves the highlight on the real screenshot. The visitor controls the pace.
5. **Features.** Read-only scanning is the trust anchor, so it gets the flagship treatment. The other five features are a compact ruled list. No identical card grid, no generic icon set.
6. **File types.** A recovery index: the real results screenshot beside a definition list of formats. The list is content, so it stays scannable and monospace for the format names.
7. **Limits.** The honest limits are the strongest trust signal after read-only. They get the dark navy band, a change in tone that says "read this before you start."
8. **FAQ.** Seven questions the product actually raises. A quiet two-column layout, native details, no template questions.
9. **Closing.** One last plain statement and the download action. No centered card, no fake urgency.
10. **Footer.** One row for the product and one row for the project, language, licence, and Slint attribution. Not a four-column template.

## What the page deliberately does not use

- No dot grid, blueprint, or graph paper background.
- No uppercase kicker above the headline.
- No pill badge above the H1.
- No blue-purple gradient, radial orb, or glow.
- No glass header.
- No uniform feature card grid with one icon per card.
- No decorative arrow on every link.
- No auto-playing product tour.
- No four-column footer.
- No scroll-reveal animation.
- No invented statistics, testimonials, customer logos, or ratings.
- No "installer under 10 MB" claim. The Windows installer is larger than that, so the copy now says every download is signed.

## Accessibility and performance

- All text meets WCAG AA in both themes. The muted text is 5.4:1 or better on paper.
- Interactive targets are at least 44 by 44 pixels.
- Every control is a native link, button, summary, or details element.
- Focus is visible and uses the navy or mint focus token, never `outline: none`.
- The hero screenshot is an `<img>` in the HTML with `fetchpriority="high"`, explicit dimensions, and no lazy loading.
- Every other image has explicit dimensions and lazy loading.
- Motion stops under `prefers-reduced-motion: reduce`.
- The page ships no web font and no render-blocking third-party script.
- The theme follows the operating system, matching the desktop app. Both light and dark states are designed, and there is no separate in-page toggle to fall out of sync with the app.

## Deployment note

The site is a GitHub Pages project site at `https://pwvid.github.io/reclaim/`. Astro uses `site = https://pwvid.github.io` and `base = /reclaim`. All internal links go through `localePath()` or the `BASE` helper so the project path is never dropped.
