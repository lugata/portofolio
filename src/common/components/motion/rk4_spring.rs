// src/common/components/motion/rk4_spring.rs
// Pure-JS 4th-order Runge-Kutta (RK4) spring solver and easing curves.
// Zero external WASM downloads or network requests on initial paint.

pub fn script() -> &'static str {
    r###"
        // =========================================================================
        // 1. PURE-JS RK4 SPRING ENGINE & EASINGS
        // =========================================================================
        const ANIMATO_PRESETS = {
            smooth:        { k: 140, c: 2 * Math.sqrt(140), eps: 0.05 },
            scroll_snappy: { k: 300, c: 2 * Math.sqrt(300), eps: 0.05 },
            snappy:        { k: 300, c: 30, eps: 0.001 },
            wobbly:        { k: 180, c: 12, eps: 0.001 },
            stiff:         { k: 210, c: 20, eps: 0.001 },
            gentle:        { k: 60,  c: 14, eps: 0.001 },
        };

        const resolveScrollPreset = (preset, scrollMode) => {
            if (!scrollMode) return preset;
            if (preset === 'snappy') return 'scroll_snappy';
            if (preset === 'wobbly') return 'stiff';
            return preset;
        };

        class JsRk4Spring {
            constructor(preset, initial) {
                const p = ANIMATO_PRESETS[preset] || ANIMATO_PRESETS.smooth;
                this.k = p.k; this.c = p.c; this.eps = p.eps;
                this.pos = Number.isFinite(initial) ? initial : 0;
                this.vel = 0;
                this.target = this.pos;
            }
            set_preset(preset) {
                const p = ANIMATO_PRESETS[preset] || ANIMATO_PRESETS.smooth;
                this.k = p.k; this.c = p.c; this.eps = p.eps;
            }
            set_custom(k, c, eps) {
                if (Number.isFinite(k)) this.k = Math.min(800, Math.max(15, k));
                if (Number.isFinite(c)) this.c = Math.min(160, Math.max(2, c));
                if (Number.isFinite(eps)) this.eps = Math.min(1, Math.max(0.001, eps));
            }
            set_target(t) { if (Number.isFinite(t)) this.target = t; }
            snap_to(x) { if (Number.isFinite(x)) { this.pos = x; this.target = x; this.vel = 0; } }
            step(dt) {
                const h = Number.isFinite(dt) ? Math.min(0.05, Math.max(0, dt)) : 0;
                if (h === 0 || this.is_settled()) return this.pos;
                const acc = (p, v) => -this.k * (p - this.target) - this.c * v;
                const p0 = this.pos, v0 = this.vel;
                const k1v = acc(p0, v0), k1p = v0;
                const k2v = acc(p0 + k1p * h / 2, v0 + k1v * h / 2), k2p = v0 + k1v * h / 2;
                const k3v = acc(p0 + k2p * h / 2, v0 + k2v * h / 2), k3p = v0 + k2v * h / 2;
                const k4v = acc(p0 + k3p * h, v0 + k3v * h), k4p = v0 + k3v * h;
                this.pos += (h / 6) * (k1p + 2 * k2p + 2 * k3p + k4p);
                this.vel += (h / 6) * (k1v + 2 * k2v + 2 * k3v + k4v);
                return this.pos;
            }
            position() { return this.pos; }
            velocity() { return this.vel; }
            stiffness() { return this.k; }
            damping() { return this.c; }
            is_settled() { return Math.abs(this.pos - this.target) < this.eps && Math.abs(this.vel) < this.eps; }
        }

        const jsEase = (name, t) => {
            const x = Math.min(1, Math.max(0, Number.isFinite(t) ? t : 0));
            switch (name) {
                case 'linear': return x;
                case 'expo_out': return x >= 1 ? 1 : 1 - Math.pow(2, -10 * x);
                case 'expo_in_out': return x === 0 || x === 1 ? x : x < 0.5 ? Math.pow(2, 20 * x - 10) / 2 : (2 - Math.pow(2, -20 * x + 10)) / 2;
                case 'quint_out': return 1 - Math.pow(1 - x, 5);
                case 'quart_in_out': return x < 0.5 ? 8 * x * x * x * x : 1 - Math.pow(-2 * x + 2, 4) / 2;
                case 'sine_in_out': return -(Math.cos(Math.PI * x) - 1) / 2;
                case 'back_out': { const c1 = 1.70158; const c3 = c1 + 1; return 1 + c3 * Math.pow(x - 1, 3) + c1 * Math.pow(x - 1, 2); }
                default: return x < 0.5 ? 4 * x * x * x : 1 - Math.pow(-2 * x + 2, 3) / 2;
            }
        };

        const animatoState = {
            backend: 'js-rk4',
            version: 'rk4 · 60fps',
            preset: 'smooth',
            liveSprings: [],
            createSpring(preset, initial, scrollMode) {
                const effective = resolveScrollPreset(preset, scrollMode);
                const handle = {
                    preset: effective,
                    scrollMode: Boolean(scrollMode),
                    target: initial,
                    impl: new JsRk4Spring(effective, initial),
                    setPreset(next) {
                        const mapped = resolveScrollPreset(next, this.scrollMode);
                        this.preset = mapped;
                        this.impl.set_preset(mapped);
                    },
                    setCustom(k, c, eps) {
                        const pos = this.position();
                        const vel = this.velocity();
                        const s = new JsRk4Spring(this.preset, pos);
                        s.vel = vel;
                        s.set_target(this.target);
                        s.set_custom(k, c, eps);
                        this.impl = s;
                    },
                    setTarget(v) { this.target = v; this.impl.set_target(v); },
                    snapTo(v) { this.target = v; this.impl.snap_to(v); },
                    step(dt) { return this.impl.step(dt); },
                    position() { return this.impl.position(); },
                    velocity() { return this.impl.velocity(); },
                    stiffness() { return this.impl.stiffness(); },
                    damping() { return this.impl.damping(); },
                    isSettled() { return this.impl.is_settled(); },
                };
                animatoState.liveSprings.push(handle);
                return handle;
            },
            registerPreset(slug, k, c, eps, easing) {
                ANIMATO_PRESETS[slug] = { k, c, eps: eps || 0.02, easing: easing || 'cubic_in_out' };
            },
            applyCustomPhysics(k, c, eps) {
                animatoState.liveSprings.forEach((h) => h.setCustom(k, c, eps || 0.02));
            },
            ease(name, t) {
                return jsEase(name, t);
            },
            setGlobalPreset(preset) {
                if (!ANIMATO_PRESETS[preset]) return;
                animatoState.preset = preset;
                animatoState.liveSprings.forEach((h) => h.setPreset(preset));
                document.querySelectorAll('[data-preset-btn]').forEach((btn) => {
                    const active = btn.dataset.presetBtn === preset;
                    btn.setAttribute('aria-pressed', String(active));
                    btn.className = active
                        ? 'bench-preset-btn is-active px-3.5 py-1.5 rounded-full text-xs font-medium bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 transition-all cursor-pointer'
                        : 'bench-preset-btn px-3.5 py-1.5 rounded-full text-xs font-medium border border-black/15 dark:border-white/15 text-neutral-700 dark:text-neutral-300 hover:border-black/40 dark:hover:border-white/40 transition-all cursor-pointer';
                });
                if (typeof window.__nudgeBench === 'function') window.__nudgeBench();
            },
        };
        window.__lugataMotionConfig = {
            active_preset: 'smooth',
            scroll_k: 140,
            scroll_c: 23.66,
            bench_k: 140,
            bench_c: 23.66,
            easing: 'cubic_in_out',
            parallax_scale: 1.0,
            stagger_ms: 40,
            hero_flip_deg: 360,
            wave_speed: 1.0,
            smooth_scroll: true,
            sections: {}
        };
        window.__lugataAnimato = animatoState;
        window.setAnimatoPreset = (preset) => animatoState.setGlobalPreset(preset);

        const syncMotionBadges = () => {
            document.querySelectorAll('[data-animato-badge]').forEach((el) => {
                el.textContent = animatoState.version;
            });
        };
        if (document.readyState === 'loading') {
            document.addEventListener('DOMContentLoaded', syncMotionBadges, { once: true });
        } else {
            syncMotionBadges();
        }
    "###
}

