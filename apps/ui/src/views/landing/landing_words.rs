#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LandingWords {
    pub title: &'static str,
    pub lead: &'static str,
    pub accent: &'static str,
    pub detail: &'static str,
    pub limits: &'static str,
}

const OPEN_WORDS: LandingWords = LandingWords {
    title: "See the ads that last. Post your own version today.",
    lead: "See the ads that last.",
    accent: "Post your own version today.",
    detail: "kilat shows the ads that run in your market. Then it writes a post about your product, and nothing goes out before your yes.",
    limits: "We do not copy the ad. We do not know its sales, only how long it runs. We do not post without your yes.",
};

const EARLY_WORDS: LandingWords = LandingWords {
    title: "See the ads that last.",
    lead: "See the ads",
    accent: "that last.",
    detail: "kilat shows the ads that run in your market, and how long each one runs. Save the good ones and follow the shops you want to beat.",
    limits: "We do not know the sales of an ad, only how long it runs. A long run is a good sign, and it is not a proof.",
};

pub fn find_landing_words(is_writer_open: bool) -> LandingWords {
    if is_writer_open {
        OPEN_WORDS
    } else {
        EARLY_WORDS
    }
}

#[cfg(test)]
#[path = "landing_words_tests.rs"]
mod tests;
