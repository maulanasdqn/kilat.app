mod actions;
mod end;
mod held;
mod link_end;
pub mod link_page;
mod note;
mod open_sheet;
mod page;
mod past;
mod past_words;
mod reader;
mod rows;
mod rule;
mod rule_words;
mod wish;
mod words;

pub use held::ShowHeldPost;
pub use note::ShowOwnerNote;
pub use page::ShowAskedPosts;
pub use rows::ShowAskedLine;
pub use rows::ShowMissedPost;
pub use rule::ShowYesRule;
pub use rule_words::find_guest_end;
pub use rule_words::find_guest_work;
pub use words::find_plan_label;
pub use words::format_held_line;
pub use words::format_place_time;
pub use words::format_yes_state;
pub use words::ASK_LABEL;

const LINK: &str = "min-h-11 cursor-pointer py-2.5 text-left text-base font-semibold \
    text-foreground hover:underline";
