-- database/migrations/0004_seed_portfolio_and_animations.sql
-- Seed awal profil Dauw Bastha FL, 6 preset + 8 section animasi softcode, dan 26 real project (lokal + PDF 2024).

INSERT INTO users (id, username, email, password_hash, role, is_active) VALUES
    (1, 'root', 'lugata.ata@gmail.com', 'env_root_configured', 'root', TRUE)
ON CONFLICT (id) DO NOTHING;

INSERT INTO site_profile (
    id, full_name, display_name, role_tag, sub_badge, bio, quote,
    period, campus, email_primary, email_secondary, whatsapp,
    avatar_url, avatar_back_url, avatar_filter
) VALUES (
    1,
    'Dauw Bastha Fiastat Lugata',
    'Dauw Bastha FL',
    'FULLSTACK DEVELOPER',
    '{ RUST (PROA · LOCO · AXUM) · LARAVEL · FLUTTER }',
    'Fullstack Developer — Rust (Proa, Loco, Axum), Laravel, Flutter.',
    'Pleasure in the job puts perfection in the work.',
    '2018 — 2026',
    'ITB Yadika Pasuruan · Fakultas Teknologi Informasi',
    'lugata.ata@gmail.com',
    '',
    '083134831328',
    '/assets/images/portrait.png',
    '',
    'editorial-mono'
) ON CONFLICT (id) DO NOTHING;

INSERT INTO animation_presets (slug, label, stiffness_k, damping_c, epsilon, easing, is_builtin) VALUES
    ('smooth',    'Smooth',    140.0, 23.66, 0.05,  'cubic_in_out', TRUE),
    ('snappy',    'Snappy',    300.0, 30.00, 0.01,  'expo_out',     TRUE),
    ('wobbly',    'Wobbly',    180.0, 12.00, 0.01,  'back_out',     TRUE),
    ('stiff',     'Stiff',     210.0, 20.00, 0.01,  'quint_out',    TRUE),
    ('gentle',    'Gentle',     60.0, 14.00, 0.01,  'sine_in_out',  TRUE),
    ('cinematic', 'Cinematic',  95.0, 19.50, 0.02,  'quart_in_out', TRUE)
ON CONFLICT (slug) DO NOTHING;

INSERT INTO section_animations (section_key, label, preset_slug, stiffness_k, damping_c, easing, parallax_scale, stagger_ms, flip_degrees, enabled) VALUES
    ('scroll',     'Global Scroll',    'smooth',    140.0, 23.66, 'cubic_in_out', 1.0, 40, 360.0, TRUE),
    ('hero',       'Hero 3D Stage',    'smooth',    140.0, 23.66, 'cubic_in_out', 1.0, 45, 360.0, TRUE),
    ('motion',     'Animato Bench',    'smooth',    140.0, 23.66, 'cubic_in_out', 1.0, 35, 360.0, TRUE),
    ('projects',   'Project Folders',  'snappy',    300.0, 30.00, 'expo_out',     1.0, 50, 360.0, TRUE),
    ('skills',     'Tech Stack',       'gentle',     60.0, 14.00, 'sine_in_out',  1.0, 60, 360.0, TRUE),
    ('experience', 'Sine Wave Track',  'cinematic',  95.0, 19.50, 'quart_in_out', 1.0, 40, 360.0, TRUE),
    ('footer',     'Cityscape Footer', 'smooth',    140.0, 23.66, 'cubic_in_out', 1.0, 30, 360.0, TRUE),
    ('drawer',     'Cuberto Drawer',   'snappy',    300.0, 30.00, 'expo_out',     1.0, 36, 360.0, TRUE)
ON CONFLICT (section_key) DO NOTHING;

INSERT INTO projects (id, title, description, tech_stack, is_published) VALUES
    (1,  'core_banking_system',    'Modular Rust core banking, ledger & trial balance.',                  ARRAY['Rust','Axum','WASM','PostgreSQL'], TRUE),
    (2,  'AutoPasFotoWeb',         'Client-side Rust WASM ID photo & 4R studio.',                        ARRAY['Rust','WASM','ONNX'], TRUE),
    (3,  'doc-template-engine',    'Pure-Rust DOCX, XLSX, TXT/CSV/XML & lossless PDF engine on crates.io (rlib, C-ABI, CLI) with interactive Live Playground.', ARRAY['Rust','crates.io','C-ABI','PDF','WASM Demo'], TRUE),
    (4,  'Surasari Jemput Bola',   'BPR field savings app with Bluetooth thermal print.',                ARRAY['Flutter','Firebase','Core API'], TRUE),
    (5,  'AutoPasFoto',            'Offline Rust CLI ID photo via RetinaFace & MODNet.',                 ARRAY['Rust','ONNX','CLI'], TRUE),
    (6,  'TemplateFileEngine',     'Zero-dependency std-only Rust document processor.',                  ARRAY['Rust','Std-Only'], TRUE),
    (7,  'KTP OCR',                'Indonesian e-KTP NIK extractor and validator.',                      ARRAY['Python','PaddleOCR','OpenCV'], TRUE),
    (8,  'Batik Generator',        'Real-time Batik synthesis via SDXL-Lightning.',                      ARRAY['Python','SDXL','PyTorch'], TRUE),
    (9,  'music-separation',       'AI multi-stem audio separation with Demucs v4.',                     ARRAY['Python','Demucs','Gradio'], TRUE),
    (10, 'Mobile Engine Review CV','Mobile CV scoring & review platform (mercv).',                       ARRAY['Flutter','Firebase','Gemini'], TRUE),
    (11, 'Andal Project',          'Cross-platform Flutter suite (andal_app, andal_web, bening_app).',   ARRAY['Flutter','Dart','Web'], TRUE),
    (12, 'botwa_broadcast',        'Automated WhatsApp broadcast & scheduling service.',                 ARRAY['TypeScript','Baileys','Express'], TRUE),
    (13, 'ImageScrollMagic',       'Reactive Flutter BLoC image scroll motion engine.',                  ARRAY['Flutter','BLoC'], TRUE),
    (14, 'SSIM',                   'Parallel perceptual-hash image similarity deduplicator.',            ARRAY['Python','pHash','BK-Tree'], TRUE),
    (15, 'Mosiga App',             '1st Place Work In Tech · On-demand roadside tire, tow & fuel app.',   ARRAY['Flutter','Firebase','Maps'], TRUE),
    (16, 'Bening App',             'ITB Yadika thesis · One-touch AI photo enhancer.',                   ARRAY['Flutter','Firebase','AI Vision'], TRUE),
    (17, 'Anti NSFW AI',           'Google AI Competition · ContentGuardian real-time filter.',          ARRAY['TypeScript','Firebase','Google AI'], TRUE),
    (18, 'RT Sejahtera App',       'Kelurahan Krapyakrejo smart citizen & letter workflow.',             ARRAY['Flutter','Google Script','Firebase'], TRUE),
    (19, 'Web Car CRUD',           'Multi-criteria vehicle marketplace & search platform.',              ARRAY['Laravel 11','PHP','MySQL'], TRUE),
    (20, 'Web SPMI App',           'Academic quality assurance & Kaprodi verification portal.',          ARRAY['PHP','MySQL','Fullstack'], TRUE),
    (21, 'Chat Wae App',           'Native Android real-time room & user messaging app.',                ARRAY['Java','Android','Mobile'], TRUE),
    (22, 'Dealer App',             'Desktop vehicle dealer, inventory & payment suite.',                 ARRAY['VB.Net','MySQL','Desktop'], TRUE),
    (23, 'Perpus App',             'Desktop library circulation & borrowing system.',                    ARRAY['VB.Net','MySQL','Desktop'], TRUE),
    (24, 'HIMATEKLIS 13th Brand Kit','Politeknik Negeri Madiun 13th anniversary poster & stationery.',   ARRAY['Brand Design','Typography','Vector'], TRUE),
    (25, 'LTWOND E-Sport Identity','Competitive gaming emblem & blue-stone visual identity.',            ARRAY['Logo Design','Branding','Vector'], TRUE),
    (26, 'Logo FTI ITB Yadika',    'Official Faculty of IT emblem & stationery system.',                 ARRAY['Brand Identity','Academic','Vector'], TRUE)
ON CONFLICT (id) DO NOTHING;

SELECT setval(pg_get_serial_sequence('projects', 'id'), COALESCE((SELECT MAX(id) FROM projects), 1));

