// src/common/components/motion/styles.rs
// CSS design tokens, Anatomy isometric four-tone Dark/Light palette,
// Hero pinned stage, scroll reveals, and ambient prefers-reduced-motion rules.

pub fn css() -> &'static str {
    r###"
        :root {
            --ease-expo: cubic-bezier(0.16, 1, 0.3, 1);
            --ease-out: cubic-bezier(0.22, 1, 0.36, 1);
            --ease-in-out: cubic-bezier(0.76, 0, 0.24, 1);
            --ground: var(--theme-light-bg, #f7f7f5);
            --surface: var(--theme-light-surface, #ffffff);
            --surface-2: color-mix(in srgb, var(--ground) 90%, var(--ink) 10%);
            --ink: var(--theme-light-text, #0a0a0c);
            --ink-muted: color-mix(in srgb, var(--ink) 62%, var(--ground));
            --hairline: color-mix(in srgb, var(--ink) 12%, transparent);

            /* Anatomy Isometric Four-Tone Tokens (Light Paper Mode) */
            --anatomy-paper: var(--surface);
            --anatomy-face: var(--surface);
            --anatomy-top: var(--surface);
            --anatomy-shade-0: color-mix(in srgb, var(--ground) 82%, var(--ink) 18%);
            --anatomy-shade-1: color-mix(in srgb, var(--ground) 87%, var(--ink) 13%);
            --anatomy-shade-2: color-mix(in srgb, var(--ground) 92%, var(--ink) 8%);
            --anatomy-shade-3: color-mix(in srgb, var(--ground) 96%, var(--ink) 4%);
            --anatomy-lit-top: var(--surface);
            --anatomy-lit-shade: color-mix(in srgb, var(--ground) 90%, var(--theme-light-accent, #0a0a0c) 10%);
            --anatomy-hi: color-mix(in srgb, var(--ink) 85%, var(--ground));
            --anatomy-mid: color-mix(in srgb, var(--ink) 48%, var(--ground));
            --anatomy-lo: color-mix(in srgb, var(--ink) 28%, var(--ground));
            --anatomy-faint: color-mix(in srgb, var(--ink) 14%, var(--ground));
            --anatomy-lit: var(--theme-light-accent, #09090b);
            --anatomy-halo: color-mix(in srgb, var(--ink) 42%, var(--ground));
            --anatomy-halo-opacity: 0.28;
            --anatomy-dot: color-mix(in srgb, var(--ink) 78%, var(--ground));
            --anatomy-weight: 0.65px;
            --anatomy-mono: "Geist Mono", ui-monospace, SFMono-Regular, Menlo, monospace;
        }
        html.dark {
            --ground: var(--theme-dark-bg, #08080a);
            --surface: var(--theme-dark-surface, #111114);
            --surface-2: color-mix(in srgb, var(--surface) 88%, var(--ink) 12%);
            --ink: var(--theme-dark-text, #f5f5f7);
            --ink-muted: color-mix(in srgb, var(--ink) 62%, var(--ground));
            --hairline: color-mix(in srgb, var(--ink) 13%, transparent);

            /* Anatomy Isometric Four-Tone Tokens (Obsidian Dark Mode) */
            --anatomy-paper: var(--surface);
            --anatomy-face: color-mix(in srgb, var(--surface) 88%, var(--ink) 12%);
            --anatomy-top: color-mix(in srgb, var(--surface) 85%, var(--ink) 15%);
            --anatomy-shade-0: color-mix(in srgb, var(--ground) 72%, var(--surface) 28%);
            --anatomy-shade-1: color-mix(in srgb, var(--ground) 45%, var(--surface) 55%);
            --anatomy-shade-2: var(--surface);
            --anatomy-shade-3: color-mix(in srgb, var(--surface) 92%, var(--ink) 8%);
            --anatomy-lit-top: color-mix(in srgb, var(--surface) 78%, var(--theme-dark-accent, #ffffff) 22%);
            --anatomy-lit-shade: color-mix(in srgb, var(--surface) 88%, var(--theme-dark-accent, #ffffff) 12%);
            --anatomy-hi: color-mix(in srgb, var(--ink) 86%, var(--ground));
            --anatomy-mid: color-mix(in srgb, var(--ink) 48%, var(--ground));
            --anatomy-lo: color-mix(in srgb, var(--ink) 26%, var(--ground));
            --anatomy-faint: color-mix(in srgb, var(--ink) 14%, var(--ground));
            --anatomy-lit: var(--theme-dark-accent, #ffffff);
            --anatomy-halo: color-mix(in srgb, var(--ground) 82%, #000000 18%);
            --anatomy-halo-opacity: 0.88;
            --anatomy-dot: var(--ink);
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
                color-mix(in srgb, var(--ink) 5%, transparent) 31px,
                color-mix(in srgb, var(--ink) 5%, transparent) 32px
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
        .portrait-3d-card {
            transform-style: preserve-3d;
            -webkit-transform-style: preserve-3d;
            will-change: transform;
        }
        .portrait-3d-face { backface-visibility: hidden; -webkit-backface-visibility: hidden; }
        .portrait-3d-front { transform: rotateY(0deg) translateZ(1px); }
        .portrait-3d-back { transform: rotateY(180deg) translateZ(1px); }

        a[href], button:not(:disabled), summary, select, label[for] { cursor: pointer; }
        button:disabled { cursor: not-allowed; }
        :focus-visible {
            outline: 2px solid var(--ink);
            outline-offset: 2px;
        }

        /* Pinned Hero -> About stage when viewport is a normal interactive height (520px..1500px) */
        @media (min-height: 520px) and (max-height: 1500px) {
            .js [data-hero-stage] { height: 195vh; height: 195svh; }
            .js [data-hero-sticky] {
                position: sticky;
                top: 0;
                height: 100vh;
                height: 100svh;
                padding-top: 0;
                padding-bottom: 0;
                overflow: hidden;
            }
            .js [data-hero-title] {
                position: absolute;
                left: 1.25rem;
                right: 1.25rem;
                top: clamp(4.25rem, 9.5vh, 6.25rem);
            }
            .js [data-hero-about-left],
            .js [data-hero-about-right] { opacity: 0; }
        }

        @media (max-height: 519px), (min-height: 1501px) {
            .js [data-hero-stage] { height: auto; }
            .js [data-hero-sticky] {
                position: relative;
                height: auto;
                padding-top: 4.5rem;
                padding-bottom: 2.25rem;
                overflow: visible;
            }
            .js [data-hero-title] { position: static; margin-bottom: 1.25rem; }
            .js [data-hero-meta] { position: static; margin-top: 1.5rem; }
            .js [data-hero-cue] { display: none; }
            .js [data-hero-about-left],
            .js [data-hero-about-right] { opacity: 1; }
        }

        /* Compact narrow viewports (e.g. 360x640 phones & 200% zoom) unpin so H1 never overlaps portrait or clips CTAs */
        @media (max-width: 767px) and (max-height: 700px) {
            .js [data-hero-stage] { height: auto; }
            .js [data-hero-sticky] {
                position: relative;
                height: auto;
                padding-top: 4.5rem;
                padding-bottom: 2.25rem;
                overflow: visible;
            }
            .js [data-hero-title] { position: static; margin-bottom: 1.25rem; }
            .js [data-hero-meta] { position: static; margin-top: 1.5rem; }
            .js [data-hero-cue] { display: none; }
            .js [data-hero-about-left],
            .js [data-hero-about-right] { opacity: 1; }
        }

        @media (min-width: 768px) {
            .js [data-hero-title] {
                left: 2rem;
                right: 2rem;
                top: clamp(4.25rem, 10vh, 6.75rem);
            }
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

        @media (prefers-reduced-motion: no-preference) {
            .js [data-reveal="footer-stage"] {
                clip-path: inset(5% 0 0 0);
                opacity: 0.88;
                transition: clip-path 920ms var(--ease-expo), opacity 720ms var(--ease-out);
            }
            .js [data-reveal="footer-stage"].is-in {
                clip-path: inset(0 0 0 0);
                opacity: 1;
            }
        }

        /* Experience Milestone Activation tied to Scroll Wave & Mobile Rail */
        .js .exp-item {
            transform: translateY(10px);
            transition: transform 650ms var(--ease-out);
        }
        .js .exp-item.is-lit { transform: translateY(0); }

        .exp-wave-track { stroke: var(--hairline); }
        #experience-wave-progress { stroke: var(--ink); }
        .exp-node-stem {
            stroke: var(--hairline);
            transition: stroke 320ms ease, opacity 320ms ease;
            opacity: 0.65;
        }
        .exp-node-stem.is-lit { stroke: var(--ink); opacity: 0.9; }
        .exp-node-dot {
            fill: var(--ground);
            stroke: var(--hairline);
            transition: transform 360ms var(--ease-out), fill 300ms ease, stroke 300ms ease;
            transform-box: fill-box;
            transform-origin: center;
        }
        .exp-node-dot.is-lit { transform: scale(1.25); fill: var(--ink); stroke: var(--ink); }

        #experience-mobile-rail {
            transform: scaleY(0);
            transform-origin: top center;
            will-change: transform;
        }

        html.js-smooth-scroll { scroll-behavior: auto !important; }

        #motion, #projects, #skills, #experience, #credentials, #contact {
            content-visibility: auto;
            contain-intrinsic-size: auto 760px;
        }

        @media (min-height: 1501px) {
            .js [data-reveal="up"],
            .js [data-reveal="folder"] {
                opacity: 1;
                transform: none;
                transition: none;
            }
            .js [data-reveal="line"] > .reveal-line-inner {
                transform: none;
                transition: none;
            }
            .js [data-reveal="rule"] {
                transform: scaleX(1);
                transition: none;
            }
            .js [data-reveal="footer-stage"] {
                clip-path: none;
                opacity: 1;
                transition: none;
            }
            #motion, #projects, #skills, #experience, #credentials, #contact {
                content-visibility: visible;
            }
        }

        @media (prefers-reduced-motion: reduce) {
            html { scroll-behavior: auto !important; }
        }
    "###
}
