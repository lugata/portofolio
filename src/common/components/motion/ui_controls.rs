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
                    .catch(() => { pre.textContent = `GET /api/projects/${id} — open raw endpoint to inspect.`; });
            }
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
                const input = document.getElementById('assistant-input');
                if (input) input.focus();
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

        function handleContactSubmit(e) {
            e.preventDefault();
            const targetEmail = (window.__lugataTexts || {})['contact.email'] || 'lugata.ata@gmail.com';
            const name = (document.getElementById('contact-name')?.value || '').trim();
            const email = (document.getElementById('contact-email')?.value || '').trim();
            const msg = (document.getElementById('contact-msg')?.value || '').trim();
            const status = document.getElementById('contact-status');
            if (!name || !email || !msg) return;
            const subject = encodeURIComponent(`Portfolio Inquiry from ${name}`);
            const body = encodeURIComponent(`From: ${name} (${email})\n\n${msg}`);
            if (status) status.textContent = `Draft ready for ${targetEmail}.`;
            window.location.href = `mailto:${targetEmail}?subject=${subject}&body=${body}`;
        }

        function appendAssistantMessage(text, isUser) {
            const log = document.getElementById('assistant-log');
            if (!log) return;
            const p = document.createElement('p');
            p.className = isUser
                ? 'ml-auto max-w-[85%] p-2.5 rounded-xl bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 font-medium'
                : 'p-2.5 rounded-xl bg-black/[0.05] dark:bg-white/[0.07] text-neutral-800 dark:text-neutral-200';
            p.textContent = text;
            log.appendChild(p);
            log.scrollTop = log.scrollHeight;
        }

        function askPreset(key) {
            const t = window.__lugataTexts || {};
            const answers = {
                banking: t['ask.ans_banking'] || 'Developed Core Banking System (double-entry ledger, trial balance in Rust/Axum/PostgreSQL) and Surasari Jemput Bola (BPR field savings app with Bluetooth thermal print).',
                doc: t['ask.ans_doc'] || 'Built sub-10ms Document Template Engine (doc-template-engine & TemplateFileEngine) supporting DOCX, XLSX & PDF across Rust rlib, C-ABI, and CLI.',
                projects: t['ask.ans_projects'] || '26 fullstack, mobile, AI, desktop, and brand builds including core_banking_system, Surasari Jemput Bola, doc-template-engine, Mosiga App, Bening App & Web Car CRUD.',
                stack: t['ask.ans_stack'] || 'Frameworks & Tech: Axum, Tokio, Laravel, Express, .NET, Flutter, BLoC, Tailwind CSS, Android SDK, Gradio, PostgreSQL, MySQL, Firebase, Redis, ONNX Runtime, PyTorch, OpenCV, PaddleOCR, Demucs.',
                contact: t['ask.ans_contact'] || 'Email lugata.ata@gmail.com or WhatsApp 083134831328.'
            };
            appendAssistantMessage(answers[key] || answers.projects, false);
        }

        function handleAssistantInput(e) {
            e.preventDefault();
            const input = document.getElementById('assistant-input');
            if (!input) return;
            const raw = input.value.trim();
            if (!raw) return;
            input.value = '';
            appendAssistantMessage(raw, true);
            const q = raw.toLowerCase();
            if (q.includes('contact') || q.includes('email') || q.includes('wa') || q.includes('hire')) askPreset('contact');
            else if (q.includes('bank') || q.includes('jemput') || q.includes('bpr') || q.includes('surasari')) askPreset('banking');
            else if (q.includes('doc') || q.includes('pdf') || q.includes('xlsx') || q.includes('template')) askPreset('doc');
            else if (q.includes('stack') || q.includes('rust') || q.includes('flutter') || q.includes('laravel')) askPreset('stack');
            else askPreset('projects');
        }
    "###
}
