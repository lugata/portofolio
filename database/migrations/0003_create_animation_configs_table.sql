-- database/migrations/0003_create_animation_configs_table.sql
-- Schema terstruktur untuk konfigurasi animasi softcode (preset & per-section) + profil portfolio.

CREATE TABLE IF NOT EXISTS site_profile (
    id SMALLINT PRIMARY KEY DEFAULT 1,
    full_name VARCHAR(150) NOT NULL,
    display_name VARCHAR(100) NOT NULL,
    role_tag VARCHAR(80) NOT NULL,
    sub_badge VARCHAR(100) NOT NULL,
    bio TEXT NOT NULL,
    quote TEXT NOT NULL,
    period VARCHAR(40) NOT NULL,
    campus VARCHAR(150) NOT NULL,
    email_primary VARCHAR(150) NOT NULL,
    email_secondary VARCHAR(150) NOT NULL,
    whatsapp VARCHAR(40) NOT NULL,
    avatar_url VARCHAR(255) NOT NULL DEFAULT '/assets/images/portrait.png',
    avatar_back_url VARCHAR(255) NOT NULL DEFAULT '',
    avatar_filter VARCHAR(40) NOT NULL DEFAULT 'editorial-mono',
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

ALTER TABLE projects ADD COLUMN IF NOT EXISTS image_url VARCHAR(255) NOT NULL DEFAULT '';

CREATE TABLE IF NOT EXISTS animation_presets (
    slug VARCHAR(64) PRIMARY KEY,
    label VARCHAR(80) NOT NULL,
    stiffness_k REAL NOT NULL CHECK (stiffness_k BETWEEN 15.0 AND 800.0),
    damping_c REAL NOT NULL CHECK (damping_c BETWEEN 2.0 AND 160.0),
    epsilon REAL NOT NULL DEFAULT 0.05 CHECK (epsilon > 0.0 AND epsilon <= 1.0),
    easing VARCHAR(40) NOT NULL DEFAULT 'cubic_in_out',
    is_builtin BOOLEAN NOT NULL DEFAULT FALSE,
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS section_animations (
    section_key VARCHAR(40) PRIMARY KEY,
    label VARCHAR(80) NOT NULL,
    preset_slug VARCHAR(64) NOT NULL REFERENCES animation_presets(slug) ON UPDATE CASCADE,
    stiffness_k REAL NOT NULL CHECK (stiffness_k BETWEEN 15.0 AND 800.0),
    damping_c REAL NOT NULL CHECK (damping_c BETWEEN 2.0 AND 160.0),
    easing VARCHAR(40) NOT NULL DEFAULT 'cubic_in_out',
    parallax_scale REAL NOT NULL DEFAULT 1.0 CHECK (parallax_scale BETWEEN 0.0 AND 2.5),
    stagger_ms INTEGER NOT NULL DEFAULT 40 CHECK (stagger_ms BETWEEN 0 AND 300),
    flip_degrees REAL NOT NULL DEFAULT 360.0 CHECK (flip_degrees BETWEEN 0.0 AND 720.0),
    enabled BOOLEAN NOT NULL DEFAULT TRUE,
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_section_animations_preset ON section_animations(preset_slug);

