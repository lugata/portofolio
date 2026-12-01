-- database/migrations/0006_create_studio_global_table.sql
-- Global softcode RK4 spring configuration row persisted in PostgreSQL.

CREATE TABLE IF NOT EXISTS studio_global (
    id SMALLINT PRIMARY KEY DEFAULT 1,
    active_preset VARCHAR(64) NOT NULL DEFAULT 'smooth',
    scroll_k REAL NOT NULL DEFAULT 140.0 CHECK (scroll_k BETWEEN 15.0 AND 800.0),
    scroll_c REAL NOT NULL DEFAULT 23.66 CHECK (scroll_c BETWEEN 2.0 AND 160.0),
    bench_k REAL NOT NULL DEFAULT 140.0 CHECK (bench_k BETWEEN 15.0 AND 800.0),
    bench_c REAL NOT NULL DEFAULT 23.66 CHECK (bench_c BETWEEN 2.0 AND 160.0),
    easing VARCHAR(40) NOT NULL DEFAULT 'cubic_in_out',
    parallax_scale REAL NOT NULL DEFAULT 1.0 CHECK (parallax_scale BETWEEN 0.0 AND 2.5),
    stagger_ms INTEGER NOT NULL DEFAULT 40 CHECK (stagger_ms BETWEEN 0 AND 300),
    hero_flip_deg REAL NOT NULL DEFAULT 360.0 CHECK (hero_flip_deg BETWEEN 0.0 AND 720.0),
    wave_speed REAL NOT NULL DEFAULT 1.0 CHECK (wave_speed BETWEEN 0.2 AND 3.0),
    smooth_scroll BOOLEAN NOT NULL DEFAULT TRUE,
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

INSERT INTO studio_global (
    id, active_preset, scroll_k, scroll_c, bench_k, bench_c,
    easing, parallax_scale, stagger_ms, hero_flip_deg, wave_speed, smooth_scroll
) VALUES (
    1, 'smooth', 140.0, 23.66, 140.0, 23.66,
    'cubic_in_out', 1.0, 40, 360.0, 1.0, TRUE
) ON CONFLICT (id) DO NOTHING;