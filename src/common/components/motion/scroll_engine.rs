// src/common/components/motion/scroll_engine.rs
// Scroll-trigger reveals, Hero 3D flip scrub, Stack parallax, Wave timeline,
// Footer parallax, and Animato RK4 spring smooth-scroll with hard boundary clamping.

pub fn script() -> &'static str {
    r###"
        // =========================================================================
        // 4. SCROLL-TRIGGER & ANIMATO SPRING SMOOTH-SCROLL ENGINE
        // =========================================================================
        window.addEventListener('DOMContentLoaded', () => {
            updateThemeIcons();
            initScrollEngine();
            initSpringBench();
            if (typeof initMotionStudio === 'function') initMotionStudio();

            if (window.location.pathname.startsWith('/projects') && /^#project-\d+$/.test(window.location.hash)) {
                const id = window.location.hash.replace('#project-', '');
                inspectProject(null, id);
            }
        });

        function initScrollEngine() {
            const clamp = (v, min, max) => Math.min(max, Math.max(min, v));
            const easeInOut = (t) => animatoState.ease(window.__lugataMotionConfig?.easing || 'cubic_in_out', t);

            // 1. IntersectionObserver for [data-reveal]
            const revealEls = [...document.querySelectorAll('[data-reveal]')];
            if (!('IntersectionObserver' in window)) {
                revealEls.forEach(el => el.classList.add('is-in'));
            } else {
                const io = new IntersectionObserver((entries) => {
                    for (const entry of entries) {
                        if (entry.isIntersecting) {
                            entry.target.classList.add('is-in');
                            io.unobserve(entry.target);
                        }
                    }
                }, { rootMargin: '0px 0px -6% 0px', threshold: 0.05 });
                revealEls.forEach(el => io.observe(el));
            }

            // 2. Scroll-linked continuity across sections
            const navbar = document.getElementById('site-navbar');
            const progressBar = document.getElementById('scroll-progress-bar');
            const heroStage = document.querySelector('[data-hero-stage]');
            const heroTitle = document.querySelector('[data-hero-title]');
            const heroMeta = document.querySelector('[data-hero-meta]');
            const heroScrollCue = document.querySelector('[data-hero-cue]');
            const heroPortrait = document.querySelector('[data-hero-portrait]');
            const heroAboutLeft = document.querySelector('[data-hero-about-left]');
            const heroAboutRight = document.querySelector('[data-hero-about-right]');

            const connectors = [...document.querySelectorAll('[data-scroll-connector]')];
            const stackSection = document.getElementById('skills');
            const stackCols = [...document.querySelectorAll('[data-stack-col]')];

            const waveSection = document.querySelector('[data-wave-timeline]');
            const wavePath = document.getElementById('experience-wave-progress');
            const mobileRail = document.getElementById('experience-mobile-rail');
            const waveNodes = [...document.querySelectorAll('.exp-node-dot')];
            const expItems = [...document.querySelectorAll('.exp-item')];
            let waveLength = 0;
            const ensureWaveLength = () => {
                if (wavePath && typeof wavePath.getTotalLength === 'function' && waveLength <= 0) {
                    const len = wavePath.getTotalLength();
                    if (len > 0) {
                        waveLength = len;
                        wavePath.style.strokeDasharray = String(waveLength);
                        wavePath.style.strokeDashoffset = String(waveLength);
                    }
                }
            };
            ensureWaveLength();

            const footerStage = document.querySelector('[data-footer-stage]');
            const footerWatermark = document.querySelector('[data-footer-watermark]');
            const footerBack = document.querySelector('[data-footer-layer="back"]');
            const footerMid = document.querySelector('[data-footer-layer="mid"]');
            const footerFront = document.querySelector('[data-footer-layer="front"]');

            const sectionIds = ['about', 'motion', 'projects', 'skills', 'experience', 'contact'];
            const navLinks = [...document.querySelectorAll('[data-nav-section]')];

            const clearHeroStyles = () => {
                if (heroTitle) { heroTitle.style.opacity = ''; heroTitle.style.transform = ''; heroTitle.style.pointerEvents = ''; }
                if (heroMeta) { heroMeta.style.opacity = ''; heroMeta.style.transform = ''; }
                if (heroScrollCue) { heroScrollCue.style.opacity = ''; }
                if (heroPortrait) { heroPortrait.style.transform = ''; }
                if (heroAboutLeft) { heroAboutLeft.style.opacity = ''; heroAboutLeft.style.transform = ''; heroAboutLeft.style.pointerEvents = ''; }
                if (heroAboutRight) { heroAboutRight.style.opacity = ''; heroAboutRight.style.transform = ''; heroAboutRight.style.pointerEvents = ''; }
            };

            let rafId = 0;
            const updateOnScroll = () => {
                rafId = 0;
                const docHeight = document.documentElement.scrollHeight - window.innerHeight;
                const scrollFrac = docHeight > 0 ? clamp(window.scrollY / docHeight, 0, 1) : 0;
                if (progressBar) progressBar.style.transform = `scaleX(${scrollFrac.toFixed(4)})`;
                if (navbar) navbar.classList.toggle('is-scrolled', window.scrollY > 36);

                let currentSec = 'home';
                if (window.location.pathname.startsWith('/projects')) {
                    currentSec = 'catalog';
                } else if (window.location.pathname.startsWith('/manage')) {
                    currentSec = 'manage';
                } else if (window.scrollY > 40) {
                    for (const id of sectionIds) {
                        const sec = document.getElementById(id);
                        if (sec && sec.getBoundingClientRect().top <= window.innerHeight * 0.45) {
                            currentSec = id;
                        }
                    }
                }
                navLinks.forEach(link => {
                    const active = link.dataset.navSection === currentSec;
                    link.classList.toggle('is-active', active);
                    link.classList.toggle('font-semibold', active);
                });

                const isDesktop = window.innerWidth >= 768;
                if (heroStage && heroPortrait) {
                    if (isDesktop) {
                        const rect = heroStage.getBoundingClientRect();
                        const travel = Math.max(1, heroStage.offsetHeight - window.innerHeight);
                        const p = clamp(-rect.top / travel, 0, 1);

                        const pOut = clamp(p / 0.44, 0, 1);
                        const eOut = easeInOut(pOut);
                        if (heroTitle) {
                            heroTitle.style.opacity = String((1 - eOut).toFixed(3));
                            heroTitle.style.transform = `translate3d(0, ${(-eOut * 72).toFixed(1)}px, 0) scale(${(1 - eOut * 0.08).toFixed(3)})`;
                            heroTitle.style.pointerEvents = pOut > 0.7 ? 'none' : 'auto';
                        }
                        if (heroMeta) {
                            heroMeta.style.opacity = String((1 - clamp(p / 0.36, 0, 1)).toFixed(3));
                            heroMeta.style.transform = `translate3d(0, ${(-eOut * 24).toFixed(1)}px, 0)`;
                        }
                        if (heroScrollCue) {
                            heroScrollCue.style.opacity = String((1 - clamp(p / 0.2, 0, 1)).toFixed(3));
                        }

                        const pFlip = clamp((p - 0.10) / 0.64, 0, 1);
                        const eFlip = easeInOut(pFlip);
                        const startY = clamp(window.innerHeight * 0.145, 58, 138);
                        const curY = startY * (1 - eFlip);
                        const flipDeg = Number(window.__lugataMotionConfig?.hero_flip_deg ?? 360);
                        const rotY = eFlip * flipDeg;
                        const scale = 0.88 + 0.12 * eFlip;
                        heroPortrait.style.transform = `translate3d(0, ${curY.toFixed(1)}px, 0) rotateY(${rotY.toFixed(1)}deg) scale(${scale.toFixed(3)})`;

                        const pIn = clamp((p - 0.44) / 0.40, 0, 1);
                        const eIn = easeInOut(pIn);
                        if (heroAboutLeft) {
                            heroAboutLeft.style.opacity = String(eIn.toFixed(3));
                            heroAboutLeft.style.transform = `translate3d(${(-36 * (1 - eIn)).toFixed(1)}px, 0, 0)`;
                            heroAboutLeft.style.pointerEvents = pIn > 0.4 ? 'auto' : 'none';
                        }
                        if (heroAboutRight) {
                            heroAboutRight.style.opacity = String(eIn.toFixed(3));
                            heroAboutRight.style.transform = `translate3d(${(36 * (1 - eIn)).toFixed(1)}px, 0, 0)`;
                            heroAboutRight.style.pointerEvents = pIn > 0.4 ? 'auto' : 'none';
                        }
                    } else {
                        clearHeroStyles();
                    }
                }

                for (const conn of connectors) {
                    const fill = conn.querySelector('[data-scroll-connector-fill]');
                    if (!fill) continue;
                    const cRect = conn.getBoundingClientRect();
                    const cp = clamp((window.innerHeight * 0.86 - cRect.top) / (window.innerHeight * 0.42), 0, 1);
                    fill.style.transform = `scaleY(${cp.toFixed(3)})`;
                }

                const pScale = Number(window.__lugataMotionConfig?.parallax_scale ?? 1.0);
                if (stackSection && stackCols.length) {
                    if (isDesktop) {
                        const sRect = stackSection.getBoundingClientRect();
                        const sp = clamp((window.innerHeight * 0.92 - sRect.top) / (window.innerHeight * 0.65), 0, 1);
                        const rem = 1 - easeInOut(sp);
                        stackCols.forEach((col, i) => {
                            const dy = rem * (18 + i * 16) * pScale;
                            col.style.transform = `translate3d(0, ${dy.toFixed(1)}px, 0)`;
                        });
                    } else {
                        stackCols.forEach(col => { col.style.transform = ''; });
                    }
                }

                if (waveSection) {
                    ensureWaveLength();
                    const wRect = waveSection.getBoundingClientRect();
                    const wSpeed = Math.max(0.2, Number(window.__lugataMotionConfig?.wave_speed ?? 1.0));
                    const wp = clamp(((window.innerHeight * 0.84 - wRect.top) / Math.max(1, wRect.height * 0.68)) * wSpeed, 0, 1);
                    if (wavePath && waveLength > 0) {
                        wavePath.style.strokeDashoffset = (waveLength * (1 - wp)).toFixed(1);
                    }
                    if (mobileRail) {
                        mobileRail.style.transform = `scaleY(${wp.toFixed(3)})`;
                    }
                    const total = Math.max(1, expItems.length);
                    expItems.forEach((item, idx) => {
                        const threshold = idx / total * 0.78 + 0.04;
                        const lit = wp >= threshold;
                        item.classList.toggle('is-lit', lit);
                        if (waveNodes[idx]) waveNodes[idx].classList.toggle('is-lit', lit);
                    });
                }

                if (footerStage) {
                    const fRect = footerStage.getBoundingClientRect();
                    const fp = clamp((window.innerHeight - fRect.top) / (window.innerHeight * 0.85), 0, 1);
                    const remain = 1 - fp;
                    if (footerWatermark) footerWatermark.style.transform = `translate3d(0, ${(remain * 30 * pScale).toFixed(1)}px, 0)`;
                    if (footerBack) footerBack.style.transform = `translate3d(0, ${(remain * 22 * pScale).toFixed(1)}px, 0)`;
                    if (footerMid) footerMid.style.transform = `translate3d(0, ${(remain * 10 * pScale).toFixed(1)}px, 0)`;
                    if (footerFront) footerFront.style.transform = `translate3d(0, ${(-remain * 8 * pScale).toFixed(1)}px, 0)`;
                }
            };

            const schedule = () => {
                if (!rafId) rafId = requestAnimationFrame(updateOnScroll);
            };
            window.__triggerMotionRefresh = schedule;

            const initSmoothScroll = () => {
                document.documentElement.classList.add('js-smooth-scroll');
                const scrollSpring = animatoState.createSpring(animatoState.preset, window.scrollY, true);
                let smoothRaf = 0;
                let lastTs = 0;
                const expectedWrites = [];

                const maxScroll = () => Math.max(0, document.documentElement.scrollHeight - window.innerHeight);

                const writeScroll = (y) => {
                    const clamped = clamp(y, 0, maxScroll());
                    const now = performance.now();
                    expectedWrites.push({ y: clamped, t: now }, { y: Math.round(clamped), t: now });
                    if (expectedWrites.length > 16) expectedWrites.splice(0, expectedWrites.length - 16);
                    window.scrollTo(0, clamped);
                };

                const isOwnScrollEvent = () => {
                    const now = performance.now();
                    while (expectedWrites.length && now - expectedWrites[0].t > 260) {
                        expectedWrites.shift();
                    }
                    const cur = window.scrollY;
                    return expectedWrites.some(w => Math.abs(cur - w.y) <= 2.5);
                };

                const hasScrollableAncestor = (el, deltaY) => {
                    let node = el instanceof Element ? el : el?.parentElement;
                    while (node && node !== document.body && node !== document.documentElement) {
                        const oy = getComputedStyle(node).overflowY;
                        if ((oy === 'auto' || oy === 'scroll') && node.scrollHeight > node.clientHeight + 1) {
                            if (deltaY > 0 && node.scrollTop + node.clientHeight < node.scrollHeight - 1) return true;
                            if (deltaY < 0 && node.scrollTop > 1) return true;
                        }
                        node = node.parentElement;
                    }
                    return false;
                };

                const stopSmooth = () => {
                    if (smoothRaf) {
                        cancelAnimationFrame(smoothRaf);
                        smoothRaf = 0;
                        lastTs = 0;
                    }
                    expectedWrites.length = 0;
                };

                const stepSmooth = (ts) => {
                    const dt = lastTs ? Math.min(0.05, Math.max(0.001, (ts - lastTs) / 1000)) : 1 / 60;
                    lastTs = ts;
                    const maxS = maxScroll();
                    const dest = clamp(scrollSpring.target, 0, maxS);
                    scrollSpring.setTarget(dest);
                    const rawY = scrollSpring.step(dt);

                    // Hard boundary clamp: never allow virtual overshoot past 0 or maxScroll() to rebound
                    const hitTopWall = dest <= 0.5 && rawY <= 0;
                    const hitBottomWall = dest >= maxS - 0.5 && rawY >= maxS;
                    const nextY = clamp(rawY, 0, maxS);

                    if (hitTopWall || hitBottomWall || (Math.abs(dest - nextY) < 0.45 && Math.abs(scrollSpring.velocity()) < 1.5)) {
                        scrollSpring.snapTo(dest);
                        smoothRaf = 0;
                        lastTs = 0;
                        writeScroll(dest);
                        updateOnScroll();
                        return;
                    }
                    writeScroll(nextY);
                    updateOnScroll();
                    smoothRaf = requestAnimationFrame(stepSmooth);
                };

                const startSmooth = (destY) => {
                    const clamped = clamp(destY, 0, maxScroll());
                    if (!smoothRaf) {
                        scrollSpring.snapTo(window.scrollY);
                    }
                    scrollSpring.setTarget(clamped);
                    if (Math.abs(clamped - scrollSpring.position()) < 0.45) {
                        scrollSpring.snapTo(clamped);
                        writeScroll(clamped);
                        updateOnScroll();
                        return;
                    }
                    if (!smoothRaf) {
                        lastTs = 0;
                        smoothRaf = requestAnimationFrame(stepSmooth);
                    }
                };

                window.smoothScrollTo = (destY) => startSmooth(destY);

                window.addEventListener('wheel', (e) => {
                    if (document.documentElement.classList.contains('nav-drawer-open')) return;
                    if (window.__lugataMotionConfig?.smooth_scroll === false) return;
                    if (e.ctrlKey || e.metaKey || e.defaultPrevented) return;
                    let delta = e.deltaY;
                    if (e.deltaMode === 1) delta *= 40;
                    else if (e.deltaMode === 2) delta *= window.innerHeight * 0.85;
                    if (Math.abs(delta) < 0.01 || hasScrollableAncestor(e.target, delta)) return;
                    e.preventDefault();
                    const base = smoothRaf ? scrollSpring.target : window.scrollY;
                    startSmooth(base + delta);
                }, { passive: false });

                window.addEventListener('scroll', () => {
                    if (isOwnScrollEvent()) return;
                    stopSmooth();
                    scrollSpring.snapTo(window.scrollY);
                    schedule();
                }, { passive: true });

                window.addEventListener('touchstart', () => {
                    stopSmooth();
                    scrollSpring.snapTo(window.scrollY);
                }, { passive: true });

                window.addEventListener('mousedown', (e) => {
                    if (e.clientX >= document.documentElement.clientWidth) stopSmooth();
                }, { passive: true });

                window.addEventListener('resize', () => {
                    scrollSpring.snapTo(clamp(window.scrollY, 0, maxScroll()));
                    schedule();
                }, { passive: true });

                // Single centralized click & keydown listener for floating widgets + anchor smooth scroll
                document.addEventListener('click', (e) => {
                    const target = e.target instanceof Element ? e.target : null;
                    const navHeader = document.getElementById('site-navbar');
                    const navMenu = document.getElementById('nav-dots-menu');
                    if (navMenu && navMenu.classList.contains('is-open')) {
                        const insideNav = (navHeader && navHeader.contains(e.target)) || navMenu.contains(e.target);
                        if ((target && target.closest('#nav-dots-menu a[href]')) || !insideNav) {
                            closeNavMenu();
                        }
                    }
                    const widget = document.getElementById('assistant-widget');
                    if (widget && !widget.contains(e.target)) {
                        toggleAssistant(false);
                    }
                    const studioWidget = document.getElementById('motion-studio-widget');
                    if (studioWidget && !studioWidget.contains(e.target) && typeof toggleMotionStudio === 'function') {
                        toggleMotionStudio(false);
                    }

                    const a = target ? target.closest('a[href]') : null;
                    if (!a || e.defaultPrevented || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey || a.target === '_blank') return;
                    let url;
                    try { url = new URL(a.href, window.location.href); } catch (_) { return; }
                    if (url.origin === window.location.origin && url.pathname === window.location.pathname) {
                        if (!url.hash) {
                            if (window.scrollY > 8) {
                                e.preventDefault();
                                startSmooth(0);
                                history.pushState(null, '', url.pathname);
                            }
                            return;
                        }
                        if (url.hash === '#top') {
                            e.preventDefault();
                            startSmooth(0);
                            history.pushState(null, '', '#top');
                            return;
                        }
                        const el = document.getElementById(url.hash.slice(1));
                        if (el) {
                            e.preventDefault();
                            const marginTop = parseFloat(getComputedStyle(el).scrollMarginTop) || 0;
                            const dest = el.getBoundingClientRect().top + window.scrollY - marginTop;
                            startSmooth(dest);
                            history.pushState(null, '', url.hash);
                        }
                    }
                });

                document.addEventListener('keydown', (e) => {
                    if (e.key === 'Escape') {
                        closeNavMenu();
                        toggleAssistant(false);
                        if (typeof toggleMotionStudio === 'function') toggleMotionStudio(false);
                        return;
                    }
                    const active = document.activeElement;
                    if (active && active.hasAttribute && active.hasAttribute('data-spring-bench') && typeof window.__benchKeyNav === 'function') {
                        if (window.__benchKeyNav(e.key)) {
                            e.preventDefault();
                            return;
                        }
                    }
                    const keys = ['ArrowUp', 'ArrowDown', 'PageUp', 'PageDown', 'Home', 'End', ' '];
                    const editing = active && (active.tagName === 'INPUT' || active.tagName === 'TEXTAREA' || active.isContentEditable);
                    if (!editing && keys.includes(e.key)) {
                        stopSmooth();
                    }
                });
            };

            initSmoothScroll();
            updateOnScroll();
        }
    "###
}
