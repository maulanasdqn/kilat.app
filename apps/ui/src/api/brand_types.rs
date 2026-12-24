use serde::Deserialize;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Country {
    pub code: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Brand {
    pub countries: Vec<Country>,
}

#[derive(Serialize)]
pub struct CountriesRequest {
    pub countries: Vec<String>,
}
