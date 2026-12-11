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
            if (typeof initMotionStudio === 'function') {
                const isManageOrAuthed = Boolean(document.querySelector('[data-manage-page]')) || Boolean((() => {
                    try { return localStorage.getItem('lugata_sb_session'); } catch (_) { return ''; }
                })());
                if (isManageOrAuthed) {
                    initMotionStudio();
                } else {
                    const startStudio = () => {
                        if (typeof requestIdleCallback === 'function') {
                            requestIdleCallback(() => initMotionStudio(), { timeout: 1500 });
                        } else {
                            setTimeout(() => initMotionStudio(), 250);
                        }
                    };
                    if (document.readyState === 'complete') startStudio();
                    else window.addEventListener('load', startStudio, { once: true });
                }
            }
            if (typeof initAnalyticsTracker === 'function') {
                const startAnalytics = () => {
                    if (typeof requestIdleCallback === 'function') {
                        requestIdleCallback(() => initAnalyticsTracker(), { timeout: 2500 });
                    } else {
                        setTimeout(() => initAnalyticsTracker(), 1200);
                    }
                };
                if (document.readyState === 'complete') startAnalytics();
                else window.addEventListener('load', startAnalytics, { once: true });
            }

            if (window.location.pathname.startsWith('/projects') && /^#project-\d+$/.test(window.location.hash)) {
                const id = window.location.hash.replace('#project-', '');
                inspectProject(null, id);
            }
        });

        function initScrollEngine() {
            const clamp = (v, min, max) => Math.min(max, Math.max(min, v));
            const easeInOut = (t) => animatoState.ease(window.__lugataMotionConfig?.easing || 'cubic_in_out', t);

            // 1. IntersectionObserver for [data-reveal] (tall crawler viewports > 1500px reveal immediately)
            const revealEls = [...document.querySelectorAll('[data-reveal]')];
            if (!('IntersectionObserver' in window) || window.innerHeight > 1500) {
                revealEls.forEach(el => el.classList.add('is-in'));
            } else {
                const io = new IntersectionObserver((entries) => {
                    for (const entry of entries) {
                        if (entry.isIntersecting) {
                            entry.target.classList.add('is-in');
                            io.unobserve(entry.target);
                        }
                    }
                }, { rootMargin: '0px', threshold: 0.01 });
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
            const connectorPairs = connectors
                .map((conn) => [conn, conn.querySelector('[data-scroll-connector-fill]')])
                .filter(([, fill]) => fill);
            const stackSection = document.getElementById('skills');
            const stackCols = [...document.querySelectorAll('[data-stack-col]')];

            const waveSection = document.querySelector('[data-wave-timeline]');
            const wavePath = document.getElementById('experience-wave-progress');
            const mobileRail = document.getElementById('experience-mobile-rail');
            const waveNodes = [...document.querySelectorAll('.exp-node-dot')];
            const waveStems = [...document.querySelectorAll('.exp-node-stem')];
            const expItems = [...document.querySelectorAll('.exp-item')];
            let waveLength = 0;
            let waveNodeFractions = [0.11, 0.37, 0.63, 0.89];
            const ensureWaveLength = () => {
                if (wavePath && typeof wavePath.getTotalLength === 'function' && waveLength <= 0) {
                    const len = wavePath.getTotalLength();
                    if (len > 0) {
                        waveLength = len;
                        wavePath.style.strokeDasharray = String(waveLength);
                        wavePath.style.strokeDashoffset = String(waveLength);
                        if (typeof wavePath.getPointAtLength === 'function' && waveNodes.length) {
                            waveNodeFractions = waveNodes.map((node, idx) => {
                                const cx = parseFloat(node.getAttribute('cx') || '0');
                                for (let s = 0; s <= 120; s++) {
                                    const pt = wavePath.getPointAtLength((s / 120) * len);
                                    if (pt.x >= cx) return s / 120;
                                }
                                return (idx + 0.5) / Math.max(1, waveNodes.length);
                            });
                        }
                    }
                }
            };
            if (waveSection && 'IntersectionObserver' in window) {
                const wio = new IntersectionObserver((entries) => {
                    if (entries.some((e) => e.isIntersecting)) {
                        ensureWaveLength();
                        wio.disconnect();
                        schedule();
                    }
                }, { rootMargin: '250px 0px' });
                wio.observe(waveSection);
            }

            const footerEl = document.querySelector('[data-site-footer]');
            const footerCurtain = document.querySelector('[data-footer-curtain]');
            const footerStage = document.querySelector('[data-footer-stage]');
            const footerWatermark = document.querySelector('[data-footer-watermark]');
            const footerBack = document.querySelector('[data-footer-layer="back"]');
            const footerMid = document.querySelector('[data-footer-layer="mid"]');
            const footerFront = document.querySelector('[data-footer-layer="front"]');
            const footerClock = document.querySelector('[data-footer-clock]');

            const finePointer = typeof matchMedia === 'function' && matchMedia('(hover: hover) and (pointer: fine)').matches;
            const reducedMotion = typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;
            const ptrSpringX = animatoState.createSpring('gentle', 0, false);
            const ptrSpringY = animatoState.createSpring('gentle', 0, false);
            let ptrTargetX = 0;
            let ptrTargetY = 0;
            let ptrRaf = 0;
            let lastPtrTs = 0;
            let lastScrollRemain = 1;

            const applyFooterParallax = () => {
                if (!footerStage) return;
                const pScale = Number(window.__lugataMotionConfig?.parallax_scale ?? 1.0);
                const sx = ptrSpringX.position();
                const sy = ptrSpringY.position();
                const remain = lastScrollRemain;
                if (footerWatermark) {
                    const sc = 1 + remain * 0.03;
                    footerWatermark.style.transform = `translate3d(${(sx * -14).toFixed(1)}px, ${(remain * 30 * pScale + sy * -5).toFixed(1)}px, 0) scale(${sc.toFixed(4)})`;
                }
                if (footerBack) footerBack.style.transform = `translate3d(${(sx * -9).toFixed(1)}px, ${(remain * 22 * pScale + sy * -3).toFixed(1)}px, 0)`;
                if (footerMid) footerMid.style.transform = `translate3d(${(sx * 4).toFixed(1)}px, ${(remain * 10 * pScale + sy * 1.5).toFixed(1)}px, 0)`;
                if (footerFront) footerFront.style.transform = `translate3d(${(sx * 14).toFixed(1)}px, ${(-remain * 8 * pScale + sy * 4).toFixed(1)}px, 0)`;
            };

            const stepPointerParallax = (ts) => {
                const dt = lastPtrTs ? Math.min(0.04, Math.max(0.004, (ts - lastPtrTs) / 1000)) : 1 / 60;
                lastPtrTs = ts;
                ptrSpringX.setTarget(ptrTargetX);
                ptrSpringY.setTarget(ptrTargetY);
                ptrSpringX.step(dt);
                ptrSpringY.step(dt);
                applyFooterParallax();
                const settledX = Math.abs(ptrTargetX - ptrSpringX.position()) < 0.002 && Math.abs(ptrSpringX.velocity()) < 0.004;
                const settledY = Math.abs(ptrTargetY - ptrSpringY.position()) < 0.002 && Math.abs(ptrSpringY.velocity()) < 0.004;
                if (settledX && settledY) {
                    ptrSpringX.snapTo(ptrTargetX);
                    ptrSpringY.snapTo(ptrTargetY);
                    applyFooterParallax();
                    ptrRaf = 0;
                    lastPtrTs = 0;
                    return;
                }
                ptrRaf = requestAnimationFrame(stepPointerParallax);
            };

            if (footerStage && finePointer && !reducedMotion) {
                footerStage.addEventListener('pointermove', (e) => {
                    const rect = footerStage.getBoundingClientRect();
                    if (!rect.width || !rect.height) return;
                    ptrTargetX = clamp(((e.clientX - rect.left) / rect.width - 0.5) * 2, -1, 1);
                    ptrTargetY = clamp(((e.clientY - rect.top) / rect.height - 0.5) * 2, -1, 1);
                    if (!ptrRaf) ptrRaf = requestAnimationFrame(stepPointerParallax);
                }, { passive: true });
                footerStage.addEventListener('pointerleave', () => {
                    ptrTargetX = 0;
                    ptrTargetY = 0;
                    if (!ptrRaf) ptrRaf = requestAnimationFrame(stepPointerParallax);
                }, { passive: true });
            }

            if (footerEl && 'IntersectionObserver' in window) {
                const fio = new IntersectionObserver((entries) => {
                    for (const entry of entries) {
                        footerEl.classList.toggle('footer-offscreen', !entry.isIntersecting);
                    }
                }, { rootMargin: '120px 0px 120px 0px', threshold: 0 });
                fio.observe(footerEl);
                document.addEventListener('visibilitychange', () => {
                    if (document.hidden) footerEl.classList.add('footer-offscreen');
                    else footerEl.classList.remove('footer-offscreen');
                });
            }

            if (footerClock) {
                const updateWibClock = () => {
                    try {
                        const fmt = new Intl.DateTimeFormat('en-GB', {
                            timeZone: 'Asia/Jakarta',
                            hour: '2-digit',
                            minute: '2-digit',
                            hour12: false,
                        }).format(new Date());
                        footerClock.textContent = `${fmt} WIB - Pasuruan, ID`;
                    } catch (_) {}
                };
                updateWibClock();
                setInterval(updateWibClock, 30000);
            }

            if (finePointer && !reducedMotion) {
                document.querySelectorAll('[data-magnetic-btn]').forEach((btn) => {
                    btn.addEventListener('pointermove', (e) => {
                        const r = btn.getBoundingClientRect();
                        if (!r.width || !r.height) return;
                        const dx = clamp(((e.clientX - r.left) / r.width - 0.5) * 10, -6, 6);
                        const dy = clamp(((e.clientY - r.top) / r.height - 0.5) * 8, -4, 4);
                        btn.style.transform = `translate3d(${dx.toFixed(1)}px, ${dy.toFixed(1)}px, 0)`;
                    }, { passive: true });
                    btn.addEventListener('pointerleave', () => {
                        btn.style.transform = '';
                    }, { passive: true });
                });
            }

            const sectionIds = ['about', 'motion', 'projects', 'skills', 'experience', 'credentials', 'contact'];
            const sectionEls = sectionIds
                .map((id) => [id, document.getElementById(id)])
                .filter(([, el]) => el);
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
                // PHASE 1: Batch all DOM geometry reads before any style/class writes (zero forced reflow)
                const scrollY = window.scrollY;
                const viewW = window.innerWidth;
                const viewH = window.innerHeight;
                const docHeight = document.documentElement.scrollHeight - viewH;
                const isDesktop = viewW >= 768;
                const isPinnedHero = viewH >= 520 && viewH <= 1500;
                const usePinnedHero = isPinnedHero && (isDesktop || viewH > 700);
                const pathname = window.location.pathname;

                let currentSec = 'home';
                if (pathname.startsWith('/projects')) {
                    currentSec = 'catalog';
                } else if (pathname.startsWith('/manage')) {
                    currentSec = 'manage';
                } else if (scrollY > 40) {
                    const secLimit = viewH * 0.45;
                    for (const [id, sec] of sectionEls) {
                        if (sec.getBoundingClientRect().top <= secLimit) {
                            currentSec = id;
                        }
                    }
                }

                const heroRect = heroStage && heroPortrait && usePinnedHero
                    ? heroStage.getBoundingClientRect()
                    : null;
                const portraitRect = heroStage && heroPortrait && !usePinnedHero && viewH <= 1500
                    ? (heroPortrait.parentElement || heroPortrait).getBoundingClientRect()
                    : null;
                const connTops = connectorPairs.map(([conn]) => conn.getBoundingClientRect().top);
                const stackTop = isDesktop && stackSection && stackCols.length
                    ? stackSection.getBoundingClientRect().top
                    : 0;
                const waveRect = waveSection ? waveSection.getBoundingClientRect() : null;
                const footerTop = footerStage ? footerStage.getBoundingClientRect().top : 0;

                if (waveRect && waveLength <= 0 && waveRect.top < viewH * 1.4) {
                    ensureWaveLength();
                }

                // PHASE 2: Batch all DOM/style/class writes (no layout reads below this line)
                const scrollFrac = docHeight > 0 ? clamp(scrollY / docHeight, 0, 1) : 0;
                if (progressBar) progressBar.style.transform = `scaleX(${scrollFrac.toFixed(4)})`;
                if (navbar) navbar.classList.toggle('is-scrolled', scrollY > 36);

                navLinks.forEach(link => {
                    const active = link.dataset.navSection === currentSec;
                    link.classList.toggle('is-active', active);
                    link.classList.toggle('font-semibold', active);
                });

                if (heroStage && heroPortrait) {
                    if (usePinnedHero && heroRect) {
                        const travel = Math.max(1, heroRect.height - viewH);
                        const p = clamp(-heroRect.top / travel, 0, 1);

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
                        const startY = isDesktop
                            ? clamp(viewH * 0.145, 58, 138)
                            : clamp(viewH * 0.11, 34, 88);
                        const curY = startY * (1 - eFlip);
                        const flipDeg = Number(window.__lugataMotionConfig?.hero_flip_deg ?? 360);
                        const rotY = eFlip * flipDeg;
                        const scale = 0.88 + 0.12 * eFlip;
                        heroPortrait.style.transform = `translate3d(0, ${curY.toFixed(1)}px, 0) rotateY(${rotY.toFixed(1)}deg) scale(${scale.toFixed(3)})`;

                        const pIn = clamp((p - 0.44) / 0.40, 0, 1);
                        const eIn = easeInOut(pIn);
                        if (heroAboutLeft) {
                            heroAboutLeft.style.opacity = String(eIn.toFixed(3));
                            heroAboutLeft.style.transform = isDesktop
                                ? `translate3d(${(-36 * (1 - eIn)).toFixed(1)}px, 0, 0)`
                                : `translate3d(0, ${(20 * (1 - eIn)).toFixed(1)}px, 0)`;
                            heroAboutLeft.style.pointerEvents = pIn > 0.4 ? 'auto' : 'none';
                        }
                        if (heroAboutRight) {
                            heroAboutRight.style.opacity = String(eIn.toFixed(3));
                            heroAboutRight.style.transform = isDesktop
                                ? `translate3d(${(36 * (1 - eIn)).toFixed(1)}px, 0, 0)`
                                : `translate3d(0, ${(20 * (1 - eIn)).toFixed(1)}px, 0)`;
                            heroAboutRight.style.pointerEvents = pIn > 0.4 ? 'auto' : 'none';
                        }
                    } else if (portraitRect && scrollY > 0) {
                        clearHeroStyles();
                        const vpH = Math.max(1, viewH);
                        const cp = clamp(scrollY / Math.max(1, vpH * 0.75 + portraitRect.height * 0.4), 0, 1);
                        const flipDeg = Number(window.__lugataMotionConfig?.hero_flip_deg ?? 360);
                        const rotY = easeInOut(cp) * flipDeg;
                        heroPortrait.style.transform = `rotateY(${rotY.toFixed(1)}deg)`;
                    } else {
                        clearHeroStyles();
                    }
                }

                for (let i = 0; i < connectorPairs.length; i++) {
                    const cp = clamp((viewH * 0.86 - connTops[i]) / (viewH * 0.42), 0, 1);
                    connectorPairs[i][1].style.transform = `scaleY(${cp.toFixed(3)})`;
                }

                const pScale = Number(window.__lugataMotionConfig?.parallax_scale ?? 1.0);
                if (stackSection && stackCols.length) {
                    if (isDesktop) {
                        const sp = clamp((viewH * 0.92 - stackTop) / (viewH * 0.65), 0, 1);
                        const rem = 1 - easeInOut(sp);
                        stackCols.forEach((col, i) => {
                            const dy = rem * (18 + i * 16) * pScale;
                            col.style.transform = `translate3d(0, ${dy.toFixed(1)}px, 0)`;
                        });
                    } else {
                        stackCols.forEach(col => { col.style.transform = ''; });
                    }
                }

                if (waveRect) {
                    const wSpeed = Math.max(0.2, Number(window.__lugataMotionConfig?.wave_speed ?? 1.0));
                    const wp = clamp(((viewH * 0.84 - waveRect.top) / Math.max(1, waveRect.height * 0.68)) * wSpeed, 0, 1);
                    if (wavePath && waveLength > 0) {
                        wavePath.style.strokeDashoffset = (waveLength * (1 - wp)).toFixed(1);
                    }
                    if (mobileRail) {
                        mobileRail.style.transform = `scaleY(${wp.toFixed(3)})`;
                    }
                    const total = Math.max(1, expItems.length);
                    expItems.forEach((item, idx) => {
                        const threshold = waveNodeFractions[idx] ?? ((idx + 0.5) / total);
                        const lit = wp >= threshold;
                        item.classList.toggle('is-lit', lit);
                        if (waveNodes[idx]) waveNodes[idx].classList.toggle('is-lit', lit);
                        if (waveStems[idx]) waveStems[idx].classList.toggle('is-lit', lit);
                    });
                }

                if (footerStage) {
                    const fp = clamp((viewH - footerTop) / (viewH * 0.85), 0, 1);
                    const remain = 1 - easeInOut(fp);
                    lastScrollRemain = remain;
                    if (footerCurtain) {
                        const sc = 0.985 + (1 - remain) * 0.015;
                        footerCurtain.style.transform = `translate3d(0, ${(remain * 16 * pScale).toFixed(1)}px, 0) scale(${sc.toFixed(4)})`;
                    }
                    applyFooterParallax();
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

                const onViewportChange = () => {
                    scrollSpring.snapTo(clamp(window.scrollY, 0, maxScroll()));
                    schedule();
                };
                window.addEventListener('resize', onViewportChange, { passive: true });
                window.addEventListener('orientationchange', onViewportChange, { passive: true });
                if (window.visualViewport) {
                    window.visualViewport.addEventListener('resize', onViewportChange, { passive: true });
                }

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
                    if (active && active.hasAttribute && active.hasAttribute('data-footer-game') && typeof window.__footerGameKey === 'function') {
                        if (window.__footerGameKey(e.key)) {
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
            const scheduleFooterGame = () => {
                const canvas = document.getElementById('footer-game-canvas');
                if (!canvas) return;
                const loadFooterGame = () => {
                    if (typeof initFooterGame === 'function') {
                        initFooterGame();
                        return;
                    }
                    if (window.__footerGameLoading) return;
                    window.__footerGameLoading = true;
                    const s = document.createElement('script');
                    s.src = '/assets/footer-game.js';
                    s.onload = () => { if (typeof initFooterGame === 'function') initFooterGame(); };
                    document.head.appendChild(s);
                };
                if ('IntersectionObserver' in window) {
                    const fgio = new IntersectionObserver((entries) => {
                        if (entries.some((e) => e.isIntersecting)) {
                            fgio.disconnect();
                            loadFooterGame();
                        }
                    }, { rootMargin: '450px 0px' });
                    fgio.observe(canvas);
                } else {
                    loadFooterGame();
                }
            };
            scheduleFooterGame();
            schedule();
        }
    "###
}
