#![forbid(unsafe_code)]
//! Parameterized async PostgreSQL repository functions using `sqlx::PgPool`.

use std::collections::HashMap;

use sqlx::{PgPool, Row};

use crate::models::{
    sync_texts_to_profile, AnimationPreset, GlobalMotionConfig, ProfileConfig, Project,
    SectionAnimation, StudioSnapshot, User, COPY_SPECS,
};

pub async fn load_users(pool: &PgPool) -> Result<Vec<User>, sqlx::Error> {
    let rows = sqlx::query("SELECT id, username, email, role FROM users ORDER BY id ASC")
        .fetch_all(pool)
        .await?;

    Ok(rows
        .into_iter()
        .filter_map(|r| {
            let raw_id: i64 = r.try_get(0).ok()?;
            let id = u64::try_from(raw_id).ok()?;
            Some(User {
                id,
                username: r.try_get(1).ok()?,
                email: r.try_get(2).ok()?,
                role: r.try_get(3).ok()?,
            })
        })
        .collect())
}

pub async fn load_projects(
    pool: &PgPool,
) -> Result<(Vec<Project>, HashMap<u64, String>), sqlx::Error> {
    let rows = sqlx::query(
        "SELECT id, title, description, tech_stack, image_url \
         FROM projects WHERE is_published = TRUE ORDER BY id ASC",
    )
    .fetch_all(pool)
    .await?;

    let mut projects = Vec::with_capacity(rows.len());
    let mut images = HashMap::new();
    for r in rows {
        let raw_id: i64 = r.try_get(0)?;
        let Ok(id) = u64::try_from(raw_id) else {
            continue;
        };
        projects.push(Project {
            id,
            title: r.try_get(1)?,
            description: r.try_get(2)?,
            tech_stack: r.try_get(3)?,
        });
        let img: String = r.try_get(4)?;
        let img = img.trim();
        if !img.is_empty() {
            images.insert(id, img.to_string());
        }
    }
    Ok((projects, images))
}

pub async fn insert_project(
    pool: &PgPool,
    title: &str,
    description: &str,
    tech_stack: &[String],
) -> Result<Project, sqlx::Error> {
    let raw_id: i64 = sqlx::query_scalar(
        "INSERT INTO projects (title, description, tech_stack, is_published) \
         VALUES ($1, $2, $3, TRUE) RETURNING id",
    )
    .bind(title)
    .bind(description)
    .bind(tech_stack)
    .fetch_one(pool)
    .await?;

    let id = u64::try_from(raw_id).map_err(|err| sqlx::Error::Decode(Box::new(err)))?;
    Ok(Project {
        id,
        title: title.to_string(),
        description: description.to_string(),
        tech_stack: tech_stack.to_vec(),
    })
}

pub async fn update_project(pool: &PgPool, p: &Project) -> Result<(), sqlx::Error> {
    let id = i64::try_from(p.id).map_err(|err| sqlx::Error::Encode(Box::new(err)))?;
    sqlx::query(
        "UPDATE projects SET title = $2, description = $3, tech_stack = $4, \
         updated_at = CURRENT_TIMESTAMP WHERE id = $1",
    )
    .bind(id)
    .bind(&p.title)
    .bind(&p.description)
    .bind(&p.tech_stack)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn set_project_image(pool: &PgPool, id: u64, url: &str) -> Result<(), sqlx::Error> {
    let id = i64::try_from(id).map_err(|err| sqlx::Error::Encode(Box::new(err)))?;
    sqlx::query("UPDATE projects SET image_url = $2, updated_at = CURRENT_TIMESTAMP WHERE id = $1")
        .bind(id)
        .bind(url)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn delete_project(pool: &PgPool, id: u64) -> Result<(), sqlx::Error> {
    let id = i64::try_from(id).map_err(|err| sqlx::Error::Encode(Box::new(err)))?;
    sqlx::query("DELETE FROM projects WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn save_profile(pool: &PgPool, p: &ProfileConfig) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO site_profile (\
            id, full_name, display_name, role_tag, sub_badge, bio, quote, \
            period, campus, email_primary, email_secondary, whatsapp, \
            avatar_url, avatar_back_url, avatar_filter\
         ) VALUES (1, $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14) \
         ON CONFLICT (id) DO UPDATE SET \
            full_name = EXCLUDED.full_name,\
            display_name = EXCLUDED.display_name,\
            role_tag = EXCLUDED.role_tag,\
            sub_badge = EXCLUDED.sub_badge,\
            bio = EXCLUDED.bio,\
            quote = EXCLUDED.quote,\
            period = EXCLUDED.period,\
            campus = EXCLUDED.campus,\
            email_primary = EXCLUDED.email_primary,\
            email_secondary = EXCLUDED.email_secondary,\
            whatsapp = EXCLUDED.whatsapp,\
            avatar_url = EXCLUDED.avatar_url,\
            avatar_back_url = EXCLUDED.avatar_back_url,\
            avatar_filter = EXCLUDED.avatar_filter,\
            updated_at = CURRENT_TIMESTAMP",
    )
    .bind(&p.full_name)
    .bind(&p.display_name)
    .bind(&p.role_tag)
    .bind(&p.sub_badge)
    .bind(&p.bio)
    .bind(&p.quote)
    .bind(&p.period)
    .bind(&p.campus)
    .bind(&p.email_primary)
    .bind(&p.email_secondary)
    .bind(&p.whatsapp)
    .bind(&p.avatar_url)
    .bind(&p.avatar_back_url)
    .bind(&p.avatar_filter)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn save_global(pool: &PgPool, g: &GlobalMotionConfig) -> Result<(), sqlx::Error> {
    let stagger_ms = i32::try_from(g.stagger_ms).unwrap_or(i32::MAX);
    sqlx::query(
        "INSERT INTO studio_global (\
            id, active_preset, scroll_k, scroll_c, bench_k, bench_c, \
            easing, parallax_scale, stagger_ms, hero_flip_deg, wave_speed, smooth_scroll\
         ) VALUES (1, $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11) \
         ON CONFLICT (id) DO UPDATE SET \
            active_preset = EXCLUDED.active_preset,\
            scroll_k = EXCLUDED.scroll_k,\
            scroll_c = EXCLUDED.scroll_c,\
            bench_k = EXCLUDED.bench_k,\
            bench_c = EXCLUDED.bench_c,\
            easing = EXCLUDED.easing,\
            parallax_scale = EXCLUDED.parallax_scale,\
            stagger_ms = EXCLUDED.stagger_ms,\
            hero_flip_deg = EXCLUDED.hero_flip_deg,\
            wave_speed = EXCLUDED.wave_speed,\
            smooth_scroll = EXCLUDED.smooth_scroll,\
            updated_at = CURRENT_TIMESTAMP",
    )
    .bind(&g.active_preset)
    .bind(g.scroll_k)
    .bind(g.scroll_c)
    .bind(g.bench_k)
    .bind(g.bench_c)
    .bind(&g.easing)
    .bind(g.parallax_scale)
    .bind(stagger_ms)
    .bind(g.hero_flip_deg)
    .bind(g.wave_speed)
    .bind(g.smooth_scroll)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn upsert_preset(pool: &PgPool, p: &AnimationPreset) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO animation_presets (slug, label, stiffness_k, damping_c, epsilon, easing, is_builtin) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) \
         ON CONFLICT (slug) DO UPDATE SET \
            label = EXCLUDED.label,\
            stiffness_k = EXCLUDED.stiffness_k,\
            damping_c = EXCLUDED.damping_c,\
            epsilon = EXCLUDED.epsilon,\
            easing = EXCLUDED.easing,\
            updated_at = CURRENT_TIMESTAMP",
    )
    .bind(&p.slug)
    .bind(&p.label)
    .bind(p.stiffness_k)
    .bind(p.damping_c)
    .bind(p.epsilon)
    .bind(&p.easing)
    .bind(p.is_builtin)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn save_section(pool: &PgPool, s: &SectionAnimation) -> Result<(), sqlx::Error> {
    let stagger_ms = i32::try_from(s.stagger_ms).unwrap_or(i32::MAX);
    sqlx::query(
        "UPDATE section_animations SET \
            preset_slug = $2,\
            stiffness_k = $3,\
            damping_c = $4,\
            easing = $5,\
            parallax_scale = $6,\
            stagger_ms = $7,\
            enabled = $8,\
            updated_at = CURRENT_TIMESTAMP \
         WHERE section_key = $1",
    )
    .bind(&s.section)
    .bind(&s.preset)
    .bind(s.stiffness_k)
    .bind(s.damping_c)
    .bind(&s.easing)
    .bind(s.parallax_scale)
    .bind(stagger_ms)
    .bind(s.enabled)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn save_texts(pool: &PgPool, copy: &crate::models::SiteCopy) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    for spec in COPY_SPECS {
        let val = copy.get(spec.key);
        sqlx::query(
            "INSERT INTO site_texts (text_key, group_key, label, content, is_multiline) \
             VALUES ($1, $2, $3, $4, $5) \
             ON CONFLICT (text_key) DO UPDATE SET \
                content = EXCLUDED.content,\
                updated_at = CURRENT_TIMESTAMP",
        )
        .bind(spec.key)
        .bind(spec.group)
        .bind(spec.label)
        .bind(val)
        .bind(spec.multiline)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

pub async fn reset_studio(pool: &PgPool, snap: &StudioSnapshot) -> Result<(), sqlx::Error> {
    save_global(pool, &snap.global).await?;
    for p in &snap.presets {
        upsert_preset(pool, p).await?;
    }
    for s in &snap.sections {
        save_section(pool, s).await?;
    }
    save_profile(pool, &snap.profile).await?;
    save_texts(pool, &snap.texts).await?;
    Ok(())
}

pub async fn hydrate_studio(pool: &PgPool, snap: &mut StudioSnapshot) -> Result<(), sqlx::Error> {
    if let Some(row) = sqlx::query(
        "SELECT full_name, display_name, role_tag, sub_badge, bio, quote, \
                period, campus, email_primary, email_secondary, whatsapp, \
                avatar_url, avatar_back_url, avatar_filter \
         FROM site_profile WHERE id = 1",
    )
    .fetch_optional(pool)
    .await?
    {
        snap.profile = ProfileConfig {
            full_name: row.try_get(0)?,
            display_name: row.try_get(1)?,
            role_tag: row.try_get(2)?,
            sub_badge: row.try_get(3)?,
            bio: row.try_get(4)?,
            quote: row.try_get(5)?,
            period: row.try_get(6)?,
            campus: row.try_get(7)?,
            email_primary: row.try_get(8)?,
            email_secondary: row.try_get(9)?,
            whatsapp: row.try_get(10)?,
            avatar_url: row.try_get(11)?,
            avatar_back_url: row.try_get(12)?,
            avatar_filter: row.try_get(13)?,
        };
    }

    let presets = sqlx::query(
        "SELECT slug, label, stiffness_k, damping_c, epsilon, easing, is_builtin \
         FROM animation_presets ORDER BY is_builtin DESC, slug ASC",
    )
    .fetch_all(pool)
    .await?;
    if !presets.is_empty() {
        snap.presets = presets
            .into_iter()
            .map(|r| {
                Ok(AnimationPreset {
                    slug: r.try_get(0)?,
                    label: r.try_get(1)?,
                    stiffness_k: r.try_get::<f32, _>(2).unwrap_or(140.0),
                    damping_c: r.try_get::<f32, _>(3).unwrap_or(23.66),
                    epsilon: r.try_get::<f32, _>(4).unwrap_or(0.05),
                    easing: r.try_get(5)?,
                    is_builtin: r.try_get(6).unwrap_or(false),
                })
            })
            .collect::<Result<Vec<_>, sqlx::Error>>()?;
    }

    let sections = sqlx::query(
        "SELECT section_key, label, preset_slug, stiffness_k, damping_c, easing, \
                parallax_scale, stagger_ms, enabled \
         FROM section_animations ORDER BY section_key ASC",
    )
    .fetch_all(pool)
    .await?;
    if !sections.is_empty() {
        snap.sections = sections
            .into_iter()
            .map(|r| {
                let raw_stagger: i32 = r.try_get(7).unwrap_or(40);
                Ok(SectionAnimation {
                    section: r.try_get(0)?,
                    label: r.try_get(1)?,
                    preset: r.try_get(2)?,
                    stiffness_k: r.try_get::<f32, _>(3).unwrap_or(140.0),
                    damping_c: r.try_get::<f32, _>(4).unwrap_or(23.66),
                    easing: r.try_get(5)?,
                    parallax_scale: r.try_get::<f32, _>(6).unwrap_or(1.0),
                    stagger_ms: u32::try_from(raw_stagger).unwrap_or(40),
                    enabled: r.try_get(8).unwrap_or(true),
                })
            })
            .collect::<Result<Vec<_>, sqlx::Error>>()?;
    }

    if let Some(g) = sqlx::query(
        "SELECT active_preset, scroll_k, scroll_c, bench_k, bench_c, \
                easing, parallax_scale, stagger_ms, hero_flip_deg, wave_speed, smooth_scroll \
         FROM studio_global WHERE id = 1",
    )
    .fetch_optional(pool)
    .await?
    {
        let raw_stagger: i32 = g.try_get(7).unwrap_or(40);
        snap.global = GlobalMotionConfig {
            active_preset: g.try_get(0)?,
            scroll_k: g.try_get::<f32, _>(1).unwrap_or(140.0),
            scroll_c: g.try_get::<f32, _>(2).unwrap_or(23.66),
            bench_k: g.try_get::<f32, _>(3).unwrap_or(140.0),
            bench_c: g.try_get::<f32, _>(4).unwrap_or(23.66),
            easing: g.try_get(5)?,
            parallax_scale: g.try_get::<f32, _>(6).unwrap_or(1.0),
            stagger_ms: u32::try_from(raw_stagger).unwrap_or(40),
            hero_flip_deg: g.try_get::<f32, _>(8).unwrap_or(360.0),
            wave_speed: g.try_get::<f32, _>(9).unwrap_or(1.0),
            smooth_scroll: g.try_get(10).unwrap_or(true),
        };
    }

    let text_rows = sqlx::query("SELECT text_key, content FROM site_texts")
        .fetch_all(pool)
        .await?;
    for r in text_rows {
        let key: String = r.try_get(0)?;
        let val: String = r.try_get(1)?;
        snap.texts.set_clean(&key, &val);
    }
    sync_texts_to_profile(&snap.texts, &mut snap.profile);

    Ok(())
}
