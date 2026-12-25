use kilat_core::domain::blog::BlogProblem;
use kilat_core::domain::error::DomainError;

pub fn build_home_error(problem: BlogProblem, address: &str) -> DomainError {
    if problem == BlogProblem::Silent {
        return DomainError::InvalidInput(format!("{address} does not answer. Try again later."));
    }
    let name = address.strip_prefix("www.").unwrap_or(address);
    let is_plain = !name.starts_with("blog.") && !name.contains('/');
    let next = if is_plain {
        format!(" Is your blog on another address, such as blog.{name}?")
    } else {
        String::new()
    };
    DomainError::InvalidInput(format!("We found no WordPress at {address}.{next}"))
}

pub fn build_login_error(problem: BlogProblem, name: &str) -> DomainError {
    let text = match problem {
        BlogProblem::Rights => {
            format!("This WordPress user cannot publish on {name}. Use an author, an editor, or an administrator.")
        }
        BlogProblem::Silent => format!("{name} does not answer. Try again later."),
        _ => format!("{name} did not accept this login. Try again, or make a new app password."),
    };
    DomainError::InvalidInput(text)
}

#[cfg(test)]
#[path = "blog_words_tests.rs"]
mod tests;
