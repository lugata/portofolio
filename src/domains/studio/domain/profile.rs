// src/apps/studio/models/profile.rs
// Domain model & zero-dependency JSON serialization for softcoded portfolio identity & portrait settings.

use crate::common::escape_json;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileConfig {
    pub full_name: String,
    pub display_name: String,
    pub role_tag: String,
    pub sub_badge: String,
    pub bio: String,
    pub quote: String,
    pub period: String,
    pub campus: String,
    pub email_primary: String,
    pub email_secondary: String,
    pub whatsapp: String,
    pub avatar_url: String,
    pub avatar_back_url: String,
    pub avatar_filter: String,
}

impl ProfileConfig {
    pub fn to_json(&self) -> String {
        format!(
            r#"{{"full_name":"{}","display_name":"{}","role_tag":"{}","sub_badge":"{}","bio":"{}","quote":"{}","period":"{}","campus":"{}","email_primary":"{}","email_secondary":"{}","whatsapp":"{}","avatar_url":"{}","avatar_back_url":"{}","avatar_filter":"{}"}}"#,
            escape_json(&self.full_name),
            escape_json(&self.display_name),
            escape_json(&self.role_tag),
            escape_json(&self.sub_badge),
            escape_json(&self.bio),
            escape_json(&self.quote),
            escape_json(&self.period),
            escape_json(&self.campus),
            escape_json(&self.email_primary),
            escape_json(&self.email_secondary),
            escape_json(&self.whatsapp),
            escape_json(&self.avatar_url),
            escape_json(&self.avatar_back_url),
            escape_json(&self.avatar_filter)
        )
    }
}

