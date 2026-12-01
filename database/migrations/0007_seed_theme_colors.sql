-- database/migrations/0007_seed_theme_colors.sql
-- Softcode theme colors & Theme Studio tab managed via `/manage` + `/api/texts`.

INSERT INTO site_texts (text_key, group_key, label, content, is_multiline)
VALUES
    ('tab.manage_theme', 'menus', 'Studio Tab: Theme Colors', 'Theme Colors', FALSE),
    ('theme.dark_bg', 'theme', 'Dark Background', '#08080a', FALSE),
    ('theme.dark_surface', 'theme', 'Dark Surface / Card', '#111114', FALSE),
    ('theme.dark_text', 'theme', 'Dark Text', '#f5f5f7', FALSE),
    ('theme.dark_accent', 'theme', 'Dark Accent / Primary', '#ffffff', FALSE),
    ('theme.light_bg', 'theme', 'Light Background', '#f7f7f5', FALSE),
    ('theme.light_surface', 'theme', 'Light Surface / Card', '#ffffff', FALSE),
    ('theme.light_text', 'theme', 'Light Text', '#0a0a0c', FALSE),
    ('theme.light_accent', 'theme', 'Light Accent / Primary', '#0a0a0c', FALSE)
ON CONFLICT (text_key) DO NOTHING;
