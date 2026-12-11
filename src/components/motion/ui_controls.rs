// src/common/components/motion/ui_controls.rs
// Theme toggle (storage-safe), project domain filtering with empty-tier collapse,
// live JSON spec inspector, floating navbar dropdown, contact form, and Ask drawer.

pub fn script() -> &'static str {
    r###"
        // =========================================================================
        // 2. THEME TOGGLE & PROJECT SPEC INSPECTOR + DOMAIN FILTER
        // =========================================================================
        function toggleTheme() {
            const isDark = document.documentElement.classList.toggle('dark');
            try { localStorage.theme = isDark ? 'dark' : 'light'; } catch (_) {}
            updateThemeIcons();
            if (typeof window.__lugataTrack === 'function') window.__lugataTrack('click', { meta: 'theme:' + (isDark ? 'dark' : 'light') });
        }

        function updateThemeIcons() {
            const isDark = document.documentElement.classList.contains('dark');
            document.querySelectorAll('.theme-icon-sun').forEach(el => el.classList.toggle('hidden', isDark));
            document.querySelectorAll('.theme-icon-moon').forEach(el => el.classList.toggle('hidden', !isDark));
            const btn = document.getElementById('theme-toggle-btn');
            if (btn) btn.setAttribute('aria-pressed', String(isDark));
        }

        function filterProjects(domain) {
            const items = document.querySelectorAll('[data-project-domain]');
            let visibleIndex = 0;
            items.forEach((el) => {
                const match = domain === 'all' || el.dataset.projectDomain === domain;
                el.classList.toggle('hidden', !match);
                if (match) {
                    el.classList.add('is-in');
                    el.style.setProperty('--delay', `${Math.min(visibleIndex, 6) * 40}ms`);
                    visibleIndex += 1;
                }
            });

            // Collapse empty homepage tiers so filtering AI/Ops never leaves an empty gap or orphan divider
            const flagshipGrid = document.querySelector('[data-flagship-grid]');
            const archiveSection = document.querySelector('[data-archive-section]');
            if (flagshipGrid) {
                const visibleFlagship = flagshipGrid.querySelectorAll('[data-project-domain]:not(.hidden)').length;
                flagshipGrid.classList.toggle('hidden', visibleFlagship === 0);
                if (archiveSection) {
                    const visibleArchive = archiveSection.querySelectorAll('[data-project-domain]:not(.hidden)').length;
                    archiveSection.classList.toggle('hidden', visibleArchive === 0);
                    const hasFlagship = visibleFlagship > 0;
                    archiveSection.classList.toggle('mt-14', hasFlagship);
                    archiveSection.classList.toggle('pt-8', hasFlagship);
                    archiveSection.classList.toggle('border-t', hasFlagship);
                }
            }

            document.querySelectorAll('[data-filter-btn]').forEach((btn) => {
                const active = btn.dataset.filterBtn === domain;
                btn.setAttribute('aria-pressed', String(active));
                btn.className = active
                    ? 'project-filter-btn is-active px-3.5 py-1.5 rounded-full text-xs font-medium bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 transition-all cursor-pointer'
                    : 'project-filter-btn px-3.5 py-1.5 rounded-full text-xs font-medium border border-black/15 dark:border-white/15 text-neutral-700 dark:text-neutral-300 hover:border-black/35 dark:hover:border-white/35 transition-all cursor-pointer';
            });
            if (typeof window.__lugataTrack === 'function') window.__lugataTrack('click', { section: 'projects', meta: 'filter:' + domain });
        }

        function inspectProject(e, id) {
            const forceInline = arguments[2] === true;
            if (!forceInline && !window.location.pathname.startsWith('/projects')) {
                return true;
            }
            if (e) e.preventDefault();
            const panel = document.getElementById(`project-spec-${id}`);
            const pre = document.getElementById(`project-spec-json-${id}`);
            const card = document.querySelector(`[data-project-card="${id}"]`);
            if (!panel || !pre) return false;
            const willOpen = panel.classList.contains('hidden');
            panel.classList.toggle('hidden', !willOpen);
            if (card) {
                card.classList.add('is-in');
                card.querySelectorAll('[data-inline-inspect]').forEach((tr) => {
                    tr.setAttribute('aria-expanded', String(willOpen));
                });
            }
            const label = card ? card.querySelector('.project-action-label') : null;
            if (label) {
                const t = window.__lugataTexts || {};
                label.textContent = forceInline
                    ? (willOpen ? 'Hide' : (t['projects.row_action'] || 'Spec'))
                    : (willOpen ? 'Hide spec' : (t['projects.card_action'] || 'View project'));
            }
            if (willOpen && !panel.dataset.loaded) {
                panel.dataset.loaded = '1';
                fetch(`/api/projects/${id}`)
                    .then(r => r.ok ? r.json() : Promise.reject(new Error('HTTP ' + r.status)))
                    .then(data => { pre.textContent = JSON.stringify(data, null, 2); })
                    .catch(() => { pre.textContent = `GET /api/projects/${id} - open raw endpoint to inspect.`; });
            }
            if (typeof window.__lugataTrack === 'function') window.__lugataTrack('click', { section: 'projects', meta: `inspect:${id}:${willOpen ? 'open' : 'close'}` });
            return false;
        }

        // =========================================================================
        // 5. SHARED FLOATING PANEL & CONTACT CONTROLS
        // =========================================================================
        function toggleNavMenu(forceState) {
            const menu = document.getElementById('nav-dots-menu');
            const backdrop = document.getElementById('nav-drawer-backdrop');
            const btn = document.getElementById('nav-dots-btn');
            if (!menu || !btn) return;
            const wasOpen = menu.classList.contains('is-open');
            const open = typeof forceState === 'boolean' ? forceState : !wasOpen;
            menu.classList.toggle('is-open', open);
            menu.setAttribute('aria-hidden', String(!open));
            if (backdrop) {
                backdrop.classList.toggle('is-open', open);
                backdrop.setAttribute('aria-hidden', String(!open));
            }
            document.documentElement.classList.toggle('nav-drawer-open', open);
            btn.setAttribute('aria-expanded', String(open));
            const dots = btn.querySelector('.nav-dots-icon');
            const close = btn.querySelector('.nav-close-icon');
            if (dots) dots.classList.toggle('hidden', open);
            if (close) close.classList.toggle('hidden', !open);
            if (open && !wasOpen) {
                const closeBtn = document.getElementById('nav-drawer-close');
                if (closeBtn) requestAnimationFrame(() => closeBtn.focus({ preventScroll: true }));
            } else if (!open && wasOpen) {
                btn.focus({ preventScroll: true });
            }
        }

        function closeNavMenu() { toggleNavMenu(false); }

        function toggleAssistant(forceState) {
            const drawer = document.getElementById('assistant-drawer');
            const btn = document.getElementById('assistant-toggle-btn');
            if (!drawer || !btn) return;
            const open = typeof forceState === 'boolean' ? forceState : drawer.classList.contains('hidden');
            drawer.classList.toggle('hidden', !open);
            btn.setAttribute('aria-expanded', String(open));
            if (open) {
                warmupAssistantLlm();
                const input = document.getElementById('assistant-input');
                if (input) input.focus();
                if (typeof window.__lugataTrack === 'function') window.__lugataTrack('click', { meta: 'ask:open' });
            }
        }

        function copyContactEmail() {
            const t = window.__lugataTexts || {};
            const email = t['contact.email'] || 'lugata.ata@gmail.com';
            const copyLabel = t['contact.copy_btn'] || 'Copy';
            const copiedLabel = t['contact.copied_btn'] || 'Copied';
            const btn = document.getElementById('copy-email-btn');
            const markCopied = () => {
                if (!btn) return;
                btn.textContent = copiedLabel;
                setTimeout(() => { btn.textContent = t['contact.copy_btn'] || copyLabel; }, 1800);
            };
            const fallbackCopy = () => {
                const ta = document.createElement('textarea');
                ta.value = email;
                ta.setAttribute('readonly', '');
                ta.style.position = 'fixed';
                ta.style.opacity = '0';
                document.body.appendChild(ta);
                ta.select();
                try { document.execCommand('copy'); markCopied(); } catch (_) {}
                document.body.removeChild(ta);
            };
            if (navigator.clipboard && navigator.clipboard.writeText) {
                navigator.clipboard.writeText(email).then(markCopied).catch(fallbackCopy);
            } else {
                fallbackCopy();
            }
        }

        async function handleContactSubmit(e) {
            e.preventDefault();
            const form = document.getElementById('contact-form');
            const targetEmail = (window.__lugataTexts || {})['contact.email'] || 'lugata.ata@gmail.com';
            const name = (document.getElementById('contact-name')?.value || '').trim();
            const email = (document.getElementById('contact-email')?.value || '').trim();
            const message = (document.getElementById('contact-msg')?.value || '').trim();
            const status = document.getElementById('contact-status');
            const btn = form?.querySelector('button[type="submit"]');
            if (!name || !email || !message) return;

            if (btn) btn.disabled = true;
            if (status) status.textContent = 'Sending message...';
            try {
                const res = await fetch('/api/contact', {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify({ name, email, message }),
                });
                const data = await res.json().catch(() => ({}));
                if (!res.ok) throw new Error(data.error || ('HTTP ' + res.status));
                if (form) form.reset();
                if (status) status.textContent = 'Message sent to inbox. Thank you, I will reply soon.';
                if (typeof window.__lugataTrack === 'function') {
                    window.__lugataTrack('click', { section: 'contact', meta: 'contact:submit' });
                }
            } catch (err) {
                if (status) {
                    status.textContent = `Could not save message (${err?.message || 'error'}). You can email ${targetEmail} directly.`;
                }
            } finally {
                if (btn) btn.disabled = false;
            }
        }

        let assistantWorker = null;
        let assistantContext = null;
        let assistantContextPromise = null;
        let assistantBusy = false;
        let assistantReqId = 0;
        const assistantPendingMap = new Map();

        function getLlmAssetUrls() {
            const ds = document.body ? document.body.dataset : {};
            const origin = window.location.origin;
            const resolveUrl = (val, fallback) => {
                const raw = (val && val.trim()) ? val.trim() : fallback;
                return new URL(raw, origin).href;
            };
            return {
                workerUrl: resolveUrl(ds.llmWorker, '/static/ask-llm-worker.js'),
                jsUrl: resolveUrl(ds.llmJs, '/static/wasm/lugata_llm.js'),
                wasmUrl: resolveUrl(ds.llmWasm, '/static/wasm/lugata_llm_bg.wasm')
            };
        }

        function isSafeAssistantUrl(url) {
            if (typeof url !== 'string') return false;
            const trimmed = url.trim();
            return trimmed.startsWith('https://') || (trimmed.startsWith('/') && !trimmed.startsWith('//'));
        }

        function setAssistantStatus(text) {
            const el = document.getElementById('assistant-llm-status');
            if (!el) return;
            if (text) {
                el.textContent = text;
                el.classList.remove('hidden');
            } else {
                el.textContent = '';
                el.classList.add('hidden');
            }
        }

        function extractHttpsUrls(text) {
            if (typeof text !== 'string' || !text) return [];
            const matches = text.match(/https:\/\/[^\s)\]>"'<]+/g) || [];
            const seen = new Set();
            const out = [];
            for (const raw of matches) {
                const url = raw.replace(/[.,;:!?]+$/, '');
                if (!isSafeAssistantUrl(url) || seen.has(url)) continue;
                seen.add(url);
                let label = url;
                try {
                    label = new URL(url).hostname.replace(/^www\./, '');
                } catch (_) {}
                out.push({ label, url });
                if (out.length >= 4) break;
            }
            return out;
        }

        function setAssistantMessageContent(bubble, text, sources) {
            bubble.innerHTML = '';
            const body = document.createElement('p');
            body.className = 'whitespace-pre-line break-words';
            body.textContent = text;
            bubble.appendChild(body);
            if (Array.isArray(sources) && sources.length > 0) {
                const row = document.createElement('div');
                row.className = 'flex flex-wrap gap-1.5 mt-2 pt-2 border-t border-black/10 dark:border-white/10';
                let appended = 0;
                for (const src of sources) {
                    if (!src || !isSafeAssistantUrl(src.url)) continue;
                    const a = document.createElement('a');
                    a.href = src.url.trim();
                    if (src.url.trim().startsWith('https://')) {
                        a.target = '_blank';
                        a.rel = 'noopener noreferrer';
                    }
                    a.className = 'inline-flex items-center px-2 py-0.5 rounded-full border border-black/15 dark:border-white/20 text-[10px] font-mono hover:bg-black/[0.06] dark:hover:bg-white/[0.1] transition-colors';
                    a.textContent = (src.label || 'Source') + ' ->';
                    row.appendChild(a);
                    appended += 1;
                }
                if (appended > 0) bubble.appendChild(row);
            }
            return body;
        }

        function appendAssistantMessage(text, isUser, sources) {
            const log = document.getElementById('assistant-log');
            if (!log) return null;
            const bubble = document.createElement('div');
            bubble.className = isUser
                ? 'ml-auto max-w-[85%] p-2.5 rounded-xl bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 font-medium'
                : 'p-2.5 rounded-xl bg-black/[0.05] dark:bg-white/[0.07] text-neutral-800 dark:text-neutral-200';
            const body = setAssistantMessageContent(bubble, text, isUser ? null : sources);
            log.appendChild(bubble);
            log.scrollTop = log.scrollHeight;
            return { bubble, body };
        }

        function setAssistantBusyState(busy) {
            assistantBusy = busy;
            const btn = document.getElementById('assistant-send-btn');
            if (btn) btn.disabled = busy;
        }

        async function ensureAssistantContext() {
            if (assistantContext) return assistantContext;
            if (!assistantContextPromise) {
                assistantContextPromise = fetch('/api/ask/context')
                    .then((res) => (res.ok ? res.json() : Promise.reject(new Error('HTTP ' + res.status))))
                    .then((ctx) => {
                        assistantContext = ctx;
                        return ctx;
                    })
                    .catch((err) => {
                        assistantContextPromise = null;
                        throw err;
                    });
            }
            return assistantContextPromise;
        }

        function ensureAssistantWorker() {
            if (assistantWorker) return assistantWorker;
            const { workerUrl } = getLlmAssetUrls();
            const worker = new Worker(workerUrl, { type: 'module' });
            worker.onmessage = (event) => {
                const msg = event.data || {};
                const badge = document.getElementById('assistant-engine-badge');
                const log = document.getElementById('assistant-log');
                if (msg.type === 'progress') {
                    setAssistantStatus(msg.label || 'Loading Rust WASM...');
                } else if (msg.type === 'ready') {
                    setAssistantStatus('');
                    if (badge) {
                        badge.textContent = 'Rust WASM - Ready';
                    }
                } else if (msg.type === 'token') {
                    const entry = assistantPendingMap.get(msg.id);
                    if (entry && entry.body) {
                        entry.text += msg.token;
                        entry.body.textContent = entry.text;
                        if (log) log.scrollTop = log.scrollHeight;
                    }
                } else if (msg.type === 'done') {
                    const entry = assistantPendingMap.get(msg.id);
                    assistantPendingMap.delete(msg.id);
                    const finalText = (msg.text || (entry && entry.text) || '').trim();
                    if (entry && entry.bubble) {
                        const links = extractHttpsUrls(finalText);
                        setAssistantMessageContent(entry.bubble, finalText || '...', links);
                        if (log) log.scrollTop = log.scrollHeight;
                        if (entry.question && finalText && typeof window.__lugataTrack === 'function') {
                            window.__lugataTrack('ask_chat', {
                                prompt: entry.question,
                                reply: finalText,
                                engine: 'rust-wasm-micro-lm',
                                latency_ms: Math.max(1, Math.round(performance.now() - (entry.startedAt || performance.now())))
                            });
                        }
                    }
                    if (badge) {
                        badge.textContent = 'Rust WASM - Ready';
                    }
                    setAssistantBusyState(false);
                } else if (msg.type === 'error') {
                    const entry = assistantPendingMap.get(msg.id);
                    assistantPendingMap.delete(msg.id);
                    const errText = msg.message || 'Unable to run Rust WASM Micro-LM in browser.';
                    setAssistantStatus(errText);
                    if (entry && entry.bubble) {
                        setAssistantMessageContent(entry.bubble, errText, []);
                    }
                    setAssistantBusyState(false);
                }
            };
            worker.onerror = (err) => {
                setAssistantStatus(err.message || 'Rust WASM worker failed.');
                assistantPendingMap.forEach((entry) => {
                    if (entry && entry.bubble) {
                        setAssistantMessageContent(entry.bubble, err.message || 'Rust WASM worker failed.', []);
                    }
                });
                assistantPendingMap.clear();
                setAssistantBusyState(false);
            };
            assistantWorker = worker;
            return worker;
        }

        function warmupAssistantLlm() {
            const { jsUrl, wasmUrl } = getLlmAssetUrls();
            ensureAssistantContext()
                .then((ctx) => {
                    const worker = ensureAssistantWorker();
                    worker.postMessage({
                        type: 'init',
                        jsUrl,
                        wasmUrl,
                        passagesTsv: ctx.passages_tsv
                    });
                })
                .catch((err) => {
                    setAssistantStatus(err.message || 'Failed to load context.');
                });
        }

        function clearAssistantChat() {
            assistantContext = null;
            assistantContextPromise = null;
            assistantPendingMap.clear();
            if (assistantWorker) {
                assistantWorker.postMessage({ type: 'reset' });
            }
            setAssistantBusyState(false);
            setAssistantStatus('');
            const log = document.getElementById('assistant-log');
            if (!log) return;
            Array.from(log.children).forEach((el) => {
                if (!el.hasAttribute('data-ask-keep')) el.remove();
            });
        }

        async function sendAssistantQuery(questionText) {
            if (assistantBusy) return;
            setAssistantBusyState(true);
            const id = ++assistantReqId;
            const pending = appendAssistantMessage('Thinking...', false, []);
            assistantPendingMap.set(id, {
                bubble: pending ? pending.bubble : null,
                body: pending ? pending.body : null,
                text: '',
                question: String(questionText || ''),
                startedAt: performance.now()
            });
            try {
                const { jsUrl, wasmUrl } = getLlmAssetUrls();
                const ctx = await ensureAssistantContext();
                const worker = ensureAssistantWorker();
                worker.postMessage({
                    type: 'generate',
                    id,
                    jsUrl,
                    wasmUrl,
                    passagesTsv: ctx.passages_tsv,
                    question: questionText
                });
            } catch (err) {
                assistantPendingMap.delete(id);
                if (pending && pending.bubble) {
                    setAssistantMessageContent(
                        pending.bubble,
                        (err && err.message) || 'Failed to initialize Rust WASM Micro-LM.',
                        []
                    );
                }
                setAssistantBusyState(false);
            }
        }

        function askPreset(key) {
            const prompts = {
                banking: 'Tell me about Dauw Bastha Fiastat Lugata experience with Rust (Proa, Loco, Axum) and doc-template-engine.',
                doc: 'Tell me about Dauw Bastha Fiastat Lugata experience with Laravel, PHP, and backend web systems.',
                projects: 'What are the flagship projects including doc-template-engine, Bening App (Juara Android 2024), and Mosiga App?',
                stack: 'What is the core tech stack and frameworks used by Dauw Bastha Fiastat Lugata?',
                contact: 'How can I contact Dauw Bastha Fiastat Lugata (email, WhatsApp, GitHub, LinkedIn)?',
                research: 'Tell me about the Journal SPIRIT research paper (DOI 10.53567/spirit.v15i1.279) and Google Play Academy Study Jams quote.',
                certs: 'List all verified certificates, awards, and credential links earned by Dauw Bastha Fiastat Lugata.'
            };
            const q = prompts[key] || prompts.projects;
            appendAssistantMessage(q, true, []);
            sendAssistantQuery(q);
        }

        function handleAssistantInput(e) {
            e.preventDefault();
            if (assistantBusy) return;
            const input = document.getElementById('assistant-input');
            if (!input) return;
            const raw = input.value.trim();
            if (!raw) return;
            input.value = '';
            appendAssistantMessage(raw, true, []);
            sendAssistantQuery(raw);
        }
    "###
}
