// src/common/components/motion/studio_runtime.rs
// Live Softcoded Animation Management Runtime:
// - Drives live SVG RK4 spring oscilloscope
// - Syncs sliders, custom presets, per-section motion overrides, projects CRUD & profile editor with API DB

pub fn public_script() -> &'static str {
    r###"
        // =========================================================================
        // 6. SOFTCODED MOTION PUBLIC HYDRATION RUNTIME
        // =========================================================================
        let __studioSnapshotCache = null;
        let __studioAdminPromise = null;

        const THEME_COLOR_MAP = {
            'theme.dark_bg': '--theme-dark-bg',
            'theme.dark_surface': '--theme-dark-surface',
            'theme.dark_text': '--theme-dark-text',
            'theme.dark_accent': '--theme-dark-accent',
            'theme.light_bg': '--theme-light-bg',
            'theme.light_surface': '--theme-light-surface',
            'theme.light_text': '--theme-light-text',
            'theme.light_accent': '--theme-light-accent',
        };

        function normalizeThemeHex(raw) {
            const v = String(raw || '').trim().toLowerCase();
            return /^#[0-9a-f]{6}$/.test(v) ? v : null;
        }

        function hexToRgb(hex) {
            const norm = normalizeThemeHex(hex);
            if (!norm) return [0, 0, 0];
            return [
                parseInt(norm.slice(1, 3), 16),
                parseInt(norm.slice(3, 5), 16),
                parseInt(norm.slice(5, 7), 16),
            ];
        }

        function contrastOnHex(hex) {
            const [r, g, b] = hexToRgb(hex);
            return (r * 299 + g * 587 + b * 114) / 1000 > 152 ? '#0a0a0c' : '#ffffff';
        }

        function loadStudioAdminRuntime() {
            if (typeof window.handleRootLogin === 'function') return Promise.resolve();
            if (!__studioAdminPromise) {
                __studioAdminPromise = new Promise((resolve) => {
                    const s = document.createElement('script');
                    s.src = '/assets/studio-admin.js';
                    s.onload = () => resolve();
                    s.onerror = () => resolve();
                    document.head.appendChild(s);
                });
            }
            return __studioAdminPromise;
        }

        function applyThemeColorsDom(texts) {
            if (!texts || typeof texts !== 'object') return;
            const rootStyle = document.documentElement.style;
            Object.entries(THEME_COLOR_MAP).forEach(([key, cssVar]) => {
                const hex = normalizeThemeHex(texts[key]);
                if (!hex) return;
                rootStyle.setProperty(cssVar, hex);
                if (key === 'theme.dark_accent') {
                    rootStyle.setProperty('--theme-dark-on-accent', contrastOnHex(hex));
                } else if (key === 'theme.light_accent') {
                    rootStyle.setProperty('--theme-light-on-accent', contrastOnHex(hex));
                }
                document.querySelectorAll(`[data-theme-color-picker="${key}"]`).forEach((el) => {
                    if (document.activeElement !== el) el.value = hex;
                });
                document.querySelectorAll(`[data-theme-color-hex="${key}"]`).forEach((el) => {
                    if (document.activeElement !== el) el.value = hex;
                });
            });
            if (typeof window.__invalidateFooterPalette === 'function') window.__invalidateFooterPalette();
            if (typeof updateThemeLivePreview === 'function') updateThemeLivePreview();
        }

        function applySiteTextsDom(texts) {
            if (!texts || typeof texts !== 'object') return;
            window.__lugataTexts = Object.assign(window.__lugataTexts || {}, texts);

            document.querySelectorAll('[data-copy]').forEach((el) => {
                const key = el.dataset.copy;
                if (key && typeof texts[key] === 'string' && el.tagName !== 'INPUT' && el.tagName !== 'TEXTAREA') {
                    el.textContent = texts[key];
                }
            });

            document.querySelectorAll('[data-copy-lines]').forEach((el) => {
                const key = el.dataset.copyLines;
                if (!key || typeof texts[key] !== 'string') return;
                const lines = texts[key].split('\n');
                const nodes = [];
                lines.forEach((line, idx) => {
                    if (idx > 0) nodes.push(document.createElement('br'));
                    nodes.push(document.createTextNode(line));
                });
                el.replaceChildren(...nodes);
            });

            document.querySelectorAll('[data-copy-dual]').forEach((track) => {
                const key = track.dataset.copyDual;
                if (!key || typeof texts[key] !== 'string') return;
                track.querySelectorAll(':scope > span').forEach((s) => { s.textContent = texts[key]; });
            });

            document.querySelectorAll('[data-copy-api-dual]').forEach((track) => {
                const key = track.dataset.copyApiDual;
                if (!key || typeof texts[key] !== 'string') return;
                const val = `${texts[key]} / JSON`;
                track.querySelectorAll(':scope > span').forEach((s) => { s.textContent = val; });
            });

            if (typeof texts['contact.email'] === 'string') {
                const em = texts['contact.email'];
                document.querySelectorAll('[data-copy-email-dual="contact.email"] > span').forEach((s) => {
                    s.textContent = `${em} \u2197`;
                });
                document.querySelectorAll('[data-copy-mailto]').forEach((a) => {
                    a.setAttribute('href', `mailto:${em}`);
                });
            }

            if (typeof texts['contact.whatsapp'] === 'string') {
                const digits = texts['contact.whatsapp'].replace(/\D+/g, '');
                const waNum = digits.startsWith('0') ? `62${digits.slice(1)}` : (digits || '6283134831328');
                document.querySelectorAll('[data-copy-wa]').forEach((a) => {
                    a.setAttribute('href', `https://wa.me/${waNum}`);
                });
            }

            document.querySelectorAll('[data-copy-placeholder]').forEach((el) => {
                const key = el.dataset.copyPlaceholder;
                if (key && typeof texts[key] === 'string') el.placeholder = texts[key];
            });

            if (typeof texts['hero.role_tag'] === 'string') {
                const raw = texts['hero.role_tag'].trim();
                const spIdx = raw.indexOf(' ');
                const top = spIdx >= 0 ? raw.slice(0, spIdx) : raw;
                const bottom = spIdx >= 0 ? raw.slice(spIdx + 1).trimStart() : '';
                document.querySelectorAll('[data-copy-hero-top]').forEach((el) => { el.textContent = top; });
                document.querySelectorAll('[data-copy-hero-bottom]').forEach((el) => { el.textContent = bottom; });
            }

            document.querySelectorAll('[data-stack-pills]').forEach((wrap) => {
                const key = wrap.dataset.stackPills;
                if (!key || typeof texts[key] !== 'string') return;
                const spans = [];
                texts[key].split(',').map((s) => s.trim()).filter(Boolean).forEach((tok) => {
                    const isPrim = tok.endsWith('*');
                    const name = isPrim ? tok.slice(0, -1).trim() : tok;
                    if (!name) return;
                    const sp = document.createElement('span');
                    sp.className = isPrim
                        ? 'px-3 py-1 rounded-md text-xs font-medium bg-neutral-950 text-white dark:bg-white dark:text-neutral-950'
                        : 'px-3 py-1 rounded-md text-xs font-medium border border-black/15 dark:border-white/15 text-neutral-800 dark:text-neutral-200';
                    sp.textContent = name;
                    spans.push(sp);
                });
                wrap.replaceChildren(...spans);
            });

            document.querySelectorAll('[data-copy-editor]').forEach((input) => {
                const key = input.dataset.copyEditor;
                if (key && typeof texts[key] === 'string' && document.activeElement !== input) {
                    input.value = texts[key];
                }
            });

            const profileMap = {
                'prof-display-name': 'hero.display_name',
                'prof-role-tag': 'hero.role_tag',
                'prof-quote': 'hero.quote',
                'prof-campus': 'hero.campus',
                'prof-email-primary': 'contact.email',
                'prof-whatsapp': 'contact.whatsapp',
            };
            Object.entries(profileMap).forEach(([elId, copyKey]) => {
                const el = document.getElementById(elId);
                if (el && typeof texts[copyKey] === 'string' && document.activeElement !== el) {
                    el.value = texts[copyKey];
                }
            });

            if (typeof window.__syncBenchTexts === 'function') {
                window.__syncBenchTexts(texts);
            }
            applyThemeColorsDom(texts);
        }

        function applySoftcodeConfig(payload) {
            const g = payload?.global ? payload.global : payload;
            if (!g) return;
            if (Array.isArray(payload?.presets)) {
                payload.presets.forEach((p) => {
                    animatoState.registerPreset(p.slug, p.stiffness_k, p.damping_c, p.epsilon, p.easing);
                });
            }
            const cfg = Object.assign(window.__lugataMotionConfig || {}, g);
            if (Array.isArray(payload?.sections)) {
                cfg.sections = {};
                payload.sections.forEach((s) => { cfg.sections[s.section] = s; });
            }
            window.__lugataMotionConfig = cfg;

            const k = Number(cfg.scroll_k || 140);
            const c = Number(cfg.scroll_c || 23.66);
            animatoState.applyCustomPhysics(k, c, 0.02);
            document.documentElement.style.setProperty('--motion-stagger-ms', `${Number(cfg.stagger_ms ?? 40)}ms`);

            const footerEl = document.querySelector('footer');
            if (footerEl && cfg.sections?.footer) {
                footerEl.classList.toggle('footer-anim-paused', cfg.sections.footer.enabled === false);
            }

            if (typeof syncStudioFields === 'function') syncStudioFields(cfg);
            if (payload?.texts) {
                applySiteTextsDom(payload.texts);
            }
            if (typeof renderSpringOscilloscope === 'function') renderSpringOscilloscope(k, c);
            if (typeof window.__triggerMotionRefresh === 'function') window.__triggerMotionRefresh();
            if (typeof window.__nudgeBench === 'function') window.__nudgeBench();
        }

        function applyProjectImageDom(id, rawUrl) {
            const url = (rawUrl || '').trim();
            document.querySelectorAll(`[data-project-media-wrap="${id}"]`).forEach((wrap) => {
                let img = wrap.querySelector(`img[data-project-img="${id}"]`);
                if (url) {
                    if (!img) {
                        img = document.createElement('img');
                        img.dataset.projectImg = String(id);
                        img.width = 640;
                        img.height = 360;
                        img.loading = 'lazy';
                        img.decoding = 'async';
                        const card = wrap.closest('[data-project-card]');
                        const heading = card ? card.querySelector('h2, h3, h4') : null;
                        img.alt = heading ? heading.textContent.trim() : `Project ${id}`;
                        img.className = 'w-full h-full object-cover transition-transform duration-500 group-hover:scale-[1.03]';
                        wrap.appendChild(img);
                    }
                    img.src = url;
                    img.classList.remove('hidden');
                    img.classList.add('block');
                } else if (img) {
                    img.remove();
                }
                wrap.classList.toggle('hidden', !url);
                wrap.classList.toggle('block', Boolean(url));
            });
            document.querySelectorAll(`[data-project-thumb-slot="${id}"]`).forEach((slot) => {
                let img = slot.querySelector(`img[data-project-img="${id}"]`);
                if (url) {
                    if (!img) {
                        img = document.createElement('img');
                        img.dataset.projectImg = String(id);
                        img.width = 40;
                        img.height = 40;
                        img.loading = 'lazy';
                        img.decoding = 'async';
                        const card = slot.closest('[data-project-card]');
                        const heading = card ? card.querySelector('h2, h3, h4') : null;
                        img.alt = heading ? heading.textContent.trim() : `Project ${id}`;
                        img.className = 'block w-10 h-10 rounded-lg object-cover border border-black/10 dark:border-white/10 shrink-0';
                        slot.appendChild(img);
                    }
                    img.src = url;
                } else if (img) {
                    img.remove();
                }
                slot.classList.toggle('hidden', !url);
                slot.classList.toggle('block', Boolean(url));
            });
            document.querySelectorAll(`#manage-projects-list img[data-project-img="${id}"]`).forEach((img) => {
                if (url) img.src = url;
                else img.removeAttribute('src');
                img.classList.toggle('hidden', !url);
                img.classList.toggle('block', Boolean(url));
            });
        }

        function applyPortraitDom(profile) {
            if (!profile) return;
            const filter = profile.avatar_filter || 'editorial-mono';
            const sbBasePath = String((window.__LUGATA_SUPABASE__ && window.__LUGATA_SUPABASE__.basePath) || '').trim().replace(/\/+$/, '');
            const normalizeLocalAsset = (u) => {
                if (!u || /^https?:\/\//i.test(u) || u.startsWith('data:')) return u;
                const clean = u.replace(/^\/portofolio(?=\/)/, '');
                if (sbBasePath && clean.startsWith(sbBasePath + '/')) return clean;
                return sbBasePath && clean.startsWith('/') ? sbBasePath + clean : clean;
            };
            const frontUrl = normalizeLocalAsset(profile.avatar_url || '/assets/images/portrait.png');
            const backUrl = normalizeLocalAsset(profile.avatar_back_url || '');
            const isSvg = filter === 'vector-svg';
            const isDefaultFront = !frontUrl || /\/assets\/images\/portrait\.png(\?.*)?$/.test(frontUrl);

            const heroPic = document.getElementById('hero-portrait-picture');
            const heroImg = document.getElementById('hero-portrait-img');
            const heroSvg = document.getElementById('hero-portrait-svg');
            if (heroPic) {
                heroPic.classList.toggle('hidden', isSvg);
                heroPic.classList.toggle('block', !isSvg);
            }
            if (heroImg) {
                if (!isDefaultFront) {
                    if (heroPic) heroPic.querySelectorAll('source').forEach((s) => s.remove());
                    heroImg.removeAttribute('srcset');
                    heroImg.removeAttribute('sizes');
                    heroImg.src = frontUrl;
                }
                heroImg.className = isSvg
                    ? 'hidden'
                    : (filter === 'full-color'
                        ? 'w-full h-full object-cover object-top grayscale-0 transition-all duration-500'
                        : 'w-full h-full object-cover object-top grayscale contrast-[1.08] hover:grayscale-0 transition-all duration-500');
            }
            if (heroSvg) {
                heroSvg.classList.toggle('hidden', !isSvg);
            }

            let backImg = document.getElementById('hero-portrait-back-img');
            if (backUrl) {
                if (!backImg) {
                    const backFace = document.querySelector('.portrait-3d-back');
                    if (backFace) {
                        backImg = document.createElement('img');
                        backImg.id = 'hero-portrait-back-img';
                        backImg.width = 480;
                        backImg.height = 600;
                        backImg.loading = 'lazy';
                        backImg.decoding = 'async';
                        backImg.alt = '';
                        backImg.className = 'block absolute inset-0 w-full h-full object-cover opacity-35';
                        backFace.prepend(backImg);
                    }
                }
                if (backImg) {
                    backImg.src = backUrl;
                    backImg.classList.remove('hidden');
                }
            } else if (backImg) {
                backImg.remove();
            }

            const prev = document.getElementById('manage-portrait-preview');
            if (prev) {
                prev.src = isDefaultFront
                    ? frontUrl.replace(/portrait\.png(\?.*)?$/, 'portrait-480.webp')
                    : frontUrl;
            }
            const backPrev = document.getElementById('manage-portrait-back-preview');
            if (backPrev) {
                if (backUrl) backPrev.src = backUrl;
                else backPrev.removeAttribute('src');
                backPrev.classList.toggle('hidden', !backUrl);
            }

            const urlIn = document.getElementById('media-avatar-url');
            if (urlIn && document.activeElement !== urlIn) urlIn.value = frontUrl.split('?')[0];
            const backIn = document.getElementById('media-avatar-back-url');
            if (backIn && document.activeElement !== backIn) backIn.value = backUrl.split('?')[0];

            document.querySelectorAll('[data-portrait-filter-btn]').forEach((btn) => {
                const active = btn.dataset.portraitFilterBtn === filter;
                btn.setAttribute('aria-pressed', String(active));
                btn.classList.toggle('bg-neutral-950', active);
                btn.classList.toggle('text-white', active);
                btn.classList.toggle('dark:bg-white', active);
                btn.classList.toggle('dark:text-neutral-950', active);
            });
        }

        async function initMotionStudio() {
            const cfg = window.__lugataMotionConfig || {};
            if (typeof renderSpringOscilloscope === 'function') {
                renderSpringOscilloscope(Number(cfg.scroll_k || 140), Number(cfg.scroll_c || 23.66));
            }
            if (typeof initAdobeColorWheel === 'function') initAdobeColorWheel();
            const isManageView = Boolean(document.querySelector('[data-manage-page]'));
            const hasSupabaseBridge = Boolean(
                window.__LUGATA_SUPABASE__ &&
                window.__LUGATA_SUPABASE__.url &&
                window.__LUGATA_SUPABASE__.anonKey
            );
            const isSearchCrawler = /Googlebot|Bingbot|Slurp|DuckDuckBot|Baiduspider|YandexBot/i.test(navigator.userAgent || '');
            if (isSearchCrawler && !hasSupabaseBridge && !isManageView) {
                return;
            }
            try {
                const [authRes, animRes, imgRes, projRes] = await Promise.all([
                    fetch('/api/auth/session'),
                    fetch('/api/animations'),
                    fetch('/api/images'),
                    fetch('/api/projects'),
                ]);
                let isAuthed = false;
                if (authRes.ok) {
                    const session = await authRes.json();
                    isAuthed = Boolean(session.authenticated);
                }
                if (animRes.ok) {
                    const snap = await animRes.json();
                    __studioSnapshotCache = snap;
                    applySoftcodeConfig(snap);
                    applyPortraitDom(snap.profile);
                }
                if (imgRes.ok) {
                    const media = await imgRes.json();
                    applyPortraitDom(media);
                    if (media.project_images) {
                        Object.entries(media.project_images).forEach(([id, url]) => applyProjectImageDom(id, url));
                    }
                }
                if (projRes.ok) {
                    const list = await projRes.json();
                    const sel = document.getElementById('drawer-project-id');
                    if (sel && Array.isArray(list) && list.length) {
                        sel.replaceChildren();
                        list.forEach((p) => {
                            const opt = document.createElement('option');
                            opt.value = String(p.id);
                            opt.textContent = `#${String(p.id).padStart(2, '0')} ${p.title}`;
                            sel.appendChild(opt);
                        });
                    }
                }
                if (isAuthed || document.querySelector('[data-manage-page]')) {
                    await loadStudioAdminRuntime();
                    const widget = document.getElementById('motion-studio-widget');
                    if (widget) widget.classList.toggle('hidden', !isAuthed);
                    const liveCfg = window.__lugataMotionConfig || {};
                    if (typeof syncStudioFields === 'function') syncStudioFields(liveCfg);
                    if (typeof renderSpringOscilloscope === 'function') {
                        renderSpringOscilloscope(Number(liveCfg.scroll_k || 140), Number(liveCfg.scroll_c || 23.66));
                    }
                    if (typeof initAdobeColorWheel === 'function') initAdobeColorWheel();
                    if (isAuthed && typeof refreshContactInbox === 'function') refreshContactInbox();
                    if (document.getElementById('manage-analytics-panel') && typeof refreshAnalyticsDashboard === 'function') {
                        refreshAnalyticsDashboard();
                    }
                }
            } catch (_) {}
        }
    "###
}

pub fn admin_script() -> &'static str {
    r###"
        // =========================================================================
        // 6. SOFTCODED MOTION STUDIO ADMIN RUNTIME (/manage & Authenticated Drawer)
        // =========================================================================

        function setStudioStatus(text) {
            document.querySelectorAll('[data-studio-status]').forEach((el) => {
                el.textContent = text;
            });
        }

        async function handleRootLogin(e) {
            if (e) e.preventDefault();
            const username = (document.getElementById('root-username')?.value || '').trim();
            const password = document.getElementById('root-password')?.value || '';
            const errEl = document.getElementById('root-login-error');
            if (errEl) errEl.textContent = '';
            try {
                const res = await fetch('/api/auth/login', {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify({ username, password }),
                });
                if (!res.ok) {
                    if (errEl) errEl.textContent = 'Invalid root username or password.';
                    return;
                }
                window.location.href = '/manage';
            } catch (_) {
                if (errEl) errEl.textContent = 'Authentication request failed.';
            }
        }

        async function handleRootLogout() {
            try {
                await fetch('/api/auth/logout', { method: 'POST' });
            } catch (_) {}
            window.location.href = '/';
        }

        function guardUnauthorized(res) {
            if (res && res.status === 401) {
                setStudioStatus('Root login required (/manage)');
                return true;
            }
            return false;
        }

        function toggleMotionStudio(forceState) {
            const drawer = document.getElementById('motion-studio-drawer');
            const btn = document.getElementById('motion-studio-toggle-btn');
            if (!drawer || !btn) return;
            const open = typeof forceState === 'boolean' ? forceState : drawer.classList.contains('hidden');
            drawer.classList.toggle('hidden', !open);
            drawer.setAttribute('aria-hidden', String(!open));
            btn.setAttribute('aria-expanded', String(open));
            if (open) {
                const cfg = window.__lugataMotionConfig || {};
                renderSpringOscilloscope(Number(cfg.scroll_k || 140), Number(cfg.scroll_c || 23.66));
            }
        }

        function renderSpringOscilloscope(k, c) {
            const safeK = Math.min(800, Math.max(15, Number(k) || 140));
            const safeC = Math.min(160, Math.max(2, Number(c) || 23.66));
            const zeta = safeC / (2 * Math.sqrt(safeK));
            const regime = zeta < 0.94 ? 'Underdamped' : (zeta <= 1.08 ? 'Critical' : 'Overdamped');

            document.querySelectorAll('[data-osc-badge]').forEach((el) => {
                el.textContent = `zeta=${zeta.toFixed(2)} - ${regime}`;
            });

            const sim = new JsRk4Spring('smooth', 0);
            sim.set_custom(safeK, safeC, 0.0005);
            sim.set_target(1);
            const steps = 72;
            const pts = [0];
            for (let i = 0; i < steps; i++) {
                pts.push(sim.step(1 / 60));
            }

            document.querySelectorAll('[data-osc-path]').forEach((pathEl) => {
                const svg = pathEl.closest('svg');
                const vb = svg?.viewBox?.baseVal;
                const w = vb && vb.width ? vb.width : 300;
                const h = vb && vb.height ? vb.height : 72;
                const yZero = h * 0.86;
                const yOne = h * 0.30;
                const span = yZero - yOne;
                const d = pts
                    .map((val, idx) => {
                        const x = (idx / steps) * w;
                        const y = Math.min(h - 4, Math.max(4, yZero - val * span));
                        return `${idx === 0 ? 'M' : 'L'}${x.toFixed(1)} ${y.toFixed(1)}`;
                    })
                    .join(' ');
                pathEl.setAttribute('d', d);
            });
        }

        function syncStudioFields(cfg) {
            const fields = ['scroll_k', 'scroll_c', 'bench_k', 'bench_c', 'hero_flip_deg', 'parallax_scale', 'stagger_ms', 'easing'];
            fields.forEach((key) => {
                const val = cfg[key];
                if (val === undefined) return;
                document.querySelectorAll(`[data-studio-field="${key}"]`).forEach((input) => {
                    if (document.activeElement !== input) input.value = String(val);
                });
                document.querySelectorAll(`[data-studio-val="${key}"]`).forEach((badge) => {
                    if (typeof val === 'number') {
                        badge.textContent = key === 'parallax_scale' ? val.toFixed(2) : (key === 'scroll_c' ? val.toFixed(1) : String(Math.round(val)));
                    } else {
                        badge.textContent = String(val);
                    }
                });
            });
        }

        const THEME_DEFAULT_COLORS = {
            'theme.dark_bg': '#08080a',
            'theme.dark_surface': '#111114',
            'theme.dark_text': '#f5f5f7',
            'theme.dark_accent': '#ffffff',
            'theme.light_bg': '#f7f7f5',
            'theme.light_surface': '#ffffff',
            'theme.light_text': '#0a0a0c',
            'theme.light_accent': '#0a0a0c',
        };

        const THEME_PRESETS = {
            'editorial-mono': { ...THEME_DEFAULT_COLORS },
            'midnight-slate': {
                'theme.dark_bg': '#070b14',
                'theme.dark_surface': '#101829',
                'theme.dark_text': '#e6edf8',
                'theme.dark_accent': '#38bdf8',
                'theme.light_bg': '#f4f7fb',
                'theme.light_surface': '#ffffff',
                'theme.light_text': '#0f172a',
                'theme.light_accent': '#0369a1',
            },
            'warm-paper': {
                'theme.dark_bg': '#14110f',
                'theme.dark_surface': '#1f1a16',
                'theme.dark_text': '#f5eee6',
                'theme.dark_accent': '#e7c28a',
                'theme.light_bg': '#f6f1e9',
                'theme.light_surface': '#fffdf9',
                'theme.light_text': '#1c1713',
                'theme.light_accent': '#7c4a21',
            },
            'forest-ink': {
                'theme.dark_bg': '#07110d',
                'theme.dark_surface': '#0f1d17',
                'theme.dark_text': '#e8f4ee',
                'theme.dark_accent': '#34d399',
                'theme.light_bg': '#f2f7f4',
                'theme.light_surface': '#ffffff',
                'theme.light_text': '#0b1b13',
                'theme.light_accent': '#047857',
            },
            'nordic-cobalt': {
                'theme.dark_bg': '#090a14',
                'theme.dark_surface': '#13162a',
                'theme.dark_text': '#eef0ff',
                'theme.dark_accent': '#818cf8',
                'theme.light_bg': '#f5f6fb',
                'theme.light_surface': '#ffffff',
                'theme.light_text': '#11142b',
                'theme.light_accent': '#3730a3',
            },
        };

        function onThemeColorInput(key, value) {
            const hex = normalizeThemeHex(value);
            if (!hex || !THEME_COLOR_MAP[key]) return;
            const rootStyle = document.documentElement.style;
            rootStyle.setProperty(THEME_COLOR_MAP[key], hex);
            if (key === 'theme.dark_accent') {
                rootStyle.setProperty('--theme-dark-on-accent', contrastOnHex(hex));
            } else if (key === 'theme.light_accent') {
                rootStyle.setProperty('--theme-light-on-accent', contrastOnHex(hex));
            }
            document.querySelectorAll(`[data-theme-color-picker="${key}"]`).forEach((el) => {
                if (el.value !== hex) el.value = hex;
            });
            document.querySelectorAll(`[data-theme-color-hex="${key}"]`).forEach((el) => {
                if (el.value !== hex) el.value = hex;
            });
            if (__studioSnapshotCache?.texts) __studioSnapshotCache.texts[key] = hex;
            document.querySelectorAll(`[data-copy-editor="${key}"]`).forEach((el) => {
                el.value = hex;
            });
            updateThemeLivePreview();
        }

        const __adobeWheelState = {
            hue: 210,
            sat: 72,
            light: 58,
            tint: 35,
            rule: 'analogous',
            target: 'both',
        };

        function hslToRgb(h, s, l) {
            const hn = ((h % 360) + 360) % 360;
            const sn = Math.max(0, Math.min(100, s)) / 100;
            const ln = Math.max(0, Math.min(100, l)) / 100;
            const c = (1 - Math.abs(2 * ln - 1)) * sn;
            const x = c * (1 - Math.abs(((hn / 60) % 2) - 1));
            const m = ln - c / 2;
            let r1 = 0, g1 = 0, b1 = 0;
            if (hn < 60) { r1 = c; g1 = x; }
            else if (hn < 120) { r1 = x; g1 = c; }
            else if (hn < 180) { g1 = c; b1 = x; }
            else if (hn < 240) { g1 = x; b1 = c; }
            else if (hn < 300) { r1 = x; b1 = c; }
            else { r1 = c; b1 = x; }
            return [
                Math.round((r1 + m) * 255),
                Math.round((g1 + m) * 255),
                Math.round((b1 + m) * 255),
            ];
        }

        function hslToHex(h, s, l) {
            const [r, g, b] = hslToRgb(h, s, l);
            return '#' + [r, g, b].map((v) => v.toString(16).padStart(2, '0')).join('');
        }

        function hexToHsl(hex) {
            const [r0, g0, b0] = hexToRgb(hex).map((v) => v / 255);
            const max = Math.max(r0, g0, b0), min = Math.min(r0, g0, b0);
            const d = max - min;
            let h = 0;
            if (d !== 0) {
                if (max === r0) h = ((g0 - b0) / d) % 6;
                else if (max === g0) h = (b0 - r0) / d + 2;
                else h = (r0 - g0) / d + 4;
                h *= 60;
                if (h < 0) h += 360;
            }
            const l = (max + min) / 2;
            const s = d === 0 ? 0 : d / (1 - Math.abs(2 * l - 1));
            return { h: Math.round(h), s: Math.round(s * 100), l: Math.round(l * 100) };
        }

        function relLuminance(hex) {
            const vals = hexToRgb(hex).map((v) => {
                const c = v / 255;
                return c <= 0.03928 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
            });
            return 0.2126 * vals[0] + 0.7152 * vals[1] + 0.0722 * vals[2];
        }

        function wcagContrast(hexA, hexB) {
            const l1 = relLuminance(hexA);
            const l2 = relLuminance(hexB);
            const hi = Math.max(l1, l2);
            const lo = Math.min(l1, l2);
            return (hi + 0.05) / (lo + 0.05);
        }

        function getActiveThemeValue(key) {
            const rawHex = document.querySelector(`[data-theme-color-hex="${key}"]`)?.value
                || document.documentElement.style.getPropertyValue(THEME_COLOR_MAP[key])
                || __studioSnapshotCache?.texts?.[key]
                || THEME_DEFAULT_COLORS[key];
            return normalizeThemeHex(rawHex) || THEME_DEFAULT_COLORS[key];
        }

        function harmonyPinsForState(st) {
            const h = st.hue;
            const s = st.sat;
            const l = st.light;
            if (st.rule === 'monochromatic') {
                return [
                    { h, s, l, primary: true },
                    { h, s: Math.max(12, s * 0.65), l: Math.max(15, l - 22) },
                    { h, s: Math.max(10, s * 0.45), l: Math.min(92, l + 22) },
                    { h, s: Math.max(8, s * 0.25), l: 18 },
                ];
            }
            if (st.rule === 'complementary') {
                return [
                    { h, s, l, primary: true },
                    { h: (h + 180) % 360, s, l },
                    { h, s: Math.max(12, s * 0.45), l: 22 },
                    { h: (h + 180) % 360, s: Math.max(10, s * 0.35), l: 88 },
                ];
            }
            if (st.rule === 'triad') {
                return [
                    { h, s, l, primary: true },
                    { h: (h + 120) % 360, s: Math.max(24, s * 0.85), l },
                    { h: (h + 240) % 360, s: Math.max(24, s * 0.85), l },
                    { h, s: Math.max(10, s * 0.3), l: 20 },
                ];
            }
            if (st.rule === 'split-complementary') {
                return [
                    { h, s, l, primary: true },
                    { h: (h + 150) % 360, s: Math.max(24, s * 0.85), l },
                    { h: (h + 210) % 360, s: Math.max(24, s * 0.85), l },
                    { h, s: Math.max(10, s * 0.3), l: 20 },
                ];
            }
            if (st.rule === 'golden-phi') {
                return [
                    { h, s, l, primary: true },
                    { h: (h + 137.508) % 360, s: Math.max(30, s * 0.92), l },
                    { h: (h + 275.016) % 360, s: Math.max(24, s * 0.8), l },
                    { h: (h + 52.523) % 360, s: Math.max(18, s * 0.65), l: 24 },
                ];
            }
            if (st.rule === 'compound') {
                return [
                    { h, s, l, primary: true },
                    { h: (h + 25) % 360, s: Math.max(28, s * 0.9), l },
                    { h: (h + 165) % 360, s: Math.max(24, s * 0.8), l },
                    { h: (h + 195) % 360, s: Math.max(18, s * 0.65), l: 24 },
                ];
            }
            // analogous default
            return [
                { h, s, l, primary: true },
                { h: (h + 28) % 360, s: Math.max(20, s * 0.85), l },
                { h: (h + 332) % 360, s: Math.max(20, s * 0.85), l },
                { h, s: Math.max(10, s * 0.3), l: 18 },
            ];
        }

        function applyHarmonyFromWheel() {
            const pins = harmonyPinsForState(__adobeWheelState);
            const base = pins[0];
            const surfHue = base.h;
            const tintRatio = __adobeWheelState.tint / 100;

            const darkAccent = hslToHex(base.h, base.s, Math.max(54, Math.min(80, base.l)));
            const lightAccent = hslToHex(base.h, Math.min(90, base.s + 6), Math.max(28, Math.min(44, base.l - 18)));
            const darkBg = hslToHex(surfHue, Math.round(tintRatio * 34), 6 + Math.round(tintRatio * 3));
            const darkSurface = hslToHex(surfHue, Math.round(tintRatio * 32), 11 + Math.round(tintRatio * 5));
            const darkText = hslToHex(surfHue, Math.round(tintRatio * 18), 94);
            const lightBg = hslToHex(surfHue, Math.round(tintRatio * 28), 95 - Math.round(tintRatio * 3));
            const lightSurface = hslToHex(surfHue, Math.round(tintRatio * 14), 99);
            const lightText = hslToHex(surfHue, Math.round(tintRatio * 24), 9);

            if (__adobeWheelState.target === 'both' || __adobeWheelState.target === 'dark') {
                onThemeColorInput('theme.dark_bg', darkBg);
                onThemeColorInput('theme.dark_surface', darkSurface);
                onThemeColorInput('theme.dark_text', darkText);
                onThemeColorInput('theme.dark_accent', darkAccent);
            }
            if (__adobeWheelState.target === 'both' || __adobeWheelState.target === 'light') {
                onThemeColorInput('theme.light_bg', lightBg);
                onThemeColorInput('theme.light_surface', lightSurface);
                onThemeColorInput('theme.light_text', lightText);
                onThemeColorInput('theme.light_accent', lightAccent);
            }

            const readout = document.getElementById('wheel-hsl-readout');
            if (readout) {
                readout.textContent = `H ${Math.round(__adobeWheelState.hue)}\u00B0 - S ${Math.round(__adobeWheelState.sat)}% - L ${Math.round(__adobeWheelState.light)}%`;
            }
            drawAdobeColorWheel();
            setStudioStatus(`Harmony: ${__adobeWheelState.rule} (${darkAccent})`);
        }

        function drawAdobeColorWheel() {
            const canvas = document.getElementById('adobe-color-wheel');
            if (!canvas) return;
            const ctx = canvas.getContext('2d');
            if (!ctx) return;

            const dpr = Math.min(window.devicePixelRatio || 1, 2);
            const cssSize = 240;
            const pxSize = cssSize * dpr;
            if (canvas.width !== pxSize || canvas.height !== pxSize) {
                canvas.width = pxSize;
                canvas.height = pxSize;
            }
            ctx.save();
            ctx.scale(dpr, dpr);

            const cx = cssSize / 2;
            const cy = cssSize / 2;
            const radius = cssSize / 2 - 10;

            if (!canvas.__wheelBitmap) {
                const off = document.createElement('canvas');
                off.width = cssSize;
                off.height = cssSize;
                const octx = off.getContext('2d');
                const img = octx.createImageData(cssSize, cssSize);
                const data = img.data;
                for (let y = 0; y < cssSize; y++) {
                    for (let x = 0; x < cssSize; x++) {
                        const dx = x - cx;
                        const dy = y - cy;
                        const dist = Math.hypot(dx, dy);
                        const idx = (y * cssSize + x) * 4;
                        if (dist <= radius) {
                            const angle = ((Math.atan2(dy, dx) * 180) / Math.PI + 360) % 360;
                            const sat = Math.min(100, (dist / radius) * 100);
                            const [r, g, b] = hslToRgb(angle, sat, 54);
                            data[idx] = r;
                            data[idx + 1] = g;
                            data[idx + 2] = b;
                            data[idx + 3] = dist > radius - 1.5 ? Math.round((radius - dist) / 1.5 * 255) : 255;
                        } else {
                            data[idx + 3] = 0;
                        }
                    }
                }
                octx.putImageData(img, 0, 0);
                canvas.__wheelBitmap = off;
            }

            ctx.clearRect(0, 0, cssSize, cssSize);
            ctx.drawImage(canvas.__wheelBitmap, 0, 0);

            ctx.beginPath();
            ctx.arc(cx, cy, radius, 0, Math.PI * 2);
            ctx.strokeStyle = 'rgba(255,255,255,0.22)';
            ctx.lineWidth = 1.5;
            ctx.stroke();

            const pins = harmonyPinsForState(__adobeWheelState);
            const coords = pins.map((pin) => {
                const rad = (pin.h * Math.PI) / 180;
                const rr = (Math.min(100, Math.max(0, pin.s)) / 100) * (radius - 4);
                return {
                    x: cx + Math.cos(rad) * rr,
                    y: cy + Math.sin(rad) * rr,
                    color: hslToHex(pin.h, pin.s, pin.l),
                    primary: !!pin.primary,
                };
            });

            ctx.strokeStyle = 'rgba(255,255,255,0.85)';
            ctx.lineWidth = 1.5;
            coords.forEach((pt) => {
                ctx.beginPath();
                ctx.moveTo(cx, cy);
                ctx.lineTo(pt.x, pt.y);
                ctx.stroke();
            });

            coords.forEach((pt) => {
                const pr = pt.primary ? 9 : 6;
                ctx.beginPath();
                ctx.arc(pt.x, pt.y, pr + 2, 0, Math.PI * 2);
                ctx.fillStyle = 'rgba(0,0,0,0.55)';
                ctx.fill();

                ctx.beginPath();
                ctx.arc(pt.x, pt.y, pr, 0, Math.PI * 2);
                ctx.fillStyle = pt.color;
                ctx.fill();
                ctx.strokeStyle = '#ffffff';
                ctx.lineWidth = pt.primary ? 2.5 : 1.75;
                ctx.stroke();
            });

            ctx.restore();
        }

        function updateThemeLivePreview() {
            const preview = document.getElementById('theme-live-preview');
            if (!preview) return;
            const isDark = document.documentElement.classList.contains('dark');
            const bg = getActiveThemeValue(isDark ? 'theme.dark_bg' : 'theme.light_bg');
            const sf = getActiveThemeValue(isDark ? 'theme.dark_surface' : 'theme.light_surface');
            const tx = getActiveThemeValue(isDark ? 'theme.dark_text' : 'theme.light_text');
            const ac = getActiveThemeValue(isDark ? 'theme.dark_accent' : 'theme.light_accent');

            preview.style.backgroundColor = bg;
            preview.style.color = tx;
            const pill = document.getElementById('preview-nav-pill');
            if (pill) { pill.style.backgroundColor = sf; pill.style.color = tx; }
            const card = document.getElementById('preview-card');
            if (card) { card.style.backgroundColor = sf; card.style.color = tx; }
            const cta = document.getElementById('preview-accent-cta');
            if (cta) {
                cta.style.backgroundColor = ac;
                cta.style.color = contrastOnHex(ac);
            }

            const ratio = wcagContrast(tx, bg);
            const grade = ratio >= 7 ? 'AAA' : (ratio >= 4.5 ? 'AA' : 'LOW');
            const badge = document.getElementById('theme-contrast-badge');
            if (badge) {
                badge.textContent = `WCAG ${grade} - ${ratio.toFixed(1)}:1`;
            }

            const slots = { bg, surface: sf, text: tx, accent: ac };
            Object.entries(slots).forEach(([slot, hex]) => {
                const wrap = document.querySelector(`#theme-swatch-strip [data-swatch-slot="${slot}"]`);
                if (!wrap) return;
                const box = wrap.querySelector('[data-swatch-box]');
                const txt = wrap.querySelector('[data-swatch-hex]');
                if (box) box.style.backgroundColor = hex;
                if (txt) txt.textContent = hex;
            });
        }

        function setThemeHarmonyRule(rule) {
            __adobeWheelState.rule = rule;
            document.querySelectorAll('[data-harmony-rule]').forEach((btn) => {
                const active = btn.dataset.harmonyRule === rule;
                btn.setAttribute('aria-pressed', String(active));
                btn.className = active
                    ? 'px-3 py-1.5 rounded-full text-[11px] font-medium bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 cursor-pointer transition-colors'
                    : 'px-3 py-1.5 rounded-full text-[11px] font-medium border border-black/15 dark:border-white/15 text-neutral-700 dark:text-neutral-300 hover:border-black/45 dark:hover:border-white/45 cursor-pointer transition-colors';
            });
            applyHarmonyFromWheel();
        }

        function setWheelTargetMode(mode) {
            __adobeWheelState.target = mode;
            document.querySelectorAll('[data-wheel-target]').forEach((btn) => {
                const active = btn.dataset.wheelTarget === mode;
                btn.setAttribute('aria-pressed', String(active));
                btn.className = active
                    ? 'px-2.5 py-1 rounded-full text-[10px] font-mono bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 cursor-pointer transition-colors'
                    : 'px-2.5 py-1 rounded-full text-[10px] font-mono border border-black/15 dark:border-white/15 text-neutral-600 dark:text-neutral-300 cursor-pointer transition-colors';
            });
            applyHarmonyFromWheel();
        }

        function onWheelControlChange() {
            const lEl = document.getElementById('wheel-lightness');
            const tEl = document.getElementById('wheel-tint');
            if (lEl) {
                __adobeWheelState.light = Number(lEl.value);
                const v = document.getElementById('wheel-lightness-val');
                if (v) v.textContent = `${__adobeWheelState.light}%`;
            }
            if (tEl) {
                __adobeWheelState.tint = Number(tEl.value);
                const v = document.getElementById('wheel-tint-val');
                if (v) v.textContent = `${__adobeWheelState.tint}%`;
            }
            applyHarmonyFromWheel();
        }

        function initAdobeColorWheel() {
            const canvas = document.getElementById('adobe-color-wheel');
            if (!canvas) return;
            const initialAccent = getActiveThemeValue('theme.dark_accent');
            const hsl = hexToHsl(initialAccent);
            if (hsl.s > 8) {
                __adobeWheelState.hue = hsl.h;
                __adobeWheelState.sat = Math.max(20, hsl.s);
                __adobeWheelState.light = Math.min(84, Math.max(22, hsl.l));
                const lEl = document.getElementById('wheel-lightness');
                const lVal = document.getElementById('wheel-lightness-val');
                if (lEl) lEl.value = String(__adobeWheelState.light);
                if (lVal) lVal.textContent = `${__adobeWheelState.light}%`;
            }
            drawAdobeColorWheel();
            updateThemeLivePreview();

            if (canvas.__wheelBound) return;
            canvas.__wheelBound = true;
            let dragging = false;

            const pickPoint = (ev) => {
                const r = canvas.getBoundingClientRect();
                if (!r.width || !r.height) return;
                const cx = r.left + r.width / 2;
                const cy = r.top + r.height / 2;
                const dx = ev.clientX - cx;
                const dy = ev.clientY - cy;
                const maxR = Math.max(10, Math.min(r.width, r.height) / 2 - 10);
                const dist = Math.min(maxR, Math.hypot(dx, dy));
                __adobeWheelState.hue = ((Math.atan2(dy, dx) * 180) / Math.PI + 360) % 360;
                __adobeWheelState.sat = Math.round((dist / maxR) * 100);
                applyHarmonyFromWheel();
            };

            canvas.addEventListener('pointerdown', (ev) => {
                dragging = true;
                try { canvas.setPointerCapture(ev.pointerId); } catch (_) {}
                pickPoint(ev);
            });
            canvas.addEventListener('pointermove', (ev) => {
                if (dragging) pickPoint(ev);
            });
            const stopDrag = () => { dragging = false; };
            canvas.addEventListener('pointerup', stopDrag);
            canvas.addEventListener('pointercancel', stopDrag);
        }

        function applyThemePreset(slug) {
            const palette = THEME_PRESETS[slug];
            if (!palette) return;
            Object.entries(palette).forEach(([key, hex]) => onThemeColorInput(key, hex));
            setStudioStatus(`Theme preview: ${slug} (Save to persist)`);
        }

        async function saveThemeColorsToDb(e) {
            if (e) e.preventDefault();
            const payload = {};
            Object.keys(THEME_COLOR_MAP).forEach((key) => {
                const raw = document.querySelector(`[data-theme-color-hex="${key}"]`)?.value
                    || document.querySelector(`[data-theme-color-picker="${key}"]`)?.value;
                const hex = normalizeThemeHex(raw);
                if (hex) payload[key] = hex;
            });
            setStudioStatus('Saving theme colors...');
            try {
                const res = await fetch('/api/texts', {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify(payload),
                });
                if (guardUnauthorized(res)) return;
                if (!res.ok) throw new Error('HTTP ' + res.status);
                const data = await res.json();
                if (data?.values) {
                    if (__studioSnapshotCache) __studioSnapshotCache.texts = data.values;
                    applySiteTextsDom(data.values);
                }
                setStudioStatus('Theme colors saved');
            } catch (_) {
                setStudioStatus('Theme save failed');
            }
        }

        async function resetThemeColorsToDb() {
            applyThemeColorsDom(THEME_DEFAULT_COLORS);
            setStudioStatus('Resetting theme colors...');
            try {
                const res = await fetch('/api/texts', {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify(THEME_DEFAULT_COLORS),
                });
                if (guardUnauthorized(res)) return;
                if (!res.ok) throw new Error('HTTP ' + res.status);
                const data = await res.json();
                if (data?.values) {
                    if (__studioSnapshotCache) __studioSnapshotCache.texts = data.values;
                    applySiteTextsDom(data.values);
                }
                setStudioStatus('Default theme restored');
            } catch (_) {
                setStudioStatus('Theme reset failed');
            }
        }

        function switchManageTab(tab) {
            document.querySelectorAll('[data-manage-tab]').forEach((btn) => {
                const active = btn.dataset.manageTab === tab;
                btn.setAttribute('aria-selected', String(active));
                btn.className = active
                    ? 'manage-workspace-tab is-active px-3.5 py-1.5 rounded-full text-xs font-medium bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 cursor-pointer transition-all inline-flex items-center'
                    : 'manage-workspace-tab px-3.5 py-1.5 rounded-full text-xs font-medium border border-black/15 dark:border-white/15 text-neutral-700 dark:text-neutral-300 hover:border-black/40 dark:hover:border-white/40 cursor-pointer transition-all inline-flex items-center';
            });
            document.querySelectorAll('[data-manage-panel]').forEach((panel) => {
                const show = tab === 'all' || panel.dataset.managePanel === tab;
                panel.classList.toggle('hidden', !show);
            });
            if (tab === 'analytics' || tab === 'all') {
                if (typeof refreshAnalyticsDashboard === 'function') refreshAnalyticsDashboard();
            }
            if (tab === 'inbox' || tab === 'all') {
                if (typeof refreshContactInbox === 'function') refreshContactInbox();
            }
        }

        let __activeCopyGroup = 'menus';
        function switchCopyGroupTab(group) {
            __activeCopyGroup = group || 'menus';
            document.querySelectorAll('[data-copy-group-btn]').forEach((btn) => {
                const active = btn.dataset.copyGroupBtn === __activeCopyGroup;
                btn.setAttribute('aria-selected', String(active));
                btn.className = active
                    ? 'copy-group-tab is-active px-3 py-1.5 rounded-full text-[11px] font-medium bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 cursor-pointer transition-all'
                    : 'copy-group-tab px-3 py-1.5 rounded-full text-[11px] font-medium border border-black/15 dark:border-white/15 text-neutral-700 dark:text-neutral-300 hover:border-black/40 dark:hover:border-white/40 cursor-pointer transition-all';
            });
            filterCopyFields();
        }

        function filterCopyFields() {
            const q = (document.getElementById('copy-search-input')?.value || '').trim().toLowerCase();
            document.querySelectorAll('[data-copy-item]').forEach((item) => {
                const hay = item.dataset.copySearch || '';
                const grpMatch = __activeCopyGroup === 'all' || item.dataset.copyGroup === __activeCopyGroup;
                const show = q ? hay.includes(q) : grpMatch;
                item.classList.toggle('hidden', !show);
            });
        }

        async function saveSiteTextsToDb(e) {
            if (e) e.preventDefault();
            const payload = {};
            document.querySelectorAll('[data-copy-editor]').forEach((el) => {
                const key = el.dataset.copyEditor;
                const val = (el.value || '').trim();
                if (key && val) payload[key] = val;
            });
            setStudioStatus('Saving all texts...');
            try {
                const res = await fetch('/api/texts', {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify(payload),
                });
                if (guardUnauthorized(res)) return;
                if (!res.ok) throw new Error('HTTP ' + res.status);
                const data = await res.json();
                if (data?.values) {
                    if (__studioSnapshotCache) __studioSnapshotCache.texts = data.values;
                    applySiteTextsDom(data.values);
                }
                setStudioStatus('All texts & menu tabs saved');
            } catch (_) {
                setStudioStatus('Text save failed');
            }
        }

        async function resetSiteTextsToDb() {
            setStudioStatus('Resetting texts...');
            try {
                const res = await fetch('/api/texts/reset', { method: 'POST' });
                if (guardUnauthorized(res)) return;
                if (!res.ok) throw new Error('HTTP ' + res.status);
                const data = await res.json();
                if (data?.values) {
                    if (__studioSnapshotCache) __studioSnapshotCache.texts = data.values;
                    applySiteTextsDom(data.values);
                }
                setStudioStatus('Default texts restored');
            } catch (_) {
                setStudioStatus('Reset texts failed');
            }
        }

        function toggleEditProjectRow(id) {
            const form = document.getElementById(`edit-project-form-${id}`);
            if (form) form.classList.toggle('hidden');
        }

        async function saveProjectEditToDb(e, id) {
            if (e) e.preventDefault();
            const title = (document.getElementById(`edit-proj-title-${id}`)?.value || '').trim();
            const description = (document.getElementById(`edit-proj-desc-${id}`)?.value || '').trim();
            const tech_stack = (document.getElementById(`edit-proj-stack-${id}`)?.value || '')
                .split(',').map((s) => s.trim()).filter(Boolean);
            if (!title || !description) return;
            setStudioStatus(`Updating project #${id}...`);
            try {
                const res = await fetch(`/api/projects/${id}`, {
                    method: 'PUT',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify({ title, description, tech_stack }),
                });
                if (guardUnauthorized(res)) return;
                if (!res.ok) throw new Error('HTTP ' + res.status);
                const updated = await res.json();
                const tEl = document.querySelector(`[data-project-row-title="${id}"]`);
                const dEl = document.querySelector(`[data-project-row-desc="${id}"]`);
                const sEl = document.querySelector(`[data-project-row-stack="${id}"]`);
                if (tEl) tEl.textContent = updated.title;
                if (dEl) dEl.textContent = updated.description;
                if (sEl && Array.isArray(updated.tech_stack)) sEl.textContent = updated.tech_stack.join(', ');
                document.getElementById(`edit-project-form-${id}`)?.classList.add('hidden');
                setStudioStatus(`Updated project #${id}`);
            } catch (_) {
                setStudioStatus('Project update failed');
            }
        }

        function readStudioPayloadFromDom() {
            const cfg = { ...(window.__lugataMotionConfig || {}) };
            document.querySelectorAll('[data-studio-field]').forEach((el) => {
                const key = el.dataset.studioField;
                if (!key) return;
                cfg[key] = el.tagName === 'SELECT' ? el.value : Number(el.value);
            });
            return cfg;
        }

        function onStudioSliderChange() {
            const evTarget = typeof event !== 'undefined' ? event?.target : null;
            const changedKey = evTarget?.dataset?.studioField;
            const next = { ...(window.__lugataMotionConfig || {}) };
            if (changedKey) {
                next[changedKey] = evTarget.tagName === 'SELECT' ? evTarget.value : Number(evTarget.value);
                if (changedKey === 'scroll_k') next.bench_k = next.scroll_k;
                if (changedKey === 'scroll_c') next.bench_c = next.scroll_c;
            } else {
                Object.assign(next, readStudioPayloadFromDom());
            }
            applySoftcodeConfig(next);
            setStudioStatus('Live preview (unsaved)');
        }

        async function applyStudioPreset(slug) {
            setStudioStatus(`Applying ${slug}...`);
            try {
                const res = await fetch('/api/animations', {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify({ active_preset: slug }),
                });
                if (guardUnauthorized(res)) return;
                if (!res.ok) throw new Error('HTTP ' + res.status);
                const snap = await res.json();
                __studioSnapshotCache = snap;
                applySoftcodeConfig(snap);
                syncPresetButtonsDom(snap);
                setStudioStatus(`Active: ${slug}`);
            } catch (_) {
                setStudioStatus('Failed to apply preset');
            }
        }

        function syncPresetButtonsDom(snap) {
            const wrap = document.getElementById('studio-presets-list');
            if (!wrap || !snap?.presets) return;
            wrap.replaceChildren();
            snap.presets.forEach((p) => {
                const btn = document.createElement('button');
                btn.type = 'button';
                btn.dataset.studioPreset = p.slug;
                const active = p.slug === snap.global?.active_preset;
                btn.className = active
                    ? 'studio-preset-pill is-active px-3 py-1.5 rounded-full text-xs font-medium bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 transition-all cursor-pointer'
                    : 'studio-preset-pill px-3 py-1.5 rounded-full text-xs font-medium border border-black/15 dark:border-white/15 text-neutral-700 dark:text-neutral-300 hover:border-black/40 dark:hover:border-white/40 transition-all cursor-pointer';
                btn.onclick = () => applyStudioPreset(p.slug);
                const spanK = document.createElement('span');
                spanK.className = 'font-mono text-[10px] opacity-60';
                spanK.textContent = ` k=${Math.round(p.stiffness_k)}`;
                btn.textContent = p.label;
                btn.appendChild(spanK);
                wrap.appendChild(btn);
            });
        }

        async function saveStudioConfigToDb(e) {
            if (e) e.preventDefault();
            const cfg = window.__lugataMotionConfig || readStudioPayloadFromDom();
            setStudioStatus('Saving to DB...');
            try {
                const res = await fetch('/api/animations', {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify({
                        scroll_k: cfg.scroll_k,
                        scroll_c: cfg.scroll_c,
                        bench_k: cfg.scroll_k,
                        bench_c: cfg.scroll_c,
                        easing: cfg.easing,
                        parallax_scale: cfg.parallax_scale,
                        stagger_ms: Math.round(Number(cfg.stagger_ms || 40)),
                        hero_flip_deg: cfg.hero_flip_deg,
                        wave_speed: cfg.wave_speed ?? 1.0,
                        smooth_scroll: cfg.smooth_scroll !== false,
                    }),
                });
                if (guardUnauthorized(res)) return;
                if (!res.ok) throw new Error('HTTP ' + res.status);
                const snap = await res.json();
                __studioSnapshotCache = snap;
                applySoftcodeConfig(snap);
                setStudioStatus('Saved to DB');
            } catch (_) {
                setStudioStatus('Save failed');
            }
        }

        async function createCustomPreset(e) {
            e.preventDefault();
            const slug = document.getElementById('preset-slug')?.value?.trim() || '';
            const label = document.getElementById('preset-label')?.value?.trim() || '';
            const stiffness_k = Number(document.getElementById('preset-k')?.value || 200);
            const damping_c = Number(document.getElementById('preset-c')?.value || 18);
            const easing = document.getElementById('preset-easing')?.value || 'cubic_in_out';
            if (!slug || !label) return;
            setStudioStatus('Saving preset...');
            try {
                const res = await fetch('/api/animations/presets', {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify({ slug, label, stiffness_k, damping_c, easing, activate: true }),
                });
                if (guardUnauthorized(res)) return;
                if (!res.ok) throw new Error('HTTP ' + res.status);
                const snap = await res.json();
                __studioSnapshotCache = snap;
                applySoftcodeConfig(snap);
                syncPresetButtonsDom(snap);
                setStudioStatus(`Preset '${slug}' saved`);
            } catch (_) {
                setStudioStatus('Preset error');
            }
        }

        async function saveSectionMotion(sectionKey) {
            const enabled = document.querySelector(`[data-sec-enabled="${sectionKey}"]`)?.checked ?? true;
            const preset = document.querySelector(`[data-sec-preset="${sectionKey}"]`)?.value || 'smooth';
            const stiffness_k = Number(document.querySelector(`[data-sec-k="${sectionKey}"]`)?.value || 140);
            const damping_c = Number(document.querySelector(`[data-sec-c="${sectionKey}"]`)?.value || 23.66);
            const stagger_ms = Math.round(Number(document.querySelector(`[data-sec-stagger="${sectionKey}"]`)?.value || 40));
            setStudioStatus(`Saving #${sectionKey}...`);
            try {
                const res = await fetch('/api/animations', {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify({ section: sectionKey, preset, stiffness_k, damping_c, stagger_ms, enabled }),
                });
                if (guardUnauthorized(res)) return;
                if (!res.ok) throw new Error('HTTP ' + res.status);
                const snap = await res.json();
                __studioSnapshotCache = snap;
                applySoftcodeConfig(snap);
                setStudioStatus(`#${sectionKey} updated`);
            } catch (_) {
                setStudioStatus('Section save failed');
            }
        }

        async function resetStudioConfig() {
            setStudioStatus('Resetting...');
            try {
                const res = await fetch('/api/animations/reset', { method: 'POST' });
                if (guardUnauthorized(res)) return;
                if (!res.ok) throw new Error('HTTP ' + res.status);
                const snap = await res.json();
                __studioSnapshotCache = snap;
                applySoftcodeConfig(snap);
                syncPresetButtonsDom(snap);
                setStudioStatus('Defaults restored');
            } catch (_) {
                setStudioStatus('Reset failed');
            }
        }

        async function createProjectInDb(e) {
            e.preventDefault();
            const title = document.getElementById('new-proj-title')?.value?.trim() || '';
            const description = document.getElementById('new-proj-desc')?.value?.trim() || '';
            const tech_stack = (document.getElementById('new-proj-stack')?.value || '')
                .split(',').map((s) => s.trim()).filter(Boolean);
            const image_url = document.getElementById('new-proj-image')?.value?.trim() || '';
            if (!title || !description) return;
            setStudioStatus('Adding project...');
            try {
                const res = await fetch('/api/projects', {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify({ title, description, tech_stack, image_url }),
                });
                if (guardUnauthorized(res)) return;
                if (!res.ok) throw new Error('HTTP ' + res.status);
                window.location.reload();
            } catch (_) {
                setStudioStatus('Create failed');
            }
        }

        async function deleteProjectFromDb(id) {
            setStudioStatus(`Deleting #${id}...`);
            try {
                const res = await fetch(`/api/projects/${id}`, { method: 'DELETE' });
                if (guardUnauthorized(res)) return;
                if (!res.ok) throw new Error('HTTP ' + res.status);
                document.getElementById(`manage-project-row-${id}`)?.remove();
                setStudioStatus(`Deleted #${id}`);
            } catch (_) {
                setStudioStatus('Delete failed');
            }
        }

        async function saveProfileToDb(e) {
            e.preventDefault();
            const payload = {
                display_name: document.getElementById('prof-display-name')?.value || '',
                role_tag: document.getElementById('prof-role-tag')?.value || '',
                quote: document.getElementById('prof-quote')?.value || '',
                campus: document.getElementById('prof-campus')?.value || '',
                email_primary: document.getElementById('prof-email-primary')?.value || '',
                whatsapp: document.getElementById('prof-whatsapp')?.value || '',
            };
            setStudioStatus('Saving profile...');
            try {
                const res = await fetch('/api/profile', {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify(payload),
                });
                if (guardUnauthorized(res)) return;
                if (!res.ok) throw new Error('HTTP ' + res.status);
                const prof = await res.json();
                if (__studioSnapshotCache) __studioSnapshotCache.profile = prof;
                applySiteTextsDom({
                    'hero.display_name': prof.display_name,
                    'hero.role_tag': prof.role_tag,
                    'hero.quote': prof.quote,
                    'hero.campus': prof.campus,
                    'contact.email': prof.email_primary,
                    'contact.whatsapp': prof.whatsapp,
                });
                setStudioStatus('Profile saved');
            } catch (_) {
                setStudioStatus('Profile error');
            }
        }

        async function uploadStudioImage(ev, target) {
            const file = ev?.target?.files?.[0];
            if (!file) return;
            setStudioStatus(`Uploading ${target}...`);
            try {
                const res = await fetch(`/api/images/upload/${encodeURIComponent(target)}`, {
                    method: 'POST',
                    body: file,
                });
                if (guardUnauthorized(res)) return;
                if (!res.ok) throw new Error('HTTP ' + res.status);
                const data = await res.json();
                const bustedUrl = `${data.url}?v=${Date.now()}`;
                if (target === 'portrait') {
                    const prof = { ...(__studioSnapshotCache?.profile || {}), avatar_url: bustedUrl };
                    if (__studioSnapshotCache) __studioSnapshotCache.profile = prof;
                    applyPortraitDom(prof);
                } else if (target === 'portrait-back') {
                    const prof = { ...(__studioSnapshotCache?.profile || {}), avatar_back_url: bustedUrl };
                    if (__studioSnapshotCache) __studioSnapshotCache.profile = prof;
                    applyPortraitDom(prof);
                } else if (target.startsWith('project-')) {
                    const id = target.replace('project-', '');
                    applyProjectImageDom(id, bustedUrl);
                }
                setStudioStatus(`Uploaded ${target}`);
            } catch (_) {
                setStudioStatus('Upload failed');
            } finally {
                if (ev?.target) ev.target.value = '';
            }
        }

        function uploadDrawerProjectImage(ev) {
            const id = document.getElementById('drawer-project-id')?.value || '1';
            uploadStudioImage(ev, `project-${id}`);
        }

        async function setPortraitFilter(mode) {
            const next = { ...(__studioSnapshotCache?.profile || {}), avatar_filter: mode };
            if (__studioSnapshotCache) __studioSnapshotCache.profile = next;
            applyPortraitDom(next);
            setStudioStatus(`Filter: ${mode}`);
            try {
                const res = await fetch('/api/profile', {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify({ avatar_filter: mode }),
                });
                if (guardUnauthorized(res)) return;
                if (res.ok) {
                    const prof = await res.json();
                    if (__studioSnapshotCache) __studioSnapshotCache.profile = prof;
                    applyPortraitDom(prof);
                }
            } catch (_) {}
        }

        async function saveMediaUrlsToDb(e) {
            if (e) e.preventDefault();
            const avatar_url = document.getElementById('media-avatar-url')?.value?.trim() || '/assets/images/portrait.png';
            const avatar_back_url = document.getElementById('media-avatar-back-url')?.value?.trim() || '';
            setStudioStatus('Saving media URLs...');
            try {
                const res = await fetch('/api/profile', {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify({ avatar_url, avatar_back_url }),
                });
                if (guardUnauthorized(res)) return;
                if (!res.ok) throw new Error('HTTP ' + res.status);
                const prof = await res.json();
                if (__studioSnapshotCache) __studioSnapshotCache.profile = prof;
                applyPortraitDom(prof);
                setStudioStatus('Media URLs saved');
            } catch (_) {
                setStudioStatus('Media URL error');
            }
        }

        async function resetPortraitImage() {
            setStudioStatus('Resetting portrait...');
            try {
                const res = await fetch('/api/profile', {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify({
                        avatar_url: '/assets/images/portrait.png',
                        avatar_back_url: '',
                        avatar_filter: 'editorial-mono',
                    }),
                });
                if (guardUnauthorized(res)) return;
                if (!res.ok) throw new Error('HTTP ' + res.status);
                const prof = await res.json();
                if (__studioSnapshotCache) __studioSnapshotCache.profile = prof;
                applyPortraitDom(prof);
                setStudioStatus('Portrait restored');
            } catch (_) {
                setStudioStatus('Reset error');
            }
        }

        async function promptProjectImageUrl(id) {
            const cur = document.querySelector(`[data-project-img="${id}"]`)?.getAttribute('src') || '';
            const next = window.prompt('Image URL (/assets/images/... or https://..., blank to remove):', cur.split('?')[0]);
            if (next === null) return;
            setStudioStatus(`Updating #${id} image...`);
            try {
                const res = await fetch(`/api/projects/${id}`, {
                    method: 'PUT',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify({ image_url: next.trim() }),
                });
                if (guardUnauthorized(res)) return;
                if (!res.ok) throw new Error('HTTP ' + res.status);
                const proj = await res.json();
                applyProjectImageDom(id, proj.image_url || '');
                setStudioStatus(`Updated #${id} image`);
            } catch (_) {
                setStudioStatus('Image update error');
            }
        }

        // =========================================================================
        // 6B. ANALYTICS, ASK LUGATA LOGS & GA4 MEASUREMENT ID DASHBOARD
        // =========================================================================
        let __analyticsCache = null;
        let __analyticsEventFilter = 'all';

        function fmtAnDwell(ms) {
            const n = Number(ms || 0);
            if (n >= 60000) return `${Math.floor(n / 60000)}m ${Math.floor((n % 60000) / 1000)}s`;
            if (n >= 1000) return `${(n / 1000).toFixed(1)}s`;
            return `${Math.round(n)}ms`;
        }

        function shortAnId(raw) {
            const s = String(raw || '').trim();
            return s.length <= 14 ? s : s.slice(0, 14);
        }

        function makeEl(tag, cls, text) {
            const el = document.createElement(tag);
            if (cls) el.className = cls;
            if (text !== undefined) el.textContent = String(text);
            return el;
        }

        function renderBarRow(leftText, rightText, pctVal) {
            const wrap = makeEl('div', 'space-y-1');
            const head = makeEl('div', 'flex items-center justify-between gap-2 text-[11px] font-mono');
            head.appendChild(makeEl('span', 'font-semibold text-neutral-900 dark:text-neutral-100', leftText));
            head.appendChild(makeEl('span', 'text-neutral-500 tabular-nums', rightText));
            const track = makeEl('div', 'h-1.5 w-full rounded-full bg-black/[0.06] dark:bg-white/[0.08] overflow-hidden');
            const fill = makeEl('div', 'h-full rounded-full bg-emerald-500');
            fill.style.width = `${Math.min(100, Math.max(0, Number(pctVal || 0)))}%`;
            track.appendChild(fill);
            wrap.appendChild(head);
            wrap.appendChild(track);
            return wrap;
        }

        function renderAnalyticsChats() {
            const tbody = document.getElementById('analytics-chats-tbody');
            if (!tbody || !__analyticsCache) return;
            const q = (document.getElementById('analytics-chat-search')?.value || '').trim().toLowerCase();
            const chats = (__analyticsCache.recent_chats || []).filter((c) => {
                if (!q) return true;
                return (c.prompt || '').toLowerCase().includes(q)
                    || (c.reply || '').toLowerCase().includes(q)
                    || (c.visitor_id || '').toLowerCase().includes(q);
            });
            tbody.replaceChildren();
            if (!chats.length) {
                const tr = document.createElement('tr');
                const td = makeEl('td', 'py-4 text-center text-xs font-mono text-neutral-500', 'No matching Ask Lugata logs.');
                td.colSpan = 5;
                tr.appendChild(td);
                tbody.appendChild(tr);
                return;
            }
            chats.forEach((c) => {
                const tr = makeEl('tr', 'border-b border-black/[0.06] dark:border-white/[0.06] align-top');
                tr.appendChild(makeEl('td', 'py-2.5 pr-3 text-[10px] font-mono text-neutral-500 whitespace-nowrap', c.created_at || ''));
                const tdId = makeEl('td', 'py-2.5 pr-3 text-[10px] font-mono text-neutral-600 dark:text-neutral-300 whitespace-nowrap');
                tdId.appendChild(document.createTextNode(shortAnId(c.visitor_id)));
                tdId.appendChild(document.createElement('br'));
                tdId.appendChild(makeEl('span', 'opacity-60', shortAnId(c.session_id)));
                tr.appendChild(tdId);
                tr.appendChild(makeEl('td', 'py-2.5 pr-3 text-[10px] font-mono text-neutral-600 dark:text-neutral-400 whitespace-nowrap', `${c.path || '/'} (${c.latency_ms || 0}ms)`));
                tr.appendChild(makeEl('td', 'py-2.5 pr-3 text-xs text-neutral-950 dark:text-white break-words max-w-[240px]', c.prompt || ''));
                tr.appendChild(makeEl('td', 'py-2.5 text-xs text-neutral-600 dark:text-neutral-300 break-words max-w-[360px]', c.reply || ''));
                tbody.appendChild(tr);
            });
        }

        function renderAnalyticsEvents() {
            const tbody = document.getElementById('analytics-events-tbody');
            if (!tbody || !__analyticsCache) return;
            const list = (__analyticsCache.recent_events || []).filter((e) => __analyticsEventFilter === 'all' || e.event_type === __analyticsEventFilter);
            tbody.replaceChildren();
            if (!list.length) {
                const tr = document.createElement('tr');
                const td = makeEl('td', 'py-4 text-center text-xs font-mono text-neutral-500', 'No matching telemetry events.');
                td.colSpan = 7;
                tr.appendChild(td);
                tbody.appendChild(tr);
                return;
            }
            list.forEach((e) => {
                const tr = makeEl('tr', 'border-b border-black/[0.06] dark:border-white/[0.06]');
                tr.appendChild(makeEl('td', 'py-2 pr-3 text-[10px] font-mono text-neutral-500 whitespace-nowrap', e.created_at || ''));
                tr.appendChild(makeEl('td', 'py-2 pr-3 text-[10px] font-mono text-neutral-600 dark:text-neutral-300 whitespace-nowrap', `${shortAnId(e.visitor_id)} (${e.device || 'desktop'})`));
                tr.appendChild(makeEl('td', 'py-2 pr-3 text-[10px] font-mono font-semibold text-neutral-900 dark:text-white whitespace-nowrap', e.event_type || ''));
                tr.appendChild(makeEl('td', 'py-2 pr-3 text-[10px] font-mono text-neutral-600 dark:text-neutral-400 whitespace-nowrap', e.path || '/'));
                tr.appendChild(makeEl('td', 'py-2 pr-3 text-[10px] font-mono text-neutral-600 dark:text-neutral-400 whitespace-nowrap', e.section || '-'));
                const dwellStr = Number(e.duration_ms || 0) > 0 ? fmtAnDwell(e.duration_ms) : '-';
                tr.appendChild(makeEl('td', 'py-2 pr-3 text-[10px] font-mono text-neutral-600 dark:text-neutral-400 text-right tabular-nums whitespace-nowrap', `${e.scroll_pct || 0}% / ${dwellStr}`));
                tr.appendChild(makeEl('td', 'py-2 text-[11px] font-mono text-neutral-500 truncate max-w-[260px]', e.meta || ''));
                tbody.appendChild(tr);
            });
        }

        function renderAnalyticsDashboard(data) {
            if (!data) return;
            __analyticsCache = data;
            const setKpi = (key, val) => {
                document.querySelectorAll(`[data-an-kpi="${key}"]`).forEach((el) => { el.textContent = String(val); });
            };
            setKpi('unique_visitors', data.unique_visitors ?? 0);
            setKpi('total_visits', data.total_visits ?? 0);
            setKpi('total_pageviews', data.total_pageviews ?? 0);
            setKpi('avg_dwell', fmtAnDwell(data.avg_session_dwell_ms ?? 0));
            setKpi('avg_scroll', `${data.avg_max_scroll_pct ?? 0}%`);
            setKpi('total_chats', data.total_chats ?? 0);
            document.querySelectorAll('[data-an-sub="total_pageviews"]').forEach((el) => {
                el.textContent = `${data.total_events ?? 0} total events`;
            });
            document.querySelectorAll('[data-an-storage-badge]').forEach((el) => {
                el.textContent = data.storage_mode === 'postgresql' ? 'PostgreSQL' : 'Memory Fallback';
            });
            document.querySelectorAll('[data-an-ga-badge]').forEach((el) => {
                const gid = data.ga_measurement_id || '';
                el.textContent = gid ? `GA4 Active: ${gid}` : 'GA4 Not Configured';
                el.className = gid
                    ? 'text-[11px] font-mono px-2.5 py-1 rounded-full bg-emerald-500/15 text-emerald-700 dark:text-emerald-300 border border-emerald-500/30'
                    : 'text-[11px] font-mono px-2.5 py-1 rounded-full bg-black/[0.05] dark:bg-white/[0.08] text-neutral-600 dark:text-neutral-300';
            });
            const gaInput = document.getElementById('ga-measurement-id-input');
            if (gaInput && document.activeElement !== gaInput) {
                gaInput.value = data.ga_measurement_id || '';
            }

            const secEl = document.getElementById('analytics-sections-list');
            if (secEl) {
                const secs = data.sections || [];
                secEl.replaceChildren();
                if (!secs.length) {
                    secEl.appendChild(makeEl('p', 'text-xs font-mono text-neutral-500 py-4', 'No section dwell recorded yet - browse and scroll the portfolio to capture real section timing.'));
                } else {
                    const maxDwell = Math.max(1, ...secs.map((s) => Number(s.total_dwell_ms || 0)));
                    secs.forEach((s) => {
                        const pct = Math.min(100, Math.max(4, Math.round((Number(s.total_dwell_ms || 0) * 100) / maxDwell)));
                        secEl.appendChild(renderBarRow(
                            `#${s.section}`,
                            `${fmtAnDwell(s.total_dwell_ms)} total - ${fmtAnDwell(s.avg_dwell_ms)} avg - ${s.views} views - ${s.unique_visitors} orang`,
                            pct
                        ));
                    });
                }
            }

            const scrollEl = document.getElementById('analytics-scroll-bars');
            if (scrollEl) {
                const denom = Math.max(1, Number(data.total_visits || 0));
                const ms = data.scroll_milestones || [0, 0, 0, 0];
                const labels = ['25% Scroll', '50% Halfway', '75% Deep', '95%+ Footer'];
                scrollEl.replaceChildren();
                labels.forEach((lbl, idx) => {
                    const count = Number(ms[idx] || 0);
                    const pct = Math.min(100, Math.round((count * 100) / denom));
                    scrollEl.appendChild(renderBarRow(lbl, `${count} visits (${pct}%)`, pct));
                });
            }

            const pdEl = document.getElementById('analytics-paths-devices');
            if (pdEl) {
                pdEl.replaceChildren();
                const listWrap = makeEl('div', 'space-y-2');
                const paths = (data.paths || []).slice(0, 6);
                if (!paths.length) {
                    listWrap.appendChild(makeEl('p', 'text-[11px] font-mono text-neutral-500', 'No pageviews recorded yet.'));
                } else {
                    paths.forEach((p) => {
                        const row = makeEl('div', 'flex items-center justify-between gap-2 text-[11px] font-mono py-1 border-b border-black/[0.06] dark:border-white/[0.06] last:border-b-0');
                        row.appendChild(makeEl('span', 'truncate text-neutral-900 dark:text-neutral-100', p.path || '/'));
                        row.appendChild(makeEl('span', 'shrink-0 tabular-nums text-neutral-500', `${p.pageviews} pv - ${p.unique_visitors} orang - ${p.avg_scroll_pct}% - ${fmtAnDwell(p.avg_dwell_ms)}`));
                        listWrap.appendChild(row);
                    });
                }
                const devGrid = makeEl('div', 'grid grid-cols-3 gap-2 pt-3 border-t border-black/10 dark:border-white/10 text-center');
                const devs = data.device_counts || {};
                [['Desktop', devs.desktop ?? 0], ['Tablet', devs.tablet ?? 0], ['Mobile', devs.mobile ?? 0]].forEach(([lbl, val]) => {
                    const box = makeEl('div', 'rounded-lg bg-black/[0.03] dark:bg-white/[0.04] p-2');
                    box.appendChild(makeEl('p', 'text-[10px] font-mono text-neutral-500', lbl));
                    box.appendChild(makeEl('p', 'text-xs font-mono font-bold tabular-nums', String(val)));
                    devGrid.appendChild(box);
                });
                pdEl.appendChild(listWrap);
                pdEl.appendChild(devGrid);
            }

            renderAnalyticsChats();
            renderAnalyticsEvents();
        }

        async function refreshAnalyticsDashboard() {
            if (!document.getElementById('manage-analytics-panel')) return;
            try {
                const res = await fetch('/api/analytics/dashboard');
                if (guardUnauthorized(res)) return;
                if (!res.ok) return;
                const data = await res.json();
                renderAnalyticsDashboard(data);
            } catch (_) {}
        }

        function filterAnalyticsChats() {
            renderAnalyticsChats();
        }

        function filterAnalyticsEvents(type) {
            __analyticsEventFilter = type || 'all';
            document.querySelectorAll('[data-an-ev-filter]').forEach((btn) => {
                const active = btn.dataset.anEvFilter === __analyticsEventFilter;
                btn.className = active
                    ? 'an-ev-filter px-2.5 py-1 rounded-full text-[11px] font-mono bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 cursor-pointer'
                    : 'an-ev-filter px-2.5 py-1 rounded-full text-[11px] font-mono border border-black/15 dark:border-white/15 text-neutral-600 dark:text-neutral-300 cursor-pointer';
            });
            renderAnalyticsEvents();
        }

        async function saveGaMeasurementId(e) {
            if (e) e.preventDefault();
            const input = document.getElementById('ga-measurement-id-input');
            const statusEl = document.getElementById('ga-token-status');
            const val = (input?.value || '').trim().toUpperCase();
            setStudioStatus('Saving GA4 ID...');
            try {
                const res = await fetch('/api/analytics/ga', {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify({ ga_measurement_id: val }),
                });
                if (guardUnauthorized(res)) return;
                const data = await res.json();
                if (!res.ok) {
                    if (statusEl) statusEl.textContent = data.error || 'Invalid Google Analytics ID.';
                    setStudioStatus('GA4 ID invalid');
                    return;
                }
                if (input) input.value = data.ga_measurement_id || '';
                if (statusEl) {
                    statusEl.textContent = data.active
                        ? `Active (${data.ga_source}): ${data.ga_measurement_id}`
                        : 'GA4 cleared - no external tracking tag injected.';
                }
                setStudioStatus(data.active ? `GA4 saved: ${data.ga_measurement_id}` : 'GA4 cleared');
                refreshAnalyticsDashboard();
            } catch (_) {
                setStudioStatus('GA4 update failed');
            }
        }

        async function clearGaMeasurementId() {
            const input = document.getElementById('ga-measurement-id-input');
            if (input) input.value = '';
            await saveGaMeasurementId(null);
        }

        async function clearAnalyticsLogs() {
            setStudioStatus('Clearing analytics logs...');
            try {
                const res = await fetch('/api/analytics/clear', { method: 'POST' });
                if (guardUnauthorized(res)) return;
                if (!res.ok) throw new Error('HTTP ' + res.status);
                await refreshAnalyticsDashboard();
                setStudioStatus('Analytics logs cleared');
            } catch (_) {
                setStudioStatus('Clear logs error');
            }
        }

        // =========================================================================
        // 6C. LET'S TALK INBOX & UNREAD NOTIFICATION BADGES
        // =========================================================================
        let __inboxCache = null;
        let __inboxFilter = 'all';

        function updateInboxBadges(unreadCount) {
            const count = Math.max(0, Number(unreadCount || 0));
            document.querySelectorAll('[data-inbox-badge]').forEach((el) => {
                el.textContent = String(count);
                el.classList.toggle('hidden', count === 0);
            });
            document.querySelectorAll('[data-inbox-notif]').forEach((btn) => {
                btn.classList.toggle('hidden', count === 0);
                const lbl = btn.querySelector('[data-inbox-notif-text]');
                if (lbl) lbl.textContent = `${count} pesan baru`;
            });
        }

        function renderContactInbox(data) {
            __inboxCache = data || { unread_count: 0, total: 0, messages: [] };
            updateInboxBadges(__inboxCache.unread_count);
            const listEl = document.getElementById('manage-inbox-list');
            if (!listEl) return;
            listEl.replaceChildren();

            const allMsgs = __inboxCache.messages || [];
            const filtered = __inboxFilter === 'unread' ? allMsgs.filter((m) => !m.is_read) : allMsgs;
            if (!filtered.length) {
                const empty = document.createElement('p');
                empty.className = 'text-xs font-mono text-neutral-500 py-4';
                empty.textContent = __inboxFilter === 'unread'
                    ? 'Tidak ada pesan baru yang belum dibaca.'
                    : "Belum ada pesan masuk dari Let's talk.";
                listEl.appendChild(empty);
                return;
            }

            filtered.forEach((m) => {
                const card = document.createElement('div');
                card.id = `manage-inbox-row-${m.id}`;
                card.className = `rounded-xl border ${m.is_read ? 'border-black/10 dark:border-white/10' : 'border-red-500/35 dark:border-red-400/35'} bg-[#f7f7f5] dark:bg-[#0c0c0f] p-4 space-y-2.5`;

                const top = document.createElement('div');
                top.className = 'flex flex-wrap items-center justify-between gap-2';
                const left = document.createElement('div');
                left.className = 'flex items-center gap-2 flex-wrap min-w-0';

                if (!m.is_read) {
                    const badge = document.createElement('span');
                    badge.className = 'inline-flex items-center gap-1 px-2 py-0.5 rounded-full bg-red-500/15 text-red-600 dark:text-red-400 text-[10px] font-mono font-semibold';
                    const dot = document.createElement('span');
                    dot.className = 'w-1.5 h-1.5 rounded-full bg-red-500';
                    badge.appendChild(dot);
                    badge.appendChild(document.createTextNode('NEW'));
                    left.appendChild(badge);
                }

                const nameEl = document.createElement('span');
                nameEl.className = 'text-xs font-bold text-neutral-950 dark:text-white';
                nameEl.textContent = m.name || 'Visitor';
                left.appendChild(nameEl);

                const mailEl = document.createElement('a');
                mailEl.href = `mailto:${m.email || ''}`;
                mailEl.className = 'text-[11px] font-mono text-neutral-600 dark:text-neutral-400 hover:underline truncate';
                mailEl.textContent = m.email || '';
                left.appendChild(mailEl);

                const timeEl = document.createElement('span');
                timeEl.className = 'text-[10px] font-mono text-neutral-500 shrink-0';
                timeEl.textContent = m.created_at || '';
                top.appendChild(left);
                top.appendChild(timeEl);

                const bodyEl = document.createElement('p');
                bodyEl.className = 'text-xs text-neutral-800 dark:text-neutral-200 whitespace-pre-line break-words leading-relaxed';
                bodyEl.textContent = m.message || '';

                const actions = document.createElement('div');
                actions.className = 'flex items-center justify-end gap-1.5 pt-1 flex-wrap';

                const replyEl = document.createElement('a');
                replyEl.href = `mailto:${m.email || ''}?subject=${encodeURIComponent('Re: Portfolio Inquiry')}`;
                replyEl.className = 'px-2.5 py-1 rounded-full border border-black/15 dark:border-white/15 text-[10px] font-mono no-underline hover:opacity-75';
                replyEl.textContent = 'Reply';

                const readBtn = document.createElement('button');
                readBtn.type = 'button';
                readBtn.className = 'px-2.5 py-1 rounded-full border border-black/15 dark:border-white/15 text-[10px] font-mono hover:opacity-75 cursor-pointer';
                readBtn.textContent = m.is_read ? 'Mark Unread' : 'Mark Read';
                readBtn.onclick = () => toggleContactRead(m.id, !m.is_read);

                const delBtn = document.createElement('button');
                delBtn.type = 'button';
                delBtn.className = 'px-2.5 py-1 rounded-full border border-red-500/30 text-red-600 dark:text-red-400 text-[10px] font-mono hover:bg-red-500/10 cursor-pointer';
                delBtn.textContent = 'Delete';
                delBtn.onclick = () => deleteContactMessage(m.id);

                actions.appendChild(replyEl);
                actions.appendChild(readBtn);
                actions.appendChild(delBtn);

                card.appendChild(top);
                card.appendChild(bodyEl);
                card.appendChild(actions);
                listEl.appendChild(card);
            });
        }

        async function refreshContactInbox() {
            try {
                const res = await fetch('/api/contact');
                if (!res.ok) return;
                const data = await res.json();
                renderContactInbox(data);
            } catch (_) {}
        }

        function filterContactInbox(mode) {
            __inboxFilter = mode === 'unread' ? 'unread' : 'all';
            document.querySelectorAll('[data-inbox-filter]').forEach((btn) => {
                const active = btn.dataset.inboxFilter === __inboxFilter;
                btn.className = active
                    ? 'px-2.5 py-1 rounded-full text-[11px] font-mono bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 cursor-pointer'
                    : 'px-2.5 py-1 rounded-full text-[11px] font-mono border border-black/15 dark:border-white/15 text-neutral-600 dark:text-neutral-300 cursor-pointer';
            });
            if (__inboxCache) renderContactInbox(__inboxCache);
        }

        async function toggleContactRead(id, isRead) {
            setStudioStatus(`Updating message #${id}...`);
            try {
                const res = await fetch(`/api/contact/${id}/read`, {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify({ is_read: Boolean(isRead) }),
                });
                if (guardUnauthorized(res)) return;
                if (!res.ok) throw new Error('HTTP ' + res.status);
                await refreshContactInbox();
                setStudioStatus(isRead ? `Marked #${id} read` : `Marked #${id} unread`);
            } catch (_) {
                setStudioStatus('Inbox update failed');
            }
        }

        async function markAllContactsRead() {
            setStudioStatus('Marking all read...');
            try {
                const res = await fetch('/api/contact/read-all', { method: 'POST' });
                if (guardUnauthorized(res)) return;
                if (!res.ok) throw new Error('HTTP ' + res.status);
                await refreshContactInbox();
                setStudioStatus('All messages marked read');
            } catch (_) {
                setStudioStatus('Mark all failed');
            }
        }

        async function deleteContactMessage(id) {
            setStudioStatus(`Deleting message #${id}...`);
            try {
                const res = await fetch(`/api/contact/${id}`, { method: 'DELETE' });
                if (guardUnauthorized(res)) return;
                if (!res.ok) throw new Error('HTTP ' + res.status);
                await refreshContactInbox();
                setStudioStatus(`Deleted message #${id}`);
            } catch (_) {
                setStudioStatus('Delete message failed');
            }
        }
    "###
}
