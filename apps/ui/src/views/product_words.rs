use crate::api::types::Product;
use crate::api::types::ProductDetail;
use crate::views::dates::format_date;
use crate::views::format::format_count;
use crate::views::format::format_noun_count;
use crate::views::format::format_price;
use crate::views::format::format_source;

const ROUND_STEP: i64 = 10;
const HIDDEN_SALES: &str = "The shop does not show how many it sold";

pub fn format_sold(count: Option<i64>) -> String {
    match count {
        None => HIDDEN_SALES.to_string(),
        Some(total) if total > 0 && total % ROUND_STEP == 0 => {
            format!("{} or more sold", format_count(total))
        }
        Some(total) => format!("{} sold", format_count(total)),
    }
}

pub fn format_versions(product: &Product) -> Option<String> {
    let count = product.color_count.filter(|total| *total > 1)?;
    Some(format_noun_count(count, "version"))
}

pub fn format_row_price(product: &Product) -> String {
    match product.from_price {
        Some(price) => format!("From {}", format_price(Some(price), &product.currency)),
        None => format_price(product.price, &product.currency),
    }
}

pub fn format_offer(product: &Product) -> String {
    let mut words = vec![product.title.clone()];
    if product.price.is_some() {
        words.push(format_row_price(product));
    }
    if product.is_sold_out {
        words.push("sold out".to_string());
    }
    words.join(", ")
}

pub fn format_version_label((product, place): (&Product, usize), count: usize) -> String {
    let mut words = vec![format!("Version {place} of {count}")];
    if product.price.is_some() {
        words.push(format_price(product.price, &product.currency));
    }
    if product.is_sold_out {
        words.push("sold out".to_string());
    }
    words.join(", ")
}

pub fn format_sales(detail: &ProductDetail) -> String {
    let total = format_sold(detail.product.sold_count);
    let Some(recent) = &detail.recent_sales else {
        return total;
    };
    let Some(day) = format_date(&recent.since) else {
        return total;
    };
    format!(
        "{total}, about {} of them since {day}",
        format_count(recent.count)
    )
}

pub fn format_old_price(detail: &ProductDetail) -> Option<String> {
    let old = detail.old_price.as_ref()?;
    let price = format_price(Some(old.price), &detail.product.currency);
    let day = format_date(&old.until)?;
    Some(format!("It was {price} until {day}"))
}

pub fn format_origin(product: &Product) -> String {
    let source = format_source(&product.source);
    format_date(&product.updated_at).map_or_else(
        || source.to_string(),
        |day| format!("{source}, read on {day}"),
    )
}

pub fn format_list_origin(products: &[Product]) -> Option<String> {
    let mut sources: Vec<&str> = Vec::new();
    for product in products {
        let source = format_source(&product.source);
        if !sources.contains(&source) {
            sources.push(source);
        }
    }
    let names = match sources.as_slice() {
        [] => return None,
        [one] => (*one).to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    };
    let moments = products.iter().map(|product| product.updated_at.as_str());
    let first = format_date(moments.clone().min()?)?;
    let last = format_date(moments.max()?)?;
    if first == last {
        return Some(format!("Numbers from {names}, read on {first}"));
    }
    Some(format!("Numbers from {names}, read from {first} to {last}"))
}

pub fn format_ad_lead(count: i64) -> String {
    let verb = if count == 1 { "leads" } else { "lead" };
    format!("{} {verb} to this product", format_noun_count(count, "ad"))
}

pub fn format_longest_ad(days: Option<i64>, count: i64) -> String {
    let Some(days) = days else {
        return "The source does not show since when".to_string();
    };
    let subject = if count == 1 { "It" } else { "The longest one" };
    format!("{subject} ran for {}", format_noun_count(days, "day"))
}

#[cfg(test)]
#[path = "product_words_tests.rs"]
mod tests;
