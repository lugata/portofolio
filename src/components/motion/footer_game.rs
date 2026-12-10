// src/components/motion/footer_game.rs
// Full-width editorial STACK SLASH - φ Fibonacci mini-game runtime with Golden Ratio physics,
// 137.508° phyllotaxis sparks, logarithmic Golden Spirals, and harmonic Web Audio overtones.

pub fn script() -> &'static str {
    r###"
        // =========================================================================
        // 3B. INTERACTIVE FOOTER GAME: STACK SLASH - φ (FIBONACCI EDITION)
        // =========================================================================
        function initFooterGame() {
            const canvas = document.getElementById('footer-game-canvas');
            const root = document.querySelector('[data-footer-game]');
            if (!canvas || !root || canvas.dataset.gameBound === '1') return;
            canvas.dataset.gameBound = '1';

            const ctx = canvas.getContext('2d');
            if (!ctx) return;

            const PHI = (1 + Math.sqrt(5)) / 2;
            const GOLDEN_ANGLE = Math.PI * (3 - Math.sqrt(5));
            const FIB_SEQ = [1, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89, 144];
            const FIB_RATIOS = [3 / 2, 5 / 3, 8 / 5, 13 / 8];
            const BEST_KEY = 'lugata_stack_slash_best';
            const ORB_GRAVITY = 155;
            const STACK_TAGS = ['RUST', 'PROA', 'AXUM', 'SQLX', 'LOCO', 'LARAVEL', 'FLUTTER', 'DOCKER', 'PGSQL', 'WEBGPU'];
            const reducedMotion = typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;

            const elScore = document.querySelector('[data-game-score]');
            const elBest = document.querySelector('[data-game-best]');
            const elCombo = document.querySelector('[data-game-combo]');
            const elMode = document.querySelector('[data-game-mode]');
            const elFeverBar = document.querySelector('[data-game-fever-bar]');
            const elSfxBtn = document.querySelector('[data-game-sfx]');
            const elToggleBtn = document.querySelector('[data-game-toggle]');

            let bestSaved = 0;
            try { bestSaved = parseInt(localStorage.getItem(BEST_KEY) || '0', 10) || 0; } catch (_) {}

            const st = {
                w: 800,
                h: 320,
                dpr: 1,
                demo: true,
                paused: false,
                visible: false,
                sized: false,
                sfx: true,
                score: 0,
                best: bestSaved,
                fibIdx: 0,
                comboTimer: 0,
                fever: 0,
                feverOn: false,
                feverTimer: 0,
                spiralPulse: 0,
                shake: 0,
                hitStop: 0,
                waveCd: 0.75,
                time: 0,
                lastTs: 0,
                raf: 0,
                pointerDown: false,
                px: 0,
                py: 0,
                lastPx: 0,
                lastPy: 0,
                orbs: [],
                halves: [],
                sparks: [],
                rings: [],
                spirals: [],
                trail: [],
                popups: [],
                banner: '',
                bannerTimer: 0,
                bannerGold: false
            };

            let audioCtx = null;
            function ensureAudio() {
                if (!st.sfx) return null;
                const AC = window.AudioContext || window.webkitAudioContext;
                if (!AC) return null;
                if (!audioCtx) audioCtx = new AC();
                if (audioCtx.state === 'suspended') audioCtx.resume().catch(() => {});
                return audioCtx;
            }

            function playTone(freq, ratio, dur, gainPeak, waveType) {
                const ac = ensureAudio();
                if (!ac) return;
                const now = ac.currentTime;
                const master = ac.createGain();
                master.gain.setValueAtTime(0.0001, now);
                master.gain.exponentialRampToValueAtTime(gainPeak, now + 0.012);
                master.gain.exponentialRampToValueAtTime(0.0001, now + dur);
                master.connect(ac.destination);

                const osc = ac.createOscillator();
                osc.type = waveType || 'triangle';
                osc.frequency.setValueAtTime(freq, now);
                osc.frequency.exponentialRampToValueAtTime(freq * 1.12, now + dur);
                osc.connect(master);
                osc.start(now);
                osc.stop(now + dur + 0.02);

                if (ratio > 1) {
                    const over = ac.createOscillator();
                    const overGain = ac.createGain();
                    over.type = 'sine';
                    over.frequency.setValueAtTime(freq * ratio, now);
                    overGain.gain.setValueAtTime(0.45, now);
                    over.connect(overGain);
                    overGain.connect(master);
                    over.start(now);
                    over.stop(now + dur + 0.02);
                }
            }

            function playSliceSfx(kind, fibIdx) {
                if (!st.sfx) return;
                if (kind === 'bug') {
                    playTone(138, 1, 0.22, 0.09, 'sawtooth');
                    return;
                }
                const ratio = FIB_RATIOS[Math.min(FIB_RATIOS.length - 1, Math.floor(fibIdx / 3))];
                const base = kind === 'phi' ? 528 : 264 * Math.pow(PHI, Math.min(fibIdx, 8) / 6);
                playTone(base, ratio, kind === 'phi' ? 0.26 : 0.14, kind === 'phi' ? 0.08 : 0.055, 'triangle');
            }

            function isDark() {
                return document.documentElement.classList.contains('dark');
            }

            let paletteCache = { dark: null, val: null };
            window.__invalidateFooterPalette = () => { paletteCache.dark = null; };

            function themePalette(dark) {
                if (paletteCache.dark === dark && paletteCache.val) return paletteCache.val;
                const cs = getComputedStyle(document.documentElement);
                const read = (v, fb) => cs.getPropertyValue(v).trim() || fb;
                paletteCache.dark = dark;
                paletteCache.val = dark
                    ? {
                        fg: read('--theme-dark-text', '#ffffff'),
                        surface: read('--theme-dark-surface', '#111114'),
                        accent: read('--theme-dark-accent', '#ffffff'),
                    }
                    : {
                        fg: read('--theme-light-text', '#0a0a0c'),
                        surface: read('--theme-light-surface', '#ffffff'),
                        accent: read('--theme-light-accent', '#0a0a0c'),
                    };
                return paletteCache.val;
            }

            function fibMult() {
                return FIB_SEQ[st.fibIdx] || 1;
            }

            function syncHud() {
                if (elScore) elScore.textContent = String(st.score);
                if (elBest) elBest.textContent = String(st.best);
                if (elCombo) elCombo.textContent = 'F' + (st.fibIdx + 1) + ' - x' + fibMult();
                if (elFeverBar) elFeverBar.style.width = Math.min(100, Math.round(st.fever)) + '%';
                if (elMode) {
                    if (st.paused) elMode.textContent = 'PAUSED';
                    else if (st.demo) elMode.textContent = 'DEMO';
                    else if (st.feverOn) elMode.textContent = 'PHI OVERDRIVE';
                    else elMode.textContent = 'LIVE';
                }
                if (elSfxBtn) elSfxBtn.textContent = st.sfx ? 'SFX ON' : 'SFX OFF';
                if (elToggleBtn) elToggleBtn.textContent = st.paused ? 'Resume' : 'Pause';
            }

            function resize() {
                const rect = canvas.getBoundingClientRect();
                if (!rect.width || !rect.height) return;
                st.dpr = Math.min(window.devicePixelRatio || 1, 2);
                st.w = rect.width;
                st.h = rect.height;
                canvas.width = Math.round(rect.width * st.dpr);
                canvas.height = Math.round(rect.height * st.dpr);
                ctx.setTransform(st.dpr, 0, 0, st.dpr, 0, 0);
            }

            function makeOrb(x, y, vx, vy, kind, label, r) {
                return {
                    x, y, vx, vy,
                    r: r || (kind === 'phi' ? 28 : kind === 'bug' ? 23 : 26),
                    kind,
                    label,
                    rot: (Math.random() - 0.5) * 0.5,
                    vr: (Math.random() - 0.5) * 1.0,
                    sliced: false,
                    pulse: Math.random() * Math.PI * 2
                };
            }

            function spawnShowcaseOrbs() {
                st.orbs = [];
                const slots = [
                    { fx: 0.22, fy: 0.44, kind: 'stack', label: 'RUST', r: 27 },
                    { fx: 0.41, fy: 0.36, kind: 'phi', label: '\u03c6', r: 30 },
                    { fx: 0.61, fy: 0.49, kind: 'stack', label: 'AXUM', r: 27 },
                    { fx: 0.79, fy: 0.39, kind: 'stack', label: 'PROA', r: 26 }
                ];
                for (let i = 0; i < slots.length; i++) {
                    const s = slots[i];
                    st.orbs.push(makeOrb(
                        st.w * s.fx,
                        st.h * s.fy,
                        (i % 2 === 0 ? 10 : -10),
                        -26 - (i * 5),
                        s.kind,
                        s.label,
                        s.r
                    ));
                }
            }

            function spawnWave() {
                const count = st.feverOn ? 5 : 3;
                const margin = Math.min(90, st.w * 0.14);
                const span = Math.max(120, st.w - margin * 2);
                for (let i = 0; i < count; i++) {
                    const roll = Math.random();
                    let kind = 'stack';
                    let label = STACK_TAGS[Math.floor(Math.random() * STACK_TAGS.length)];
                    if (!st.feverOn && roll < 0.17) {
                        kind = 'bug';
                        label = 'BUG';
                    } else if (roll > 0.82) {
                        kind = 'phi';
                        label = '\u03c6';
                    }
                    const x = margin + span * ((i + 0.35 + Math.random() * 0.3) / count);
                    const y = st.h + 26 + i * 10;
                    const peak = st.h * (0.24 + Math.random() * 0.26);
                    const vy = -Math.sqrt(Math.max(90, 2 * ORB_GRAVITY * (y - peak)));
                    const targetX = st.w * (0.25 + Math.random() * 0.5);
                    const vx = (targetX - x) * 0.30;
                    st.orbs.push(makeOrb(x, y, vx, vy, kind, label));
                }
            }

            function segHitsCircle(x1, y1, x2, y2, cx, cy, r) {
                const dx = x2 - x1;
                const dy = y2 - y1;
                const lenSq = dx * dx + dy * dy;
                if (lenSq < 0.0001) {
                    const ddx = cx - x1;
                    const ddy = cy - y1;
                    return ddx * ddx + ddy * ddy <= r * r;
                }
                const t = Math.max(0, Math.min(1, ((cx - x1) * dx + (cy - y1) * dy) / lenSq));
                const px = x1 + t * dx;
                const py = y1 + t * dy;
                const distSq = (cx - px) * (cx - px) + (cy - py) * (cy - py);
                return distSq <= r * r;
            }

            function spawnPhyllotaxisSparks(x, y, count, gold, baseAngle) {
                for (let i = 0; i < count; i++) {
                    const theta = i * GOLDEN_ANGLE + baseAngle;
                    const speed = 75 + (140 * Math.sqrt((i + 1) / count));
                    st.sparks.push({
                        x, y,
                        vx: Math.cos(theta) * speed,
                        vy: Math.sin(theta) * speed - 25,
                        r: gold ? 2.8 : 2.1,
                        life: 0.52 + (i % 5) * 0.06,
                        maxLife: 0.76,
                        gold
                    });
                }
            }

            function triggerMilestone(idx) {
                let text = '';
                if (idx === 4) text = 'F5 - 5X GOLDEN!';
                else if (idx === 6) text = 'F7 - 13X SPIRAL!';
                else if (idx === 8) text = 'F9 - 34X PHI!';
                else if (idx === 11) text = 'F12 - 144X FIB GOD!';
                if (text) {
                    st.banner = text;
                    st.bannerTimer = 1.6;
                    st.bannerGold = true;
                }
            }

            function sliceOrb(orb, angle) {
                if (orb.sliced) return;
                orb.sliced = true;
                const dark = isDark();
                const pal = themePalette(dark);

                if (orb.kind === 'bug') {
                    st.fibIdx = 0;
                    st.comboTimer = 0;
                    st.fever = Math.max(0, st.fever * 0.5);
                    st.feverOn = false;
                    st.banner = 'BUG HIT - FIB RESET';
                    st.bannerTimer = 1.15;
                    st.bannerGold = false;
                    st.rings.push({ x: orb.x, y: orb.y, r: orb.r, maxR: orb.r * PHI * 2.2, life: 0.42, maxLife: 0.42, color: '#ef4444' });
                    st.popups.push({ x: orb.x, y: orb.y - 8, text: 'RESET F1', life: 0.9, maxLife: 0.9, color: '#ef4444' });
                    if (!reducedMotion) st.shake = 7;
                    playSliceSfx('bug', 0);
                    syncHud();
                    return;
                }

                const step = orb.kind === 'phi' ? 2 : 1;
                const prevIdx = st.fibIdx;
                st.fibIdx = Math.min(FIB_SEQ.length - 1, st.fibIdx + step);
                st.comboTimer = 3.8;

                const mult = fibMult();
                const pts = (orb.kind === 'phi' ? 21 : 10) * mult * (st.feverOn ? 2 : 1);
                st.score += pts;
                if (st.score > st.best) {
                    st.best = st.score;
                    try { localStorage.setItem(BEST_KEY, String(st.best)); } catch (_) {}
                }

                st.fever = Math.min(100, st.fever + (orb.kind === 'phi' ? 34 : 13));
                if (st.fever >= 100 && !st.feverOn) {
                    st.feverOn = true;
                    st.feverTimer = 6.5;
                    st.banner = 'PHI OVERDRIVE - 2X SCORE';
                    st.bannerTimer = 1.5;
                    st.bannerGold = true;
                }

                if (st.fibIdx > prevIdx) {
                    for (let k = prevIdx + 1; k <= st.fibIdx; k++) triggerMilestone(k);
                }

                st.spiralPulse = Math.min(1, st.spiralPulse + (orb.kind === 'phi' ? 0.75 : 0.4));
                if (!reducedMotion) {
                    st.hitStop = orb.kind === 'phi' ? 0.028 : 0.014;
                    st.shake = orb.kind === 'phi' ? 4 : 2;
                }

                const perp = angle + Math.PI * 0.5;
                for (const sign of [-1, 1]) {
                    st.halves.push({
                        x: orb.x + Math.cos(perp) * 4 * sign,
                        y: orb.y + Math.sin(perp) * 4 * sign,
                        vx: orb.vx + Math.cos(perp) * 115 * sign,
                        vy: orb.vy - 65 + Math.sin(perp) * 90 * sign,
                        r: orb.r,
                        angle,
                        vr: sign * 3.1,
                        side: sign,
                        gold: orb.kind === 'phi',
                        label: orb.label,
                        life: 0.72,
                        maxLife: 0.72
                    });
                }

                const ringColor = orb.kind === 'phi' ? '#f59e0b' : pal.accent;
                st.rings.push({ x: orb.x, y: orb.y, r: orb.r * 0.85, maxR: orb.r * PHI * 2.1, life: 0.44, maxLife: 0.44, color: ringColor });
                st.rings.push({ x: orb.x, y: orb.y, r: orb.r * 0.85 * PHI, maxR: orb.r * PHI * PHI * 2.1, life: 0.52, maxLife: 0.52, color: orb.kind === 'phi' ? '#fbbf24' : ringColor });

                st.spirals.push({
                    x: orb.x,
                    y: orb.y,
                    angle,
                    scale: orb.r * 0.25,
                    maxScale: orb.r * PHI * 2.2,
                    life: 0.55,
                    maxLife: 0.55,
                    gold: orb.kind === 'phi'
                });

                spawnPhyllotaxisSparks(orb.x, orb.y, orb.kind === 'phi' ? 21 : 13, orb.kind === 'phi', angle);
                st.popups.push({
                    x: orb.x,
                    y: orb.y - 12,
                    text: '+' + pts + ' F' + (st.fibIdx + 1),
                    life: 0.85,
                    maxLife: 0.85,
                    color: orb.kind === 'phi' ? '#f59e0b' : pal.fg
                });

                playSliceSfx(orb.kind, st.fibIdx);
                syncHud();
            }

            function slashSegment(x1, y1, x2, y2) {
                const dx = x2 - x1;
                const dy = y2 - y1;
                const speed = Math.hypot(dx, dy);
                if (speed < 3) return;
                const angle = Math.atan2(dy, dx);
                for (let i = 0; i < st.orbs.length; i++) {
                    const o = st.orbs[i];
                    if (!o.sliced && segHitsCircle(x1, y1, x2, y2, o.x, o.y, o.r + 7)) {
                        sliceOrb(o, angle);
                    }
                }
            }

            function step(dt) {
                st.time += dt;
                if (st.hitStop > 0) {
                    st.hitStop = Math.max(0, st.hitStop - dt);
                    return;
                }
                if (st.shake > 0) st.shake = Math.max(0, st.shake - dt * 24);
                if (st.spiralPulse > 0) st.spiralPulse = Math.max(0, st.spiralPulse - dt * 1.4);
                if (st.bannerTimer > 0) st.bannerTimer = Math.max(0, st.bannerTimer - dt);

                if (st.comboTimer > 0) {
                    st.comboTimer -= dt;
                    if (st.comboTimer <= 0 && st.fibIdx > 0) {
                        st.fibIdx = 0;
                        syncHud();
                    }
                }

                if (st.feverOn) {
                    st.feverTimer -= dt;
                    st.fever = Math.max(0, (st.feverTimer / 6.5) * 100);
                    if (st.feverTimer <= 0) {
                        st.feverOn = false;
                        st.fever = 0;
                    }
                    syncHud();
                } else if (st.fever > 0) {
                    st.fever = Math.max(0, st.fever - dt * 3.5);
                }

                if (!st.demo && !st.paused) {
                    st.waveCd -= dt;
                    if (st.waveCd <= 0) {
                        spawnWave();
                        st.waveCd = st.feverOn ? 1.55 : 2.35;
                    }
                }

                const gravity = st.demo ? 0 : ORB_GRAVITY;
                for (let i = st.orbs.length - 1; i >= 0; i--) {
                    const o = st.orbs[i];
                    o.pulse += dt * 3;
                    if (st.demo) {
                        o.y += Math.sin(st.time * 1.4 + i * PHI) * 14 * dt;
                    } else {
                        o.vy += gravity * dt;
                        o.x += o.vx * dt;
                        o.y += o.vy * dt;
                        o.rot += o.vr * dt;
                        if (o.x < o.r + 12) { o.x = o.r + 12; o.vx = Math.abs(o.vx) * 0.85; }
                        if (o.x > st.w - o.r - 12) { o.x = st.w - o.r - 12; o.vx = -Math.abs(o.vx) * 0.85; }
                    }
                    const dropped = !st.demo && !o.sliced && o.vy > 0 && o.y > st.h + o.r;
                    if (dropped && o.kind !== 'bug') {
                        const penalty = o.kind === 'phi' ? 21 : 13;
                        st.score -= penalty;
                        st.fibIdx = Math.max(0, st.fibIdx - 1);
                        st.fever = Math.max(0, st.fever - 8);
                        st.popups.push({
                            x: Math.max(36, Math.min(st.w - 36, o.x)),
                            y: st.h - 22,
                            text: '-' + penalty + ' MISS',
                            life: 0.95,
                            maxLife: 0.95,
                            color: '#ef4444'
                        });
                        if (st.sfx) playTone(175, 1, 0.14, 0.045, 'sine');
                        syncHud();
                    }
                    if (o.sliced || dropped) {
                        st.orbs.splice(i, 1);
                    }
                }

                for (let i = st.halves.length - 1; i >= 0; i--) {
                    const h = st.halves[i];
                    h.vy += 240 * dt;
                    h.x += h.vx * dt;
                    h.y += h.vy * dt;
                    h.angle += h.vr * dt;
                    h.life -= dt;
                    if (h.life <= 0) st.halves.splice(i, 1);
                }

                for (let i = st.sparks.length - 1; i >= 0; i--) {
                    const sp = st.sparks[i];
                    sp.vy += 160 * dt;
                    sp.x += sp.vx * dt;
                    sp.y += sp.vy * dt;
                    sp.life -= dt;
                    if (sp.life <= 0) st.sparks.splice(i, 1);
                }

                for (let i = st.rings.length - 1; i >= 0; i--) {
                    const rg = st.rings[i];
                    rg.life -= dt;
                    if (rg.life <= 0) st.rings.splice(i, 1);
                }

                for (let i = st.spirals.length - 1; i >= 0; i--) {
                    const sp = st.spirals[i];
                    sp.life -= dt;
                    if (sp.life <= 0) st.spirals.splice(i, 1);
                }

                for (let i = st.popups.length - 1; i >= 0; i--) {
                    const p = st.popups[i];
                    p.y -= 36 * dt;
                    p.life -= dt;
                    if (p.life <= 0) st.popups.splice(i, 1);
                }

                for (let i = st.trail.length - 1; i >= 0; i--) {
                    st.trail[i].life -= dt;
                    if (st.trail[i].life <= 0) st.trail.splice(i, 1);
                }
            }

            function drawGoldenSpiralBackdrop(dark) {
                const cx = st.w * 0.5;
                const cy = st.h * 0.52;
                const pulse = st.spiralPulse;
                const baseAlpha = (dark ? 0.08 : 0.07) + pulse * 0.14;
                const ink = dark ? '255,255,255' : '15,23,42';
                const goldInk = '245,158,11';

                // 34-dot phyllotaxis seed constellation
                const maxDots = 34;
                const spread = Math.min(st.w, st.h) * 0.13;
                for (let n = 1; n <= maxDots; n++) {
                    const angle = n * GOLDEN_ANGLE + st.time * 0.12;
                    const rad = Math.sqrt(n) * spread * 0.42;
                    const dx = cx + Math.cos(angle) * rad;
                    const dy = cy + Math.sin(angle) * rad;
                    ctx.beginPath();
                    ctx.arc(dx, dy, 1.5 + (n % 3 === 0 ? 0.8 : 0), 0, Math.PI * 2);
                    ctx.fillStyle = (n % 5 === 0 && pulse > 0.08)
                        ? `rgba(${goldInk},${(0.18 + pulse * 0.35).toFixed(3)})`
                        : `rgba(${ink},${baseAlpha.toFixed(3)})`;
                    ctx.fill();
                }

                // Subtle logarithmic Golden Spiral curve
                ctx.save();
                ctx.translate(cx, cy);
                ctx.rotate(st.time * 0.08);
                ctx.beginPath();
                const turns = 2.6;
                const steps = 64;
                for (let i = 0; i <= steps; i++) {
                    const theta = (i / steps) * turns * Math.PI * 2;
                    const r = 3.2 * Math.pow(PHI, theta / (Math.PI * 0.5));
                    if (r > Math.max(st.w, st.h) * 0.65) break;
                    const px = Math.cos(theta) * r;
                    const py = Math.sin(theta) * r;
                    if (i === 0) ctx.moveTo(px, py);
                    else ctx.lineTo(px, py);
                }
                ctx.strokeStyle = pulse > 0.15
                    ? `rgba(${goldInk},${(0.12 + pulse * 0.25).toFixed(3)})`
                    : `rgba(${ink},${(baseAlpha * 0.9).toFixed(3)})`;
                ctx.lineWidth = 1.2 + pulse * 1.1;
                ctx.stroke();
                ctx.restore();
            }

            function draw() {
                const dark = isDark();
                const pal = themePalette(dark);
                ctx.clearRect(0, 0, st.w, st.h);

                ctx.save();
                if (st.shake > 0.1) {
                    ctx.translate((Math.random() - 0.5) * st.shake * 2, (Math.random() - 0.5) * st.shake * 2);
                }

                drawGoldenSpiralBackdrop(dark);

                const fg = pal.fg;
                const cardBg = pal.surface;

                // Expanding Golden Spiral slashes
                for (let i = 0; i < st.spirals.length; i++) {
                    const sp = st.spirals[i];
                    const t = 1 - sp.life / sp.maxLife;
                    const alpha = Math.max(0, 1 - t);
                    ctx.save();
                    ctx.translate(sp.x, sp.y);
                    ctx.rotate(sp.angle + t * 1.1);
                    ctx.beginPath();
                    const sc = sp.scale + (sp.maxScale - sp.scale) * t;
                    for (let j = 0; j <= 28; j++) {
                        const th = (j / 28) * Math.PI * 2.2;
                        const rr = (sc * 0.18) * Math.pow(PHI, th / (Math.PI * 0.5));
                        const x = Math.cos(th) * rr;
                        const y = Math.sin(th) * rr;
                        if (j === 0) ctx.moveTo(x, y);
                        else ctx.lineTo(x, y);
                    }
                    ctx.strokeStyle = sp.gold
                        ? `rgba(245,158,11,${(alpha * 0.85).toFixed(3)})`
                        : (dark ? `rgba(255,255,255,${(alpha * 0.55).toFixed(3)})` : `rgba(15,23,42,${(alpha * 0.5).toFixed(3)})`);
                    ctx.lineWidth = sp.gold ? 2.1 : 1.5;
                    ctx.stroke();
                    ctx.restore();
                }

                // Rings
                for (let i = 0; i < st.rings.length; i++) {
                    const rg = st.rings[i];
                    const t = 1 - rg.life / rg.maxLife;
                    const r = rg.r + (rg.maxR - rg.r) * t;
                    ctx.save();
                    ctx.globalAlpha = Math.max(0, 1 - t);
                    ctx.strokeStyle = rg.color;
                    ctx.lineWidth = 1.6;
                    ctx.beginPath();
                    ctx.arc(rg.x, rg.y, r, 0, Math.PI * 2);
                    ctx.stroke();
                    ctx.restore();
                }

                // Orbs
                for (let i = 0; i < st.orbs.length; i++) {
                    const o = st.orbs[i];
                    ctx.save();
                    ctx.translate(o.x, o.y);
                    ctx.rotate(o.rot);
                    const pulseR = o.r + Math.sin(o.pulse) * 1.4;

                    ctx.beginPath();
                    ctx.arc(0, 0, pulseR, 0, Math.PI * 2);
                    if (o.kind === 'bug') {
                        ctx.fillStyle = 'rgba(239,68,68,0.14)';
                        ctx.fill();
                        ctx.lineWidth = 2;
                        ctx.strokeStyle = '#ef4444';
                        ctx.stroke();
                    } else if (o.kind === 'phi') {
                        ctx.fillStyle = dark ? 'rgba(245,158,11,0.22)' : 'rgba(245,158,11,0.18)';
                        ctx.fill();
                        ctx.lineWidth = 2.2;
                        ctx.strokeStyle = '#f59e0b';
                        ctx.stroke();
                    } else {
                        ctx.fillStyle = cardBg;
                        ctx.fill();
                        ctx.lineWidth = 1.8;
                        ctx.strokeStyle = fg;
                        ctx.stroke();
                    }

                    ctx.fillStyle = o.kind === 'bug' ? '#ef4444' : o.kind === 'phi' ? '#f59e0b' : fg;
                    ctx.font = o.kind === 'phi'
                        ? '700 18px ui-monospace, SFMono-Regular, Menlo, monospace'
                        : '700 10px ui-monospace, SFMono-Regular, Menlo, monospace';
                    ctx.textAlign = 'center';
                    ctx.textBaseline = 'middle';
                    ctx.fillText(o.label, 0, 1);
                    ctx.restore();
                }

                // Halves
                for (let i = 0; i < st.halves.length; i++) {
                    const h = st.halves[i];
                    const alpha = Math.max(0, h.life / h.maxLife);
                    ctx.save();
                    ctx.globalAlpha = alpha;
                    ctx.translate(h.x, h.y);
                    ctx.rotate(h.angle);
                    ctx.beginPath();
                    if (h.side < 0) ctx.arc(0, 0, h.r, 0, Math.PI);
                    else ctx.arc(0, 0, h.r, Math.PI, Math.PI * 2);
                    ctx.closePath();
                    ctx.fillStyle = cardBg;
                    ctx.fill();
                    ctx.strokeStyle = h.gold ? '#f59e0b' : fg;
                    ctx.lineWidth = 1.6;
                    ctx.stroke();
                    ctx.restore();
                }

                // Sparks
                for (let i = 0; i < st.sparks.length; i++) {
                    const sp = st.sparks[i];
                    ctx.save();
                    ctx.globalAlpha = Math.max(0, sp.life / sp.maxLife);
                    ctx.fillStyle = sp.gold ? '#f59e0b' : pal.accent;
                    ctx.beginPath();
                    ctx.arc(sp.x, sp.y, sp.r, 0, Math.PI * 2);
                    ctx.fill();
                    ctx.restore();
                }

                // Slash trail
                if (st.trail.length > 1) {
                    for (let i = 1; i < st.trail.length; i++) {
                        const a = st.trail[i - 1];
                        const b = st.trail[i];
                        const alpha = Math.max(0, b.life / 0.16);
                        ctx.beginPath();
                        ctx.moveTo(a.x, a.y);
                        ctx.lineTo(b.x, b.y);
                        ctx.globalAlpha = alpha;
                        ctx.strokeStyle = st.feverOn ? '#f59e0b' : pal.accent;
                        ctx.lineWidth = 2 + alpha * 3.5;
                        ctx.lineCap = 'round';
                        ctx.stroke();
                        ctx.globalAlpha = 1;
                    }
                }

                // Score popups
                for (let i = 0; i < st.popups.length; i++) {
                    const p = st.popups[i];
                    ctx.save();
                    ctx.globalAlpha = Math.max(0, p.life / p.maxLife);
                    ctx.fillStyle = p.color;
                    ctx.font = '700 12px ui-monospace, SFMono-Regular, Menlo, monospace';
                    ctx.textAlign = 'center';
                    ctx.fillText(p.text, p.x, p.y);
                    ctx.restore();
                }

                // Milestone banner
                if (st.bannerTimer > 0 && st.banner) {
                    ctx.save();
                    ctx.globalAlpha = Math.min(1, st.bannerTimer * 1.4);
                    ctx.fillStyle = st.bannerGold ? '#f59e0b' : '#ef4444';
                    ctx.font = '700 13px ui-monospace, SFMono-Regular, Menlo, monospace';
                    ctx.textAlign = 'center';
                    ctx.fillText(st.banner, st.w * 0.5, 28);
                    ctx.restore();
                }

                ctx.restore();
            }

            function loop(ts) {
                if (!st.visible || document.hidden || st.paused || (reducedMotion && st.demo)) {
                    st.raf = 0;
                    return;
                }
                if (!st.lastTs) st.lastTs = ts;
                const dt = Math.min(0.05, Math.max(0.001, (ts - st.lastTs) / 1000));
                st.lastTs = ts;
                step(dt);
                draw();
                st.raf = requestAnimationFrame(loop);
            }

            function ensureLoop() {
                if (!st.raf && !st.paused && st.visible && !document.hidden) {
                    st.lastTs = 0;
                    st.raf = requestAnimationFrame(loop);
                }
            }

            function localPos(e) {
                const rect = canvas.getBoundingClientRect();
                return { x: e.clientX - rect.left, y: e.clientY - rect.top };
            }

            function activateLive(x, y) {
                if (st.demo) {
                    st.demo = false;
                    st.waveCd = 0.35;
                    syncHud();
                }
                st.px = x;
                st.py = y;
                st.lastPx = x;
                st.lastPy = y;
                ensureLoop();
            }

            canvas.addEventListener('pointerdown', (e) => {
                const p = localPos(e);
                st.pointerDown = true;
                activateLive(p.x, p.y);
                st.trail.push({ x: p.x, y: p.y, life: 0.16 });
                // Allow click/tap directly on an orb
                for (let i = 0; i < st.orbs.length; i++) {
                    const o = st.orbs[i];
                    if (!o.sliced && Math.hypot(p.x - o.x, p.y - o.y) <= o.r + 10) {
                        sliceOrb(o, 0.25);
                    }
                }
            });

            canvas.addEventListener('pointermove', (e) => {
                const p = localPos(e);
                if (st.pointerDown || !st.demo) {
                    if (st.demo && Math.hypot(p.x - st.lastPx, p.y - st.lastPy) > 10) {
                        activateLive(p.x, p.y);
                    }
                    st.trail.push({ x: p.x, y: p.y, life: 0.16 });
                    if (st.trail.length > 18) st.trail.shift();
                    slashSegment(st.lastPx, st.lastPy, p.x, p.y);
                    st.lastPx = p.x;
                    st.lastPy = p.y;
                } else {
                    st.lastPx = p.x;
                    st.lastPy = p.y;
                }
            });

            window.addEventListener('pointerup', () => { st.pointerDown = false; });
            window.addEventListener('pointercancel', () => { st.pointerDown = false; });

            window.toggleFooterGameSfx = function () {
                st.sfx = !st.sfx;
                syncHud();
            };

            window.toggleFooterGame = function () {
                if (st.demo) {
                    st.demo = false;
                    st.paused = false;
                    ensureLoop();
                } else {
                    st.paused = !st.paused;
                    if (!st.paused) ensureLoop();
                }
                syncHud();
                draw();
            };

            window.resetFooterGame = function () {
                st.score = 0;
                st.fibIdx = 0;
                st.comboTimer = 0;
                st.fever = 0;
                st.feverOn = false;
                st.feverTimer = 0;
                st.spiralPulse = 0;
                st.halves = [];
                st.sparks = [];
                st.rings = [];
                st.spirals = [];
                st.trail = [];
                st.popups = [];
                st.banner = '';
                st.bannerTimer = 0;
                st.paused = false;
                st.demo = true;
                spawnShowcaseOrbs();
                syncHud();
                draw();
                if (!reducedMotion) ensureLoop();
            };

            window.__footerGameKey = function (key) {
                if (key === ' ' || key === 'Enter') {
                    activateLive(st.w * 0.5, st.h * 0.5);
                    for (let i = 0; i < st.orbs.length; i++) {
                        if (!st.orbs[i].sliced && st.orbs[i].kind !== 'bug') {
                            sliceOrb(st.orbs[i], 0.3);
                            return true;
                        }
                    }
                    return true;
                }
                if (key === 'p' || key === 'P') { window.toggleFooterGame(); return true; }
                if (key === 'r' || key === 'R') { window.resetFooterGame(); return true; }
                if (key === 'm' || key === 'M') { window.toggleFooterGameSfx(); return true; }
                return false;
            };

            window.addEventListener('resize', () => {
                paletteCache.dark = null;
                if (!st.visible) {
                    st.sized = false;
                    return;
                }
                resize();
                st.sized = true;
                if (st.demo) spawnShowcaseOrbs();
                draw();
            }, { passive: true });

            document.addEventListener('visibilitychange', () => {
                if (document.hidden) {
                    if (st.raf) { cancelAnimationFrame(st.raf); st.raf = 0; }
                } else if (st.visible && !reducedMotion) {
                    ensureLoop();
                }
            });

            syncHud();
            if ('IntersectionObserver' in window) {
                new IntersectionObserver((entries) => {
                    st.visible = entries[entries.length - 1].isIntersecting;
                    if (st.visible) {
                        if (!st.sized) {
                            resize();
                            st.sized = true;
                            if (st.demo && !st.orbs.length) spawnShowcaseOrbs();
                        }
                        draw();
                        if (!reducedMotion) ensureLoop();
                    } else if (st.raf) {
                        cancelAnimationFrame(st.raf);
                        st.raf = 0;
                    }
                }, { rootMargin: '200px 0px' }).observe(canvas);
            } else {
                st.visible = true;
                resize();
                st.sized = true;
                spawnShowcaseOrbs();
                draw();
                if (!reducedMotion) ensureLoop();
            }
        }
    "###
}
