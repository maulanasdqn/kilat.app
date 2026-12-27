mod ask_owner;
mod ask_page;
mod ask_words;
mod asked_idea;
mod bill_card;
mod bills;
mod cancel;
mod cancel_words;
mod choice_row;
mod create_end;
mod credits_page;
mod empty;
mod empty_words;
mod end_question;
mod end_words;
mod first_choice;
mod late_bill;
mod late_words;
mod next_page;
mod offer_words;
mod old_plan;
mod paid;
mod plan_rows;
mod plan_words;
mod plans;
mod stopped_work;
mod trial_end;
mod work_words;

pub use ask_owner::find_owner_stop;
pub use ask_owner::FoundIdea;
pub use ask_owner::ShowAskButtons;
pub use ask_owner::ShowAskCard;
pub use ask_owner::ShowAskedIdea;
pub use bill_card::use_open_bill;
pub use bill_card::ShowBillCard;
pub use cancel::ShowCancel;
pub use choice_row::ShowChoiceRow as ShowPlanChoice;
pub use create_end::ShowCreateEnd;
pub use credits_page::ShowCredits;
pub use empty::ShowEmptyCredits;
pub use empty_words::is_empty as is_plan_empty;
pub use late_bill::ShowLateBill;
pub use late_bill::ShowNewCard;
pub use offer_words::format_people;
pub use paid::ShowPaid;
pub use plan_words::format_bill;
pub use plan_words::format_credits_left;
pub use plan_words::format_missing_credits;
pub use plan_words::format_plan_name;
pub use plans::ShowBrandPlans;
pub use plans::ShowPlans;
pub use stopped_work::WEEKLY;
pub use stopped_work::WRITING;
pub use trial_end::ShowTrialEnd;

pub const BUTTON: &str = "flex h-14 w-full cursor-pointer items-center justify-center rounded-lg \
    bg-primary px-4 text-base font-semibold text-primary-foreground hover:bg-primary/85 \
    disabled:cursor-not-allowed disabled:opacity-60";
pub const OUTLINE: &str =
    "flex h-14 w-full cursor-pointer items-center justify-center rounded-lg border \
    border-foreground/40 px-4 text-base font-semibold text-foreground hover:bg-muted \
    disabled:cursor-not-allowed disabled:opacity-60";
