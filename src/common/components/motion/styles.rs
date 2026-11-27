// src/common/components/motion/styles.rs
// CSS design tokens, Anatomy isometric four-tone Dark/Light palette,
// Hero pinned stage, scroll reveals, and ambient prefers-reduced-motion rules.

pub fn css() -> &'static str {
    r###"
        :root {
            --ease-expo: cubic-bezier(0.16, 1, 0.3, 1);
            --ease-out: cubic-bezier(0.22, 1, 0.36, 1);
            --ease-in-out: cubic-bezier(0.76, 0, 0.24, 1);
            --ground: #f7f7f5;
            --surface: #ffffff;
            --surface-2: #ededeb;
            --ink: #0a0a0c;
            --ink-muted: #5a5a64;
            --hairline: rgba(10, 10, 12, 0.11);

            /* Anatomy Isometric Four-Tone Tokens (Light Paper Mode) */
            --anatomy-paper: #fbfbfa;
            --anatomy-face: #ffffff;
            --anatomy-top: #ffffff;
            --anatomy-shade-0: #dcdcd9;
            --anatomy-shade-1: #e5e5e2;
            --anatomy-shade-2: #ededea;
            --anatomy-shade-3: #f4f4f1;
            --anatomy-lit-top: #ffffff;
            --anatomy-lit-shade: #eeeeeb;
            --anatomy-hi: #26262a;
            --anatomy-mid: #8a8a8f;
            --anatomy-lo: #b4b4b8;
            --anatomy-faint: #d4d4d6;
            --anatomy-lit: #09090b;
            --anatomy-halo: #8a8a80;
            --anatomy-halo-opacity: 0.28;
            --anatomy-dot: #3a3a3e;
            --anatomy-weight: 0.65px;
            --anatomy-mono: "Geist Mono", ui-monospace, SFMono-Regular, Menlo, monospace;
        }
        html.dark {
            --ground: #08080a;
            --surface: #111114;
            --surface-2: #18181c;
            --ink: #f5f5f7;
            --ink-muted: #8e8e98;
            --hairline: rgba(255, 255, 255, 0.11);

            /* Anatomy Isometric Four-Tone Tokens (Obsidian Dark Mode) */
            --anatomy-paper: #111114;
            --anatomy-face: #1b1b1f;
            --anatomy-top: #1c1c20;
            --anatomy-shade-0: #0d0d10;
            --anatomy-shade-1: #111115;
            --anatomy-shade-2: #151519;
            --anatomy-shade-3: #19191e;
            --anatomy-lit-top: #28282d;
            --anatomy-lit-shade: #1e1e23;
            --anatomy-hi: #d8d8de;
            --anatomy-mid: #707078;
            --anatomy-lo: #42424a;
            --anatomy-faint: #2b2b31;
            --anatomy-lit: #ffffff;
            --anatomy-halo: #030304;
            --anatomy-halo-opacity: 0.88;
            --anatomy-dot: #e6e6eb;
        }

        /* Anatomy Isometric SVG Rendering Rules */
        .iso-svg { display: block; width: 100%; height: auto; overflow: visible; }
        .iso-svg path, .iso-svg circle { vector-effect: non-scaling-stroke; }
        .iso-fill { fill: var(--anatomy-paper); stroke: none; }
        .iso-solid[data-lit] > .iso-fill { fill: var(--anatomy-face); }
        .iso-shade, .iso-top { stroke: none; }
        .iso-shade[data-shade="0"] { fill: var(--anatomy-shade-0); }
        .iso-shade[data-shade="1"] { fill: var(--anatomy-shade-1); }
        .iso-shade[data-shade="2"] { fill: var(--anatomy-shade-2); }
        .iso-shade[data-shade="3"] { fill: var(--anatomy-shade-3); }
        .iso-top { fill: var(--anatomy-top); }
        .iso-solid[data-lit] > .iso-top { fill: var(--anatomy-lit-top); }
        .iso-solid[data-lit] > .iso-shade { fill: var(--anatomy-lit-shade); }
        .iso-solid[data-lit] > .iso-edge { stroke: var(--anatomy-lit); }
        .iso-halo { fill: var(--anatomy-halo); stroke: none; filter: blur(9px); opacity: var(--anatomy-halo-opacity); transform: translateY(3px); }
        .iso-line { fill: none; stroke: var(--anatomy-lo); stroke-width: var(--anatomy-weight); stroke-linecap: round; stroke-linejoin: round; }
        .iso-line[data-tone="hi"] { stroke: var(--anatomy-hi); }
        .iso-line[data-tone="mid"] { stroke: var(--anatomy-mid); }
        .iso-line[data-tone="lo"] { stroke: var(--anatomy-lo); }
        .iso-line[data-tone="faint"] { stroke: var(--anatomy-faint); }
        .iso-line[data-tone="lit"] { stroke: var(--anatomy-lit); }
        .iso-dots circle { fill: var(--anatomy-dot); stroke: none; opacity: 0.34; }
        .iso-dots[data-tone="hi"] circle { opacity: 0.85; }
        .iso-dots[data-tone="mid"] circle { opacity: 0.45; }
        .iso-dots[data-tone="lo"] circle { opacity: 0.24; }
        .iso-face-text { fill: var(--anatomy-mid); font-family: var(--anatomy-mono); letter-spacing: 0.04em; }
        .iso-face-text[data-tone="lo"] { fill: var(--anatomy-lo); }
        .iso-bench-plate { touch-action: pan-y; }

        /* Subtle editorial horizontal drafting lines for Hero canvas */
        .hero-draft-lines {
            background-image: repeating-linear-gradient(
                to bottom,
                transparent 0px,
                transparent 31px,
                rgba(10, 10, 12, 0.04) 31px,
                rgba(10, 10, 12, 0.04) 32px
            );
        }
        html.dark .hero-draft-lines {
            background-image: repeating-linear-gradient(
                to bottom,
                transparent 0px,
                transparent 31px,
                rgba(255, 255, 255, 0.035) 31px,
                rgba(255, 255, 255, 0.035) 32px
            );
        }

        /* Top Scroll Continuity Progress Bar */
        #scroll-progress-bar {
            transform: scaleX(0);
            transform-origin: left center;
            will-change: transform;
        }

        /* Section-to-section Scroll-Drawn Vertical Thread Connector */
        [data-scroll-connector-fill] {
            transform: scaleY(0);
            transform-origin: top center;
            will-change: transform;
        }

        /* 3D Flip Portrait Card inside Connected Hero -> About Scroll Stage */
        .portrait-3d-scene { perspective: 1100px; }
        .portrait-3d-card { transform-style: preserve-3d; will-change: transform; }
        .portrait-3d-face { backface-visibility: hidden; -webkit-backface-visibility: hidden; }
        .portrait-3d-back { transform: rotateY(180deg); }

        /* Pinned Hero -> About stage on Desktop */
        @media (min-width: 768px) {
            .js [data-hero-stage] { height: 195vh; }
            .js [data-hero-sticky] {
                position: sticky;
                top: 0;
                height: 100vh;
                padding-top: 0;
                padding-bottom: 0;
            }
            .js [data-hero-title] {
                position: absolute;
                left: 2rem;
                right: 2rem;
                top: clamp(4.5rem, 11.5vh, 7.5rem);
            }
            .js [data-hero-about-left],
            .js [data-hero-about-right] { opacity: 0; }
        }

        /* Scroll-Trigger Choreographed Reveals (no-JS stays 100% visible) */
        .js [data-reveal="up"] {
            opacity: 0;
            transform: translateY(24px);
            transition: opacity 680ms var(--ease-expo) var(--delay, 0ms),
                        transform 780ms var(--ease-expo) var(--delay, 0ms);
        }
        .js [data-reveal="up"].is-in { opacity: 1; transform: translateY(0); }

        .js [data-reveal="folder"] {
            opacity: 0;
            transform: translateY(32px) scale(0.98);
            transition: opacity 720ms var(--ease-expo) var(--delay, 0ms),
                        transform 820ms var(--ease-expo) var(--delay, 0ms);
        }
        .js [data-reveal="folder"].is-in { opacity: 1; transform: translateY(0) scale(1); }

        .js [data-reveal="line"] {
            display: block;
            overflow: clip;
            padding-bottom: 0.08em;
            margin-bottom: -0.08em;
        }
        .js [data-reveal="line"] > .reveal-line-inner {
            display: block;
            transform: translateY(108%);
            transition: transform 840ms var(--ease-expo) var(--delay, 0ms);
        }
        .js [data-reveal="line"].is-in > .reveal-line-inner { transform: translateY(0); }

        .js [data-reveal="rule"] {
            transform: scaleX(0);
            transform-origin: left center;
            transition: transform 900ms var(--ease-expo) var(--delay, 0ms);
        }
        .js [data-reveal="rule"].is-in { transform: scaleX(1); }

        /* Experience Milestone Activation tied to Scroll Wave & Mobile Rail */
        .js .exp-item {
            opacity: 0.42;
            transform: translateY(12px);
            transition: opacity 550ms var(--ease-out), transform 650ms var(--ease-out);
        }
        .js .exp-item.is-lit { opacity: 1; transform: translateY(0); }

        .exp-node-dot {
            transition: transform 360ms var(--ease-out), fill 300ms ease, stroke 300ms ease;
            transform-box: fill-box;
            transform-origin: center;
        }
        .exp-node-dot.is-lit { transform: scale(1.32); }

        #experience-mobile-rail {
            transform: scaleY(0);
            transform-origin: top center;
            will-change: transform;
        }

        html.js-smooth-scroll { scroll-behavior: auto !important; }

        @media (prefers-reduced-motion: reduce) {
            html { scroll-behavior: auto !important; }
        }
    "###
}
