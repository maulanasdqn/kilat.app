use dioxus::prelude::*;

use crate::parts::build_part;
use crate::parts::Part;
use crate::parts::ShowPart;
use crate::route::Route;
use crate::views::folders::add_ad::ShowAddAd;
use crate::views::folders::added_ad::ShowAddedAd;
use crate::views::list_query::ListQuery;
use crate::views::product_page::ShowProductPage;
use crate::views::questions::places::ShowQuestionPlaces;
use crate::views::questions::ShowQuestions;
use crate::views::ShowAdPage;
use crate::views::ShowAds;
use crate::views::ShowBoard;
use crate::views::ShowBrands;
use crate::views::ShowFolders;
use crate::views::ShowLooking;
use crate::views::ShowNiche;
use crate::views::ShowProducts;
use crate::views::ShowRival;
use crate::views::ShowSharedBoard;
use crate::views::ShowShopDetail;
use crate::views::ShowShopPrices;
use crate::views::ShowShopProducts;
use crate::views::ShowShops;

build_part! {
    show_discover, Part::Discover;
    Shops { list: ListQuery } => ShowShops;
    ShopDetail { id: String } => ShowShopDetail;
    ShopProducts { id: String } => ShowShopProducts;
    ShopPrices { id: String, since: i64 } => ShowShopPrices;
    Products { list: ListQuery } => ShowProducts;
    ProductPage { id: String } => ShowProductPage;
    Ads { list: ListQuery } => ShowAds;
    AdPage { id: String } => ShowAdPage;
    Looking { word: String, country: String } => ShowLooking;
    Brands { list: ListQuery } => ShowBrands;
    Rival { name: Vec<String> } => ShowRival;
    Questions { list: ListQuery } => ShowQuestions;
    QuestionPlaces { id: String } => ShowQuestionPlaces;
    Folders {} => ShowFolders;
    AddAd { list: ListQuery } => ShowAddAd;
    AddedAd { id: String } => ShowAddedAd;
    Board { id: String } => ShowBoard;
    Niche { name: String } => ShowNiche;
    SharedBoard { token: String } => ShowSharedBoard;
}
