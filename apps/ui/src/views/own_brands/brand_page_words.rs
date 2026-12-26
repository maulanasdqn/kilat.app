use crate::api::brand_types::BrandDetails;
use crate::views::setup::setup_words::find_missing_field;
use crate::views::setup::setup_words::BrandField;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrandLine {
    Name,
    Voice,
    LeftOut,
    Offer,
    Words,
    Buyers,
    Language,
}

impl BrandLine {
    pub fn id(self) -> &'static str {
        match self {
            Self::Name => "line-name",
            Self::Voice => "line-voice",
            Self::LeftOut => "line-left-out",
            Self::Offer => "line-offer",
            Self::Words => "line-words",
            Self::Buyers => "line-buyers",
            Self::Language => "line-language",
        }
    }

    pub fn field_id(self) -> &'static str {
        match self {
            Self::Name => BrandField::Name.id(),
            Self::Voice => "brand-tone",
            Self::LeftOut => "brand-left-out",
            Self::Offer => BrandField::Offer.id(),
            Self::Words => BrandField::Words.id(),
            Self::Buyers => "brand-buyers",
            Self::Language => "brand-language",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Name => "Brand name",
            Self::Voice => "You sound",
            Self::LeftOut => "You leave out",
            Self::Offer => "You sell",
            Self::Words => "We look for ads about",
            Self::Buyers => "To",
            Self::Language => "You write in",
        }
    }

    pub fn empty_text(self) -> &'static str {
        match self {
            Self::Voice => "Say how you sound",
            Self::LeftOut => "Words and topics that you never use",
            Self::Buyers => "Say who buys from you",
            Self::Language => "Choose a language",
            Self::Name | Self::Offer | Self::Words => "Write it here",
        }
    }
}

pub fn find_open_problem(draft: &BrandDetails) -> Option<(BrandField, BrandLine)> {
    let field = find_missing_field(draft)?;
    let line = match field {
        BrandField::Name => BrandLine::Name,
        BrandField::Words => BrandLine::Words,
        BrandField::Offer | BrandField::Types | BrandField::Country => BrandLine::Offer,
    };
    Some((field, line))
}

#[cfg(test)]
#[path = "brand_page_words_tests.rs"]
mod tests;
