use super::error::DomainError;

const SOURCE_GROUPS: [(&str, &[&str]); 6] = [
    ("meta", &["meta_ads", "meta_page", "facebook_page"]),
    ("google", &["google_ads"]),
    ("tiktok", &["tiktok_profile"]),
    ("shopify", &["shopify"]),
    ("tokopedia", &["tokopedia"]),
    ("lazada", &["lazada"]),
];

#[derive(Debug, Clone, Default)]
pub struct SourceSwitch {
    closed: Vec<&'static str>,
}

fn find_group(name: &str) -> Result<&'static [&'static str], DomainError> {
    let found = SOURCE_GROUPS.iter().find(|(group, _)| *group == name);
    found.map(|(_, sources)| *sources).ok_or_else(|| {
        let names: Vec<&str> = SOURCE_GROUPS.iter().map(|(group, _)| *group).collect();
        let names = names.join(", ");
        DomainError::InvalidInput(format!("\"{name}\" is not a source. Use {names}."))
    })
}

impl SourceSwitch {
    pub fn parse(text: &str) -> Result<Self, DomainError> {
        let names = text.split(',').map(|name| name.trim().to_lowercase());
        let mut closed = Vec::new();
        for name in names.filter(|name| !name.is_empty()) {
            closed.extend(find_group(&name)?);
        }
        Ok(Self { closed })
    }

    pub fn is_open(&self, source: &str) -> bool {
        !self.closed.contains(&source)
    }
}

#[cfg(test)]
#[path = "source_switch_tests.rs"]
mod tests;
