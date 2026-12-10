// src/common/components/motion/bench_runtime.rs
// Anatomy Isometric Animato RK4 Bench controller:
// - Attribute-only SVG path updates at 60fps (zero innerHTML parsing / DOM churn)
// - Touch-friendly click/drag via Pointer Capture + keyboard Arrow navigation

pub fn script() -> &'static str {
    r###"
        // =========================================================================
        // 3. ANATOMY ISOMETRIC ANIMATO SPRING BENCH RUNTIME
        // =========================================================================
        function initSpringBench() {
            const stage = document.querySelector('[data-spring-bench]');
            if (!stage) return;
            const svg = stage.querySelector('svg');
            if (!svg) {
                const host = stage.querySelector('[data-bench-svg-src]');
                if (!host || host.dataset.benchLoading === '1') return;
                host.dataset.benchLoading = '1';
                const loadSvg = () => {
                    const src = host.dataset.benchSvgSrc;
                    if (!src) return;
                    fetch(src)
                        .then((r) => (r.ok ? r.text() : Promise.reject(new Error('HTTP ' + r.status))))
                        .then((txt) => {
                            const doc = new DOMParser().parseFromString(txt, 'image/svg+xml');
                            const svgNode = doc && doc.querySelector('svg');
                            if (svgNode) {
                                host.replaceChildren(document.importNode(svgNode, true));
                                initSpringBench();
                            }
                        })
                        .catch(() => { host.dataset.benchLoading = ''; });
                };
                if ('IntersectionObserver' in window) {
                    const bio = new IntersectionObserver((entries) => {
                        if (entries.some((e) => e.isIntersecting)) {
                            bio.disconnect();
                            loadSvg();
                        }
                    }, { rootMargin: '450px 0px' });
                    bio.observe(stage);
                } else {
                    loadSvg();
                }
                return;
            }

            const carriage = svg.querySelector('[data-part="carriage"]');
            const coilBack = svg.querySelector('[data-part="coil-back"]');
            const coilFront = svg.querySelector('[data-part="coil-front"]');
            const guideRod = svg.querySelector('[data-part="guide-rod"]');
            const needle = svg.querySelector('[data-part="needle"]');
            const readout = stage.querySelector('[data-bench-readout]');
            const skillLine = document.querySelector('[data-bench-skill]');
            const moduleBlocks = Array.from(carriage.querySelectorAll(':scope > .iso-solid')).slice(2, 6);
            if (!carriage || !coilBack || !coilFront || !needle) return;

            // Create reusable SVG path nodes for the horizontal guide rod once (zero per-frame DOM churn)
            let rodTop = null, rodSide = null, rodEdge = null;
            if (guideRod) {
                const NS = 'http://www.w3.org/2000/svg';
                const solid = document.createElementNS(NS, 'g');
                solid.setAttribute('class', 'iso-solid');
                rodTop = document.createElementNS(NS, 'path');
                rodTop.setAttribute('class', 'iso-top');
                rodSide = document.createElementNS(NS, 'path');
                rodSide.setAttribute('class', 'iso-shade');
                rodSide.setAttribute('data-shade', '1');
                rodEdge = document.createElementNS(NS, 'path');
                rodEdge.setAttribute('class', 'iso-line iso-edge');
                rodEdge.setAttribute('data-tone', 'hi');
                solid.append(rodTop, rodSide, rodEdge);
                guideRod.replaceChildren(solid);
            }

            // Pre-projected isometric camera matching bench.svg geometry
            const ORIGIN = [310.09974648756844, 226.3947747461606];
            const K = 1.0654239586476224 * Math.sqrt(1.6);
            const a = 42 * Math.PI / 180;
            const e = 30 * Math.PI / 180;
            const sinA = Math.sin(a), cosA = Math.cos(a), sinE = Math.sin(e), cosE = Math.cos(e);

            const iso = (x, y, z) => [
                ORIGIN[0] + (x * sinA - y * cosA) * K,
                ORIGIN[1] + ((x * cosA + y * sinA) * sinE - z * cosE) * K,
            ];
            const depthOf = (x, y, z) => (x * cosA + y * sinA) * cosE + z * sinE;
            const fmt = (n) => (Math.round(n * 10) / 10).toFixed(1).replace(/\.0$/, '');
            const pathOf = (pts, closed) =>
                pts.map((p, i) => `${i ? 'L' : 'M'}${fmt(p[0])} ${fmt(p[1])}`).join('') + (closed ? 'Z' : '');

            const STOPS = [14, 42, 70, 96];
            let STOP_LABELS = ['Axum - Laravel', 'Flutter - Tailwind', 'PostgreSQL - Redis', 'ONNX - PyTorch'];
            let STOP_SKILLS = [
                'Backend - Axum, Tokio, Laravel, Express, .NET',
                'Mobile & Frontend - Flutter, BLoC, Tailwind CSS, Android SDK',
                'Database & Cloud - PostgreSQL, MySQL, Firebase, Redis',
                'AI & Vision - ONNX Runtime, PyTorch, OpenCV, PaddleOCR',
            ];
            const DIAL = [54, -42];
            const DIAL_R = 21;
            const DIAL_TOP = 86;
            const COIL_ANCHOR = -69;
            const CARRIAGE_LEFT = -29;
            const COIL_R = 5.2;
            const COIL_TURNS = 7;

            const buildCoil = (toX) => {
                const count = COIL_TURNS * 14;
                const back = [], front = [];
                let run = [], near = null;
                for (let i = 0; i <= count; i++) {
                    const share = i / count;
                    const ang = share * COIL_TURNS * Math.PI * 2;
                    const u = COIL_R * Math.cos(ang);
                    const v = COIL_R * Math.sin(ang);
                    const along = COIL_ANCHOR + (toX - COIL_ANCHOR) * share;
                    const facing = depthOf(0, Math.cos(ang), Math.sin(ang)) > 0;
                    const pt = iso(along, u, 14 + v);
                    if (near === null) near = facing;
                    if (facing !== near) {
                        run.push(pt);
                        (near ? front : back).push(pathOf(run, false));
                        run = [pt];
                        near = facing;
                        continue;
                    }
                    run.push(pt);
                }
                if (run.length > 1) (near ? front : back).push(pathOf(run, false));
                return { back: back.join(''), front: front.join('') };
            };

            const updateRod = (toX) => {
                if (!rodTop || !rodSide || !rodEdge) return;
                const x0 = COIL_ANCHOR - 0.5;
                const x1 = Math.max(x0 + 6, toX + 1);
                const t0 = iso(x0, -1.8, 15.8), t1 = iso(x1, -1.8, 15.8), t2 = iso(x1, 1.8, 15.8), t3 = iso(x0, 1.8, 15.8);
                const b2 = iso(x1, 1.8, 12.2), b3 = iso(x0, 1.8, 12.2);
                rodTop.setAttribute('d', pathOf([t0, t1, t2, t3], true));
                rodSide.setAttribute('d', pathOf([t3, t2, b2, b3], true));
                rodEdge.setAttribute('d', pathOf([t0, t1, t2, b2, b3, t3], true));
            };

            const needlePath = (turn) => {
                const ang = turn * Math.PI * 2;
                const aPt = iso(DIAL[0] - Math.sin(ang) * 3.6, DIAL[1] + Math.cos(ang) * 3.6, DIAL_TOP + 0.2);
                const bPt = iso(DIAL[0] + Math.sin(ang) * (DIAL_R - 4), DIAL[1] - Math.cos(ang) * (DIAL_R - 4), DIAL_TOP + 0.2);
                return pathOf([aPt, bPt], false);
            };

            const spring = animatoState.createSpring(animatoState.preset, STOPS[0], false);
            let stopIndex = 0;
            let rafId = 0;
            let lastTs = 0;
            let visible = false;
            let touring = true;
            let tourClock = 0;
            let idleTimer = 0;

            const syncStopButtons = (idx) => {
                document.querySelectorAll('[data-stop-btn]').forEach((btn) => {
                    const active = Number(btn.dataset.stopBtn) === idx;
                    btn.setAttribute('aria-pressed', String(active));
                    btn.className = active
                        ? 'bench-stop-btn is-active px-2.5 py-1 rounded-md text-[11px] font-mono bg-black/[0.08] dark:bg-white/[0.12] text-neutral-950 dark:text-white cursor-pointer'
                        : 'bench-stop-btn px-2.5 py-1 rounded-md text-[11px] font-mono text-neutral-600 dark:text-neutral-400 hover:bg-black/[0.05] dark:hover:bg-white/[0.07] cursor-pointer';
                });
                if (skillLine && STOP_SKILLS[idx]) {
                    skillLine.textContent = STOP_SKILLS[idx];
                }
                moduleBlocks.forEach((blk, i) => blk.toggleAttribute('data-lit', i === idx));
            };

            const draw = () => {
                const x = spring.position();
                const v = spring.velocity();
                const tx = x * sinA * K;
                const ty = x * cosA * sinE * K;
                carriage.setAttribute('transform', `translate(${fmt(tx)} ${fmt(ty)})`);

                const coilEnd = x + CARRIAGE_LEFT;
                const c = buildCoil(coilEnd);
                coilBack.setAttribute('d', c.back);
                coilFront.setAttribute('d', c.front);
                updateRod(coilEnd);

                const norm = (x - STOPS[0]) / (STOPS[STOPS.length - 1] - STOPS[0]);
                const velKick = Math.min(0.08, Math.max(-0.08, v * 0.00045));
                needle.setAttribute('d', needlePath(0.08 + norm * 0.72 + velKick));

                const nearest = STOPS.reduce((best, s, i) => (Math.abs(s - x) < Math.abs(STOPS[best] - x) ? i : best), 0);
                if (nearest !== stopIndex) {
                    stopIndex = nearest;
                    syncStopButtons(stopIndex);
                }

                if (readout) {
                    const kVal = Math.round(spring.stiffness());
                    const cVal = Math.round(spring.damping());
                    readout.textContent = `${animatoState.preset} - k=${kVal} c=${cVal} - ${STOP_LABELS[stopIndex]} - x=${x.toFixed(1)}`;
                }
                stage.setAttribute('aria-valuenow', String(Math.round(Math.min(100, Math.max(0, norm * 100)))));
            };

            const tick = (ts) => {
                const dt = lastTs ? Math.min(0.033, Math.max(0.001, (ts - lastTs) / 1000)) : 1 / 60;
                lastTs = ts;
                if (touring) {
                    tourClock += dt;
                    const idx = Math.floor(tourClock / 2.6) % STOPS.length;
                    spring.setTarget(STOPS[idx]);
                }
                spring.step(dt);
                draw();
                if (visible && (touring || !spring.isSettled())) {
                    rafId = requestAnimationFrame(tick);
                } else {
                    rafId = 0;
                    lastTs = 0;
                }
            };

            const wake = () => {
                if (!rafId && visible) {
                    lastTs = 0;
                    rafId = requestAnimationFrame(tick);
                }
            };

            const steerTo = (targetX) => {
                touring = false;
                const clamped = Math.min(STOPS[STOPS.length - 1] + 4, Math.max(STOPS[0] - 4, targetX));
                spring.setTarget(clamped);
                clearTimeout(idleTimer);
                idleTimer = setTimeout(() => {
                    touring = true;
                    wake();
                }, 4500);
                wake();
            };

            window.selectBenchStop = (idx) => {
                const safeIdx = Math.min(STOPS.length - 1, Math.max(0, Number(idx) || 0));
                syncStopButtons(safeIdx);
                steerTo(STOPS[safeIdx]);
            };

            window.__nudgeBench = () => {
                const nextIdx = (stopIndex + 1) % STOPS.length;
                syncStopButtons(nextIdx);
                steerTo(STOPS[nextIdx]);
            };

            let dragging = false;
            const updateFromPointer = (ev) => {
                const rect = svg.getBoundingClientRect();
                const share = Math.min(1, Math.max(0, ((ev.clientX - rect.left) / Math.max(1, rect.width) - 0.24) / 0.52));
                steerTo(STOPS[0] + share * (STOPS[STOPS.length - 1] - STOPS[0]));
            };
            stage.addEventListener('pointerdown', (ev) => {
                dragging = true;
                try { stage.setPointerCapture(ev.pointerId); } catch (_) {}
                updateFromPointer(ev);
            });
            stage.addEventListener('pointermove', (ev) => {
                if (dragging) updateFromPointer(ev);
            });
            const endDrag = () => { dragging = false; };
            stage.addEventListener('pointerup', endDrag, { passive: true });
            stage.addEventListener('pointercancel', endDrag, { passive: true });
            window.addEventListener('pointerup', endDrag, { passive: true });

            window.__benchKeyNav = (key) => {
                if (key === 'ArrowRight' || key === 'ArrowUp') {
                    window.selectBenchStop(Math.min(STOPS.length - 1, stopIndex + 1));
                    return true;
                }
                if (key === 'ArrowLeft' || key === 'ArrowDown') {
                    window.selectBenchStop(Math.max(0, stopIndex - 1));
                    return true;
                }
                return false;
            };

            if ('IntersectionObserver' in window) {
                new IntersectionObserver((entries) => {
                    visible = entries[entries.length - 1].isIntersecting;
                    if (visible) wake();
                }, { rootMargin: '120px 0px' }).observe(stage);
            } else {
                visible = true;
                wake();
            }
            window.__syncBenchTexts = (texts) => {
                if (!texts) return;
                for (let i = 0; i < 4; i++) {
                    if (texts[`tab.stop_${i}`]) STOP_LABELS[i] = texts[`tab.stop_${i}`];
                    if (texts[`bench.skill_${i}`]) STOP_SKILLS[i] = texts[`bench.skill_${i}`];
                }
                syncStopButtons(stopIndex);
                draw();
            };

            syncStopButtons(stopIndex);
            draw();
        }
    "###
}
