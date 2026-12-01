-- database/migrations/0008_create_analytics_and_chat_logs.sql
-- Behavioral analytics events (scroll depth, section dwell, pageviews, clicks),
-- Ask Lugata Micro-LM chat transcripts, and GA4 softcoded config keys.

CREATE TABLE IF NOT EXISTS analytics_events (
    id BIGSERIAL PRIMARY KEY,
    visitor_id VARCHAR(64) NOT NULL,
    session_id VARCHAR(64) NOT NULL,
    event_type VARCHAR(32) NOT NULL,
    path VARCHAR(120) NOT NULL,
    section VARCHAR(40) NOT NULL DEFAULT '',
    scroll_pct SMALLINT NOT NULL DEFAULT 0,
    duration_ms INTEGER NOT NULL DEFAULT 0,
    referrer VARCHAR(200) NOT NULL DEFAULT '',
    device VARCHAR(16) NOT NULL DEFAULT 'desktop',
    meta VARCHAR(200) NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_analytics_events_created_at ON analytics_events (created_at DESC);
CREATE INDEX IF NOT EXISTS idx_analytics_events_visitor ON analytics_events (visitor_id);
CREATE INDEX IF NOT EXISTS idx_analytics_events_session ON analytics_events (session_id);
CREATE INDEX IF NOT EXISTS idx_analytics_events_type_sec ON analytics_events (event_type, section);

CREATE TABLE IF NOT EXISTS ask_chat_logs (
    id BIGSERIAL PRIMARY KEY,
    visitor_id VARCHAR(64) NOT NULL,
    session_id VARCHAR(64) NOT NULL,
    path VARCHAR(120) NOT NULL,
    prompt TEXT NOT NULL,
    reply TEXT NOT NULL,
    engine VARCHAR(48) NOT NULL DEFAULT 'rust-wasm-micro-lm',
    latency_ms INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_ask_chat_logs_created_at ON ask_chat_logs (created_at DESC);
CREATE INDEX IF NOT EXISTS idx_ask_chat_logs_visitor ON ask_chat_logs (visitor_id);

INSERT INTO site_texts (text_key, group_key, label, content, is_multiline)
VALUES
    ('tab.manage_analytics', 'menus', 'Studio Tab: Analytics & Logs', 'Analytics & Logs', FALSE),
    ('analytics.ga_measurement_id', 'contact_footer', 'Google Analytics 4 ID (G-...)', '', FALSE)
ON CONFLICT (text_key) DO NOTHING;
