use crate::api::credit_types::PlanView;
use crate::route::Route;
use crate::views::format::format_count;
use crate::views::format::format_noun_count;
use crate::views::plan::empty_words::format_empty_title;
use crate::views::plan::empty_words::is_empty;
use crate::views::plan::next_page::PaidWork;

pub const WEEKLY: &str = "weekly";
pub const WRITING: &str = "writing";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StoppedWork {
    Ideas(usize),
    Weekly(usize),
    Writing(usize),
    Carousel(String),
}

impl StoppedWork {
    pub fn find(posts: usize, post: String) -> Self {
        if post.is_empty() {
            Self::Ideas(posts)
        } else if post == WEEKLY {
            Self::Weekly(posts)
        } else if post == WRITING {
            Self::Writing(posts)
        } else {
            Self::Carousel(post)
        }
    }

    pub fn has_page(&self) -> bool {
        *self != Self::Ideas(0)
    }

    pub fn find_page(&self) -> Route {
        match self {
            Self::Ideas(0) => Route::Create {},
            Self::Ideas(_) => Route::WeekIdeas {},
            Self::Weekly(_) => Route::Weekly {},
            Self::Writing(_) => Route::WeekWriting {},
            Self::Carousel(id) => Route::PostPage { id: id.clone() },
        }
    }

    pub fn build_paid(&self) -> PaidWork {
        match self {
            Self::Ideas(0) => PaidWork::Plan,
            Self::Weekly(_) => PaidWork::Weekly,
            Self::Writing(_) => PaidWork::Writing,
            Self::Ideas(_) => PaidWork::Ideas,
            Self::Carousel(id) => PaidWork::Post(id.clone()),
        }
    }

    pub fn get_back_label(&self) -> &'static str {
        match self {
            Self::Ideas(0) | Self::Weekly(_) | Self::Writing(_) => "Back to my posts",
            Self::Ideas(_) => "Back to my ideas",
            Self::Carousel(_) => "Back to my post",
        }
    }

    pub fn is_stopped(&self, plan: &PlanView) -> bool {
        if plan.is_over {
            return true;
        }
        match self {
            Self::Ideas(posts) | Self::Weekly(posts) | Self::Writing(posts) => {
                let posts = i64::try_from(*posts).unwrap_or(i64::MAX);
                is_empty(plan) || plan.posts_left < posts
            }
            Self::Carousel(_) => plan.credits_left < plan.carousel_credits,
        }
    }

    pub fn format_title(&self, plan: &PlanView) -> String {
        let credits = format_noun_count(plan.credits_left, "credit");
        match self {
            _ if plan.is_over || !self.is_stopped(plan) => format_empty_title(plan),
            Self::Carousel(_) => {
                let price = format_count(plan.carousel_credits);
                let left = format_count(plan.credits_left);
                format!("This carousel needs {price} credits. You have {left}")
            }
            Self::Ideas(posts) if *posts > 1 && is_empty(plan) => {
                format!("You have {credits} for {posts} ideas")
            }
            Self::Weekly(posts) | Self::Writing(posts) if *posts > 0 => {
                let count = i64::try_from(*posts).unwrap_or(1);
                let price = format_count(plan.post_credits * count);
                let left = format_count(plan.credits_left);
                match self {
                    Self::Writing(1) => {
                        format!("Your post needs {price} credits. You have {left}")
                    }
                    Self::Writing(_) => {
                        format!("Your posts need {price} credits. You have {left}")
                    }
                    _ => format!("Your posts of the week need {price} credits. You have {left}"),
                }
            }
            Self::Ideas(_) | Self::Weekly(_) | Self::Writing(_) => format_empty_title(plan),
        }
    }

    pub fn get_saved_line(&self) -> &'static str {
        match self {
            Self::Ideas(0 | 1) => "The idea is saved. You did not pay for anything",
            Self::Weekly(_) => "kilat makes posts each week while you have credits",
            Self::Ideas(_) | Self::Writing(_) => {
                "Your ideas are saved. You did not pay for anything"
            }
            Self::Carousel(_) => "Your post is saved. You did not pay for anything",
        }
    }

    pub fn get_wait_line(&self) -> &'static str {
        match self {
            Self::Ideas(0 | 1) => "The idea stays in kilat",
            Self::Ideas(_) | Self::Writing(_) => "The ideas stay in kilat",
            Self::Weekly(_) => "kilat makes your posts again when you have credits",
            Self::Carousel(_) => "Your post stays in kilat",
        }
    }

    pub fn format_team_line(&self) -> String {
        let start = match self {
            Self::Ideas(0 | 1) | Self::Writing(1) => "Your idea stays here".to_string(),
            Self::Writing(0) => "Your ideas stay here".to_string(),
            Self::Ideas(posts) | Self::Writing(posts) => format!("Your {posts} ideas stay here"),
            Self::Weekly(_) => "kilat makes fewer posts now".to_string(),
            Self::Carousel(_) => "Your post stays here".to_string(),
        };
        format!("{start}. Only the owner can get more credits")
    }

    pub fn count_posts(&self) -> usize {
        match self {
            Self::Ideas(posts) | Self::Weekly(posts) | Self::Writing(posts) => *posts,
            Self::Carousel(_) => 1,
        }
    }
}

#[cfg(test)]
#[path = "stopped_work_tests.rs"]
mod tests;
