use kilat_core::domain::post::PostChange;
use kilat_core::domain::post_lesson::PostOpening;

pub fn find_change_task(change: PostChange) -> &'static str {
    match change {
        PostChange::Shorter => {
            "Make the post in \"words\" about half as long. Do not change what it says."
        }
        PostChange::Longer => {
            "Add one or two sentences to the post in \"words\", from the facts only. Do not change what it says."
        }
        PostChange::Wish => {
            "Change the post in \"words\" as the field \"wish\" says. The owner of the brand wrote the wish, so you can say what it says. Do not add anything else that the facts do not have."
        }
        PostChange::FirstLine => {
            "Write a new first_line for the post in \"words\". Do not change the other fields."
        }
        PostChange::Line => {
            "Write the post in \"words\" again. Change only the sentences that use a word of \"left_out\", and say the same thing without that word. Copy all other sentences with no change, in the same order. Do not add or remove a sentence."
        }
        PostChange::Again => "Write a new post that starts in a different way than \"words\".",
    }
}

pub fn find_start_task(opening: PostOpening) -> &'static str {
    match opening {
        PostOpening::Question => "The first_line must be a new question.",
        PostOpening::Number => "The first_line must have a number from the facts.",
        PostOpening::Plain => "The first_line must have no question and no number.",
    }
}

pub fn build_length_task(max_letters: usize) -> String {
    format!(
        "Write the post in \"words\" again in {max_letters} characters or fewer, with all fields \
        together. This limit is more important than the limits above. Use the one strongest reason \
        from \"words\". Do not add anything that \"words\" does not say. Write complete sentences."
    )
}
