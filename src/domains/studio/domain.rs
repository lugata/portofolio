pub(super) mod copy;
pub(super) mod motion;
pub(super) mod profile;

pub use copy::SiteCopy;
pub use motion::{AnimationPreset, GlobalMotionConfig, SectionAnimation};
pub use profile::ProfileConfig;

#[derive(Debug, Clone, PartialEq)]
pub struct StudioSnapshot {
    pub global: GlobalMotionConfig,
    pub presets: Vec<AnimationPreset>,
    pub sections: Vec<SectionAnimation>,
    pub profile: ProfileConfig,
    pub texts: SiteCopy,
}

impl StudioSnapshot {
    pub fn to_json(&self) -> String {
        let presets: Vec<String> = self.presets.iter().map(AnimationPreset::to_json).collect();
        let sections: Vec<String> = self.sections.iter().map(SectionAnimation::to_json).collect();
        format!(
            r#"{{"global":{},"presets":[{}],"sections":[{}],"profile":{},"texts":{}}}"#,
            self.global.to_json(),
            presets.join(","),
            sections.join(","),
            self.profile.to_json(),
            self.texts.to_values_json()
        )
    }
}

