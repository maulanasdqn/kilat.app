use crate::api::allowance_types::Allowance;
use crate::api::allowance_types::CreditLine;
use crate::api::post_types::Post;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WriteKind {
    #[default]
    Post,
    Carousel,
    Article,
}

impl WriteKind {
    pub fn get_noun(self) -> &'static str {
        match self {
            Self::Post => "post",
            Self::Carousel => "carousel",
            Self::Article => "article",
        }
    }

    pub fn get_verb(self) -> &'static str {
        match self {
            Self::Carousel => "makes",
            Self::Post | Self::Article => "writes",
        }
    }
}

impl CreditLine {
    pub fn get_price(&self, kind: WriteKind) -> i64 {
        match kind {
            WriteKind::Post => self.post,
            WriteKind::Carousel => self.post + self.carousel,
            WriteKind::Article => self.article,
        }
    }
}

impl Allowance {
    pub fn has_room(&self, kind: WriteKind) -> bool {
        let credits = self.credits.as_ref();
        credits.is_none_or(|credits| credits.left >= credits.get_price(kind))
    }
}

impl Post {
    pub fn get_write_kind(&self) -> WriteKind {
        match (self.is_article(), self.has_wanted_cards()) {
            (true, _) => WriteKind::Article,
            (false, true) => WriteKind::Carousel,
            (false, false) => WriteKind::Post,
        }
    }
}
