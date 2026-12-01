#![forbid(unsafe_code)]
//! Parameterized async PostgreSQL repository functions using `sqlx::PgPool`.

use std::collections::HashMap;

use sqlx::{PgPool, Row};

use crate::models::{
    sync_texts_to_profile, AnalyticsDashboard, AnalyticsEvent, AnimationPreset, AskChatLog,
    ContactMessage, GlobalMotionConfig, PathStat, ProfileConfig, Project, SectionAnimation,
    SectionStat, StudioSnapshot, User, COPY_SPECS,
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

pub async fn insert_analytics_event(
    pool: &PgPool,
    ev: &AnalyticsEvent,
) -> Result<u64, sqlx::Error> {
    let scroll_pct = i16::from(ev.scroll_pct.min(100));
    let duration_ms = i32::try_from(ev.duration_ms).unwrap_or(i32::MAX);
    let raw_id: i64 = sqlx::query_scalar(
        "INSERT INTO analytics_events (\
            visitor_id, session_id, event_type, path, section, \
            scroll_pct, duration_ms, referrer, device, meta\
         ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) RETURNING id",
    )
    .bind(&ev.visitor_id)
    .bind(&ev.session_id)
    .bind(&ev.event_type)
    .bind(&ev.path)
    .bind(&ev.section)
    .bind(scroll_pct)
    .bind(duration_ms)
    .bind(&ev.referrer)
    .bind(&ev.device)
    .bind(&ev.meta)
    .fetch_one(pool)
    .await?;

    Ok(u64::try_from(raw_id).unwrap_or(0))
}

pub async fn insert_ask_chat_log(pool: &PgPool, chat: &AskChatLog) -> Result<u64, sqlx::Error> {
    let latency_ms = i32::try_from(chat.latency_ms).unwrap_or(i32::MAX);
    let raw_id: i64 = sqlx::query_scalar(
        "INSERT INTO ask_chat_logs (\
            visitor_id, session_id, path, prompt, reply, engine, latency_ms\
         ) VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id",
    )
    .bind(&chat.visitor_id)
    .bind(&chat.session_id)
    .bind(&chat.path)
    .bind(&chat.prompt)
    .bind(&chat.reply)
    .bind(&chat.engine)
    .bind(latency_ms)
    .fetch_one(pool)
    .await?;

    Ok(u64::try_from(raw_id).unwrap_or(0))
}

pub async fn clear_analytics_logs(pool: &PgPool) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query("DELETE FROM analytics_events")
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM ask_chat_logs")
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn load_analytics_dashboard_pg(
    pool: &PgPool,
    ga_id: &str,
    ga_source: &str,
) -> Result<AnalyticsDashboard, sqlx::Error> {
    let summary = sqlx::query(
        "SELECT \
            (SELECT COUNT(DISTINCT visitor_id)::BIGINT FROM analytics_events) AS unique_visitors, \
            (SELECT COUNT(DISTINCT session_id)::BIGINT FROM analytics_events) AS total_visits, \
            (SELECT COUNT(*)::BIGINT FROM analytics_events WHERE event_type = 'pageview') AS total_pageviews, \
            (SELECT COUNT(*)::BIGINT FROM analytics_events) AS total_events, \
            (SELECT COUNT(*)::BIGINT FROM ask_chat_logs) AS total_chats",
    )
    .fetch_one(pool)
    .await?;

    let unique_visitors = u64::try_from(summary.try_get::<i64, _>(0)?).unwrap_or(0);
    let total_visits = u64::try_from(summary.try_get::<i64, _>(1)?).unwrap_or(0);
    let total_pageviews = u64::try_from(summary.try_get::<i64, _>(2)?).unwrap_or(0);
    let total_events = u64::try_from(summary.try_get::<i64, _>(3)?).unwrap_or(0);
    let total_chats = u64::try_from(summary.try_get::<i64, _>(4)?).unwrap_or(0);

    let depth_row = sqlx::query(
        "WITH sess AS (\
            SELECT session_id, \
                   MAX(scroll_pct)::INT AS max_scroll, \
                   SUM(CASE WHEN event_type = 'section_dwell' THEN duration_ms ELSE 0 END)::BIGINT AS dwell_ms \
            FROM analytics_events GROUP BY session_id\
         ) SELECT \
            COALESCE(AVG(max_scroll), 0)::DOUBLE PRECISION, \
            COALESCE(AVG(dwell_ms), 0)::DOUBLE PRECISION, \
            COUNT(*) FILTER (WHERE max_scroll >= 25)::BIGINT, \
            COUNT(*) FILTER (WHERE max_scroll >= 50)::BIGINT, \
            COUNT(*) FILTER (WHERE max_scroll >= 75)::BIGINT, \
            COUNT(*) FILTER (WHERE max_scroll >= 95)::BIGINT \
         FROM sess",
    )
    .fetch_one(pool)
    .await?;

    let avg_max_scroll_pct = depth_row.try_get::<f64, _>(0)?.round().clamp(0.0, 100.0) as u8;
    let avg_session_dwell_ms = depth_row.try_get::<f64, _>(1)?.max(0.0).round() as u64;
    let scroll_milestones = [
        u64::try_from(depth_row.try_get::<i64, _>(2)?).unwrap_or(0),
        u64::try_from(depth_row.try_get::<i64, _>(3)?).unwrap_or(0),
        u64::try_from(depth_row.try_get::<i64, _>(4)?).unwrap_or(0),
        u64::try_from(depth_row.try_get::<i64, _>(5)?).unwrap_or(0),
    ];

    let dev_row = sqlx::query(
        "SELECT \
            COUNT(DISTINCT session_id) FILTER (WHERE device = 'desktop')::BIGINT, \
            COUNT(DISTINCT session_id) FILTER (WHERE device = 'tablet')::BIGINT, \
            COUNT(DISTINCT session_id) FILTER (WHERE device = 'mobile')::BIGINT \
         FROM analytics_events",
    )
    .fetch_one(pool)
    .await?;
    let device_counts = [
        u64::try_from(dev_row.try_get::<i64, _>(0)?).unwrap_or(0),
        u64::try_from(dev_row.try_get::<i64, _>(1)?).unwrap_or(0),
        u64::try_from(dev_row.try_get::<i64, _>(2)?).unwrap_or(0),
    ];

    let sec_rows = sqlx::query(
        "SELECT section, \
                COUNT(*)::BIGINT, \
                COUNT(DISTINCT visitor_id)::BIGINT, \
                COALESCE(SUM(CASE WHEN event_type = 'section_dwell' THEN duration_ms ELSE 0 END), 0)::BIGINT AS total_ms, \
                COALESCE(AVG(CASE WHEN event_type = 'section_dwell' AND duration_ms > 0 THEN duration_ms END), 0)::DOUBLE PRECISION AS avg_ms \
         FROM analytics_events \
         WHERE section <> '' \
         GROUP BY section \
         ORDER BY total_ms DESC, COUNT(*) DESC \
         LIMIT 24",
    )
    .fetch_all(pool)
    .await?;
    let sections = sec_rows
        .into_iter()
        .map(|r| SectionStat {
            section: r.try_get(0).unwrap_or_default(),
            views: u64::try_from(r.try_get::<i64, _>(1).unwrap_or(0)).unwrap_or(0),
            unique_visitors: u64::try_from(r.try_get::<i64, _>(2).unwrap_or(0)).unwrap_or(0),
            total_dwell_ms: u64::try_from(r.try_get::<i64, _>(3).unwrap_or(0)).unwrap_or(0),
            avg_dwell_ms: r.try_get::<f64, _>(4).unwrap_or(0.0).max(0.0).round() as u64,
        })
        .collect();

    let path_rows = sqlx::query(
        "SELECT path, \
                COUNT(*) FILTER (WHERE event_type = 'pageview')::BIGINT AS pvs, \
                COUNT(DISTINCT visitor_id)::BIGINT AS uniq, \
                COALESCE(AVG(NULLIF(scroll_pct, 0)), 0)::DOUBLE PRECISION AS avg_sc, \
                COALESCE(SUM(CASE WHEN event_type = 'section_dwell' THEN duration_ms ELSE 0 END), 0)::BIGINT AS total_ms \
         FROM analytics_events \
         GROUP BY path \
         ORDER BY pvs DESC, COUNT(*) DESC \
         LIMIT 20",
    )
    .fetch_all(pool)
    .await?;
    let paths = path_rows
        .into_iter()
        .map(|r| {
            let uniq = u64::try_from(r.try_get::<i64, _>(2).unwrap_or(0)).unwrap_or(0);
            let total_ms = u64::try_from(r.try_get::<i64, _>(4).unwrap_or(0)).unwrap_or(0);
            PathStat {
                path: r.try_get(0).unwrap_or_default(),
                pageviews: u64::try_from(r.try_get::<i64, _>(1).unwrap_or(0)).unwrap_or(0),
                unique_visitors: uniq,
                avg_scroll_pct: r
                    .try_get::<f64, _>(3)
                    .unwrap_or(0.0)
                    .round()
                    .clamp(0.0, 100.0) as u8,
                avg_dwell_ms: total_ms.checked_div(uniq).unwrap_or(0),
            }
        })
        .collect();

    let chat_rows = sqlx::query(
        "SELECT id, visitor_id, session_id, path, prompt, reply, engine, latency_ms, \
                TO_CHAR(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD HH24:MI:SS') || ' UTC' \
         FROM ask_chat_logs \
         ORDER BY id DESC \
         LIMIT 100",
    )
    .fetch_all(pool)
    .await?;
    let recent_chats = chat_rows
        .into_iter()
        .map(|r| AskChatLog {
            id: u64::try_from(r.try_get::<i64, _>(0).unwrap_or(0)).unwrap_or(0),
            visitor_id: r.try_get(1).unwrap_or_default(),
            session_id: r.try_get(2).unwrap_or_default(),
            path: r.try_get(3).unwrap_or_default(),
            prompt: r.try_get(4).unwrap_or_default(),
            reply: r.try_get(5).unwrap_or_default(),
            engine: r.try_get(6).unwrap_or_default(),
            latency_ms: u32::try_from(r.try_get::<i32, _>(7).unwrap_or(0)).unwrap_or(0),
            created_at: r.try_get(8).unwrap_or_default(),
        })
        .collect();

    let ev_rows = sqlx::query(
        "SELECT id, visitor_id, session_id, event_type, path, section, scroll_pct, \
                duration_ms, referrer, device, meta, \
                TO_CHAR(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD HH24:MI:SS') || ' UTC' \
         FROM analytics_events \
         ORDER BY id DESC \
         LIMIT 100",
    )
    .fetch_all(pool)
    .await?;
    let recent_events = ev_rows
        .into_iter()
        .map(|r| AnalyticsEvent {
            id: u64::try_from(r.try_get::<i64, _>(0).unwrap_or(0)).unwrap_or(0),
            visitor_id: r.try_get(1).unwrap_or_default(),
            session_id: r.try_get(2).unwrap_or_default(),
            event_type: r.try_get(3).unwrap_or_default(),
            path: r.try_get(4).unwrap_or_default(),
            section: r.try_get(5).unwrap_or_default(),
            scroll_pct: u8::try_from(r.try_get::<i16, _>(6).unwrap_or(0).clamp(0, 100))
                .unwrap_or(0),
            duration_ms: u32::try_from(r.try_get::<i32, _>(7).unwrap_or(0).max(0)).unwrap_or(0),
            referrer: r.try_get(8).unwrap_or_default(),
            device: r.try_get(9).unwrap_or_default(),
            meta: r.try_get(10).unwrap_or_default(),
            created_at: r.try_get(11).unwrap_or_default(),
        })
        .collect();

    Ok(AnalyticsDashboard {
        storage_mode: "postgresql".to_string(),
        ga_measurement_id: ga_id.to_string(),
        ga_source: ga_source.to_string(),
        unique_visitors,
        total_visits,
        total_pageviews,
        total_events,
        total_chats,
        avg_session_dwell_ms,
        avg_max_scroll_pct,
        scroll_milestones,
        device_counts,
        sections,
        paths,
        recent_chats,
        recent_events,
    })
}

pub async fn load_contact_messages(pool: &PgPool) -> Result<Vec<ContactMessage>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT id, name, email, message, is_read, created_at \
         FROM contact_messages \
         ORDER BY id DESC \
         LIMIT 200",
    )
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .filter_map(|r| {
            let raw_id: i64 = r.try_get(0).ok()?;
            let id = u64::try_from(raw_id).ok()?;
            Some(ContactMessage {
                id,
                name: r.try_get(1).unwrap_or_default(),
                email: r.try_get(2).unwrap_or_default(),
                message: r.try_get(3).unwrap_or_default(),
                is_read: r.try_get(4).unwrap_or(false),
                created_at: r.try_get(5).unwrap_or_default(),
            })
        })
        .collect())
}

pub async fn insert_contact_message(
    pool: &PgPool,
    name: &str,
    email: &str,
    message: &str,
    created_at: &str,
) -> Result<ContactMessage, sqlx::Error> {
    let raw_id: i64 = sqlx::query_scalar(
        "INSERT INTO contact_messages (name, email, message, is_read, created_at) \
         VALUES ($1, $2, $3, FALSE, $4) RETURNING id",
    )
    .bind(name)
    .bind(email)
    .bind(message)
    .bind(created_at)
    .fetch_one(pool)
    .await?;

    let id = u64::try_from(raw_id).map_err(|err| sqlx::Error::Decode(Box::new(err)))?;
    Ok(ContactMessage {
        id,
        name: name.to_string(),
        email: email.to_string(),
        message: message.to_string(),
        is_read: false,
        created_at: created_at.to_string(),
    })
}

pub async fn set_contact_message_read(
    pool: &PgPool,
    id: u64,
    is_read: bool,
) -> Result<bool, sqlx::Error> {
    let Ok(pg_id) = i64::try_from(id) else {
        return Ok(false);
    };
    let res = sqlx::query("UPDATE contact_messages SET is_read = $1 WHERE id = $2")
        .bind(is_read)
        .bind(pg_id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected() > 0)
}

pub async fn mark_all_contact_messages_read(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE contact_messages SET is_read = TRUE WHERE is_read = FALSE")
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn delete_contact_message(pool: &PgPool, id: u64) -> Result<bool, sqlx::Error> {
    let Ok(pg_id) = i64::try_from(id) else {
        return Ok(false);
    };
    let res = sqlx::query("DELETE FROM contact_messages WHERE id = $1")
        .bind(pg_id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected() > 0)
}
