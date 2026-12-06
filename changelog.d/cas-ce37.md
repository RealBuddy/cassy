### Fixed — Commander hub

- **Theme captures show the settled page, not a dialog mid fade-in** — Was: the headless capture photographed the paired-machines dialog while it was still fading in, so it came out see-through with the conversation showing through it, and an agent judged its theme from a wrong picture. Now: each capture runs with reduced motion, so the page renders its final state with no transition and no wait, and the dialog is opaque in light and dark at desktop and phone sizes.
