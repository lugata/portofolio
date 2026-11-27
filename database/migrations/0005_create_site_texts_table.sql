-- database/migrations/0005_create_site_texts_table.sql
-- Softcoded UI copy, menu labels, tabs, tech stack groups & build track milestones.

CREATE TABLE IF NOT EXISTS site_texts (
    text_key VARCHAR(80) PRIMARY KEY,
    group_key VARCHAR(40) NOT NULL,
    label VARCHAR(120) NOT NULL,
    content TEXT NOT NULL,
    is_multiline BOOLEAN NOT NULL DEFAULT FALSE,
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_site_texts_group ON site_texts(group_key);

INSERT INTO site_texts (text_key, group_key, label, content, is_multiline)
VALUES
    ('nav.drawer_title', 'menus', 'Drawer Header Label', 'Navigation', FALSE),
    ('nav.social_heading', 'menus', 'Drawer Social Heading', 'Social', FALSE),
    ('nav.menu_heading', 'menus', 'Drawer Menu Heading', 'Menu', FALSE),
    ('nav.touch_heading', 'menus', 'Drawer Contact Heading', 'Get in touch', FALSE),
    ('nav.home', 'menus', 'Menu Tab: Home', 'Home', FALSE),
    ('nav.about', 'menus', 'Menu Tab: About', 'About', FALSE),
    ('nav.motion', 'menus', 'Menu Tab: Systems', 'Systems', FALSE),
    ('nav.projects', 'menus', 'Menu Tab: Projects', 'Projects', FALSE),
    ('nav.skills', 'menus', 'Menu Tab: Skills', 'Skills', FALSE),
    ('nav.experience', 'menus', 'Menu Tab: Experience', 'Experience', FALSE),
    ('nav.contact', 'menus', 'Menu Tab: Contact', 'Contact', FALSE),
    ('nav.catalog', 'menus', 'Menu Tab: All Work', 'All Work', FALSE),
    ('nav.manage', 'menus', 'Menu Tab: Root Console', 'Root Console', FALSE),
    ('nav.github', 'menus', 'Social Tab: GitHub', 'GitHub', FALSE),
    ('nav.linkedin', 'menus', 'Social Tab: LinkedIn', 'LinkedIn', FALSE),
    ('nav.api', 'menus', 'Social Tab: API', 'API', FALSE),
    ('tab.filter_all', 'menus', 'Project Tab: All', 'All', FALSE),
    ('tab.filter_rust', 'menus', 'Project Tab: Rust', 'Rust', FALSE),
    ('tab.filter_fullstack', 'menus', 'Project Tab: Fullstack', 'Fullstack', FALSE),
    ('tab.filter_ai', 'menus', 'Project Tab: AI & Vision', 'AI & Vision', FALSE),
    ('tab.filter_mobile', 'menus', 'Project Tab: Mobile', 'Mobile', FALSE),
    ('tab.filter_design', 'menus', 'Project Tab: Design', 'Brand & UI', FALSE),
    ('tab.filter_ops', 'menus', 'Project Tab: Web & Tools', 'Web & Tools', FALSE),
    ('tab.preset_smooth', 'menus', 'Bench Preset Tab: Smooth', 'Smooth', FALSE),
    ('tab.preset_snappy', 'menus', 'Bench Preset Tab: Snappy', 'Snappy', FALSE),
    ('tab.preset_wobbly', 'menus', 'Bench Preset Tab: Wobbly', 'Wobbly', FALSE),
    ('tab.stop_0', 'menus', 'Station Tab 1', 'Axum · Laravel', FALSE),
    ('tab.stop_1', 'menus', 'Station Tab 2', 'Flutter · Tailwind', FALSE),
    ('tab.stop_2', 'menus', 'Station Tab 3', 'PostgreSQL · Redis', FALSE),
    ('tab.stop_3', 'menus', 'Station Tab 4', 'ONNX · PyTorch', FALSE),
    ('tab.ask_banking', 'menus', 'Ask Tab: Banking', 'Core Banking & Jemput Bola', FALSE),
    ('tab.ask_doc', 'menus', 'Ask Tab: Document Engine', 'Document Engine', FALSE),
    ('tab.ask_projects', 'menus', 'Ask Tab: Projects', 'All Projects', FALSE),
    ('tab.ask_stack', 'menus', 'Ask Tab: Stack', 'Stack', FALSE),
    ('tab.ask_contact', 'menus', 'Ask Tab: Contact', 'Contact', FALSE),
    ('tab.manage_all', 'menus', 'Studio Tab: All Panels', 'All Panels', FALSE),
    ('tab.manage_motion', 'menus', 'Studio Tab: Motion', 'Motion & Physics', FALSE),
    ('tab.manage_texts', 'menus', 'Studio Tab: Texts & Menus', 'Texts & Menu Tabs', FALSE),
    ('tab.manage_projects', 'menus', 'Studio Tab: Projects DB', 'Projects DB', FALSE),
    ('tab.manage_media', 'menus', 'Studio Tab: Media & Profile', 'Media & Profile', FALSE),
    ('hero.role_tag', 'hero', 'Hero Display Title', 'FULLSTACK DEVELOPER', FALSE),
    ('hero.display_name', 'hero', 'About Display Name', 'Dauw Bastha FL', FALSE),
    ('hero.bio', 'hero', 'About Bio Paragraph', 'Fullstack developer building Core Banking Systems, BPR Jemput Bola mobile apps, and high-speed Document Engines.', TRUE),
    ('bench.heading', 'bench', 'Systems Section Heading', E'Systems\nArchitecture.', TRUE),
    ('projects.heading', 'projects', 'Projects Section Heading', E'Selected\nProjects', TRUE),
    ('stack.heading', 'stack_track', 'Stack Heading', 'Tech Stack', FALSE),
    ('track.heading', 'stack_track', 'Build Track Heading', 'Build Track.', FALSE),
    ('contact.heading', 'contact_footer', 'Contact Heading', E'Let''s talk.', FALSE),
    ('footer.see_you', 'contact_footer', 'Footer Close Heading', 'See you around.', FALSE)
ON CONFLICT (text_key) DO UPDATE
SET group_key = EXCLUDED.group_key,
    label = EXCLUDED.label,
    content = EXCLUDED.content,
    is_multiline = EXCLUDED.is_multiline,
    updated_at = CURRENT_TIMESTAMP;

