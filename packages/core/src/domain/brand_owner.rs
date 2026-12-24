use serde::Serialize;

use super::brand_index::{format_name_key, AdGroup, BrandIndex, BrandShop};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct AdOwner {
    pub domain: Option<String>,
    pub names: Vec<String>,
    pub other_domains: Vec<String>,
}

impl BrandIndex {
    pub fn find_brand_owner(&self, brand: &str) -> AdOwner {
        let name = format_name_key(brand);
        match self.shop_by_name.get(&name) {
            Some(position) => self.build_shop_owner(&self.shops[*position]),
            None => AdOwner {
                domain: None,
                names: self.list_spellings(&name),
                other_domains: Vec::new(),
            },
        }
    }

    pub fn find_domain_owner(&self, domain: &str) -> AdOwner {
        match self.shop_by_domain.get(domain) {
            Some(position) => self.build_shop_owner(&self.shops[*position]),
            None => AdOwner {
                domain: Some(domain.to_string()),
                ..AdOwner::default()
            },
        }
    }

    fn list_spellings(&self, name: &str) -> Vec<String> {
        let brands = self
            .groups
            .iter()
            .filter_map(|group| group.brand.as_deref());
        let mut names: Vec<String> = brands
            .filter(|brand| format_name_key(brand) == name)
            .map(str::to_string)
            .collect();
        names.sort();
        names.dedup();
        names
    }

    fn build_shop_owner(&self, shop: &BrandShop) -> AdOwner {
        let name = format_name_key(&shop.name);
        let is_only = self.shop_by_name.contains_key(&name);
        let names = if is_only {
            self.list_spellings(&name)
        } else {
            Vec::new()
        };
        let is_own_name = |group: &&AdGroup| {
            let brand = group.brand.as_ref();
            brand.is_some_and(|brand| names.contains(brand))
        };
        let mut other_domains: Vec<String> = self
            .groups
            .iter()
            .filter(is_own_name)
            .filter(|group| self.find_landing_shop(group).is_some())
            .filter_map(|group| group.landing_domain.clone())
            .collect();
        other_domains.sort();
        other_domains.dedup();
        AdOwner {
            domain: Some(shop.domain.clone()),
            names,
            other_domains,
        }
    }
}

impl AdOwner {
    pub fn is_match(&self, brand: Option<&str>, landing_domain: Option<&str>) -> bool {
        let is_landing = self.domain.is_some() && self.domain.as_deref() == landing_domain;
        let is_name = brand.is_some_and(|brand| self.names.iter().any(|name| name == brand));
        let is_other = landing_domain
            .is_some_and(|domain| self.other_domains.iter().any(|other| other == domain));
        is_landing || (is_name && !is_other)
    }
}
