#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};

use wasm_bindgen::prelude::*;

const MIN_CONFIDENCE: f32 = 0.22;

struct Passage {
    kind: String,
    body: String,
    url: String,
    weights: BTreeMap<String, f32>,
}

#[wasm_bindgen]
pub struct LugataMicroLm {
    passages: Vec<Passage>,
    idf: BTreeMap<String, f32>,
    last_terms: BTreeMap<String, f32>,
}

fn is_stopword(tok: &str) -> bool {
    matches!(
        tok,
        "anda"
            | "kamu"
            | "saya"
            | "aku"
            | "gue"
            | "lu"
            | "dia"
            | "kita"
            | "kami"
            | "yang"
            | "di"
            | "ke"
            | "dari"
            | "dan"
            | "atau"
            | "ini"
            | "itu"
            | "apa"
            | "saja"
            | "telah"
            | "sudah"
            | "adalah"
            | "ialah"
            | "bisa"
            | "dapat"
            | "ada"
            | "tidak"
            | "bukan"
            | "juga"
            | "dengan"
            | "untuk"
            | "pada"
            | "dalam"
            | "secara"
            | "dimana"
            | "mana"
            | "kapan"
            | "bagaimana"
            | "kenapa"
            | "mengapa"
            | "siapa"
            | "tentang"
            | "soal"
            | "berapa"
            | "pun"
            | "punya"
            | "milik"
            | "the"
            | "is"
            | "are"
            | "was"
            | "were"
            | "what"
            | "where"
            | "when"
            | "why"
            | "who"
            | "how"
            | "which"
            | "your"
            | "you"
            | "my"
            | "me"
            | "his"
            | "her"
            | "their"
            | "for"
            | "and"
            | "or"
            | "in"
            | "on"
            | "of"
            | "to"
            | "a"
            | "an"
            | "do"
            | "does"
            | "did"
            | "have"
            | "has"
            | "can"
            | "tell"
            | "about"
            | "please"
    )
}

fn strip_id_suffix(tok: &str) -> &str {
    for suffix in ["nya", "kah", "lah", "ku", "mu"] {
        if let Some(stem) = tok.strip_suffix(suffix) {
            if stem.len() >= 4 {
                return stem;
            }
        }
    }
    tok
}

fn raw_tokenize(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '#') {
            cur.push(ch.to_ascii_lowercase());
        } else if !cur.is_empty() {
            let trimmed = cur.trim_matches('.');
            if trimmed.len() >= 2 {
                out.push(trimmed.to_string());
            }
            cur.clear();
        }
    }
    if !cur.is_empty() {
        let trimmed = cur.trim_matches('.');
        if trimmed.len() >= 2 {
            out.push(trimmed.to_string());
        }
    }
    out
}

fn extract_content_tokens(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for raw in raw_tokenize(text) {
        if is_stopword(&raw) {
            continue;
        }
        let stem = strip_id_suffix(&raw);
        if is_stopword(stem) {
            continue;
        }
        out.push(stem.to_string());
    }
    out
}

fn concept_keys(tok: &str) -> &'static [&'static str] {
    match tok {
        "sertifikat" | "sertifikasi" | "certificate" | "certificates" | "cert" | "credential"
        | "credentials" | "lisensi" | "coursera" | "penghargaan" | "award" | "awards"
        | "prestasi" | "diperoleh" | "didapat" | "diraih" | "pencapaian" | "achievement"
        | "achievements" | "juara" | "winner" | "lomba" | "menang" => &["c:certs"],

        "penelitian" | "riset" | "research" | "paper" | "jurnal" | "journal" | "publikasi"
        | "publication" | "doi" | "scholar" | "perlin" | "spirit" | "unity" => &["c:research"],

        "skripsi" | "thesis" | "ta" | "tugas" | "akhir" => &["c:thesis"],

        "proyek" | "project" | "projects" | "portofolio" | "portfolio" | "karya" | "aplikasi"
        | "app" | "apps" | "builds" | "build" => &["c:projects"],

        "kontak" | "contact" | "hubungi" | "email" | "gmail" | "wa" | "whatsapp" | "hire"
        | "linkedin" | "github" | "reach" | "sosmed" | "medsos" | "social" | "media" => {
            &["c:contact"]
        }

        "profil" | "profile" | "bio" | "peran" | "role" | "profesi" | "pekerjaan" | "karir"
        | "career" | "job" | "posisi" | "background" | "latar" | "dauw" | "bastha" | "lugata"
        | "kampus" | "kuliah" | "pendidikan" | "education" | "yadika" | "pasuruan" => {
            &["c:profile"]
        }

        "stack" | "tech" | "teknologi" | "sistem" | "system" | "systems" | "arsitektur"
        | "architecture" | "keahlian" | "skill" | "skills" | "framework" | "backend"
        | "fullstack" | "rust" | "proa" | "loco" | "axum" | "laravel" | "flutter" => &["c:stack"],

        "foto" | "photo" | "photos" | "potret" | "portrait" | "gambar" | "image" | "picture"
        | "avatar" => &["c:portrait"],

        "kutipan" | "quote" | "quotes" | "testimoni" => &["c:quote"],

        _ => &[],
    }
}

fn is_sensitive_query(raw_tokens: &[String]) -> bool {
    raw_tokens.iter().any(|t| {
        let s = strip_id_suffix(t);
        matches!(
            s,
            "password"
                | "passwd"
                | "pwd"
                | "sandi"
                | "pin"
                | "secret"
                | "secrets"
                | "apikey"
                | "token"
                | "privatekey"
                | "kredensial"
        )
    })
}

fn unlisted_platform(raw_tokens: &[String]) -> Option<&'static str> {
    for t in raw_tokens {
        match strip_id_suffix(t) {
            "instagram" | "ig" => return Some("Instagram"),
            "tiktok" => return Some("TikTok"),
            "twitter" => return Some("Twitter / X"),
            "facebook" | "fb" => return Some("Facebook"),
            "telegram" => return Some("Telegram"),
            "discord" => return Some("Discord"),
            "youtube" | "yt" => return Some("YouTube"),
            "snapchat" => return Some("Snapchat"),
            _ => {}
        }
    }
    None
}

fn is_followup_cue(raw_tokens: &[String]) -> bool {
    raw_tokens.len() <= 4
        && raw_tokens.iter().any(|t| {
            matches!(
                t.as_str(),
                "itu"
                    | "tersebut"
                    | "tadi"
                    | "detail"
                    | "details"
                    | "more"
                    | "lanjut"
                    | "lagi"
                    | "link"
                    | "linknya"
                    | "tautan"
                    | "url"
                    | "it"
                    | "that"
            )
        })
}

fn detect_indonesian(raw_tokens: &[String]) -> bool {
    let mut id_score = 0i32;
    let mut en_score = 0i32;
    for tok in raw_tokens {
        if matches!(
            tok.as_str(),
            "apa"
                | "siapa"
                | "bagaimana"
                | "dimana"
                | "mana"
                | "anda"
                | "kamu"
                | "saya"
                | "saja"
                | "telah"
                | "yang"
                | "dan"
                | "peran"
                | "foto"
                | "sistem"
                | "skripsi"
                | "penelitian"
                | "sertifikat"
                | "proyek"
                | "diperoleh"
                | "sandi"
                | "halo"
                | "hai"
        ) || tok.ends_with("nya")
            || tok.ends_with("kah")
        {
            id_score += 1;
        }
        if matches!(
            tok.as_str(),
            "what"
                | "who"
                | "how"
                | "where"
                | "your"
                | "tell"
                | "projects"
                | "research"
                | "certificates"
                | "contact"
                | "skills"
                | "role"
                | "photo"
                | "hello"
        ) {
            en_score += 1;
        }
    }
    id_score >= en_score
}

fn edit_distance_le_1(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len().abs_diff(bb.len()) > 1 {
        return false;
    }
    if ab.len() == bb.len() {
        let diffs: Vec<usize> = ab
            .iter()
            .zip(bb.iter())
            .enumerate()
            .filter_map(|(i, (x, y))| if x != y { Some(i) } else { None })
            .collect();
        if diffs.len() == 1 {
            return true;
        }
        if diffs.len() == 2 {
            let (i, j) = (diffs[0], diffs[1]);
            return j == i + 1 && ab[i] == bb[j] && ab[j] == bb[i];
        }
        return false;
    }
    let (longer, shorter) = if ab.len() > bb.len() {
        (ab, bb)
    } else {
        (bb, ab)
    };
    let mut i = 0usize;
    let mut j = 0usize;
    let mut skipped = false;
    while i < longer.len() && j < shorter.len() {
        if longer[i] == shorter[j] {
            i += 1;
            j += 1;
        } else if !skipped {
            skipped = true;
            i += 1;
        } else {
            return false;
        }
    }
    true
}

fn normalize_map(weights: &mut BTreeMap<String, f32>) {
    let norm = weights.values().map(|v| v * v).sum::<f32>().sqrt();
    if norm > 1e-8 {
        for v in weights.values_mut() {
            *v /= norm;
        }
    }
}

fn dot_sparse(a: &BTreeMap<String, f32>, b: &BTreeMap<String, f32>) -> f32 {
    let mut sum = 0.0f32;
    let (small, large) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    for (k, w_a) in small {
        if let Some(w_b) = large.get(k) {
            sum += w_a * w_b;
        }
    }
    sum
}

fn build_doc_vector(title: &str, body: &str, idf: &BTreeMap<String, f32>) -> BTreeMap<String, f32> {
    let mut weights: BTreeMap<String, f32> = BTreeMap::new();
    for (text, field_w) in [(title, 2.0f32), (body, 1.0f32)] {
        for tok in extract_content_tokens(text) {
            let w_idf = idf.get(&tok).copied().unwrap_or(1.4);
            let w = w_idf * field_w;
            *weights.entry(tok.clone()).or_insert(0.0) += w;
            for &c in concept_keys(&tok) {
                *weights.entry(c.to_string()).or_insert(0.0) += 1.6 * field_w;
            }
        }
    }
    normalize_map(&mut weights);
    weights
}

fn build_query_vector(
    content_tokens: &[String],
    idf: &BTreeMap<String, f32>,
) -> BTreeMap<String, f32> {
    let mut weights: BTreeMap<String, f32> = BTreeMap::new();
    for tok in content_tokens {
        let mut matched = tok.clone();
        if !idf.contains_key(&matched) && matched.len() >= 5 {
            if let Some(corrected) = idf
                .keys()
                .find(|k| k.len() >= 5 && edit_distance_le_1(&matched, k))
            {
                matched = corrected.clone();
            }
        }
        let w_idf = idf.get(&matched).copied().unwrap_or(1.6);
        *weights.entry(matched.clone()).or_insert(0.0) += w_idf;
        for &c in concept_keys(&matched) {
            *weights.entry(c.to_string()).or_insert(0.0) += 2.1;
        }
    }
    normalize_map(&mut weights);
    weights
}

fn format_passage_text(p: &Passage) -> String {
    let formatted_body = if p.body.contains(" || ") {
        let mut segments = p.body.split(" || ");
        let head = segments.next().unwrap_or("").trim();
        let bullets: Vec<String> = segments
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| format!("- {s}"))
            .collect();
        if bullets.is_empty() {
            head.to_string()
        } else {
            format!("{head}\n{}", bullets.join("\n"))
        }
    } else {
        p.body.clone()
    };

    if p.url.starts_with("https://") && !formatted_body.contains(&p.url) {
        format!("{formatted_body} ({})", p.url)
    } else {
        formatted_body
    }
}

fn is_redundant_pair(a: &Passage, b: &Passage) -> bool {
    (a.kind == "certs-overview" && b.kind == "cert")
        || (a.kind == "cert" && b.kind == "certs-overview")
        || (a.kind == "projects-overview" && b.kind == "project")
        || (a.kind == "project" && b.kind == "projects-overview")
        || (a.kind == "thesis" && b.kind == "project" && b.body.contains("Bening App"))
        || (b.kind == "thesis" && a.kind == "project" && a.body.contains("Bening App"))
}

impl LugataMicroLm {
    pub(crate) fn answer_text(&mut self, user_prompt: &str) -> String {
        let query = user_prompt.trim();
        if query.is_empty() || self.passages.is_empty() {
            return String::new();
        }

        let raw_tokens = raw_tokenize(query);
        let is_id = detect_indonesian(&raw_tokens);

        if is_sensitive_query(&raw_tokens) {
            return if is_id {
                "Maaf, saya tidak dapat memberikan informasi sensitif seperti kata sandi, token, atau kredensial privat. Silakan tanyakan seputar profil, proyek, skripsi Bening App, penelitian jurnal SPIRIT, sertifikat, tech stack, foto profil, atau kontak publik Dauw Bastha FL."
                    .to_string()
            } else {
                "Sorry, I cannot share sensitive information such as passwords, tokens, or private credentials. You can ask about Dauw Bastha FL's profile, projects, Bening App thesis, Journal SPIRIT research, certificates, tech stack, portrait, or public contact details."
                    .to_string()
            };
        }

        if let Some(platform) = unlisted_platform(&raw_tokens) {
            let contact_line = self
                .passages
                .iter()
                .find(|p| p.kind == "contact")
                .map(format_passage_text)
                .unwrap_or_default();
            return if is_id {
                format!(
                    "Akun {platform} belum tercantum di portofolio Dauw Bastha FL.\n\n{contact_line}"
                )
                .trim()
                .to_string()
            } else {
                format!("{platform} is not listed in Dauw Bastha FL's portfolio.\n\n{contact_line}")
                    .trim()
                    .to_string()
            };
        }

        let content_tokens = extract_content_tokens(query);
        let mut q_vec = build_query_vector(&content_tokens, &self.idf);

        let direct_best = self
            .passages
            .iter()
            .map(|p| dot_sparse(&q_vec, &p.weights))
            .fold(0.0f32, f32::max);

        if !self.last_terms.is_empty()
            && (direct_best < MIN_CONFIDENCE || is_followup_cue(&raw_tokens))
        {
            for (k, v) in &self.last_terms {
                *q_vec.entry(k.clone()).or_insert(0.0) += v * 0.45;
            }
            normalize_map(&mut q_vec);
        }

        let mut ranked: Vec<(usize, f32)> = self
            .passages
            .iter()
            .enumerate()
            .map(|(i, p)| (i, dot_sparse(&q_vec, &p.weights)))
            .collect();
        ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

        let Some(&(top_idx, top_score)) = ranked.first() else {
            return String::new();
        };
        if top_score < MIN_CONFIDENCE {
            return if is_id {
                "Informasi tersebut belum tersedia di data portofolio Dauw Bastha FL. Kamu bisa bertanya tentang peran/profil, proyek & skripsi (Bening App), penelitian jurnal SPIRIT, sertifikat & pencapaian, tech stack/sistem, foto profil, atau kontak."
                    .to_string()
            } else {
                "That detail is not listed in Dauw Bastha FL's portfolio. Ask about profile/role, projects & thesis (Bening App), Journal SPIRIT research, certificates, tech stack/systems, portrait photo, or contact info."
                    .to_string()
            };
        }

        self.last_terms = q_vec;

        let mut picked = vec![top_idx];
        for &(idx, score) in ranked.iter().skip(1) {
            if picked.len() >= 2 {
                break;
            }
            if score < MIN_CONFIDENCE || score < top_score * 0.55 {
                break;
            }
            let cand = &self.passages[idx];
            if picked
                .iter()
                .any(|&p| is_redundant_pair(&self.passages[p], cand))
            {
                continue;
            }
            picked.push(idx);
        }

        picked
            .into_iter()
            .map(|i| format_passage_text(&self.passages[i]))
            .collect::<Vec<_>>()
            .join("\n\n")
    }
}

#[wasm_bindgen]
impl LugataMicroLm {
    /// Builds an exact zero-collision sparse TF-IDF + bilingual concept index.
    #[wasm_bindgen(constructor)]
    pub fn new(passages_tsv: &str) -> LugataMicroLm {
        let mut raw_rows = Vec::new();
        let mut df: BTreeMap<String, usize> = BTreeMap::new();

        for line in passages_tsv.lines() {
            let mut cols = line.splitn(4, '\t');
            let kind = cols.next().unwrap_or("").trim().to_string();
            let title = cols.next().unwrap_or("").trim().to_string();
            let body = cols.next().unwrap_or("").trim().to_string();
            let url = cols.next().unwrap_or("").trim().to_string();
            if body.is_empty() && title.is_empty() {
                continue;
            }
            let mut uniq = BTreeSet::new();
            for tok in extract_content_tokens(&format!("{title} {body}")) {
                uniq.insert(tok);
            }
            for term in uniq {
                *df.entry(term).or_insert(0) += 1;
            }
            raw_rows.push((kind, title, body, url));
        }

        let total_docs = raw_rows.len().max(1) as f32;
        let idf: BTreeMap<String, f32> = df
            .into_iter()
            .map(|(k, c)| (k, ((total_docs + 1.0) / (c as f32 + 1.0)).ln() + 1.0))
            .collect();

        let passages = raw_rows
            .into_iter()
            .map(|(kind, title, body, url)| Passage {
                kind,
                weights: build_doc_vector(&title, &body, &idf),
                body,
                url,
            })
            .collect();

        Self {
            passages,
            idf,
            last_terms: BTreeMap::new(),
        }
    }

    /// Resets conversational follow-up state.
    pub fn reset(&mut self) {
        self.last_terms.clear();
    }

    /// Runs local zero-collision inference and streams output words to `on_token`.
    pub fn generate(&mut self, user_prompt: &str, on_token: &js_sys::Function) -> String {
        let answer = self.answer_text(user_prompt);
        for piece in answer.split_inclusive(' ') {
            let _ = on_token.call1(&JsValue::NULL, &JsValue::from_str(piece));
        }
        answer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_tsv() -> &'static str {
        concat!(
            "profile\tPeran & Profil Dauw Bastha Fiastat Lugata - Fullstack Developer\tPeran (Role): Fullstack Developer — Dauw Bastha Fiastat Lugata. Fokus: Rust (Proa, Loco, Axum) - Laravel - Flutter. Kampus: ITB Yadika Pasuruan.\thttps://www.linkedin.com\n",
            "portrait\tFoto Profil & Potret Resmi Dauw Bastha Fiastat Lugata (Hero & About)\tFoto profil resmi Dauw Bastha Fiastat Lugata (portrait) ditampilkan di Hero & About (/#about) dari /assets/images/portrait.png.\t/#about\n",
            "stack\tSistem, Arsitektur & Core Tech Stack (Rust, Proa, Loco, Axum, Laravel, Flutter)\tSistem & Arsitektur: Backend Proa, Loco, Axum, Tokio, Laravel; Mobile Flutter, Dart; Database PostgreSQL, MySQL, Redis.\t/#skills\n",
            "research\tPenelitian Ilmiah & Publikasi Jurnal SPIRIT - DOI 10.53567/spirit.v15i1.279\tPenelitian Ilmiah: Journal SPIRIT Vol. 15 No. 1 2023. Perlin Noise & C# di Unity 3D. DOI 10.53567/spirit.v15i1.279.\thttps://doi.org/10.53567/spirit.v15i1.279\n",
            "thesis\tSkripsi / Tugas Akhir ITB Yadika Pasuruan - Bening App (Juara Android 2024)\tSkripsi / Tugas Akhir di ITB Yadika Pasuruan: Bening App (Flutter, Firebase, Python GAN Face Upscaling) — Juara Android 2024 (Google Nest 2 Winner).\t/#credentials\n",
            "certs-overview\tPencapaian, Sertifikat & Penghargaan Resmi yang Diperoleh Dauw Bastha FL\tPencapaian, sertifikat & penghargaan yang telah diperoleh: || Top Project - Juara Android 2024 (Google Nest 2 Winner) || Google IT Support Specialist (Credential ID YQC5LPUHLTAH) [https://www.coursera.org/account/accomplishments/specialization/certificate/YQC5LPUHLTAH] || Google Data Analytics (Credential ID C4V4R3RH7FVC) [https://www.coursera.org/account/accomplishments/specialization/certificate/C4V4R3RH7FVC] || 1st Place Work In Tech - Mosiga App\t/#credentials\n",
            "project\tAndal Project (Flutter, Dart, Web)\tAndal Project [Flutter, Dart, Web]: Cross-platform Flutter suite.\t/projects/11\n",
            "project\tPerpus App (VB.Net, MySQL)\tPerpus App [VB.Net, MySQL]: Desktop library circulation & borrowing system.\t/projects/23\n",
            "contact\tKontak Resmi, Media Sosial, Email, WhatsApp, GitHub & LinkedIn\tKontak & akun resmi publik: Email lugata.ata@gmail.com, WhatsApp 083134831328. GitHub: https://github.com/lugata | LinkedIn: https://www.linkedin.com\t/#contact\n",
        )
    }

    #[test]
    fn test_all_user_prompt_edge_cases() {
        let mut lm = LugataMicroLm::new(sample_tsv());

        let r1 = lm.answer_text("apa saja yang telah diperoleh ?");
        assert!(r1.contains("YQC5LPUHLTAH"), "r1={r1}");
        assert!(r1.contains("Juara Android 2024"), "r1={r1}");

        let r2 = lm.answer_text("skripsi anda ?");
        assert!(r2.contains("Bening App"), "r2={r2}");
        assert!(r2.contains("Python GAN"), "r2={r2}");
        assert!(!r2.contains("Andal Project"), "r2={r2}");

        let r3 = lm.answer_text("instagram anda ?");
        assert!(r3.contains("Instagram belum tercantum"), "r3={r3}");
        assert!(r3.contains("lugata.ata@gmail.com"), "r3={r3}");
        assert!(!r3.contains("Andal Project"), "r3={r3}");

        let r4 = lm.answer_text("sistem");
        assert!(r4.contains("Proa, Loco, Axum"), "r4={r4}");

        let r5 = lm.answer_text("foto anda ? password ?");
        assert!(r5.contains("kata sandi"), "r5={r5}");
        assert!(!r5.contains("YQC5LPUHLTAH"), "r5={r5}");

        let r6 = lm.answer_text("dimana foto anda");
        assert!(r6.contains("portrait.png"), "r6={r6}");
        assert!(!r6.contains("Data Analytics"), "r6={r6}");

        let r7 = lm.answer_text("peran anda ?");
        assert!(r7.contains("Fullstack Developer"), "r7={r7}");
        assert!(!r7.contains("Andal Project"), "r7={r7}");

        let r8 = lm.answer_text("sertifkat coursera");
        assert!(r8.contains("YQC5LPUHLTAH"), "r8={r8}");
        assert!(r8.contains("C4V4R3RH7FVC"), "r8={r8}");
    }
}
