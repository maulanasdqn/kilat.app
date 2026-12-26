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
        #[route("/settings/account/delete", crate::views::ShowLeaveAccount)]
        LeaveAccount {},
        #[route("/account-back", crate::views::ShowLeft)] LeftAccount {},
        #[route("/stop-emails?:kind&:code", crate::views::ShowStopEmails)]
        StopEmails { kind: String, code: String },
        #[route("/yes?:code", crate::views::yes::link_page::ShowYesLink)] YesLink { code: String },
        #[route("/blog/connected?:turn&:post&:user_login&:password", crate::views::ShowConnectedBlog)]
        ConnectedBlog { turn: String, post: String, user_login: String, password: String },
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
            #[route("/", crate::views::ShowDashboard)]
            Dashboard {},
            #[nest("/explorer")]
                #[redirect("/", || Route::Ads { list: ListQuery::default() })]
                #[route("/shops?:..list", crate::views::ShowShops)]
                Shops { list: ListQuery },
                #[route("/shops/:id", crate::views::ShowShopDetail)]
                ShopDetail { id: String },
                #[route("/shops/:id/products", crate::views::ShowShopProducts)]
                ShopProducts { id: String },
                #[route("/shops/:id/prices/:since", crate::views::ShowShopPrices)]
                ShopPrices { id: String, since: i64 },
                #[route("/products?:..list", crate::views::ShowProducts)]
                Products { list: ListQuery },
                #[route("/products/:id", crate::views::product_page::ShowProductPage)]
                ProductPage { id: String },
                #[route("/ads?:..list", crate::views::ShowAds)]
                Ads { list: ListQuery },
                #[route("/ads/:id", crate::views::ShowAdPage)]
                AdPage { id: String },
                #[route("/looking?:word&:country", crate::views::ShowLooking)]
                Looking { word: String, country: String },
                #[redirect("/advertisers", || Route::Brands { list: ListQuery::default() })]
                #[redirect("/competitors", || Route::Brands { list: ListQuery::default() })]
                #[route("/brands?:..list", crate::views::ShowBrands)]
                Brands { list: ListQuery },
                #[route("/brand/:..name", crate::views::ShowRival)]
                Rival { name: Vec<String> },
                #[route("/questions?:..list", crate::views::questions::ShowQuestions)]
                Questions { list: ListQuery },
                #[route("/questions/:id", crate::views::questions::places::ShowQuestionPlaces)]
                QuestionPlaces { id: String },
                #[route("/saved", crate::views::ShowFolders)]
                Folders {},
                #[route("/saved/:id", crate::views::ShowBoard)]
                Board { id: String },
                #[route("/niche/:name", crate::views::ShowNiche)]
                Niche { name: String },
            #[end_nest]
            #[route("/create", crate::views::ShowCreate)]
            Create {},
            #[route("/create/idea", crate::views::ShowAskedIdea)]
            AskedIdea {},
            #[route("/create/ad/:id", crate::views::ShowMakeVersion)]
            MakeVersion { id: String },
            #[route("/create/like/:id", crate::views::ShowLikePost)]
            LikePost { id: String },
            #[route("/create/question/:id", crate::views::create::answer_post::ShowAnswerPost)]
            AnswerPost { id: String },
            #[route("/create/start/:opening", crate::views::ShowStartPost)]
            StartPost { opening: String },
            #[route("/create/posts?:..list", crate::views::ShowPostList)]
            PostList { list: ListQuery },
            #[route("/create/posts/:id", crate::views::ShowPostPage)]
            PostPage { id: String },
            #[route("/create/posts/:id/check", crate::views::ShowAgainCheck)]
            AgainCheck { id: String },
            #[route("/create/posts/:id/video", crate::views::ShowVideoPage)]
            VideoPage { id: String },
            #[route("/create/posts/:id/video/file", crate::views::ShowVideoFile)]
            VideoFilePage { id: String },
            #[route("/publish", crate::views::publish::ShowPublish)]
            Publish {},
            #[route("/results?:..list", crate::views::ShowResults)]
            Results { list: ListQuery },
            #[route("/results/:id/:turn", crate::views::ShowOneResult)]
            OneResult { id: String, turn: String },
            #[route("/waiting", crate::views::ShowWaiting)]
            Waiting {},
            #[route("/publish/review", crate::views::publish::ShowReview)]
            Review {},
            #[route("/publish/ideas", crate::views::week::ShowWeekIdeas)]
            WeekIdeas {},
            #[route("/publish/week", crate::views::week::ShowWeekWriting)]
            WeekWriting {},
            #[route("/publish/weekly", crate::views::week::weekly::ShowWeekly)] Weekly {},
            #[route("/publish/yes", crate::views::yes::ShowAskedPosts)] AskedPosts {},
            #[route("/publish/late", crate::views::publish::ShowLateDays)] LateDays {},
            #[route("/publish/late/each", crate::views::publish::ShowLateList)]
            LateList {},
            #[route("/publish/:id", crate::views::publish::ShowPhonePost)]
            PhonePost { id: String },
            #[route("/publish/:id/places", crate::views::publish::ShowPlaces)]
            Places { id: String },
            #[route("/publish/:id/planned", crate::views::publish::ShowPlanned)]
            Planned { id: String },
            #[route("/reminders?:post", crate::views::ShowReminders)]
            Reminders { post: String },
            #[route("/help?:from", crate::views::account::help::ShowHelp)]
            Help { from: String },
            #[route("/settings", crate::views::ShowSettings)]
            Settings {},
            #[route("/settings/account", crate::views::ShowOwnAccount)]
            OwnAccount {},
            #[route("/settings/account/work", crate::views::account::work_page::ShowWork)]
            OwnWork {},
            #[route("/settings/account/step", crate::views::ShowSecondStep)]
            SecondStepPage {},
            #[route("/settings/account/devices", crate::views::ShowDevices)]
            Devices {},
            #[route("/settings/wordpress?:post", crate::views::ShowConnectBlog)]
            ConnectBlog { post: String },
            #[route("/settings/team", crate::views::team::ShowTeam)]
            Team {},
            #[route("/settings/brand?:from", crate::views::own_brands::brand_page::ShowOwnBrand)]
            OwnBrand { from: String },
            #[route("/settings/brands?:remove", crate::views::ShowOwnBrands)]
            OwnBrands { remove: String },
            #[route("/open/:id?:to", crate::views::ShowOpenBrand)]
            OpenBrand { id: String, to: String },
            #[route("/settings/brands/plans", crate::views::ShowBrandPlans)]
            BrandPlans {},
            #[route("/settings/brands/choice", crate::views::ShowBrandChoice)]
            BrandChoice {},
            #[route("/settings/brands/new", crate::views::ShowNewBrand)]
            NewBrand {},
            #[route("/settings/credits", crate::views::ShowCredits)]
            Credits {},
            #[route("/settings/credits/plans", crate::views::ShowPlans)]
            Plans {},
            #[route("/settings/credits/done", crate::views::ShowPaid)]
            Paid {},
            #[route("/settings/credits/empty?:posts&:post", crate::views::ShowEmptyCredits)]
            EmptyCredits { posts: usize, post: String },
            #[route("/settings/credits/cancel", crate::views::ShowCancel)]
            CancelPlan {},
            #[route("/settings/credits/payment", crate::views::ShowLateBill)]
            LateBillPage {},
            #[route("/settings/credits/card", crate::views::ShowNewCard)]
            NewCard {},
            #[route("/settings/credits/trial", crate::views::ShowTrialEnd)]
            TrialEnd {},
            #[layout(crate::layout::ShowTeamLayout)]
                #[route("/collect", crate::views::ShowCollect)]
                Collect {},
                #[route("/playground", crate::views::ShowPlayground)]
                Playground {},
                #[route("/jobs", crate::views::ShowJobs)]
                Jobs {},
                #[route("/jobs/:id", crate::views::ShowJobDetail)]
                JobDetail { id: String },
                #[route("/tenants", crate::views::ShowTenants)]
                Tenants {},
                #[route("/metrics", crate::views::ShowMetrics)]
                Metrics {},
            #[end_layout]
        #[end_layout]
        #[route("/shared/:token", crate::views::ShowSharedBoard)]
        SharedBoard { token: String },
        #[route("/privacy", crate::views::ShowPrivacy)]
        Privacy {},
        #[route("/terms", crate::views::ShowTerms)]
        Terms {},
        #[route("/moved", crate::views::account::moved::ShowMoved)]
        Moved {},
        #[route("/welcome", crate::views::ShowWelcome)]
        Welcome {},
        #[route("/:..segments", crate::views::ShowMissingPage)]
        NotFound { segments: Vec<String> },
}
