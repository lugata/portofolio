// Client behavioral analytics & Ask Lugata chat telemetry collector:
// - Tracks unique visitors (`visitor_id`), visits (`session_id`), pageviews, scroll depth,
//   visible section dwell time ("lama dimana" & "scroll dimana"), UI clicks, and Ask Lugata transcripts.
// - Skips tracking on `/manage` and avoids adding any `keydown` listeners.

pub fn script() -> &'static str {
    r###"
        // =========================================================================
        // 7. LOCAL BEHAVIORAL ANALYTICS & GA4 EVENT BRIDGE
        // =========================================================================
        (function () {
            let initialized = false;
            let visitorId = '';
            let sessionId = '';
            let currentSection = '';
            let maxScrollPct = 0;
            let scrollRaf = 0;
            const sentMilestones = new Set();
            const sectionVisible = new Set();
            const pendingDwellMs = new Map();
            let lastTickAt = 0;

            function genId(prefix) {
                try {
                    if (window.crypto && typeof window.crypto.randomUUID === 'function') {
                        return prefix + window.crypto.randomUUID().replace(/-/g, '').slice(0, 16);
                    }
                } catch (_) {}
                return prefix + Math.random().toString(36).slice(2, 10) + Date.now().toString(36);
            }

            function ensureIds() {
                if (visitorId && sessionId) return;
                try {
                    visitorId = (localStorage.getItem('lugata_vid') || '').trim();
                    if (!visitorId) {
                        visitorId = genId('v_');
                        localStorage.setItem('lugata_vid', visitorId);
                    }
                } catch (_) {
                    visitorId = visitorId || genId('v_');
                }
                try {
                    sessionId = (sessionStorage.getItem('lugata_sid') || '').trim();
                    if (!sessionId) {
                        sessionId = genId('s_');
                        sessionStorage.setItem('lugata_sid', sessionId);
                    }
                } catch (_) {
                    sessionId = sessionId || genId('s_');
                }
            }

            function detectDevice() {
                const w = window.innerWidth || document.documentElement.clientWidth || 1280;
                if (w < 640) return 'mobile';
                if (w < 1024) return 'tablet';
                return 'desktop';
            }

            let cachedViewH = 0;
            let cachedFullH = 0;
            let resizeRaf = 0;

            function measureDocMetrics() {
                resizeRaf = 0;
                const doc = document.documentElement;
                const body = document.body;
                cachedViewH = window.innerHeight || doc.clientHeight || 800;
                cachedFullH = Math.max(doc.scrollHeight || 0, body ? body.scrollHeight : 0, cachedViewH);
            }

            function computeScrollPct() {
                if (!cachedFullH) measureDocMetrics();
                const scrollTop = window.scrollY || 0;
                if (cachedFullH <= cachedViewH) return 100;
                return Math.min(100, Math.max(0, Math.round(((scrollTop + cachedViewH) / cachedFullH) * 100)));
            }

            function isAutomatedBot() {
                try {
                    if (navigator.webdriver) return true;
                    const ua = navigator.userAgent || '';
                    return /Googlebot|Bingbot|Slurp|DuckDuckBot|Baiduspider|YandexBot|HeadlessChrome|Lighthouse|PTST/i.test(ua);
                } catch (_) {
                    return false;
                }
            }

            function sendPayload(payload, preferBeacon) {
                if (isAutomatedBot() || window.location.pathname.startsWith('/manage')) return;
                ensureIds();
                const full = Object.assign(
                    {
                        visitor_id: visitorId,
                        session_id: sessionId,
                        path: window.location.pathname || '/',
                        section: currentSection || '',
                        scroll_pct: maxScrollPct,
                        device: detectDevice(),
                    },
                    payload || {}
                );
                const body = JSON.stringify(full);
                if (preferBeacon && navigator.sendBeacon) {
                    try {
                        const blob = new Blob([body], { type: 'text/plain;charset=UTF-8' });
                        if (navigator.sendBeacon('/api/analytics/event', blob)) return;
                    } catch (_) {}
                }
                try {
                    fetch('/api/analytics/event', {
                        method: 'POST',
                        headers: { 'Content-Type': 'application/json' },
                        body,
                        keepalive: true,
                    }).catch(() => {});
                } catch (_) {}
            }

            window.__lugataTrack = function (eventType, extra, preferBeacon) {
                if (isAutomatedBot() || window.location.pathname.startsWith('/manage')) return;
                const data = Object.assign({ event_type: eventType }, extra || {});
                sendPayload(data, Boolean(preferBeacon));
                if (typeof window.gtag === 'function') {
                    try {
                        window.gtag('event', eventType, {
                            page_path: window.location.pathname || '/',
                            section: data.section || currentSection || '',
                            scroll_pct: data.scroll_pct ?? maxScrollPct,
                            event_label: data.meta || data.prompt || '',
                        });
                    } catch (_) {}
                }
            };

            function sampleDwell() {
                const now = performance.now();
                if (!lastTickAt) {
                    lastTickAt = now;
                    return;
                }
                const delta = Math.max(0, Math.min(5000, now - lastTickAt));
                lastTickAt = now;
                if (document.visibilityState !== 'visible' || delta <= 0) return;

                let primary = currentSection;
                if (!primary && sectionVisible.size > 0) {
                    primary = Array.from(sectionVisible)[0];
                }
                sectionVisible.forEach((sec) => {
                    pendingDwellMs.set(sec, (pendingDwellMs.get(sec) || 0) + delta);
                });
                if (primary) currentSection = primary;
            }

            function flushDwell(preferBeacon) {
                sampleDwell();
                pendingDwellMs.forEach((ms, sec) => {
                    const rounded = Math.round(ms);
                    if (rounded < 500) return;
                    pendingDwellMs.set(sec, 0);
                    sendPayload(
                        {
                            event_type: 'section_dwell',
                            section: sec,
                            duration_ms: rounded,
                            scroll_pct: maxScrollPct,
                        },
                        Boolean(preferBeacon)
                    );
                });
            }

            function updateScrollMetrics() {
                scrollRaf = 0;
                const pct = computeScrollPct();
                if (pct > maxScrollPct) maxScrollPct = pct;
                [25, 50, 75, 95].forEach((m) => {
                    if (pct >= m && !sentMilestones.has(m)) {
                        sentMilestones.add(m);
                        window.__lugataTrack('scroll', { scroll_pct: m, meta: `milestone:${m}%` });
                    }
                });
            }

            window.initAnalyticsTracker = function () {
                if (initialized || isAutomatedBot() || window.location.pathname.startsWith('/manage')) return;
                initialized = true;
                ensureIds();
                maxScrollPct = computeScrollPct();
                lastTickAt = performance.now();

                let ref = '';
                try {
                    if (document.referrer) {
                        const r = new URL(document.referrer);
                        ref = r.origin === window.location.origin ? r.pathname : r.hostname;
                    }
                } catch (_) {}

                window.__lugataTrack('pageview', {
                    section: 'top',
                    scroll_pct: maxScrollPct,
                    referrer: ref,
                    meta: document.title || '',
                });

                const targets = document.querySelectorAll('section[id], #about, footer[data-site-footer]');
                if ('IntersectionObserver' in window && targets.length > 0) {
                    const obs = new IntersectionObserver(
                        (entries) => {
                            sampleDwell();
                            entries.forEach((entry) => {
                                const el = entry.target;
                                const sec = (el.id || (el.matches('footer[data-site-footer]') ? 'footer' : '')).toLowerCase();
                                if (!sec) return;
                                if (entry.isIntersecting && entry.intersectionRatio >= 0.15) {
                                    sectionVisible.add(sec);
                                    currentSection = sec;
                                } else {
                                    sectionVisible.delete(sec);
                                }
                            });
                        },
                        { threshold: [0.15, 0.45, 0.75] }
                    );
                    targets.forEach((t) => obs.observe(t));
                }

                window.addEventListener(
                    'resize',
                    () => {
                        if (!resizeRaf) resizeRaf = requestAnimationFrame(measureDocMetrics);
                    },
                    { passive: true }
                );
                window.addEventListener(
                    'scroll',
                    () => {
                        if (!scrollRaf) {
                            scrollRaf = requestAnimationFrame(updateScrollMetrics);
                        }
                    },
                    { passive: true }
                );

                document.addEventListener('click', (ev) => {
                    const target = ev.target && ev.target.closest ? ev.target.closest('a[href], button[data-filter-btn], button[data-preset], button[data-bench-preset]') : null;
                    if (!target || target.closest('#assistant-drawer')) return;
                    const href = target.getAttribute('href') || '';
                    const text = (target.textContent || '').replace(/\s+/g, ' ').trim().slice(0, 80);
                    const meta = href ? `${text || 'link'} -> ${href}`.slice(0, 180) : text;
                    if (meta) {
                        window.__lugataTrack('click', { meta });
                    }
                });

                setInterval(sampleDwell, 1000);
                setInterval(() => flushDwell(false), 15000);
                document.addEventListener('visibilitychange', () => {
                    if (document.visibilityState === 'hidden') {
                        flushDwell(true);
                    } else {
                        lastTickAt = performance.now();
                    }
                });
                window.addEventListener('pagehide', () => flushDwell(true));
            };
        })();
    "###
}
