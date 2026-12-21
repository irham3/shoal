# Site redesign: references

Viewed on 2026-12-21. Only principles are taken; no palette, font, layout or art is copied.

| Reference | Where | What we take |
|---|---|---|
| "Ocean Blues", aquatic poster | Pinterest | A school seen from above, over huge lettering |
| Barbada fish poster | Pinterest | One repeated fish as the whole composition |
| "Flow with it" by Hemang Raut | Dribbble | Water as the page, with text on calm areas |
| "Ocean Mist" by Rasel Mahmud Shakil | Dribbble | Depth through light instead of panels |
| "Chart the rocks before you sail" by Muhammad Hammad | Dribbble | Security told as a sea hazard |
| "Find the bug before someone else spends it" by Muhammad Hammad | Dribbble | The amount lost as the largest thing on screen |
| Ryvet by Mondaysys | Dribbble | Product data inside the scene |
| Faiths for Oceans | Awwwards | A scroll that moves through one continuous sea |
| Airnauts AOI | Awwwards | WebGL that follows the page content |
| "Ocean Wonders" aquarium site | Behance, search thumbnail only | Full-width sea imagery |
| Aerial photos of fish schools | Alamy and Getty previews | Light, shadow and density only; no image is used |

All art is drawn in code. The 288 fish are the 288 checks in `docs/reports/*.json`, and the staff replays the testnet run in the README.

## Direction (approved 2026-12-21)

A sunlit shoal seen from a drone. The school forms a grid of tokens by call sequences, and failed checks turn around. The docs sit on the beach where the page ends.

- Type: Dela Gothic One, Reddit Sans, Commit Mono.
- Motion: Lenis for scroll, GSAP ScrollTrigger for the scroll scenes, Motion for component state.
- Components: shadcn with Radix (tabs, tooltip), beUI (copy button), GSAP SplitText for the title, NumberFlow, Phosphor icons.
- Text always sits on water or sand that has been calmed for it, at 4.5:1 or better for small text.

Three earlier previews (sea chart, field guide, two books) were rejected.

## Shorter page (approved 2026-12-21)

Readers said the first version read like a pitch deck. The page went from 12.7 to about 7.5 screens at 1280 x 800, and the drawings now do most of the explaining.

| Reference | What it taught |
|---|---|
| bun.sh, mise.jdx.dev | The install command with a copy button on the first screen |
| uv docs, biomejs.dev | One or two sentences before the first real output |
| semgrep.dev | A finding shown in place, not described |
| ghostty.org | One moving visual that is the product |

- The hero carries the install command. The checks answer to a click at once, with no scripted scroll before them.
- The separate section on past losses is gone. The figure sits with the bug that caused it.
- Each token acts out what it does on the same hundred coins, and its button is drawn as that behavior.
