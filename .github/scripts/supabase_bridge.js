(() => {
    const cfg = window.__LUGATA_SUPABASE__ || {};
    const SB_URL = String(cfg.url || '').trim().replace(/\/+$/, '');
    const SB_KEY = String(cfg.anonKey || '').trim();
    const BASE_PATH = String(cfg.basePath || '').trim().replace(/\/+$/, '');
    const STORAGE_KEY = 'lugata_sb_session';
    const PUB_CACHE_KEY = 'lugata_sb_pub_v1';
    const BUCKET = 'portfolio-media';
    const IS_SEARCH_CRAWLER = /Googlebot|Bingbot|Slurp|DuckDuckBot|Baiduspider|YandexBot/i.test(navigator.userAgent || '');
    const nativeFetch = window.fetch.bind(window);
    const nativeBeacon = navigator.sendBeacon ? navigator.sendBeacon.bind(navigator) : null;

    function apiUrl(path) {
        return `${BASE_PATH}${path}`;
    }

    function jsonRes(data, status = 200) {
        return new Response(JSON.stringify(data), {
            status,
            headers: { 'Content-Type': 'application/json; charset=utf-8' },
        });
    }

    function readSession() {
        try {
            const raw = localStorage.getItem(STORAGE_KEY);
            return raw ? JSON.parse(raw) : null;
        } catch (_) {
            return null;
        }
    }

    function writeSession(sess) {
        try {
            if (!sess) localStorage.removeItem(STORAGE_KEY);
            else localStorage.setItem(STORAGE_KEY, JSON.stringify(sess));
        } catch (_) {}
    }

    function readPubCache() {
        try {
            const raw = localStorage.getItem(PUB_CACHE_KEY);
            return raw ? JSON.parse(raw) : null;
        } catch (_) {
            return null;
        }
    }

    function writePubCache(patch) {
        try {
            const cur = readPubCache() || {};
            localStorage.setItem(PUB_CACHE_KEY, JSON.stringify(Object.assign(cur, patch, { ts: Date.now() })));
        } catch (_) {}
    }

    function adaptManageLoginForm() {
        const form = document.getElementById('root-login-form');
        if (!form) return;
        const userLabel = document.querySelector('label[for="root-username"]');
        if (userLabel) userLabel.textContent = 'Admin Email';
        const userIn = document.getElementById('root-username');
        if (userIn) {
            userIn.type = 'email';
            userIn.placeholder = 'admin@email.com';
            if (userIn.value === 'root') userIn.value = '';
        }
        const badge = form.nextElementSibling?.querySelector('span');
        if (badge) badge.textContent = SB_URL && SB_KEY ? 'Supabase Auth' : 'Supabase Not Configured';
    }

    if (!SB_URL || !SB_KEY) {
        const showUnconfigured = () => {
            adaptManageLoginForm();
            const form = document.getElementById('root-login-form');
            const errEl = document.getElementById('root-login-error');
            if (form && errEl) {
                errEl.className = 'text-[11px] font-mono text-amber-600 dark:text-amber-400 leading-relaxed';
                errEl.textContent = 'Supabase belum dikonfigurasi. Jalankan database/supabase_setup.sql di Supabase, buat user admin di Authentication -> Users, lalu isi SUPABASE_URL & SUPABASE_ANON_KEY di GitHub Repository Variables.';
            }
        };
        if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', showUnconfigured);
        else showUnconfigured();
        return;
    }

    function sbHeaders(token, extra) {
        const headers = { apikey: SB_KEY };
        if (token) {
            headers.Authorization = `Bearer ${token}`;
        } else if (!SB_KEY.startsWith('sb_publishable_')) {
            headers.Authorization = `Bearer ${SB_KEY}`;
        }
        return Object.assign(headers, extra || {});
    }

    async function getValidToken() {
        const sess = readSession();
        if (!sess || !sess.access_token) return null;
        const now = Math.floor(Date.now() / 1000);
        if (sess.expires_at && sess.expires_at - 60 > now) {
            return sess.access_token;
        }
        if (!sess.refresh_token) {
            writeSession(null);
            return null;
        }
        try {
            const res = await nativeFetch(`${SB_URL}/auth/v1/token?grant_type=refresh_token`, {
                method: 'POST',
                headers: { apikey: SB_KEY, 'Content-Type': 'application/json' },
                body: JSON.stringify({ refresh_token: sess.refresh_token }),
            });
            if (!res.ok) {
                writeSession(null);
                return null;
            }
            const data = await res.json();
            const updated = {
                access_token: data.access_token,
                refresh_token: data.refresh_token || sess.refresh_token,
                expires_at: Math.floor(Date.now() / 1000) + Number(data.expires_in || 3600),
                email: data.user?.email || sess.email || 'admin',
            };
            writeSession(updated);
            return updated.access_token;
        } catch (_) {
            return null;
        }
    }

    async function fetchStaticJson(path) {
        const res = await nativeFetch(apiUrl(path));
        if (!res.ok) throw new Error(`Static JSON ${path} HTTP ${res.status}`);
        return res.json();
    }

    let staticAnimPromise = null;
    function getStaticAnim() {
        if (!staticAnimPromise) {
            staticAnimPromise = fetchStaticJson('/api/animations').then((anim) => ({
                snapshot: anim,
                defaultTexts: anim.texts || {},
            }));
        }
        return staticAnimPromise;
    }

    let staticTextsPromise = null;
    function getStaticDefaults() {
        if (!staticTextsPromise) {
            staticTextsPromise = Promise.all([
                getStaticAnim(),
                fetchStaticJson('/api/texts'),
            ]).then(([base, textsData]) => ({
                snapshot: base.snapshot,
                textSpecs: textsData.specs || [],
                defaultTexts: textsData.values || base.defaultTexts || {},
            }));
        }
        return staticTextsPromise;
    }

    let stateSnapshotPromise = null;
    function loadStateSnapshot(force = false) {
        if (!force && stateSnapshotPromise) return stateSnapshotPromise;
        stateSnapshotPromise = (async () => {
            try {
                const remoteRes = await nativeFetch(`${SB_URL}/rest/v1/portfolio_state?id=eq.1&select=snapshot`, {
                    headers: sbHeaders(null),
                });
                if (remoteRes && remoteRes.ok) {
                    const rows = await remoteRes.json();
                    const remote = Array.isArray(rows) ? rows[0]?.snapshot : null;
                    if (remote && typeof remote === 'object') {
                        const isComplete = Boolean(
                            remote.global &&
                            remote.profile &&
                            remote.texts &&
                            Array.isArray(remote.presets) && remote.presets.length > 0 &&
                            Array.isArray(remote.sections) && remote.sections.length > 0
                        );
                        if (isComplete) {
                            return remote;
                        }
                        if (IS_SEARCH_CRAWLER) {
                            return remote;
                        }
                        const defaults = await getStaticAnim();
                        return {
                            ...defaults.snapshot,
                            ...remote,
                            global: { ...defaults.snapshot.global, ...(remote.global || {}) },
                            profile: { ...defaults.snapshot.profile, ...(remote.profile || {}) },
                            texts: { ...defaults.defaultTexts, ...(remote.texts || {}) },
                            presets: Array.isArray(remote.presets) && remote.presets.length
                                ? remote.presets
                                : defaults.snapshot.presets,
                            sections: Array.isArray(remote.sections) && remote.sections.length
                                ? remote.sections
                                : defaults.snapshot.sections,
                        };
                    }
                }
            } catch (_) {}
            if (IS_SEARCH_CRAWLER) {
                throw new Error('Skip static /api fallback for search crawlers');
            }
            const defaults = await getStaticAnim();
            return structuredClone(defaults.snapshot);
        })();
        return stateSnapshotPromise;
    }

    async function saveStateSnapshot(snapshot, token) {
        const res = await nativeFetch(`${SB_URL}/rest/v1/portfolio_state?on_conflict=id`, {
            method: 'POST',
            headers: sbHeaders(token, {
                'Content-Type': 'application/json',
                Prefer: 'resolution=merge-duplicates,return=representation',
            }),
            body: JSON.stringify([{
                id: 1,
                snapshot,
                updated_at: new Date().toISOString(),
            }]),
        });
        if (!res.ok) {
            const err = await res.text();
            throw new Error(`Supabase state save failed (${res.status}): ${err}`);
        }
        stateSnapshotPromise = Promise.resolve(structuredClone(snapshot));
        return snapshot;
    }

    function deriveDomain(project) {
        const joined = (project.tech_stack || []).join(' ').toLowerCase();
        const title = String(project.title || '').toLowerCase();
        if (joined.includes('rust') || joined.includes('wasm') || joined.includes('std-only')) return 'rust';
        if (joined.includes('laravel') || joined.includes('php') || joined.includes('mysql') || joined.includes('vb.net') || joined.includes('fullstack')) return 'fullstack';
        if (joined.includes('python') || joined.includes('onnx') || joined.includes('sdxl') || joined.includes('demucs') || joined.includes('paddleocr') || joined.includes('phash') || joined.includes('google ai') || joined.includes('ai vision') || title.includes('ocr') || title.includes('batik') || title.includes('ssim')) return 'ai';
        if (joined.includes('flutter') || joined.includes('dart') || joined.includes('bloc') || joined.includes('android') || joined.includes('java')) return 'mobile';
        if (joined.includes('brand') || joined.includes('logo') || joined.includes('vector') || joined.includes('typography')) return 'design';
        return 'ops';
    }

    function mapProjectRow(row) {
        const proj = {
            id: Number(row.id),
            title: String(row.title || ''),
            description: String(row.description || ''),
            image_url: String(row.image_url || ''),
            tech_stack: Array.isArray(row.tech_stack) ? row.tech_stack.map(String) : [],
        };
        proj.domain = row.domain || deriveDomain(proj);
        return proj;
    }

    let liveProjectsPromise = null;
    function loadLiveProjects(force = false) {
        if (!force && liveProjectsPromise) return liveProjectsPromise;
        liveProjectsPromise = (async () => {
            try {
                const [projRes, snap] = await Promise.all([
                    nativeFetch(`${SB_URL}/rest/v1/portfolio_projects?is_published=eq.true&order=id.asc`, {
                        headers: sbHeaders(null),
                    }),
                    loadStateSnapshot(),
                ]);
                if (projRes.ok) {
                    const rows = await projRes.json();
                    if (Array.isArray(rows) && (rows.length > 0 || snap.projects_seeded === true)) {
                        return rows.map(mapProjectRow);
                    }
                }
            } catch (_) {}
            if (IS_SEARCH_CRAWLER) {
                throw new Error('Skip static /api fallback for search crawlers');
            }
            const fallback = await fetchStaticJson('/api/projects');
            return Array.isArray(fallback) ? fallback.map(mapProjectRow) : [];
        })();
        return liveProjectsPromise;
    }

    async function ensureSeededProjects(token) {
        const res = await nativeFetch(`${SB_URL}/rest/v1/portfolio_projects?select=id&limit=1`, {
            headers: sbHeaders(token),
        });
        if (!res.ok) {
            throw new Error(`Supabase project check failed (${res.status}): ${await res.text()}`);
        }
        const existing = await res.json();
        const snap = await loadStateSnapshot();
        if (Array.isArray(existing) && existing.length > 0) {
            if (!snap.projects_seeded) {
                snap.projects_seeded = true;
                await saveStateSnapshot(snap, token);
            }
            return;
        }
        if (snap.projects_seeded === true) return;

        const seed = await fetchStaticJson('/api/projects');
        if (Array.isArray(seed) && seed.length) {
            const rows = seed.map((p) => ({
                id: Number(p.id),
                title: String(p.title || ''),
                description: String(p.description || ''),
                tech_stack: Array.isArray(p.tech_stack) ? p.tech_stack : [],
                image_url: String(p.image_url || ''),
                is_published: true,
            }));
            const insRes = await nativeFetch(`${SB_URL}/rest/v1/portfolio_projects?on_conflict=id`, {
                method: 'POST',
                headers: sbHeaders(token, {
                    'Content-Type': 'application/json',
                    Prefer: 'resolution=merge-duplicates',
                }),
                body: JSON.stringify(rows),
            });
            if (!insRes.ok) {
                throw new Error(`Supabase project seed failed (${insRes.status}): ${await insRes.text()}`);
            }
        }
        snap.projects_seeded = true;
        await saveStateSnapshot(snap, token);
    }

    function sanitizeMediaUrl(raw) {
        const val = String(raw || '').trim();
        if (!val) return '';
        if (val.startsWith('https://') || (val.startsWith('/') && !val.startsWith('//'))) return val;
        return '';
    }

    function sanitizeGaId(raw) {
        const clean = String(raw || '').trim().toUpperCase();
        return /^G-[A-Z0-9]{6,20}$/.test(clean) ? clean : '';
    }

    function injectGaTagIfMissing(gaId) {
        const clean = sanitizeGaId(gaId);
        if (!clean) return;
        if (document.querySelector('script[src*="googletagmanager.com/gtag/js"]')) return;
        const s1 = document.createElement('script');
        s1.async = true;
        s1.src = `https://www.googletagmanager.com/gtag/js?id=${encodeURIComponent(clean)}`;
        document.head.appendChild(s1);
        window.dataLayer = window.dataLayer || [];
        window.gtag = function gtag() {
            window.dataLayer.push(arguments);
        };
        window.gtag('js', new Date());
        window.gtag('config', clean, { anonymize_ip: true });
    }

    function clamp(val, min, max, fallback) {
        const n = Number(val);
        if (!Number.isFinite(n)) return fallback;
        return Math.min(max, Math.max(min, n));
    }

    function syncProfileToTexts(profile, texts) {
        const map = {
            'hero.display_name': profile.display_name,
            'hero.role_tag': profile.role_tag,
            'hero.sub_badge': profile.sub_badge,
            'hero.bio': profile.bio,
            'hero.quote': profile.quote,
            'hero.period': profile.period,
            'hero.campus': profile.campus,
            'contact.email': profile.email_primary,
            'contact.whatsapp': profile.whatsapp,
        };
        Object.entries(map).forEach(([k, v]) => {
            if (typeof v === 'string' && v.trim()) texts[k] = v;
        });
    }

    function syncTextsToProfile(texts, profile) {
        if (texts['hero.display_name']) profile.display_name = texts['hero.display_name'];
        if (texts['hero.role_tag']) profile.role_tag = texts['hero.role_tag'];
        if (texts['hero.sub_badge']) profile.sub_badge = texts['hero.sub_badge'];
        if (texts['hero.bio']) profile.bio = texts['hero.bio'];
        if (texts['hero.quote']) profile.quote = texts['hero.quote'];
        if (texts['hero.period']) profile.period = texts['hero.period'];
        if (texts['hero.campus']) profile.campus = texts['hero.campus'];
        if (texts['contact.email']) profile.email_primary = texts['contact.email'];
        if (texts['contact.whatsapp']) profile.whatsapp = texts['contact.whatsapp'];
    }

    async function detectImageExt(blob) {
        const buf = new Uint8Array(await blob.slice(0, 512).arrayBuffer());
        if (buf.length >= 8 && buf[0] === 0x89 && buf[1] === 0x50 && buf[2] === 0x4e && buf[3] === 0x47) return { ext: 'png', mime: 'image/png' };
        if (buf.length >= 3 && buf[0] === 0xff && buf[1] === 0xd8 && buf[2] === 0xff) return { ext: 'jpg', mime: 'image/jpeg' };
        if (buf.length >= 12 && String.fromCharCode(...buf.slice(0, 4)) === 'RIFF' && String.fromCharCode(...buf.slice(8, 12)) === 'WEBP') return { ext: 'webp', mime: 'image/webp' };
        if (buf.length >= 6 && ['GIF87a', 'GIF89a'].includes(String.fromCharCode(...buf.slice(0, 6)))) return { ext: 'gif', mime: 'image/gif' };
        const txt = new TextDecoder().decode(buf).trimStart();
        if (txt.startsWith('<svg') || (txt.startsWith('<?xml') && txt.includes('<svg'))) return { ext: 'svg', mime: 'image/svg+xml' };
        return null;
    }

    function formatUtc(iso) {
        const d = iso ? new Date(iso) : new Date();
        if (Number.isNaN(d.getTime())) return '';
        return d.toISOString().replace('T', ' ').slice(0, 19) + ' UTC';
    }

    const analyticsQueues = { analytics_events: [], ask_chat_logs: [] };
    const analyticsTimers = { analytics_events: null, ask_chat_logs: null };

    async function flushAnalyticsQueue(table, attempt = 0) {
        if (analyticsTimers[table]) {
            clearTimeout(analyticsTimers[table]);
            analyticsTimers[table] = null;
        }
        const batch = analyticsQueues[table].splice(0, analyticsQueues[table].length);
        if (!batch.length || navigator.onLine === false) return;
        try {
            await nativeFetch(`${SB_URL}/rest/v1/${table}`, {
                method: 'POST',
                headers: sbHeaders(null, { 'Content-Type': 'application/json', Prefer: 'return=minimal' }),
                body: JSON.stringify(batch),
                keepalive: true,
            });
        } catch (_) {
            if (attempt < 1 && document.visibilityState === 'visible' && navigator.onLine !== false) {
                analyticsQueues[table].unshift(...batch);
                setTimeout(() => { flushAnalyticsQueue(table, attempt + 1); }, 1500);
            }
        }
    }

    async function sendAnalyticsToSupabase(rawBody, immediate = false) {
        let payload;
        try {
            payload = typeof rawBody === 'string' ? JSON.parse(rawBody) : rawBody;
        } catch (_) {
            return jsonRes({ error: 'Invalid JSON' }, 400);
        }
        if (!payload || !payload.visitor_id || !payload.event_type) {
            return jsonRes({ error: 'Invalid analytics payload' }, 400);
        }
        const isChat = payload.event_type === 'ask_chat';
        const table = isChat ? 'ask_chat_logs' : 'analytics_events';
        const row = isChat
            ? {
                visitor_id: String(payload.visitor_id).slice(0, 64),
                session_id: String(payload.session_id || payload.visitor_id).slice(0, 64),
                path: String(payload.path || '/').slice(0, 120),
                prompt: String(payload.prompt || '').slice(0, 500),
                reply: String(payload.reply || '').slice(0, 1200),
                engine: String(payload.engine || 'rust-wasm-micro-lm').slice(0, 48),
                latency_ms: Math.max(0, Math.min(300000, Number(payload.latency_ms || payload.duration_ms || 0))),
            }
            : {
                visitor_id: String(payload.visitor_id).slice(0, 64),
                session_id: String(payload.session_id || payload.visitor_id).slice(0, 64),
                event_type: String(payload.event_type).slice(0, 32),
                path: String(payload.path || '/').slice(0, 120),
                section: String(payload.section || '').slice(0, 48),
                scroll_pct: Math.max(0, Math.min(100, Math.round(Number(payload.scroll_pct || 0)))),
                duration_ms: Math.max(0, Math.min(3600000, Math.round(Number(payload.duration_ms || 0)))),
                referrer: String(payload.referrer || '').slice(0, 200),
                device: String(payload.device || 'desktop').slice(0, 16),
                meta: String(payload.meta || '').slice(0, 200),
            };
        if (navigator.onLine !== false) {
            analyticsQueues[table].push(row);
            if (immediate) {
                await flushAnalyticsQueue(table);
            } else if (!analyticsTimers[table]) {
                const scheduleFlush = () => {
                    analyticsTimers[table] = setTimeout(() => { flushAnalyticsQueue(table); }, 150);
                };
                if (document.readyState === 'complete') {
                    scheduleFlush();
                } else {
                    analyticsTimers[table] = -1;
                    window.addEventListener('load', () => {
                        if (analyticsTimers[table] === -1) analyticsTimers[table] = null;
                        if (typeof requestIdleCallback === 'function') {
                            requestIdleCallback(() => { flushAnalyticsQueue(table); }, { timeout: 2500 });
                        } else {
                            scheduleFlush();
                        }
                    }, { once: true });
                }
            }
        }
        return jsonRes({ recorded: true, id: 1 }, 202);
    }

    async function buildAnalyticsDashboard(token) {
        const [snap, evRes, chatRes] = await Promise.all([
            loadStateSnapshot(),
            nativeFetch(`${SB_URL}/rest/v1/analytics_events?order=id.desc&limit=1000`, { headers: sbHeaders(token) }),
            nativeFetch(`${SB_URL}/rest/v1/ask_chat_logs?order=id.desc&limit=200`, { headers: sbHeaders(token) }),
        ]);
        if (evRes.status === 401 || chatRes.status === 401) {
            writeSession(null);
            return { unauthorized: true };
        }
        const events = evRes.ok ? await evRes.json() : [];
        const chats = chatRes.ok ? await chatRes.json() : [];
        const gaId = sanitizeGaId(snap.texts?.['analytics.ga_measurement_id']);

        const uniqueVisitors = new Set();
        const sessions = new Map();
        const deviceSeen = new Map();
        const deviceCounts = { desktop: 0, tablet: 0, mobile: 0 };
        const milestones = [0, 0, 0, 0];
        const secMap = new Map();
        const pathMap = new Map();
        let totalPageviews = 0;

        for (const ev of events) {
            if (ev.visitor_id) uniqueVisitors.add(ev.visitor_id);
            const sid = ev.session_id || ev.visitor_id || 'anon';
            let sess = sessions.get(sid);
            if (!sess) {
                sess = { dwellMs: 0, maxScroll: 0 };
                sessions.set(sid, sess);
            }
            sess.maxScroll = Math.max(sess.maxScroll, Number(ev.scroll_pct || 0));
            if (ev.event_type === 'section_dwell' || ev.event_type === 'session_ping') {
                sess.dwellMs += Number(ev.duration_ms || 0);
            }
            if (!deviceSeen.has(sid)) {
                const dev = ['tablet', 'mobile'].includes(ev.device) ? ev.device : 'desktop';
                deviceSeen.set(sid, dev);
                deviceCounts[dev] += 1;
            }
            if (ev.event_type === 'pageview') {
                totalPageviews += 1;
                const pKey = ev.path || '/';
                let p = pathMap.get(pKey);
                if (!p) {
                    p = { path: pKey, pageviews: 0, visitors: new Set(), scrollSum: 0, dwellSum: 0 };
                    pathMap.set(pKey, p);
                }
                p.pageviews += 1;
                if (ev.visitor_id) p.visitors.add(ev.visitor_id);
            }
            if (ev.section) {
                let s = secMap.get(ev.section);
                if (!s) {
                    s = { section: ev.section, views: 0, visitors: new Set(), totalDwell: 0 };
                    secMap.set(ev.section, s);
                }
                if (ev.event_type === 'section_dwell') {
                    s.views += 1;
                    s.totalDwell += Number(ev.duration_ms || 0);
                }
                if (ev.visitor_id) s.visitors.add(ev.visitor_id);
            }
        }
        for (const c of chats) {
            if (c.visitor_id) uniqueVisitors.add(c.visitor_id);
        }

        let dwellTotal = 0;
        let scrollTotal = 0;
        for (const sess of sessions.values()) {
            dwellTotal += sess.dwellMs;
            scrollTotal += sess.maxScroll;
            if (sess.maxScroll >= 25) milestones[0] += 1;
            if (sess.maxScroll >= 50) milestones[1] += 1;
            if (sess.maxScroll >= 75) milestones[2] += 1;
            if (sess.maxScroll >= 95) milestones[3] += 1;
        }
        const totalVisits = sessions.size;
        return {
            storage_mode: 'supabase',
            ga_measurement_id: gaId,
            ga_source: gaId ? 'manage-db' : 'unconfigured',
            unique_visitors: uniqueVisitors.size,
            total_visits: totalVisits,
            total_pageviews: totalPageviews,
            total_events: events.length,
            total_chats: chats.length,
            avg_session_dwell_ms: totalVisits ? Math.round(dwellTotal / totalVisits) : 0,
            avg_max_scroll_pct: totalVisits ? Math.round(scrollTotal / totalVisits) : 0,
            scroll_milestones: milestones,
            device_counts: deviceCounts,
            sections: Array.from(secMap.values())
                .map((s) => ({
                    section: s.section,
                    views: s.views,
                    unique_visitors: s.visitors.size,
                    total_dwell_ms: s.totalDwell,
                    avg_dwell_ms: s.views ? Math.round(s.totalDwell / s.views) : 0,
                }))
                .sort((a, b) => b.total_dwell_ms - a.total_dwell_ms),
            paths: Array.from(pathMap.values())
                .map((p) => ({
                    path: p.path,
                    pageviews: p.pageviews,
                    unique_visitors: p.visitors.size,
                    avg_scroll_pct: 0,
                    avg_dwell_ms: 0,
                }))
                .sort((a, b) => b.pageviews - a.pageviews),
            recent_chats: chats.slice(0, 50).map((c) => ({
                id: c.id,
                visitor_id: c.visitor_id,
                session_id: c.session_id,
                path: c.path,
                prompt: c.prompt,
                reply: c.reply,
                engine: c.engine,
                latency_ms: c.latency_ms,
                created_at: formatUtc(c.created_at),
            })),
            recent_events: events.slice(0, 80).map((ev) => ({
                id: ev.id,
                visitor_id: ev.visitor_id,
                session_id: ev.session_id,
                event_type: ev.event_type,
                path: ev.path,
                section: ev.section,
                scroll_pct: ev.scroll_pct,
                duration_ms: ev.duration_ms,
                referrer: ev.referrer,
                device: ev.device,
                meta: ev.meta,
                created_at: formatUtc(ev.created_at),
            })),
        };
    }

    async function handleApiRequest(route, init) {
        const method = String(init?.method || 'GET').toUpperCase();
        const bodyText = typeof init?.body === 'string' ? init.body : '';
        const bodyJson = () => {
            try { return bodyText ? JSON.parse(bodyText) : {}; } catch (_) { return {}; }
        };

        if (route === '/api/auth/login' && method === 'POST') {
            const { username, password } = bodyJson();
            const res = await nativeFetch(`${SB_URL}/auth/v1/token?grant_type=password`, {
                method: 'POST',
                headers: { apikey: SB_KEY, 'Content-Type': 'application/json' },
                body: JSON.stringify({ email: String(username || '').trim(), password: String(password || '') }),
            });
            if (!res.ok) return jsonRes({ authenticated: false, error: 'Invalid admin credentials.' }, 401);
            const data = await res.json();
            const sess = {
                access_token: data.access_token,
                refresh_token: data.refresh_token,
                expires_at: Math.floor(Date.now() / 1000) + Number(data.expires_in || 3600),
                email: data.user?.email || username,
            };
            writeSession(sess);
            return jsonRes({ authenticated: true, username: sess.email, role: 'root' });
        }

        if (route === '/api/auth/logout' && method === 'POST') {
            const token = await getValidToken();
            if (token) {
                nativeFetch(`${SB_URL}/auth/v1/logout`, {
                    method: 'POST',
                    headers: sbHeaders(token),
                }).catch(() => {});
            }
            writeSession(null);
            return jsonRes({ authenticated: false });
        }

        if (route === '/api/auth/session' && method === 'GET') {
            const token = await getValidToken();
            const sess = readSession();
            return jsonRes(token
                ? { authenticated: true, username: sess?.email || 'admin', role: 'root' }
                : { authenticated: false });
        }

        if (route === '/api/analytics/event' && method === 'POST') {
            return sendAnalyticsToSupabase(bodyText);
        }

        if (route === '/api/contact' && method === 'POST') {
            const payload = bodyJson();
            const name = String(payload.name || '').trim().slice(0, 120);
            const email = String(payload.email || '').trim().slice(0, 160);
            const message = String(payload.message || '').trim().slice(0, 2000);
            if (!name || !message || !/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email)) {
                return jsonRes({ error: 'Name, valid email, and message are required.' }, 400);
            }
            const insRes = await nativeFetch(`${SB_URL}/rest/v1/contact_messages`, {
                method: 'POST',
                headers: sbHeaders(null, { 'Content-Type': 'application/json', Prefer: 'return=minimal' }),
                body: JSON.stringify([{ name, email, message, is_read: false }]),
            });
            if (!insRes.ok) {
                return jsonRes({ error: await insRes.text() }, insRes.status);
            }
            return jsonRes({ saved: true, id: 1 }, 201);
        }

        if (route === '/api/animations' && method === 'GET') {
            return jsonRes(await loadStateSnapshot());
        }

        if (route === '/api/profile' && method === 'GET') {
            const snap = await loadStateSnapshot();
            return jsonRes(snap.profile);
        }

        if (route === '/api/texts' && method === 'GET') {
            const [snap, defaults] = await Promise.all([loadStateSnapshot(), getStaticDefaults()]);
            const specs = defaults.textSpecs.map((s) => ({
                ...s,
                value: snap.texts?.[s.key] ?? s.value ?? '',
            }));
            return jsonRes({ values: snap.texts || {}, specs });
        }

        if (route === '/api/projects' && method === 'GET') {
            return jsonRes(await loadLiveProjects());
        }

        const projMatch = route.match(/^\/api\/projects\/(\d+)$/);
        if (projMatch && method === 'GET') {
            const id = Number(projMatch[1]);
            const list = await loadLiveProjects();
            const item = list.find((p) => p.id === id);
            return item ? jsonRes(item) : jsonRes({ error: 'Not found' }, 404);
        }

        if (route === '/api/images' && method === 'GET') {
            const [snap, projects] = await Promise.all([loadStateSnapshot(), loadLiveProjects()]);
            const project_images = {};
            for (const p of projects) {
                if (p.image_url) project_images[String(p.id)] = p.image_url;
            }
            return jsonRes({
                avatar_url: snap.profile.avatar_url || apiUrl('/assets/images/portrait.png'),
                avatar_back_url: snap.profile.avatar_back_url || '',
                avatar_filter: snap.profile.avatar_filter || 'editorial-mono',
                files: ['portrait.png'],
                project_images,
            });
        }

        // Admin-gated mutations
        const token = await getValidToken();
        if (!token) return jsonRes({ error: 'Root login required.' }, 401);

        if (route === '/api/animations' && method === 'POST') {
            const payload = bodyJson();
            const snap = structuredClone(await loadStateSnapshot());
            if (payload.active_preset) {
                const found = snap.presets.find((p) => p.slug === payload.active_preset);
                if (found) {
                    snap.global.active_preset = found.slug;
                    snap.global.scroll_k = found.stiffness_k;
                    snap.global.scroll_c = found.damping_c;
                    snap.global.bench_k = found.stiffness_k;
                    snap.global.bench_c = found.damping_c;
                    snap.global.easing = found.easing;
                }
            }
            if (payload.section) {
                const sec = snap.sections.find((s) => s.section === payload.section);
                if (sec) {
                    if (payload.preset) sec.preset = String(payload.preset);
                    if (payload.stiffness_k !== undefined) sec.stiffness_k = clamp(payload.stiffness_k, 10, 1200, sec.stiffness_k);
                    if (payload.damping_c !== undefined) sec.damping_c = clamp(payload.damping_c, 1, 150, sec.damping_c);
                    if (payload.stagger_ms !== undefined) sec.stagger_ms = Math.round(clamp(payload.stagger_ms, 0, 500, sec.stagger_ms));
                    if (typeof payload.enabled === 'boolean') sec.enabled = payload.enabled;
                }
            } else {
                if (payload.scroll_k !== undefined) snap.global.scroll_k = clamp(payload.scroll_k, 10, 1200, snap.global.scroll_k);
                if (payload.scroll_c !== undefined) snap.global.scroll_c = clamp(payload.scroll_c, 1, 150, snap.global.scroll_c);
                if (payload.bench_k !== undefined) snap.global.bench_k = clamp(payload.bench_k, 10, 1200, snap.global.bench_k);
                if (payload.bench_c !== undefined) snap.global.bench_c = clamp(payload.bench_c, 1, 150, snap.global.bench_c);
                if (payload.easing) snap.global.easing = String(payload.easing);
                if (payload.parallax_scale !== undefined) snap.global.parallax_scale = clamp(payload.parallax_scale, 0, 3, snap.global.parallax_scale);
                if (payload.stagger_ms !== undefined) snap.global.stagger_ms = Math.round(clamp(payload.stagger_ms, 0, 500, snap.global.stagger_ms));
                if (payload.hero_flip_deg !== undefined) snap.global.hero_flip_deg = clamp(payload.hero_flip_deg, 0, 360, snap.global.hero_flip_deg);
                if (payload.magnetic_pull !== undefined) snap.global.magnetic_pull = clamp(payload.magnetic_pull, 0, 1.5, snap.global.magnetic_pull);
                if (payload.reduced_motion_respect !== undefined) snap.global.reduced_motion_respect = Boolean(payload.reduced_motion_respect);
            }
            return jsonRes(await saveStateSnapshot(snap, token));
        }

        if (route === '/api/animations/presets' && method === 'POST') {
            const payload = bodyJson();
            const slug = String(payload.slug || '').trim().toLowerCase().replace(/[^a-z0-9-_]/g, '-');
            const label = String(payload.label || '').trim();
            if (!slug || !label) return jsonRes({ error: 'Invalid slug or label.' }, 400);
            const snap = structuredClone(await loadStateSnapshot());
            const preset = {
                slug,
                label,
                stiffness_k: clamp(payload.stiffness_k, 10, 1200, 200),
                damping_c: clamp(payload.damping_c, 1, 150, 18),
                epsilon: clamp(payload.epsilon, 0.001, 1, 0.02),
                easing: String(payload.easing || 'cubic_in_out'),
                is_builtin: false,
            };
            const idx = snap.presets.findIndex((p) => p.slug === slug);
            if (idx >= 0) snap.presets[idx] = { ...snap.presets[idx], ...preset };
            else snap.presets.push(preset);
            if (payload.activate !== false) {
                snap.global.active_preset = slug;
                snap.global.scroll_k = preset.stiffness_k;
                snap.global.scroll_c = preset.damping_c;
                snap.global.bench_k = preset.stiffness_k;
                snap.global.bench_c = preset.damping_c;
            }
            return jsonRes(await saveStateSnapshot(snap, token));
        }

        if (route === '/api/animations/reset' && method === 'POST') {
            const [snap, defaults] = await Promise.all([loadStateSnapshot(), getStaticDefaults()]);
            const next = { ...structuredClone(defaults.snapshot), texts: snap.texts, profile: snap.profile };
            return jsonRes(await saveStateSnapshot(next, token));
        }

        if (route === '/api/texts' && method === 'POST') {
            const updates = bodyJson();
            const [rawSnap, defaults] = await Promise.all([loadStateSnapshot(), getStaticDefaults()]);
            const snap = structuredClone(rawSnap);
            Object.entries(updates).forEach(([k, v]) => {
                if (typeof v === 'string' && Object.prototype.hasOwnProperty.call(defaults.defaultTexts, k)) {
                    snap.texts[k] = v;
                }
            });
            syncTextsToProfile(snap.texts, snap.profile);
            await saveStateSnapshot(snap, token);
            const specs = defaults.textSpecs.map((s) => ({ ...s, value: snap.texts[s.key] ?? '' }));
            return jsonRes({ values: snap.texts, specs });
        }

        if (route === '/api/texts/reset' && method === 'POST') {
            const [rawSnap, defaults] = await Promise.all([loadStateSnapshot(), getStaticDefaults()]);
            const snap = structuredClone(rawSnap);
            snap.texts = structuredClone(defaults.defaultTexts);
            syncTextsToProfile(snap.texts, snap.profile);
            await saveStateSnapshot(snap, token);
            return jsonRes({ values: snap.texts, specs: defaults.textSpecs });
        }

        if (route === '/api/profile' && method === 'POST') {
            const payload = bodyJson();
            const snap = structuredClone(await loadStateSnapshot());
            for (const key of ['full_name', 'display_name', 'role_tag', 'sub_badge', 'bio', 'quote', 'period', 'campus', 'email_primary', 'email_secondary', 'whatsapp']) {
                if (typeof payload[key] === 'string' && payload[key].trim()) {
                    snap.profile[key] = payload[key].trim();
                }
            }
            if (typeof payload.avatar_url === 'string') {
                snap.profile.avatar_url = sanitizeMediaUrl(payload.avatar_url) || apiUrl('/assets/images/portrait.png');
            }
            if (typeof payload.avatar_back_url === 'string') {
                snap.profile.avatar_back_url = sanitizeMediaUrl(payload.avatar_back_url);
            }
            if (typeof payload.avatar_filter === 'string') {
                snap.profile.avatar_filter = ['full-color', 'vector-svg'].includes(payload.avatar_filter)
                    ? payload.avatar_filter
                    : 'editorial-mono';
            }
            syncProfileToTexts(snap.profile, snap.texts);
            await saveStateSnapshot(snap, token);
            return jsonRes(snap.profile);
        }

        if (route === '/api/projects' && method === 'POST') {
            try {
                await ensureSeededProjects(token);
            } catch (err) {
                return jsonRes({ error: String(err?.message || err) }, 500);
            }
            const payload = bodyJson();
            const title = String(payload.title || '').trim();
            const description = String(payload.description || '').trim();
            if (!title || !description) return jsonRes({ error: 'Title and description are required.' }, 400);
            const stack = Array.isArray(payload.tech_stack) && payload.tech_stack.length
                ? payload.tech_stack.map((s) => String(s).trim()).filter(Boolean).slice(0, 12)
                : ['Fullstack'];
            const image_url = sanitizeMediaUrl(payload.image_url);
            const topRes = await nativeFetch(`${SB_URL}/rest/v1/portfolio_projects?select=id&order=id.desc&limit=1`, {
                headers: sbHeaders(token),
            });
            if (!topRes.ok) return jsonRes({ error: await topRes.text() }, topRes.status);
            const topRows = await topRes.json();
            const nextId = Number(topRows[0]?.id || 0) + 1;

            const res = await nativeFetch(`${SB_URL}/rest/v1/portfolio_projects`, {
                method: 'POST',
                headers: sbHeaders(token, { 'Content-Type': 'application/json', Prefer: 'return=representation' }),
                body: JSON.stringify([{ id: nextId, title, description, tech_stack: stack, image_url, is_published: true }]),
            });
            if (!res.ok) return jsonRes({ error: await res.text() }, res.status);
            const rows = await res.json();
            const created = mapProjectRow(rows[0] || { id: nextId, title, description, tech_stack: stack, image_url });
            liveProjectsPromise = null;
            loadLiveProjects(true).then(syncProjectsDom).catch(() => {});
            return jsonRes(created, 201);
        }

        if (projMatch && method === 'PUT') {
            try {
                await ensureSeededProjects(token);
            } catch (err) {
                return jsonRes({ error: String(err?.message || err) }, 500);
            }
            const id = Number(projMatch[1]);
            const payload = bodyJson();
            const patch = {};
            if (typeof payload.title === 'string' && payload.title.trim()) patch.title = payload.title.trim();
            if (typeof payload.description === 'string' && payload.description.trim()) patch.description = payload.description.trim();
            if (Array.isArray(payload.tech_stack) && payload.tech_stack.length) patch.tech_stack = payload.tech_stack.map((s) => String(s).trim()).filter(Boolean);
            if (typeof payload.image_url === 'string') patch.image_url = sanitizeMediaUrl(payload.image_url);
            const res = await nativeFetch(`${SB_URL}/rest/v1/portfolio_projects?id=eq.${id}`, {
                method: 'PATCH',
                headers: sbHeaders(token, { 'Content-Type': 'application/json', Prefer: 'return=representation' }),
                body: JSON.stringify(patch),
            });
            if (!res.ok) return jsonRes({ error: await res.text() }, res.status);
            const rows = await res.json();
            if (!Array.isArray(rows) || !rows.length) return jsonRes({ error: 'Not found' }, 404);
            const updated = mapProjectRow(rows[0]);
            liveProjectsPromise = null;
            loadLiveProjects(true).then(syncProjectsDom).catch(() => {});
            return jsonRes(updated);
        }

        if (projMatch && method === 'DELETE') {
            try {
                await ensureSeededProjects(token);
            } catch (err) {
                return jsonRes({ error: String(err?.message || err) }, 500);
            }
            const id = Number(projMatch[1]);
            const delRes = await nativeFetch(`${SB_URL}/rest/v1/portfolio_projects?id=eq.${id}`, {
                method: 'DELETE',
                headers: sbHeaders(token, { Prefer: 'return=representation' }),
            });
            if (!delRes.ok) return jsonRes({ error: await delRes.text() }, delRes.status);
            const deletedRows = await delRes.json();
            if (!Array.isArray(deletedRows) || !deletedRows.length) {
                return jsonRes({ error: 'Project not found or permission denied.' }, 404);
            }
            liveProjectsPromise = null;
            loadLiveProjects(true).then(syncProjectsDom).catch(() => {});
            return jsonRes({ deleted: true, id });
        }

        const uploadMatch = route.match(/^\/api\/images\/upload\/([a-zA-Z0-9_-]+)$/);
        if (uploadMatch && method === 'POST') {
            const target = uploadMatch[1];
            const blob = init?.body instanceof Blob ? init.body : new Blob([init?.body || '']);
            if (!blob.size || blob.size > 8 * 1024 * 1024) return jsonRes({ error: 'Image must be 1B..8MB.' }, 400);
            const info = await detectImageExt(blob);
            if (!info) return jsonRes({ error: 'Unsupported image format.' }, 400);
            const objectPath = `${target}.${info.ext}`;
            const upRes = await nativeFetch(`${SB_URL}/storage/v1/object/${BUCKET}/${objectPath}`, {
                method: 'POST',
                headers: sbHeaders(token, { 'Content-Type': info.mime, 'x-upsert': 'true' }),
                body: blob,
            });
            if (!upRes.ok) return jsonRes({ error: 'Storage upload failed.' }, upRes.status);
            const cleanUrl = `${SB_URL}/storage/v1/object/public/${BUCKET}/${objectPath}`;
            const savedUrl = `${cleanUrl}?v=${Date.now()}`;
            if (target.startsWith('project-')) {
                await ensureSeededProjects(token);
                const id = Number(target.replace('project-', ''));
                await nativeFetch(`${SB_URL}/rest/v1/portfolio_projects?id=eq.${id}`, {
                    method: 'PATCH',
                    headers: sbHeaders(token, { 'Content-Type': 'application/json' }),
                    body: JSON.stringify({ image_url: savedUrl }),
                });
                liveProjectsPromise = null;
            } else {
                const snap = structuredClone(await loadStateSnapshot());
                if (target === 'portrait') snap.profile.avatar_url = savedUrl;
                if (target === 'portrait-back') snap.profile.avatar_back_url = savedUrl;
                await saveStateSnapshot(snap, token);
            }
            return jsonRes({ url: cleanUrl, target });
        }

        if (route === '/api/analytics/dashboard' && method === 'GET') {
            const data = await buildAnalyticsDashboard(token);
            if (data.unauthorized) return jsonRes({ error: 'Root login required.' }, 401);
            return jsonRes(data);
        }

        if (route === '/api/analytics/ga' && method === 'POST') {
            const payload = bodyJson();
            const raw = String(payload.ga_measurement_id || '').trim();
            let clean = '';
            if (raw) {
                clean = sanitizeGaId(raw);
                if (!clean) return jsonRes({ error: 'Invalid Google Analytics Measurement ID (must match G-XXXXXXXXXX).' }, 400);
            }
            const snap = structuredClone(await loadStateSnapshot());
            snap.texts['analytics.ga_measurement_id'] = clean;
            await saveStateSnapshot(snap, token);
            return jsonRes({
                ga_measurement_id: clean,
                ga_source: clean ? 'manage-db' : 'unconfigured',
                active: Boolean(clean),
            });
        }

        if (route === '/api/analytics/clear' && method === 'POST') {
            await Promise.all([
                nativeFetch(`${SB_URL}/rest/v1/analytics_events?id=gt.0`, { method: 'DELETE', headers: sbHeaders(token) }),
                nativeFetch(`${SB_URL}/rest/v1/ask_chat_logs?id=gt.0`, { method: 'DELETE', headers: sbHeaders(token) }),
            ]);
            return jsonRes({ cleared: true });
        }

        if (route === '/api/contact' && method === 'GET') {
            const res = await nativeFetch(`${SB_URL}/rest/v1/contact_messages?order=id.desc&limit=200`, {
                headers: sbHeaders(token),
            });
            if (res.status === 401) {
                writeSession(null);
                return jsonRes({ error: 'Root login required.' }, 401);
            }
            if (!res.ok) return jsonRes({ error: await res.text() }, res.status);
            const rows = await res.json();
            const messages = (Array.isArray(rows) ? rows : []).map((m) => ({
                id: Number(m.id),
                name: String(m.name || ''),
                email: String(m.email || ''),
                message: String(m.message || ''),
                is_read: Boolean(m.is_read),
                created_at: formatUtc(m.created_at),
            }));
            const unread_count = messages.filter((m) => !m.is_read).length;
            return jsonRes({ unread_count, total: messages.length, messages });
        }

        if (route === '/api/contact/read-all' && method === 'POST') {
            const res = await nativeFetch(`${SB_URL}/rest/v1/contact_messages?is_read=eq.false`, {
                method: 'PATCH',
                headers: sbHeaders(token, { 'Content-Type': 'application/json', Prefer: 'return=minimal' }),
                body: JSON.stringify({ is_read: true }),
            });
            if (!res.ok) return jsonRes({ error: await res.text() }, res.status);
            return jsonRes({ unread_count: 0 });
        }

        const contactReadMatch = route.match(/^\/api\/contact\/(\d+)\/read$/);
        if (contactReadMatch && method === 'POST') {
            const id = Number(contactReadMatch[1]);
            const payload = bodyJson();
            const is_read = payload.is_read !== undefined ? Boolean(payload.is_read) : true;
            const res = await nativeFetch(`${SB_URL}/rest/v1/contact_messages?id=eq.${id}`, {
                method: 'PATCH',
                headers: sbHeaders(token, { 'Content-Type': 'application/json', Prefer: 'return=representation' }),
                body: JSON.stringify({ is_read }),
            });
            if (!res.ok) return jsonRes({ error: await res.text() }, res.status);
            const rows = await res.json();
            if (!Array.isArray(rows) || !rows.length) return jsonRes({ error: 'Not found' }, 404);
            const unreadRes = await nativeFetch(`${SB_URL}/rest/v1/contact_messages?is_read=eq.false&select=id`, {
                headers: sbHeaders(token),
            });
            const unreadRows = unreadRes.ok ? await unreadRes.json() : [];
            const m = rows[0];
            return jsonRes({
                unread_count: Array.isArray(unreadRows) ? unreadRows.length : 0,
                message: {
                    id: Number(m.id),
                    name: String(m.name || ''),
                    email: String(m.email || ''),
                    message: String(m.message || ''),
                    is_read: Boolean(m.is_read),
                    created_at: formatUtc(m.created_at),
                },
            });
        }

        const contactMatch = route.match(/^\/api\/contact\/(\d+)$/);
        if (contactMatch && method === 'DELETE') {
            const id = Number(contactMatch[1]);
            const delRes = await nativeFetch(`${SB_URL}/rest/v1/contact_messages?id=eq.${id}`, {
                method: 'DELETE',
                headers: sbHeaders(token, { Prefer: 'return=representation' }),
            });
            if (!delRes.ok) return jsonRes({ error: await delRes.text() }, delRes.status);
            const deletedRows = await delRes.json();
            if (!Array.isArray(deletedRows) || !deletedRows.length) return jsonRes({ error: 'Not found' }, 404);
            const unreadRes = await nativeFetch(`${SB_URL}/rest/v1/contact_messages?is_read=eq.false&select=id`, {
                headers: sbHeaders(token),
            });
            const unreadRows = unreadRes.ok ? await unreadRes.json() : [];
            return jsonRes({
                deleted: true,
                id,
                unread_count: Array.isArray(unreadRows) ? unreadRows.length : 0,
            });
        }

        return nativeFetch(apiUrl(route), init);
    }

    window.fetch = function bridgedFetch(input, init) {
        const rawUrl = typeof input === 'string' ? input : input?.url || '';
        try {
            const parsed = new URL(rawUrl, window.location.origin);
            if (parsed.origin === window.location.origin) {
                let path = parsed.pathname;
                if (BASE_PATH && path.startsWith(BASE_PATH + '/')) {
                    path = path.slice(BASE_PATH.length);
                }
                if (path.startsWith('/api/') && path !== '/api/ask/context') {
                    return handleApiRequest(path, init);
                }
            }
        } catch (_) {}
        return nativeFetch(input, init);
    };

    if (nativeBeacon) {
        navigator.sendBeacon = function bridgedBeacon(url, data) {
            try {
                const parsed = new URL(url, window.location.origin);
                let path = parsed.pathname;
                if (BASE_PATH && path.startsWith(BASE_PATH + '/')) {
                    path = path.slice(BASE_PATH.length);
                }
                if (path === '/api/analytics/event') {
                    if (typeof data === 'string') {
                        sendAnalyticsToSupabase(data, true).catch(() => {});
                    } else if (data instanceof Blob) {
                        data.text().then((txt) => sendAnalyticsToSupabase(txt, true)).catch(() => {});
                    }
                    return true;
                }
            } catch (_) {}
            return nativeBeacon(url, data);
        };
    }

    function escapeAttrText(val) {
        return String(val || '')
            .replace(/&/g, '&amp;')
            .replace(/"/g, '&quot;')
            .replace(/</g, '&lt;')
            .replace(/>/g, '&gt;');
    }

    function buildManageRowElement(p) {
        const id = Number(p.id);
        const padId = String(id).padStart(2, '0');
        const stackCsv = (p.tech_stack || []).join(', ');
        const domain = String(p.domain || 'ops').toUpperCase();
        const imgUrl = String(p.image_url || '').trim();
        const thumbCls = imgUrl ? 'block' : 'hidden';
        const imgSrcAttr = imgUrl ? ` src="${escapeAttrText(imgUrl)}"` : '';

        const wrap = document.createElement('div');
        wrap.id = `manage-project-row-${id}`;
        wrap.className = 'rounded-xl border border-black/10 dark:border-white/10 bg-white dark:bg-[#111114] px-4 py-3 space-y-3';
        wrap.innerHTML = `
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div class="min-w-0 flex items-center gap-3">
                    <img data-project-img="${id}"${imgSrcAttr} width="40" height="40" alt="${escapeAttrText(p.title)}" class="${thumbCls} w-10 h-10 rounded-lg object-cover border border-black/10 dark:border-white/10 shrink-0">
                    <div class="min-w-0">
                        <div class="flex items-center gap-2 flex-wrap">
                            <span class="font-mono text-[11px] text-neutral-400">#${padId}</span>
                            <h4 data-project-row-title="${id}" class="text-xs font-bold text-neutral-950 dark:text-white truncate">${escapeAttrText(p.title)}</h4>
                            <span class="px-2 py-0.5 rounded-full text-[10px] font-mono bg-black/[0.05] dark:bg-white/[0.08]">${escapeAttrText(domain)}</span>
                        </div>
                        <p data-project-row-desc="${id}" class="text-[11px] text-neutral-600 dark:text-neutral-400 truncate mt-0.5">${escapeAttrText(p.description)}</p>
                        <p data-project-row-stack="${id}" class="text-[10px] font-mono text-neutral-500 truncate mt-0.5">${escapeAttrText(stackCsv)}</p>
                    </div>
                </div>
                <div class="flex items-center gap-1.5 shrink-0 flex-wrap">
                    <button type="button" onclick="toggleEditProjectRow(${id})" class="px-2.5 py-1 rounded-full border border-black/15 dark:border-white/15 text-[10px] font-mono hover:opacity-75 cursor-pointer">Edit</button>
                    <label class="px-2.5 py-1 rounded-full bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 text-[10px] font-mono cursor-pointer hover:opacity-85">
                        Upload
                        <input type="file" accept="image/*" class="hidden" onchange="uploadStudioImage(event, 'project-${id}')">
                    </label>
                    <button type="button" onclick="promptProjectImageUrl(${id})" class="px-2.5 py-1 rounded-full border border-black/15 dark:border-white/15 text-[10px] font-mono hover:opacity-75 cursor-pointer">URL</button>
                    <a href="${apiUrl(`/api/projects/${id}`)}" class="px-2.5 py-1 rounded-full border border-black/15 dark:border-white/15 text-[10px] font-mono no-underline hover:opacity-75">JSON</a>
                    <button type="button" onclick="deleteProjectFromDb(${id})" class="px-2.5 py-1 rounded-full border border-red-500/30 text-red-600 dark:text-red-400 text-[10px] font-mono hover:bg-red-500/10 cursor-pointer">Delete</button>
                </div>
            </div>
            <form id="edit-project-form-${id}" onsubmit="saveProjectEditToDb(event, ${id})" class="hidden pt-3 border-t border-black/10 dark:border-white/10 grid grid-cols-1 sm:grid-cols-12 gap-2 text-xs">
                <input id="edit-proj-title-${id}" type="text" value="${escapeAttrText(p.title)}" placeholder="Title" required class="sm:col-span-4 w-full rounded-xl bg-white dark:bg-[#111114] border border-black/15 dark:border-white/15 px-3 py-1.5 text-xs text-neutral-950 dark:text-white focus:outline-none focus:border-neutral-950 dark:focus:border-white transition-colors">
                <input id="edit-proj-stack-${id}" type="text" value="${escapeAttrText(stackCsv)}" placeholder="Stack (comma-separated)" required class="sm:col-span-4 w-full rounded-xl bg-white dark:bg-[#111114] border border-black/15 dark:border-white/15 px-3 py-1.5 text-xs text-neutral-950 dark:text-white focus:outline-none focus:border-neutral-950 dark:focus:border-white transition-colors font-mono">
                <div class="sm:col-span-4 flex items-center justify-end gap-1.5">
                    <button type="submit" class="px-3 py-1.5 rounded-full bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 text-[11px] font-semibold cursor-pointer hover:opacity-85">Save Text</button>
                    <button type="button" onclick="toggleEditProjectRow(${id})" class="px-3 py-1.5 rounded-full border border-black/15 dark:border-white/15 text-[11px] cursor-pointer">Cancel</button>
                </div>
                <textarea id="edit-proj-desc-${id}" rows="2" placeholder="Description" required class="sm:col-span-12 w-full rounded-xl bg-white dark:bg-[#111114] border border-black/15 dark:border-white/15 px-3 py-1.5 text-xs text-neutral-950 dark:text-white focus:outline-none focus:border-neutral-950 dark:focus:border-white transition-colors">${escapeAttrText(p.description)}</textarea>
            </form>
        `;
        return wrap;
    }

    function buildPublicArchiveRowElement(p, headingTag = 'h4') {
        const id = Number(p.id);
        const padId = String(id).padStart(2, '0');
        const hTag = headingTag === 'h2' ? 'h2' : 'h4';
        const isCatalogCard = hTag === 'h2';
        const imgUrl = String(p.image_url || '').trim();
        const thumbSlotCls = imgUrl ? 'block shrink-0' : 'hidden shrink-0';
        const thumbHtml = imgUrl
            ? `<img data-project-img="${id}" src="${escapeAttrText(imgUrl)}" width="40" height="40" alt="${escapeAttrText(p.title)}" loading="lazy" decoding="async" class="block w-10 h-10 rounded-lg object-cover border border-black/10 dark:border-white/10 shrink-0">`
            : '';
        const tagsHtml = (p.tech_stack || []).slice(0, 3)
            .map((tech) => `<span class="px-2 py-0.5 rounded-md text-[10px] font-mono bg-black/[0.05] dark:bg-white/[0.07] text-neutral-700 dark:text-neutral-300">${escapeAttrText(tech)}</span>`)
            .join('');

        const article = document.createElement('article');
        article.id = `project-${id}`;
        article.dataset.projectCard = String(id);
        article.dataset.projectDomain = String(p.domain || deriveDomain(p) || 'ops');
        article.className = isCatalogCard
            ? 'group rounded-2xl border border-black/10 dark:border-white/12 bg-white dark:bg-[#111114] p-5 transition-colors hover:border-black/25 dark:hover:border-white/25'
            : 'group border-b border-black/10 dark:border-white/10 py-4 transition-colors hover:bg-black/[0.02] dark:hover:bg-white/[0.025] px-2 -mx-2 rounded-xl';
        article.innerHTML = `
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div class="min-w-0 flex items-center gap-3.5">
                    <span class="font-mono text-[11px] text-neutral-400 dark:text-neutral-500 shrink-0">${padId}</span>
                    <span data-project-thumb-slot="${id}" class="${thumbSlotCls}">${thumbHtml}</span>
                    <div class="min-w-0">
                        <div class="flex items-center gap-2.5 flex-wrap">
                            <${hTag} class="text-base font-bold tracking-[-0.02em] text-neutral-950 dark:text-white leading-snug">${escapeAttrText(p.title)}</${hTag}>
                            <span class="text-[10px] font-mono text-neutral-500 dark:text-neutral-400">${escapeAttrText(String(p.domain || deriveDomain(p) || 'ops').toUpperCase())}</span>
                        </div>
                        <p class="text-xs text-neutral-600 dark:text-neutral-400 mt-0.5 leading-relaxed">${escapeAttrText(p.description)}</p>
                    </div>
                </div>
                <div class="flex items-center gap-2.5 flex-wrap sm:flex-nowrap shrink-0 pl-7 sm:pl-0">
                    <div class="flex items-center gap-1.5 flex-wrap">${tagsHtml}</div>
                    <button type="button" data-inline-inspect="1" onclick="return inspectProject(event, ${id}, true)" aria-expanded="false" aria-controls="project-spec-${id}" class="px-3 py-1 rounded-full border border-black/15 dark:border-white/15 text-[11px] font-medium text-neutral-800 dark:text-neutral-200 hover:bg-neutral-950 hover:text-white dark:hover:bg-white dark:hover:text-neutral-950 transition-colors cursor-pointer">
                        <span class="project-action-label" data-copy="projects.row_action">Spec</span>
                    </button>
                </div>
            </div>
            <div id="project-spec-${id}" class="hidden mt-3.5 pl-0 sm:pl-7 select-text">
                <div class="flex items-center justify-between text-[11px] font-mono text-neutral-500 dark:text-neutral-400 mb-1.5">
                    <span>GET /api/projects/${id}</span>
                    <a href="${apiUrl(`/api/projects/${id}`)}" rel="nofollow" class="underline underline-offset-2 hover:text-neutral-950 dark:hover:text-white">Raw JSON &nearr;</a>
                </div>
                <pre id="project-spec-json-${id}" class="text-[11px] font-mono leading-relaxed p-3 rounded-xl bg-black/[0.04] dark:bg-white/[0.05] text-neutral-800 dark:text-neutral-200 overflow-x-auto whitespace-pre-wrap break-words">Loading live spec...</pre>
            </div>
        `;
        return article;
    }

    function syncProjectsDom(list) {
        if (!Array.isArray(list)) return;
        const liveIds = new Set(list.map((p) => String(p.id)));

        const manageList = document.getElementById('manage-projects-list');
        if (manageList) {
            manageList.querySelectorAll('[id^="manage-project-row-"]').forEach((row) => {
                const rid = row.id.replace('manage-project-row-', '');
                if (!liveIds.has(rid)) row.remove();
            });
            const heading = manageList.parentElement?.querySelector('h2');
            if (heading) heading.textContent = `Structured Projects (${list.length})`;
        }

        document.querySelectorAll('[data-project-card]').forEach((card) => {
            if (!liveIds.has(String(card.dataset.projectCard || ''))) {
                card.remove();
            }
        });

        const archiveContainer = document.querySelector('[data-archive-section] > div:last-child');
        const catalogContainer = document.querySelector('[data-projects-page] .grid');
        const publicTarget = archiveContainer || catalogContainer;
        const isCatalogGrid = !archiveContainer && Boolean(catalogContainer);

        list.forEach((p) => {
            const id = String(p.id);
            const domainSlug = String(p.domain || deriveDomain(p) || 'ops');
            const t = document.querySelector(`[data-project-row-title="${id}"]`);
            const d = document.querySelector(`[data-project-row-desc="${id}"]`);
            const s = document.querySelector(`[data-project-row-stack="${id}"]`);
            if (t) t.textContent = p.title;
            if (d) d.textContent = p.description;
            if (s) s.textContent = (p.tech_stack || []).join(', ');
            const et = document.getElementById(`edit-proj-title-${id}`);
            const ed = document.getElementById(`edit-proj-desc-${id}`);
            const es = document.getElementById(`edit-proj-stack-${id}`);
            if (et) et.value = p.title;
            if (ed) ed.value = p.description;
            if (es) es.value = (p.tech_stack || []).join(', ');

            if (manageList && !document.getElementById(`manage-project-row-${id}`)) {
                manageList.appendChild(buildManageRowElement(p));
            }

            const existingCards = document.querySelectorAll(`[data-project-card="${id}"]`);
            if (existingCards.length) {
                existingCards.forEach((card) => {
                    card.dataset.projectDomain = domainSlug;
                    const cardTitle = card.querySelector('h2, h3, h4');
                    const cardDesc = card.querySelector('p');
                    if (cardTitle) cardTitle.textContent = p.title;
                    if (cardDesc) cardDesc.textContent = p.description;
                });
                if (typeof window.applyProjectImageDom === 'function') {
                    window.applyProjectImageDom(p.id, p.image_url || '');
                }
            } else if (publicTarget) {
                publicTarget.appendChild(buildPublicArchiveRowElement(p, isCatalogGrid ? 'h2' : 'h4'));
            }
        });

        const activeFilterBtn = document.querySelector('[data-filter-btn][aria-pressed="true"]');
        const activeDomain = activeFilterBtn?.dataset.filterBtn || 'all';
        if (activeDomain !== 'all') {
            document.querySelectorAll('[data-project-domain]').forEach((el) => {
                el.classList.toggle('hidden', el.dataset.projectDomain !== activeDomain);
            });
        }

        document.querySelectorAll('[data-projects-total]').forEach((el) => {
            el.textContent = String(list.length);
        });

        const domainCounts = { all: list.length };
        list.forEach((p) => {
            const slug = String(p.domain || deriveDomain(p) || 'ops');
            domainCounts[slug] = (domainCounts[slug] || 0) + 1;
        });
        document.querySelectorAll('[data-filter-count]').forEach((el) => {
            const slug = el.dataset.filterCount || '';
            if (slug) el.textContent = String(domainCounts[slug] || 0);
        });

        const sel = document.getElementById('drawer-project-id');
        if (sel) {
            sel.replaceChildren();
            list.forEach((p) => {
                const opt = document.createElement('option');
                opt.value = String(p.id);
                opt.textContent = `#${String(p.id).padStart(2, '0')} ${p.title}`;
                sel.appendChild(opt);
            });
        }
    }

    function bootBridge() {
        const manageHost = document.querySelector('[data-manage-page]');
        const tpl = document.getElementById('static-manage-studio-tpl');
        const sess = readSession();
        const now = Math.floor(Date.now() / 1000);
        const maybeAuthed = Boolean(sess && sess.access_token && (!sess.expires_at || sess.expires_at > now || sess.refresh_token));

        if (manageHost && tpl && maybeAuthed) {
            manageHost.innerHTML = tpl.innerHTML;
            getValidToken().then((token) => {
                if (!token) window.location.reload();
            });
        } else {
            adaptManageLoginForm();
        }

        const runLiveHydration = () => {
            loadStateSnapshot().then((snap) => {
                injectGaTagIfMissing(snap.texts?.['analytics.ga_measurement_id']);
                writePubCache({ snapshot: snap });
            }).catch(() => {});

            loadLiveProjects().then((list) => {
                syncProjectsDom(list);
                writePubCache({ projects: list });
            }).catch(() => {});
        };

        if (manageHost || maybeAuthed) {
            runLiveHydration();
            return;
        }

        // Instant 0ms stale-while-revalidate for repeat visitors, deferring live Supabase I/O until after load
        const cached = readPubCache();
        if (cached && Array.isArray(cached.projects) && cached.projects.length) {
            syncProjectsDom(cached.projects);
        }
        const schedulePublicSync = () => {
            if (typeof requestIdleCallback === 'function') {
                requestIdleCallback(runLiveHydration, { timeout: 1500 });
            } else {
                setTimeout(runLiveHydration, 250);
            }
        };
        if (document.readyState === 'complete') schedulePublicSync();
        else window.addEventListener('load', schedulePublicSync, { once: true });
    }

    if (document.readyState === 'loading') {
        document.addEventListener('DOMContentLoaded', bootBridge);
    } else {
        bootBridge();
    }
})();
