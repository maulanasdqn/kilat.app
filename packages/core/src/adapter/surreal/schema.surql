DEFINE TABLE IF NOT EXISTS tenants SCHEMALESS;
DEFINE INDEX IF NOT EXISTS tenants_email ON tenants FIELDS email UNIQUE;
DEFINE INDEX IF NOT EXISTS tenants_api_key ON tenants FIELDS api_key UNIQUE;
DEFINE INDEX IF NOT EXISTS tenants_account ON tenants FIELDS account_id;
DEFINE FUNCTION OVERWRITE fn::find_account($workspace_id: any) {
    LET $workspace = type::record('tenants', <uuid>$workspace_id);
    RETURN (SELECT VALUE account_id FROM $workspace)[0] ?? <string>$workspace_id;
};
DEFINE FUNCTION OVERWRITE fn::count_brands($account: any) {
    LET $first = type::record('tenants', <uuid>$account);
    RETURN count((SELECT VALUE id FROM $first WHERE !removed_at))
        + count((SELECT VALUE id FROM tenants WHERE account_id = $account AND !removed_at));
};
DEFINE FUNCTION OVERWRITE fn::list_account($workspace_id: any) {
    LET $account = fn::find_account($workspace_id);
    LET $first = type::record('tenants', <uuid>$account);
    LET $rows = (SELECT id, created_at FROM tenants
        WHERE account_id = $account AND !removed_at ORDER BY created_at);
    LET $start = IF $first.removed_at { [] } ELSE { [$account] };
    RETURN array::concat($start, $rows.map(|$row: any| <string>record::id($row.id)));
};
DEFINE FUNCTION OVERWRITE fn::use_invite($token_hash: any, $person_id: any, $email: any) {
    LET $invite = (SELECT * FROM team_invites WHERE token_hash = $token_hash
        AND expires_at > time::now())[0];
    LET $brands = IF $invite { fn::list_account($invite.account_id) } ELSE { [] };
    IF array::len($brands) = 0 OR $invite.email != $email { RETURN NONE; };
    DELETE $invite.id RETURN NONE;
    DELETE used_invites WHERE expires_at <= time::now() RETURN NONE;
    CREATE used_invites SET token_hash = $token_hash, person_id = $person_id,
        account_id = $invite.account_id, expires_at = $invite.expires_at RETURN NONE;
    UPDATE type::record('people', <uuid>$person_id) SET last_tenant_id = $brands[0],
        confirmed_at = confirmed_at ?? time::now() RETURN NONE;
    FOR $brand IN $brands {
        LET $old = (SELECT VALUE id FROM memberships WHERE person_id = $person_id
            AND tenant_id = $brand)[0];
        IF $old {
            UPDATE $old SET removed_at = NONE, left_at = NONE RETURN NONE;
        } ELSE {
            CREATE type::record('memberships', rand::uuid::v4()) SET person_id = $person_id,
                tenant_id = $brand, role = 'editor', created_at = time::now() RETURN NONE;
        };
    };
    RETURN $brands[0];
};
DEFINE FUNCTION OVERWRITE fn::is_closed($workspace_id: any) {
    LET $row = type::record('tenants', <uuid>$workspace_id);
    LET $brand = (SELECT removed_at, waits_from FROM $row)[0];
    RETURN !!$brand.removed_at
        OR (!!$brand.waits_from AND $brand.waits_from <= time::now());
};
DEFINE FUNCTION OVERWRITE fn::list_sole_brands($person_id: any) {
    LET $own = (SELECT tenant_id, created_at FROM memberships WHERE person_id = $person_id
        AND role = 'owner' AND !removed_at ORDER BY created_at).tenant_id;
    LET $shared = (SELECT VALUE tenant_id FROM memberships WHERE tenant_id IN $own
        AND person_id != $person_id AND role = 'owner' AND !removed_at);
    RETURN array::complement($own, $shared);
};
DEFINE FUNCTION OVERWRITE fn::list_left_brands($person_id: any, $left_at: any) {
    LET $own = (SELECT tenant_id, created_at FROM memberships WHERE person_id = $person_id
        AND left_at = $left_at ORDER BY created_at).tenant_id;
    RETURN array::filter($own, |$id: any|
        (SELECT VALUE left_at FROM type::record('tenants', <uuid>$id))[0] = $left_at);
};
DEFINE FUNCTION OVERWRITE fn::stop_late_plans($workspace_id: any, $since: any, $now: any) {
    UPDATE posts SET plan = NONE, due_at = NONE,
        delivery = IF delivery.draft_id { { tries: 0, draft_id: delivery.draft_id } }
        WHERE workspace_id = $workspace_id AND !is_deleted AND due_at AND due_at <= $now
        AND !delivery.problem
        AND (due_at > $since OR array::len(plan.auto_places ?? []) > 0) RETURN NONE;
};
DEFINE TABLE IF NOT EXISTS people SCHEMALESS;
DEFINE INDEX IF NOT EXISTS people_email ON people FIELDS email UNIQUE;
DEFINE INDEX IF NOT EXISTS people_mail_key ON people FIELDS mails.key;
DEFINE TABLE IF NOT EXISTS memberships SCHEMALESS;
DEFINE INDEX IF NOT EXISTS memberships_pair ON memberships FIELDS person_id, tenant_id UNIQUE;
DEFINE INDEX IF NOT EXISTS memberships_tenant ON memberships FIELDS tenant_id;
DEFINE FUNCTION OVERWRITE fn::read_customer($row: any, $created_at: any) {
    LET $key = <string>record::id($row);
    LET $owner = (SELECT person_id, created_at FROM memberships
        WHERE tenant_id = $key AND role = 'owner' ORDER BY created_at LIMIT 1)[0].person_id;
    IF !$owner { RETURN NONE; };
    LET $person = (SELECT email, left_at, visited_at FROM type::record('people', <uuid>$owner))[0];
    LET $brands = array::concat([$key],
        (SELECT VALUE <string>record::id(id) FROM tenants WHERE account_id = $key));
    LET $done = (SELECT VALUE id FROM brands WHERE step = 'done'
        AND <string>record::id(id) IN $brands);
    LET $posts = (SELECT plan, posted FROM posts WHERE workspace_id IN $brands AND state = 'ready');
    LET $used = $posts.filter(|$post: any| !!$post.plan OR array::len($post.posted ?? []) > 0);
    LET $period = (SELECT plan, ends_at FROM type::record('credit_periods', $key))[0];
    LET $is_trial = $period.plan = 'trial';
    LET $steps = [
        IF array::len($done) > 0 { 'brand' },
        IF array::len($posts) > 0 { 'post' },
        IF array::len($used) > 0 { 'planned' },
        IF !!$period.plan AND !$is_trial { 'paid' }
    ];
    RETURN {
        email: IF !$person.left_at { $person.email },
        created_at: $created_at,
        seen_at: $person.visited_at ?? array::max((SELECT VALUE seen_at ?? created_at FROM sessions
            WHERE person_id = $owner)),
        trial_ends_at: IF $is_trial { $period.ends_at },
        steps: $steps.filter(|$step: any| $step != NONE)
    };
};
DEFINE TABLE IF NOT EXISTS ai_costs SCHEMALESS;
DEFINE INDEX IF NOT EXISTS ai_costs_created ON ai_costs FIELDS created_at;
DEFINE TABLE IF NOT EXISTS team_invites SCHEMALESS;
DEFINE INDEX IF NOT EXISTS team_invites_account ON team_invites FIELDS account_id;
DEFINE TABLE IF NOT EXISTS used_invites SCHEMALESS;
DEFINE INDEX IF NOT EXISTS used_invites_token ON used_invites FIELDS token_hash;
DEFINE TABLE IF NOT EXISTS yes_guests SCHEMALESS;
DEFINE INDEX IF NOT EXISTS yes_guests_workspace ON yes_guests FIELDS workspace_id;
DEFINE TABLE IF NOT EXISTS yes_links SCHEMALESS;
DEFINE INDEX IF NOT EXISTS yes_links_token ON yes_links FIELDS token_hash UNIQUE;
DEFINE INDEX IF NOT EXISTS yes_links_guest ON yes_links FIELDS guest_id;
DEFINE TABLE IF NOT EXISTS moves SCHEMALESS;
DEFINE TABLE IF NOT EXISTS move_mails SCHEMALESS;
DEFINE TABLE IF NOT EXISTS week_mails SCHEMALESS;
DEFINE TABLE IF NOT EXISTS sessions SCHEMALESS;
DEFINE INDEX IF NOT EXISTS sessions_token ON sessions FIELDS token_hash UNIQUE;
DEFINE INDEX IF NOT EXISTS sessions_person ON sessions FIELDS person_id;
DEFINE INDEX IF NOT EXISTS sessions_expiry ON sessions FIELDS expires_at;
DEFINE TABLE IF NOT EXISTS phones SCHEMALESS;
DEFINE INDEX IF NOT EXISTS phones_person ON phones FIELDS person_id;
DEFINE TABLE IF NOT EXISTS sender_keys SCHEMALESS;
DEFINE TABLE IF NOT EXISTS discord_starts SCHEMALESS;
DEFINE TABLE IF NOT EXISTS discord_users SCHEMALESS;
DEFINE INDEX IF NOT EXISTS discord_users_person ON discord_users FIELDS person_id;
DEFINE TABLE IF NOT EXISTS discord_requests SCHEMALESS;
DEFINE INDEX IF NOT EXISTS discord_requests_person ON discord_requests FIELDS person_id, saved_at;
DEFINE TABLE IF NOT EXISTS second_steps SCHEMALESS;

DEFINE TABLE IF NOT EXISTS email_links SCHEMALESS;
DEFINE INDEX IF NOT EXISTS email_links_token ON email_links FIELDS token_hash UNIQUE;
DEFINE INDEX IF NOT EXISTS email_links_person ON email_links FIELDS person_id, kind;
DEFINE TABLE IF NOT EXISTS jobs SCHEMALESS;
DEFINE INDEX IF NOT EXISTS jobs_tenant ON jobs FIELDS tenant_id, created_at;
DEFINE INDEX IF NOT EXISTS jobs_status ON jobs FIELDS status, created_at;
DEFINE TABLE IF NOT EXISTS usage_records SCHEMALESS;
DEFINE INDEX IF NOT EXISTS usage_tenant ON usage_records FIELDS tenant_id, recorded_at;
DEFINE TABLE IF NOT EXISTS products SCHEMALESS;
DEFINE INDEX IF NOT EXISTS products_url ON products FIELDS tenant_id, source_url UNIQUE;
DEFINE INDEX IF NOT EXISTS products_shop ON products FIELDS shop_id, sales_rank;
DEFINE TABLE IF NOT EXISTS product_snapshots SCHEMALESS;
DEFINE INDEX IF NOT EXISTS snapshots_product ON product_snapshots FIELDS product_id, captured_at;
DEFINE TABLE IF NOT EXISTS ads SCHEMALESS;
DEFINE INDEX IF NOT EXISTS ads_url ON ads FIELDS tenant_id, source_url UNIQUE;
DEFINE INDEX IF NOT EXISTS ads_domain ON ads FIELDS tenant_id, landing_domain;
DEFINE INDEX IF NOT EXISTS ads_brand ON ads FIELDS tenant_id, brand;
DEFINE FUNCTION OVERWRITE fn::build_version_key($ad: any) {
    LET $text = array::join(string::words(string::lowercase($ad.body ?? '')), ' ');
    LET $picture = string::split($ad.image_url ?? '', '?')[0];
    LET $sign = IF $text != '' THEN $text ELSE IF $picture != '' THEN $picture ELSE $ad.source_url END;
    RETURN crypto::md5(array::join([$ad.source, $ad.brand ?? '', $ad.landing_domain ?? '', $sign], '\n'));
};
UPDATE ads SET version_key = fn::build_version_key($this) WHERE version_key IS NONE RETURN NONE;
UPDATE ads SET title = brand + ' on Google'
    WHERE source = 'google_ads' AND brand AND title = brand + ' ad' RETURN NONE;
DEFINE INDEX IF NOT EXISTS ads_version ON ads FIELDS tenant_id, version_key;
LET $google_urls = (SELECT VALUE source_url FROM ads WHERE source = 'google_ads');
UPDATE ads SET source_url = string::replace(source_url, '?region=ID', '')
    WHERE source = 'google_ads' AND string::ends_with(source_url, '?region=ID')
    AND !(string::replace(source_url, '?region=ID', '') IN $google_urls) RETURN NONE;
UPDATE ads SET countries = IF source IN ['meta_ads', 'google_ads'] THEN ['ID'] ELSE [] END
    WHERE countries IS NONE RETURN NONE;
DEFINE INDEX IF NOT EXISTS ads_types ON ads FIELDS types_version;
DEFINE FUNCTION OVERWRITE fn::read_fit_text($title: any, $brand: any, $body: any, $landing: any) {
    RETURN string::lowercase(array::join([$title ?? '', $brand ?? '', $body ?? '', $landing ?? ''], ' '));
};
DEFINE TABLE IF NOT EXISTS ad_cards SCHEMALESS;
DEFINE TABLE IF NOT EXISTS hidden_ads SCHEMALESS;
DEFINE INDEX IF NOT EXISTS hidden_ads_workspace ON hidden_ads FIELDS workspace_id;
DEFINE TABLE IF NOT EXISTS brands SCHEMALESS;
UPDATE brands SET facts.price = subject.price, subject.price = ''
    WHERE (subject.price ?? '') != '' AND (facts.price ?? '') = '' RETURN NONE;
UPDATE brands SET yes_rule = 'team' WHERE has_owner_yes = true AND yes_rule IS NONE RETURN NONE;
DEFINE TABLE IF NOT EXISTS posts SCHEMALESS;
DEFINE INDEX IF NOT EXISTS posts_workspace ON posts FIELDS workspace_id, created_at;
DEFINE INDEX IF NOT EXISTS posts_due ON posts FIELDS due_at;
DEFINE INDEX IF NOT EXISTS posts_yes_step ON posts FIELDS yes_step;
DEFINE TABLE IF NOT EXISTS post_videos SCHEMALESS;
DEFINE INDEX IF NOT EXISTS post_videos_workspace ON post_videos FIELDS workspace_id;
DEFINE INDEX IF NOT EXISTS post_videos_state ON post_videos FIELDS file.state;
DEFINE TABLE IF NOT EXISTS post_numbers SCHEMALESS;
DEFINE INDEX IF NOT EXISTS post_numbers_workspace ON post_numbers FIELDS workspace_id;
DEFINE TABLE IF NOT EXISTS result_stops SCHEMALESS;
DEFINE INDEX IF NOT EXISTS result_stops_workspace ON result_stops FIELDS workspace_id;
DEFINE TABLE IF NOT EXISTS post_batches SCHEMALESS;
DEFINE TABLE IF NOT EXISTS weekly_posts SCHEMALESS;
DEFINE TABLE IF NOT EXISTS hidden_ideas SCHEMALESS;
DEFINE INDEX IF NOT EXISTS hidden_ideas_workspace ON hidden_ideas FIELDS workspace_id;
DEFINE TABLE IF NOT EXISTS credit_periods SCHEMALESS;
DEFINE INDEX IF NOT EXISTS credit_periods_period ON credit_periods FIELDS period_id;
DEFINE TABLE IF NOT EXISTS billing_customers SCHEMALESS;
DEFINE TABLE IF NOT EXISTS subscriptions SCHEMALESS;
DEFINE INDEX IF NOT EXISTS subscriptions_id ON subscriptions FIELDS subscription_id;
DEFINE TABLE IF NOT EXISTS credit_uses SCHEMALESS;
DEFINE INDEX IF NOT EXISTS credit_uses_period ON credit_uses FIELDS period_id;
DEFINE TABLE IF NOT EXISTS source_searches SCHEMALESS;
DEFINE INDEX IF NOT EXISTS source_searches_job ON source_searches FIELDS job_id;
DEFINE INDEX IF NOT EXISTS source_searches_started ON source_searches FIELDS catalog_id, started_at;
DEFINE FUNCTION OVERWRITE fn::find_search_row($catalog_id: any, $topic: any) {
    LET $key = [$catalog_id, $topic.source, $topic.word, $topic.country];
    RETURN type::record('source_searches', IF $topic.is_name { array::append($key, 'name') } ELSE { $key });
};
DEFINE TABLE IF NOT EXISTS question_looks SCHEMALESS;
DEFINE TABLE IF NOT EXISTS question_visits SCHEMALESS;
DEFINE TABLE IF NOT EXISTS own_topics SCHEMALESS;
DEFINE INDEX IF NOT EXISTS own_topics_workspace ON own_topics FIELDS workspace_id;
DEFINE TABLE IF NOT EXISTS hidden_questions SCHEMALESS;
DEFINE INDEX IF NOT EXISTS hidden_questions_workspace ON hidden_questions FIELDS workspace_id;
DEFINE TABLE IF NOT EXISTS buyer_questions SCHEMALESS;
DEFINE INDEX IF NOT EXISTS buyer_questions_topic ON buyer_questions FIELDS word, country;
DEFINE TABLE IF NOT EXISTS search_visits SCHEMALESS;
DEFINE INDEX IF NOT EXISTS search_visits_workspace ON search_visits FIELDS workspace_id, visited_at;
DEFINE TABLE IF NOT EXISTS search_waits SCHEMALESS;
DEFINE INDEX IF NOT EXISTS search_waits_asked ON search_waits FIELDS asked_at;
DEFINE TABLE IF NOT EXISTS blogs SCHEMALESS;
DEFINE TABLE IF NOT EXISTS blog_starts SCHEMALESS;
DELETE blog_starts WHERE started_at < time::now() - 1d;
DEFINE TABLE IF NOT EXISTS plan_asks SCHEMALESS;
DEFINE TABLE IF NOT EXISTS plan_ends SCHEMALESS;
DEFINE INDEX IF NOT EXISTS plan_ends_workspace ON plan_ends FIELDS workspace_id;
DEFINE TABLE IF NOT EXISTS ask_mails SCHEMALESS;
DEFINE TABLE IF NOT EXISTS use_counts SCHEMALESS;
DEFINE TABLE IF NOT EXISTS brand_follows SCHEMALESS;
DEFINE INDEX IF NOT EXISTS brand_follows_workspace ON brand_follows FIELDS workspace_id;
DEFINE TABLE IF NOT EXISTS follow_wishes SCHEMALESS;
DEFINE INDEX IF NOT EXISTS follow_wishes_workspace ON follow_wishes FIELDS workspace_id;
DEFINE TABLE IF NOT EXISTS techniques SCHEMALESS;
DEFINE INDEX IF NOT EXISTS techniques_tenant ON techniques FIELDS tenant_id, created_at;
DEFINE TABLE IF NOT EXISTS videos SCHEMALESS;
DEFINE INDEX IF NOT EXISTS videos_tenant ON videos FIELDS tenant_id, created_at;
DEFINE INDEX IF NOT EXISTS videos_status ON videos FIELDS status, updated_at;
DEFINE TABLE IF NOT EXISTS shops SCHEMALESS;
DEFINE INDEX IF NOT EXISTS shops_domain ON shops FIELDS tenant_id, domain UNIQUE;
DEFINE TABLE IF NOT EXISTS shop_follows SCHEMALESS;
DEFINE TABLE IF NOT EXISTS meta_pages SCHEMALESS;
DEFINE TABLE IF NOT EXISTS tiktok_profiles SCHEMALESS;
DEFINE INDEX IF NOT EXISTS tiktok_profiles_handle ON tiktok_profiles FIELDS handle, found_at;
DEFINE INDEX IF NOT EXISTS shop_follows_tenant ON shop_follows FIELDS tenant_id;
FOR $shop IN (SELECT id, tenant_id FROM shops WHERE is_tracked = true) {
    UPSERT type::record('shop_follows', [$shop.tenant_id, <string>record::id($shop.id)]) SET
        tenant_id = $shop.tenant_id, shop_id = <string>record::id($shop.id),
        created_at = created_at ?? time::now();
    UPDATE $shop.id UNSET is_tracked;
};
DEFINE TABLE IF NOT EXISTS shop_snapshots SCHEMALESS;
DEFINE INDEX IF NOT EXISTS shop_snapshots_shop ON shop_snapshots FIELDS shop_id, captured_at;
DEFINE TABLE IF NOT EXISTS folders SCHEMALESS;
DEFINE INDEX IF NOT EXISTS folders_tenant ON folders FIELDS tenant_id, created_at;
DEFINE TABLE IF NOT EXISTS bookmarks SCHEMALESS;
DEFINE INDEX IF NOT EXISTS bookmarks_target ON bookmarks FIELDS folder_id, kind, target_id UNIQUE;
DEFINE INDEX IF NOT EXISTS bookmarks_tenant ON bookmarks FIELDS tenant_id;
DEFINE INDEX IF NOT EXISTS bookmarks_item ON bookmarks FIELDS target_id;
DEFINE TABLE IF NOT EXISTS added_ads SCHEMALESS;
DEFINE TABLE IF NOT EXISTS projects SCHEMALESS;
DEFINE INDEX IF NOT EXISTS projects_account ON projects FIELDS account_id;
DEFINE TABLE IF NOT EXISTS project_turns SCHEMALESS;
DEFINE TABLE IF NOT EXISTS project_cards SCHEMALESS;
DEFINE INDEX IF NOT EXISTS project_cards_status ON project_cards FIELDS project_id, status_id;
DEFINE TABLE IF NOT EXISTS project_views SCHEMALESS;
DEFINE INDEX IF NOT EXISTS project_views_person ON project_views
    FIELDS project_id, person_id UNIQUE;
DEFINE TABLE IF NOT EXISTS card_events SCHEMALESS;
DEFINE INDEX IF NOT EXISTS card_events_card ON card_events FIELDS card_id, created_at;
DEFINE INDEX IF NOT EXISTS project_cards_day ON project_cards FIELDS project_id, day;
DEFINE TABLE IF NOT EXISTS card_emails SCHEMALESS;
DEFINE INDEX IF NOT EXISTS card_emails_card ON card_emails FIELDS card_id, turn;
DEFINE INDEX IF NOT EXISTS card_emails_project ON card_emails FIELDS project_id;
DEFINE INDEX IF NOT EXISTS card_emails_address ON card_emails FIELDS account_id, address_key;
DEFINE INDEX IF NOT EXISTS card_emails_start ON card_emails FIELDS account_id, started_at;
DEFINE TABLE IF NOT EXISTS closed_addresses SCHEMALESS;
DEFINE TABLE IF NOT EXISTS email_turns SCHEMALESS;
DEFINE TABLE IF NOT EXISTS card_news SCHEMALESS;
DEFINE INDEX IF NOT EXISTS card_news_person ON card_news FIELDS person_id, created_at;
DEFINE INDEX IF NOT EXISTS card_news_card ON card_news FIELDS card_id;
DEFINE INDEX IF NOT EXISTS folders_share ON folders FIELDS share_token;
DEFINE TABLE IF NOT EXISTS board_answers SCHEMALESS;
DEFINE INDEX IF NOT EXISTS board_answers_folder ON board_answers FIELDS folder_id, created_at;
LET $old_folders = (SELECT VALUE <string>record::id(id) FROM folders
    WHERE deleted_at AND deleted_at < time::now() - 1d);
LET $old_bookmarks = (SELECT VALUE <string>record::id(id) FROM bookmarks
    WHERE (deleted_at AND deleted_at < time::now() - 1d) OR folder_id IN $old_folders);
DELETE board_answers WHERE bookmark_id IN $old_bookmarks;
DELETE $old_bookmarks.map(|$id| type::record('bookmarks', <uuid>$id));
DELETE $old_folders.map(|$id| type::record('folders', <uuid>$id));
DEFINE TABLE IF NOT EXISTS launch_visitors SCHEMALESS;
DEFINE INDEX IF NOT EXISTS launch_visitors_key ON launch_visitors FIELDS key;
DEFINE TABLE IF NOT EXISTS scrape_cache SCHEMALESS;
DEFINE INDEX IF NOT EXISTS scrape_cache_expiry ON scrape_cache FIELDS expires_at;
DEFINE TABLE IF NOT EXISTS inflight_locks SCHEMALESS;
