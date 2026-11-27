// src/common/components/motion/studio_runtime.rs
// Live Softcoded Animation Management Runtime:
// - Drives live SVG RK4 spring oscilloscope
// - Syncs sliders, custom presets, per-section motion overrides, projects CRUD & profile editor with API DB

pub fn script() -> &'static str {
    r###"
        // =========================================================================
        // 6. SOFTCODED MOTION STUDIO RUNTIME
        // =========================================================================
        let __studioSnapshotCache = null;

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
                el.textContent = `zeta=${zeta.toFixed(2)} · ${regime}`;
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

            syncStudioFields(cfg);
            if (payload?.texts) {
                applySiteTextsDom(payload.texts);
            }
            renderSpringOscilloscope(k, c);
            if (typeof window.__triggerMotionRefresh === 'function') window.__triggerMotionRefresh();
            if (typeof window.__nudgeBench === 'function') window.__nudgeBench();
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
        }

        function switchManageTab(tab) {
            document.querySelectorAll('[data-manage-tab]').forEach((btn) => {
                const active = btn.dataset.manageTab === tab;
                btn.setAttribute('aria-selected', String(active));
                btn.className = active
                    ? 'manage-workspace-tab is-active px-3.5 py-1.5 rounded-full text-xs font-medium bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 cursor-pointer transition-all'
                    : 'manage-workspace-tab px-3.5 py-1.5 rounded-full text-xs font-medium border border-black/15 dark:border-white/15 text-neutral-700 dark:text-neutral-300 hover:border-black/40 dark:hover:border-white/40 cursor-pointer transition-all';
            });
            document.querySelectorAll('[data-manage-panel]').forEach((panel) => {
                const show = tab === 'all' || panel.dataset.managePanel === tab;
                panel.classList.toggle('hidden', !show);
            });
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

        function applyProjectImageDom(id, rawUrl) {
            const url = (rawUrl || '').trim();
            document.querySelectorAll(`[data-project-img="${id}"]`).forEach((img) => {
                img.src = url;
                img.classList.toggle('hidden', !url);
                img.classList.toggle('block', Boolean(url));
            });
            document.querySelectorAll(`[data-project-media-wrap="${id}"]`).forEach((wrap) => {
                wrap.classList.toggle('hidden', !url);
                wrap.classList.toggle('block', Boolean(url));
            });
        }

        function applyPortraitDom(profile) {
            if (!profile) return;
            const filter = profile.avatar_filter || 'editorial-mono';
            const frontUrl = profile.avatar_url || '/assets/images/portrait.png';
            const backUrl = profile.avatar_back_url || '';
            const isSvg = filter === 'vector-svg';

            const heroImg = document.getElementById('hero-portrait-img');
            const heroSvg = document.getElementById('hero-portrait-svg');
            if (heroImg) {
                heroImg.src = frontUrl;
                heroImg.className = isSvg
                    ? 'hidden'
                    : (filter === 'full-color'
                        ? 'w-full h-full object-cover object-top grayscale-0 transition-all duration-500'
                        : 'w-full h-full object-cover object-top grayscale contrast-[1.08] hover:grayscale-0 transition-all duration-500');
            }
            if (heroSvg) {
                heroSvg.classList.toggle('hidden', !isSvg);
            }

            const backImg = document.getElementById('hero-portrait-back-img');
            if (backImg) {
                backImg.src = backUrl;
                backImg.classList.toggle('hidden', !backUrl);
            }

            const prev = document.getElementById('manage-portrait-preview');
            if (prev) prev.src = frontUrl;
            const backPrev = document.getElementById('manage-portrait-back-preview');
            if (backPrev) {
                backPrev.src = backUrl;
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

        async function initMotionStudio() {
            const cfg = window.__lugataMotionConfig || {};
            renderSpringOscilloscope(Number(cfg.scroll_k || 140), Number(cfg.scroll_c || 23.66));
            try {
                const [authRes, animRes, imgRes, projRes] = await Promise.all([
                    fetch('/api/auth/session'),
                    fetch('/api/animations'),
                    fetch('/api/images'),
                    fetch('/api/projects'),
                ]);
                if (authRes.ok) {
                    const session = await authRes.json();
                    const widget = document.getElementById('motion-studio-widget');
                    if (widget) {
                        widget.classList.toggle('hidden', !session.authenticated);
                    }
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
            } catch (_) {}
        }
    "###
}

