#![allow(clippy::empty_enum_variants_with_brackets)]

use dioxus::prelude::*;

use crate::views::list_query::ListQuery;

#[derive(Routable, Clone, Debug, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[layout(crate::layout::ShowRootLayout)]
        #[route("/sign-up?:shop", crate::views::ShowSignUp)]
        SignUp { shop: String },
        #[route("/log-in", crate::views::ShowLogIn)]
        LogIn {},
        #[route("/reset-password", crate::views::ShowResetPassword)]
        ResetPassword {},
        #[route("/new-password?:token", crate::views::ShowNewPassword)]
        NewPassword { token: String },
        #[route("/confirm-email?:token", crate::views::ShowConfirmEmail)]
        ConfirmEmail { token: String },
        #[route("/new-email?:token", crate::views::ShowNewEmail)]
        NewEmail { token: String },
        #[route("/join?:token", crate::views::team::join::ShowJoin)]
        Join { token: String },
        #[route("/settings/account/delete", crate::parts::settings::LeaveAccount)]
        LeaveAccount {},
        #[route("/account-back", crate::views::ShowLeft)] LeftAccount {},
        #[route("/stop-emails?:kind&:code", crate::views::ShowStopEmails)]
        StopEmails { kind: String, code: String },
        #[route("/yes?:code&:post", crate::parts::yes::YesLink)] YesLink { code: String, post: String },
        #[route("/blog/connected?:turn&:post&:user_login&:password", crate::parts::settings::ConnectedBlog)]
        ConnectedBlog { turn: String, post: String, user_login: String, password: String },
        #[route("/discord/connected?:code&:state", crate::parts::projects::ConnectedDiscord)] ConnectedDiscord { code: String, state: String },
        #[layout(crate::layout::ShowAppLayout)]
            #[redirect("/shops", || Route::Shops { list: ListQuery::default() })]
            #[redirect("/shops/:id", |id: String| Route::ShopDetail { id })]
            #[redirect("/products", || Route::Products { list: ListQuery::default() })]
            #[redirect("/products/:id", |id: String| Route::ProductPage { id })]
            #[redirect("/ads", || Route::Ads { list: ListQuery::default() })]
            #[redirect("/ads/:id", |id: String| Route::AdPage { id })]
            #[redirect("/advertisers", || Route::Brands { list: ListQuery::default() })]
            #[redirect("/brandtracker", || Route::Brands { list: ListQuery::default() })]
            #[redirect("/folders", || Route::Folders {})]
            #[redirect("/folders/:id", |id: String| Route::Board { id })]
            #[route("/", crate::parts::home::Dashboard)]
            Dashboard {},
            #[nest("/explorer")]
                #[redirect("/", || Route::Ads { list: ListQuery::default() })]
                #[route("/shops?:..list", crate::parts::discover::Shops)] Shops { list: ListQuery },
                #[route("/shops/:id", crate::parts::discover::ShopDetail)] ShopDetail { id: String },
                #[route("/shops/:id/products", crate::parts::discover::ShopProducts)] ShopProducts { id: String },
                #[route("/shops/:id/prices/:since", crate::parts::discover::ShopPrices)] ShopPrices { id: String, since: i64 },
                #[route("/products?:..list", crate::parts::discover::Products)] Products { list: ListQuery },
                #[route("/search?:..list", crate::parts::discover::FoundAll)] FoundAll { list: ListQuery },
                #[route("/products/:id", crate::parts::discover::ProductPage)]
                ProductPage { id: String },
                #[route("/ads?:..list", crate::parts::discover::Ads)]
                Ads { list: ListQuery },
                #[route("/ads/:id", crate::parts::discover::AdPage)]
                AdPage { id: String },
                #[route("/looking?:word&:country", crate::parts::discover::Looking)]
                Looking { word: String, country: String },
                #[redirect("/advertisers", || Route::Brands { list: ListQuery::default() })]
                #[redirect("/competitors", || Route::Brands { list: ListQuery::default() })]
                #[route("/brands?:..list", crate::parts::discover::Brands)]
                Brands { list: ListQuery },
                #[route("/brand/:..name", crate::parts::discover::Rival)]
                Rival { name: Vec<String> },
                #[route("/questions?:..list", crate::parts::discover::Questions)]
                Questions { list: ListQuery },
                #[route("/questions/:id", crate::parts::discover::QuestionPlaces)]
                QuestionPlaces { id: String },
                #[route("/saved", crate::parts::discover::Folders)]
                Folders {},
                #[route("/saved/add?:..list", crate::parts::discover::AddAd)] AddAd { list: ListQuery },
                #[route("/saved/add/:id", crate::parts::discover::AddedAd)] AddedAd { id: String },
                #[route("/saved/:id", crate::parts::discover::Board)]
                Board { id: String },
                #[route("/niche/:name", crate::parts::discover::Niche)]
                Niche { name: String },
            #[end_nest]
            #[route("/create", crate::parts::posts::Create)]
            Create {},
            #[route("/create/idea", crate::parts::posts::AskedIdea)] AskedIdea {},
            #[route("/create/product/:id", crate::parts::posts::OwnPost)] OwnPost { id: String },
            #[route("/create/ad/:id", crate::parts::posts::MakeVersion)]
            MakeVersion { id: String },
            #[route("/create/like/:id", crate::parts::posts::LikePost)]
            LikePost { id: String },
            #[route("/create/question/:id?:kind", crate::parts::posts::AnswerPost)]
            AnswerPost { id: String, kind: String },
            #[route("/create/start/:opening", crate::parts::posts::StartPost)]
            StartPost { opening: String },
            #[route("/create/posts?:..list", crate::parts::posts::PostList)]
            PostList { list: ListQuery },
            #[route("/create/posts/:id", crate::parts::posts::PostPage)]
            PostPage { id: String },
            #[route("/create/posts/:id/check", crate::parts::posts::AgainCheck)]
            AgainCheck { id: String },
            #[route("/create/posts/:id/video", crate::parts::posts::VideoPage)]
            VideoPage { id: String },
            #[route("/create/posts/:id/video/file", crate::parts::posts::VideoFilePage)]
            VideoFilePage { id: String },
            #[route("/publish", crate::parts::publish::Publish)] Publish {},
            #[route("/results?:..list", crate::parts::posts::Results)]
            Results { list: ListQuery },
            #[route("/results/:id/:turn", crate::parts::posts::OneResult)]
            OneResult { id: String, turn: String },
            #[route("/projects", crate::parts::projects::Projects)] Projects {}, #[route("/projects/new", crate::parts::projects::NewProject)] NewProject {},
            #[route("/projects/:id?:..filter", crate::parts::projects::Project)] Project { id: String, filter: crate::views::projects::BoardFilter },
            #[route("/projects/:id/statuses", crate::parts::projects::ProjectStatuses)] ProjectStatuses { id: String },
            #[route("/projects/:id/emails", crate::parts::projects::ProjectEmails)] ProjectEmails { id: String },
            #[route("/projects/:id/discord", crate::parts::projects::ProjectRequests)] ProjectRequests { id: String },
            #[route("/projects/:id/discord/:request", crate::parts::projects::ProjectAnswer)] ProjectAnswer { id: String, request: String },
            #[route("/waiting", crate::parts::publish::Waiting)] Waiting {},
            #[route("/publish/review", crate::parts::publish::Review)] Review {},
            #[route("/publish/ideas", crate::parts::publish::WeekIdeas)] WeekIdeas {},
            #[route("/publish/week", crate::parts::publish::WeekWriting)] WeekWriting {},
            #[route("/publish/weekly", crate::parts::publish::Weekly)] Weekly {},
            #[route("/publish/yes", crate::parts::publish::AskedPosts)] AskedPosts {},
            #[route("/publish/late", crate::parts::publish::LateDays)] LateDays {},
            #[route("/publish/late/each", crate::parts::publish::LateList)] LateList {},
            #[route("/publish/:id", crate::parts::publish::PhonePost)]
            PhonePost { id: String },
            #[route("/publish/:id/places", crate::parts::publish::Places)]
            Places { id: String },
            #[route("/publish/:id/planned", crate::parts::publish::Planned)]
            Planned { id: String },
            #[route("/publish/:id/more", crate::parts::publish::MorePlaces)]
            MorePlaces { id: String },
            #[route("/reminders?:post", crate::parts::publish::Reminders)] Reminders { post: String },
            #[route("/help?:from", crate::parts::settings::Help)]
            Help { from: String },
            #[route("/settings", crate::parts::settings::Settings)]
            Settings {},
            #[route("/settings/account", crate::parts::settings::OwnAccount)]
            OwnAccount {},
            #[route("/settings/account/work", crate::parts::settings::OwnWork)]
            OwnWork {},
            #[route("/settings/account/step", crate::parts::settings::SecondStepPage)]
            SecondStepPage {},
            #[route("/settings/account/devices", crate::parts::settings::Devices)]
            Devices {},
            #[route("/settings/wordpress?:post", crate::parts::settings::ConnectBlog)]
            ConnectBlog { post: String },
            #[route("/settings/team", crate::parts::settings::Team)] Team {},
            #[route("/settings/brand?:from", crate::parts::settings::OwnBrand)] OwnBrand { from: String },
            #[route("/settings/brand/facts?:post", crate::parts::settings::BrandFacts)]
            BrandFacts { post: String },
            #[route("/settings/brands?:remove", crate::parts::settings::OwnBrands)]
            OwnBrands { remove: String },
            #[route("/open/:id?:to", crate::parts::settings::OpenBrand)]
            OpenBrand { id: String, to: String },
            #[route("/settings/brands/plans", crate::parts::settings::BrandPlans)]
            BrandPlans {},
            #[route("/settings/brands/choice", crate::parts::settings::BrandChoice)]
            BrandChoice {},
            #[route("/settings/brands/new", crate::parts::settings::NewBrand)]
            NewBrand {},
            #[route("/settings/credits", crate::parts::settings::Credits)]
            Credits {},
            #[route("/settings/credits/plans", crate::parts::settings::Plans)]
            Plans {},
            #[route("/settings/credits/done", crate::parts::settings::Paid)]
            Paid {},
            #[route("/settings/credits/empty?:posts&:post", crate::parts::settings::EmptyCredits)]
            EmptyCredits { posts: usize, post: String },
            #[route("/settings/credits/cancel", crate::parts::settings::CancelPlan)]
            CancelPlan {},
            #[route("/settings/credits/payment", crate::parts::settings::LateBillPage)]
            LateBillPage {},
            #[route("/settings/credits/card", crate::parts::settings::NewCard)]
            NewCard {},
            #[route("/settings/credits/trial", crate::parts::settings::TrialEnd)]
            TrialEnd {},
            #[layout(crate::layout::ShowTeamLayout)]
                #[route("/collect", crate::parts::staff::Collect)]
                Collect {},
                #[route("/playground", crate::parts::staff::Playground)]
                Playground {},
                #[route("/jobs", crate::parts::staff::Jobs)]
                Jobs {},
                #[route("/jobs/:id", crate::parts::staff::JobDetail)]
                JobDetail { id: String },
                #[route("/tenants", crate::parts::staff::Tenants)]
                Tenants {},
                #[route("/metrics", crate::parts::staff::Metrics)] Metrics {},
                #[route("/customers?:month", crate::parts::staff::Customers)] Customers { month: String },
            #[end_layout]
        #[end_layout]
        #[route("/shared/:token", crate::parts::discover::SharedBoard)]
        SharedBoard { token: String },
        #[route("/privacy", crate::views::ShowPrivacy)]
        Privacy {},
        #[route("/terms", crate::views::ShowTerms)]
        Terms {},
        #[route("/moved", crate::views::account::moved::ShowMoved)]
        Moved {},
        #[route("/welcome", crate::parts::home::Welcome)]
        Welcome {},
        #[route("/:..segments", crate::views::ShowMissingPage)]
        NotFound { segments: Vec<String> },
}
