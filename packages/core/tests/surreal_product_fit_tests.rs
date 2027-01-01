use kilat_core::adapter::surreal::{
    SurrealConfig, SurrealMarketingRepository, SurrealShopRepository, SurrealStore,
};
use kilat_core::domain::list_page::ListFilter;
use kilat_core::domain::marketing_port::MarketingRepository;
use kilat_core::domain::port::Result;
use kilat_core::domain::product_fit::ProductFit;
use kilat_core::domain::product_list::{ProductFilter, ProductSort};
use kilat_core::domain::product_type::TypeMatcher;
use kilat_core::domain::shop::ShopReader;
use kilat_core::domain::shop_list::{ShopFilter, ShopSort};
use kilat_core::domain::shop_port::ShopRepository;
use serde_json::{from_value, json};
use uuid::Uuid;

const LIST: ListFilter = ListFilter {
    source: None,
    search: None,
    page: 1,
    per_page: 25,
};
type ShopRow = (&'static str, &'static str, &'static [&'static str]);
const SHOPS: [ShopRow; 4] = [
    ("pets.example", "Pets", &["Litter box", "Dog collar"]),
    ("mill.example", "Coffee", &["Winter Blend"]),
    ("süd.example", "Alles", &["Kaffeebohnen Süd", "Becher"]),
    (
        "all.example",
        "Home",
        &["Whole Beans Coffee", "Lamp", "Rug", "Bed", "Vase"],
    ),
];

struct Shelf {
    shops: SurrealShopRepository,
    products: SurrealMarketingRepository,
    tenant_id: Uuid,
}

async fn connect_shelf() -> Option<Shelf> {
    let config = SurrealConfig {
        url: std::env::var("KILAT_TEST_SURREAL_URL").ok()?,
        namespace: "kilat_test".to_string(),
        database: format!("run_{}", Uuid::new_v4().simple()),
        username: "root".to_string(),
        password: std::env::var("KILAT_TEST_SURREAL_PASS").unwrap_or_default(),
    };
    let store = SurrealStore::connect(&config).await;
    let store = store.expect("SurrealDB did not connect.");
    Some(Shelf {
        shops: SurrealShopRepository::new(store.clone()),
        products: SurrealMarketingRepository::new(store),
        tenant_id: Uuid::new_v4(),
    })
}

impl Shelf {
    async fn save_shops(&self) -> Result<Vec<Uuid>> {
        let mut ids = Vec::new();
        for (domain, niche, titles) in SHOPS {
            let draft = json!({ "source": "shopify", "domain": domain, "name": domain,
                "currency": "USD", "niches": [niche] });
            let draft = from_value(draft).expect("The shop did not parse.");
            let shop = self.shops.save_shop(self.tenant_id, &draft).await?;
            for (index, title) in titles.iter().enumerate() {
                let draft = json!({ "source": "shopify", "title": title, "price": 900,
                    "source_url": format!("https://{domain}/products/{index}"),
                    "currency": "USD", "sales_rank": index + 1 });
                let draft = from_value(draft).expect("The product did not parse.");
                self.shops.save_shop_product(&shop, &draft).await?;
            }
            ids.push(shop.id);
        }
        Ok(ids)
    }

    async fn list(&self, shop_ids: &[Uuid], types: &[&str]) -> Result<Vec<String>> {
        let types: Vec<String> = types.iter().map(ToString::to_string).collect();
        let filter = ProductFilter {
            sort: ProductSort::Climbing,
            fit: Some(ProductFit {
                shop_ids: shop_ids.to_vec(),
                matcher: TypeMatcher::build(&types),
            }),
            ..ProductFilter::build_default(LIST)
        };
        let page = self.products.list_products(self.tenant_id, &filter).await?;
        let titles: Vec<String> = page
            .items
            .into_iter()
            .map(|row| row.details.title)
            .collect();
        assert_eq!(page.total, i64::try_from(titles.len()).unwrap_or_default());
        Ok(titles)
    }
}

impl Shelf {
    async fn list_domains(&self, name: &str) -> Result<Vec<String>> {
        let filter = ShopFilter {
            list: LIST,
            country: None,
            sort: ShopSort::Launches,
            niche: None,
            opened_after: None,
            is_tracked_only: false,
            hidden_domains: Vec::new(),
            fit: Some(TypeMatcher::build(&[name.to_string()])),
        };
        let reader = ShopReader::build_single(self.tenant_id);
        let page = self.shops.list_shops(reader, &filter).await?;
        let rows = page.items.into_iter().map(|row| row.shop.details.domain);
        let mut domains: Vec<String> = rows.collect();
        domains.sort();
        Ok(domains)
    }
}

#[tokio::test]
async fn list_fitting_products() -> Result<()> {
    let Some(shelf) = connect_shelf().await else {
        return Ok(());
    };
    let ids = shelf.save_shops().await?;
    let mut coffee = shelf.list(&[], &["Coffee beans"]).await?;
    coffee.sort();
    assert_eq!(
        coffee,
        [
            "Becher",
            "Kaffeebohnen Süd",
            "Whole Beans Coffee",
            "Winter Blend"
        ]
    );
    let followed = shelf.list(&ids[..1], &["Coffee beans"]).await?;
    assert_eq!(followed.len(), 6);
    assert_eq!(followed[..2], ["Litter box", "Dog collar"]);
    assert_eq!(shelf.list(&ids[..1], &[]).await?.len(), 2);
    assert_eq!(shelf.list(&[], &["Lamps"]).await?, ["Lamp"]);
    assert!(shelf.list(&[], &["Yoga mats"]).await?.is_empty());
    let domains = shelf.list_domains("Coffee beans").await?;
    assert_eq!(domains, ["mill.example", "süd.example"]);
    assert!(shelf.list_domains("Yoga mats").await?.is_empty());
    Ok(())
}

#[tokio::test]
async fn hide_products_of_shop() -> Result<()> {
    let Some(shelf) = connect_shelf().await else {
        return Ok(());
    };
    let ids = shelf.save_shops().await?;
    let list = ListFilter {
        search: Some("e".to_string()),
        ..LIST
    };
    let mut filter = ProductFilter::build_default(list);
    let all = shelf.products.list_products(shelf.tenant_id, &filter);
    let all = all.await?;
    filter.hidden_shop = Some(ids[0]);
    let others = shelf.products.list_products(shelf.tenant_id, &filter);
    let others = others.await?;
    let own = all.items.iter().filter(|row| row.shop_id == Some(ids[0]));
    let own = i64::try_from(own.count()).unwrap_or_default();
    assert!(own > 0);
    assert_eq!(others.total, all.total - own);
    assert!(others.items.iter().all(|row| row.shop_id != Some(ids[0])));
    Ok(())
}
