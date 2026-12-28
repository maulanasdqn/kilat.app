use crate::api::sales_calls::CompanyContact;
use crate::api::sales_calls::ContactPage;
use crate::api::sales_calls::ContactState;

pub fn format_page(page: ContactPage) -> &'static str {
    match page {
        ContactPage::Contact => "From their contact page",
        ContactPage::Home => "From their home page",
        ContactPage::About => "From their about page",
        ContactPage::Other => "From a page of their website",
    }
}

pub fn format_contact(contact: Option<&CompanyContact>) -> &'static str {
    let Some(contact) = contact else {
        return "kilat looks for it on their website. You can add the company now, and the address later";
    };
    match contact.state {
        ContactState::Found if contact.has_refusal => {
            "They said no. kilat writes no more emails for them"
        }
        ContactState::Found => "",
        ContactState::Missing => "kilat found no address on their website",
        ContactState::Closed => "Their website says that nobody may use its address for offers",
        ContactState::Abroad => "Not in the US. kilat writes only to companies in the US for now",
        ContactState::Unread => "kilat could not read their website",
    }
}

#[cfg(test)]
#[path = "sales_words_tests.rs"]
mod tests;
