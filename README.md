# kilat.app

Multi-tenant platform that collects sales and ads, finds marketing techniques, and makes video ads. Built in Rust.

The marketing flow has 3 steps:

1. **Collect.** Import products and ads as CSV or JSON. Each product import saves a snapshot of the price and the sold count.
2. **Analyze.** An LLM on OpenRouter finds the hook, the offer, the call to action, and the format of an ad.
3. **Produce.** The worker writes an Indonesian script and makes a vertical MP4 video with sound through BytePlus Seedance.

## Features

### Marketing

- **Sales history.** Shows the price and the sold count of a product over time.
- **Technique analysis.** Finds the marketing technique in an ad and saves it.
- **Video production.** Makes a 9:16 video from a product and a technique.
- **Cost control.** Limits the number of videos for each tenant in 24 hours.
- **Safe restart.** The worker saves the render task id. After a restart, it continues the same render and does not pay again.

### Scraping

- **Synchronous and asynchronous scraping.** Use long-poll or fire-and-forget mode.
- **Batch job submission.** Send up to 100 URLs per request.
- **RabbitMQ job queue.** Supports priorities from 0 to 10, delayed retries, scheduled jobs, and a dead-letter queue. RabbitMQ sends a job again if a worker stops before it acknowledges the job.
- **Multi-tenant.** Uses API key auth with per-tenant rate limits and concurrency limits.
- **Retry with diversification.** Rotates carrier and profile on each retry attempt.
- **Usage tracking.** Records per-tenant bandwidth and request counts.

## Prerequisites

- Rust 1.97.0. rustup installs this version from `rust-toolchain.toml`
- SurrealDB 4.1+
- RabbitMQ 4+
- [moon](https://moonrepo.dev) 2.3+
- Node.js 20+ and the Dioxus CLI (`dx`), for the UI only

## Configuration

```env
# Required
SURREAL_URL=ws://localhost:8000
SURREAL_PASS=root_password
API_ADMIN_KEY=sk_admin_your_secret_key
PROXY_PASS=shared_secret

# Optional (defaults shown)
SURREAL_NS=kilat
SURREAL_DB=main
SURREAL_USER=root
API_LISTEN=0.0.0.0:3002
AMQP_URL=amqp://kilat:kilat@localhost:5672/%2f
RABBITMQ_API_URL=http://kilat:kilat@localhost:15672
WORKER_CONCURRENCY=4

# Marketing analysis and video (optional, defaults shown)
OPENROUTER_API_KEY=
OPENROUTER_MODEL=deepseek/deepseek-chat
BRAND_READ_MONTHLY_LIMIT=1000
YOUTUBE_API_KEY=
QUESTION_DAILY_LIMIT=90
BYTEPLUS_API_KEY=
BYTEPLUS_MODEL=seedance-1-5-pro-251215
VIDEO_DAILY_LIMIT=10
POST_WRITER_OPEN=false
POST_MONTHLY_LIMIT=1000
POST_WORKSPACE_LIMIT=100
POST_CHANGE_LIMIT=10
VIDEO_MAKER_OPEN=false
VIDEO_FILE_DAILY_LIMIT=20
VIDEO_FILE_MONTHLY_LIMIT=200
FFMPEG_PATH=ffmpeg
VIDEO_DURATION_SECS=8
VIDEO_RESOLUTION=720p
VIDEO_CHECK_SECS=5

# Media storage for images and videos (optional, defaults shown)
S3_ENDPOINT=
S3_BUCKET=kilat-media
S3_REGION=us-east-1
S3_ACCESS_KEY=
S3_SECRET_KEY=
MEDIA_DIR=./media
```

If `OPENROUTER_API_KEY` is empty, the technique endpoint returns HTTP 503. If `OPENROUTER_API_KEY` or `BYTEPLUS_API_KEY` is empty, the worker does not start the video producer and writes a warning.

The setup of a new brand makes one paid model call. The call reads the public text of the shop and writes who buys there and how the brand sounds. `BRAND_READ_MONTHLY_LIMIT` is the maximum number of these calls in one month for the full server. After the limit, or without `OPENROUTER_API_KEY`, the setup continues without these two lines.

On "Your brand" a person also writes the words and topics that the brand leaves out, 20 at most. Each request for a new text has this list. When a new text still has one of the words, kilat asks the model one more time. The word can stay after that, and then the page of the post names it. The person can ask for that line again with no cost, or keep the word in this post.

A question of buyers or an ad with one of the words gives no idea. The name of the product, the question of a buyer and the own words of the person can have these words. A change of the list does not change a post.

If you set `S3_ENDPOINT`, the API and the worker keep images and videos in that S3 bucket. If `S3_ENDPOINT` is empty, they keep them in `MEDIA_DIR`. Use the same storage for the API and the worker. In Docker Compose, the two services share the `media` volume.

kilat can write the words of a post for a product of the shop. This function makes paid model calls, and it is off by default. Set `POST_WRITER_OPEN=true` together with `OPENROUTER_API_KEY` to open it. Without these two values, the screens show no "Create" page, no "Publish" page and no "Make my version" button.

A person can turn a finished post into the scenes of a video. The person changes the words, the photos and the order, and plays the video in the browser. This step makes no paid call. It is off by default. Set `VIDEO_MAKER_OPEN=true` on the API to show the "Make a video" button.

"Make my video" puts the scenes in a line in SurrealDB. The worker takes one video at a time and makes a vertical MP4 file with FFmpeg. Each scene shows one photo of the product with slow movement, and its words. The file has no sound. The worker tries a video 3 times, and then the page shows the problem.

A square or wide photo has a background with the color of its edge. The words are above the photo. A tall photo has the full height of the video, with a dark shade below the words. The last scene shows the color, the name and the address of the brand. The words are black or white, so that the contrast is 4.5 or more.

kilat also looks for the price of the product in the scenes and in the finished file. It reads the shop again before it makes a file, and before the person sends one. When the price changed, the page asks for a new sentence, and the person makes the video again.

This file makes no paid call and costs no credits. `VIDEO_FILE_DAILY_LIMIT` is the limit for each workspace in one day. `VIDEO_FILE_MONTHLY_LIMIT` is the limit for one month. A person needs a trial or a plan to make a new file.

Set `FFMPEG_PATH` when the worker cannot find FFmpeg. Without FFmpeg, the worker writes a warning, and the videos stay in the line. The Docker image of the worker contains FFmpeg and the fonts.

When the file is ready and the person did not open it in 30 seconds, kilat sends one email.

kilat can write 1 to 4 posts each Monday. A person starts and stops it on the page "Publish", and nothing goes out before the person plans it. The API writes them at 8:00 AM in the time zone of the person. When the credits or the ideas are not enough, kilat writes fewer posts and says why. `GET`, `PUT` and `DELETE /api/v1/plan/weekly` read, save and stop it.

When kilat writes no post on a Monday, the person gets one email with the reason and one button. The same reason does not send a second email in the next week. When the person leaves the team, the owner gets the posts and the emails.

A person plans a post on the "Publish" page and posts it from a phone. The API sends one reminder at the planned time, when `SMTP_URL` has a value and the person confirmed the email. Without a mail server, the post is at the top of Home, and the person can add it to a calendar. A person can also turn on reminders on a phone. Then the API sends the message to the phone at the planned time. It sends the email 10 minutes later, and only if the post still waits.

The API makes the key for these messages at its first start and saves it in SurrealDB. If you delete the table `sender_keys`, each person must turn on the reminders again.

| Variable | Use |
|---|---|
| `POST_MONTHLY_LIMIT` | The maximum number of new posts in one month for the full server. At 80% of this number, the API sends one email to each address in `STAFF_EMAILS`. |
| `POST_WORKSPACE_LIMIT` | The maximum number of new posts in one month for one workspace. A failed post does not count. |
| `POST_CHANGE_LIMIT` | The maximum number of changes that kilat makes to one post. |

The owner can invite people on "Your team". kilat sends a link that works for 7 days, one time. The new person makes and plans posts for all brands of the account, and does not see the payment. The plan sets the number of people, and an open invite counts as one person. The page needs a mail server and an open sign-up.

On "Your team" the owner also chooses who says yes before a post goes out. With "You", each planned post of an editor waits for a yes of the owner. A new text, a new picture or a new place asks again, and a new day does not.

The API sends the owner one email for all posts that wait, 10 minutes after the last one. It sends one more email 3 hours before the first post is due. The owner can also send a note to the editor. A post with no yes does not go out.

The owner can also add a person who says yes or no by email, with no account. One brand has 5 of these guests at most, and they do not count as people of the plan. The owner and each guest get the same email. The first answer counts, a yes or a note. The next person reads who answered first, and a guest does not see the words of a note.

The owner can also let each post wait for the yes of the guest. This includes the posts of the owner. kilat makes this choice when the owner adds the first guest to a team with no editor. Then only the guests get the email, and the owner gets the answer. The owner can plan one post with no yes. When the last guest stops the emails or leaves, the owner says yes to the posts that wait. The owner gets one email when the last guest stops.

The first answer counts. A second person can still send a note by email to the person who made the post. This note does not stop the post, and one person can send 3 notes for one post.

The link in the email opens `/yes?code=...`. The code opens only the posts that wait, and the database keeps only its hash. A link works for 60 days. It stops at once when the owner removes the guest. The link only opens the page, so a program that checks links cannot say yes.

kilat can look for the questions that buyers ask. It searches YouTube for a product of the brand, reads the public comments, and makes one paid model call for each search. The model only puts comments together. kilat counts the comments itself and links each one. This function is off without `YOUTUBE_API_KEY` or `OPENROUTER_API_KEY`, and then the screens do not show the tab "Questions".

`QUESTION_DAILY_LIMIT` is the maximum number of searches in one day for the full server. YouTube permits 100 searches each day for one key. Brands with the same product and country use the same search. Each night, kilat uses 70 of the 90 searches at most. The other 20 are for new brands.

A person can also type an own question. kilat looks for it on YouTube with the product type of the brand. A look takes `CREDITS_PER_LOOK` credits. The credits come back when kilat finds no question. An own question uses the same daily limit. One workspace can start 12 searches in one day. kilat does not read an own question again at night. It deletes the question after 30 days.

One source can stop while the others work. Write its name in `CLOSED_SOURCES` and restart the API. Then kilat starts no new read from this source, by hand or at night. The ads, products and posts that kilat has stay open. A search says that kilat cannot look on this source now. A read that started before the restart can still end.

kilat can save a message from Discord. A person connects a Discord account, and the menu of each message then shows "Add to kilat". Discord sends the message to `/api/v1/discord/calls`, and kilat checks the signature with `DISCORD_PUBLIC_KEY`. Then it saves the words, the link, the server, the channel and the time. It saves no name, no ID and no picture of the writer. It also hides the IDs in the words.

kilat reads no other message and sends nothing to Discord. The person copies the answer and pastes it there. Each person sees only the own list, and kilat makes no card and no email from it. It deletes the words after 30 days, or 10 minutes after the person deletes a request. When the person disconnects Discord or deletes the account, kilat deletes the full list. Without the three `DISCORD_` values, the board "Sales" shows no link to these pages.

kilat reads each subject again after 20 hours. It does this only for brands that a person opened in the last 14 days. It deletes a question when no search found it in the last 30 days.

kilat saves the words of one comment for each video, and never the name of the person who wrote it. It hides the words of a comment that has an `@` sign. When a new search does not find a question again, kilat asks YouTube if its comments still exist. It then removes the lost comments and corrects the count.

When a person cancels a plan, kilat asks for the reason. The person can cancel without an answer. kilat saves each reason in the table `plan_ends`, with the plan and the time.

One post makes two model calls. The first call writes the words. The second call compares each sentence with the facts of the shop. If the post copies the ad, kilat writes it again, up to 2 times. The model reads each ad one time. All workspaces then see the same reasons.

## Getting Started

```bash
# Start SurrealDB
moon run api:db-start

# Run API server (it creates the tables and indexes)
SURREAL_URL=ws://localhost:8000 SURREAL_PASS=root \
API_ADMIN_KEY=sk_admin_dev \
PROXY_PASS=dev_secret \
moon run api:dev

# Run worker (separate terminal)
SURREAL_URL=ws://localhost:8000 SURREAL_PASS=root \
PROXY_PASS=dev_secret \
moon run worker:dev
```

## API

### Request checks

The API checks each JSON request body with [zod-rs](https://github.com/maulanasdqn/zod-rs) before it reads the body. All handlers use the extractor `ValidJson`. If a rule fails, the API sends status 400 with a message that names the field.

A simple request type gets the derive `ZodSchema`, `#[zod(...)]` rules and the macro `add_request_schema!`. A type with an identifier, an enum or a field with a default gets a written schema and the macro `add_body_rules!`. The shared rule builders are in `apps/api/src/http/body_rules.rs`. The rules for types of `packages/core` are in `apps/api/src/http/domain_rules`.

The rules check only the shape of the body. The rules of the business stay in `packages/core/src/domain`, because the domain does not use web libraries.

### Public

```
GET  /api/v1/health
```

### Account (session cookie)

```
POST   /api/v1/account                      create an account and log in
GET    /api/v1/account                      read the person who is logged in
POST   /api/v1/account/session              log in
DELETE /api/v1/account/session              log out
POST   /api/v1/account/reset                send a link for a new password
POST   /api/v1/account/password             save a new password with the link
POST   /api/v1/account/confirmation         confirm the email with the link, and follow the shops that waited
POST   /api/v1/account/confirmation/email   send the confirmation link again
POST   /api/v1/account/email                correct an email that is not confirmed
```

### Authenticated (X-Api-Key header)

```
POST /api/v1/scrape              — synchronous scrape (long-poll)
POST /api/v1/jobs                — create async job
POST /api/v1/jobs/batch          — batch create jobs
GET  /api/v1/jobs                — list jobs (?status=completed&page=1&per_page=20)
GET  /api/v1/jobs/{id}           — get job + result
DELETE /api/v1/jobs/{id}         — cancel pending job
GET  /api/v1/usage               — monthly usage summary
```

### Marketing (X-Api-Key header)

```
POST /api/v1/products                 import products as JSON
POST /api/v1/products/csv             import products as CSV
GET  /api/v1/products                 list products, with sorts and a launch filter
GET  /api/v1/products/currencies      list the currencies of the products
GET  /api/v1/products/{id}            read one product, its last change and its ads
GET  /api/v1/products/{id}/history    list price and sold count over time
GET  /api/v1/shops                    list shops with launches, growth and top products
GET  /api/v1/shops/{id}               get one shop with the same summary
GET  /api/v1/shops/{id}/history       list the product count of a shop over time
GET  /api/v1/shops/{id}/products      list the products of a shop
PUT  /api/v1/shops/{id}/tracked       track a shop, so that the daily job collects it
DELETE /api/v1/shops/{id}/tracked     stop the daily collection of a shop
POST /api/v1/shops/tracked            follow a shop by its address
GET  /api/v1/shops/tracked/domains    list the tracked shop domains as text, one on each line
GET  /api/v1/search                   find shops, ads, advertisers, and products that match q
GET  /api/v1/shops/export             export up to 1000 shops as CSV, with the shop list filters
GET  /api/v1/ads/export               export up to 1000 ads as CSV, with the ad list filters
GET  /api/v1/advertisers/export       export up to 1000 advertisers as CSV
GET  /api/v1/products/export          export up to 1000 products as CSV
GET  /api/v1/countries                list the countries that a brand can choose
GET  /api/v1/languages                list the languages of an ad
GET  /api/v1/brand                    read the brand of the workspace and the step of its setup
PUT  /api/v1/brand                    save the brand
POST /api/v1/brand/site               fill the brand from a website, for example {"address":"yourshop.com"}
POST /api/v1/brand/told               fill the brand from a name and one sentence
GET  /api/v1/brand/types              list the product types that the catalog has
GET  /api/v1/brand/rivals             list up to 6 brands that sell the same product types
GET  /api/v1/brand/ads                list the ads that fit the brand, each with a reason
POST /api/v1/brand/hidden             hide an ad that does not fit, for example {"ad_id":"..."}
PUT  /api/v1/brand/countries          save up to 3 countries, for example {"countries":["US","DE"]}
PUT  /api/v1/brand/language           save the language of the posts, for example {"language":"de"}
GET  /api/v1/folders                  list the folders, with the number of bookmarks in each
POST /api/v1/folders                  make a folder, with a name of 1 to 60 characters
GET  /api/v1/folders/{id}             show one folder with its bookmarks and answers
DELETE /api/v1/folders/{id}           delete a folder and all its bookmarks
POST /api/v1/folders/{id}/restore     bring back a folder in the first day after the delete
PUT  /api/v1/folders/{id}/share       make a share link for a folder
DELETE /api/v1/folders/{id}/share     close the share link
GET  /api/v1/bookmarks                list each saved item and its folder
POST /api/v1/bookmarks                save an item in the folder of the last save
GET  /api/v1/folders/{id}/bookmarks   list the bookmarks in a folder
POST /api/v1/folders/{id}/bookmarks   save a shop, an ad, or a product in a folder
DELETE /api/v1/folders/{id}/bookmarks/{bookmark_id}  remove a bookmark from a folder
POST /api/v1/folders/{id}/bookmarks/{bookmark_id}/restore  bring back a bookmark in the first day
PUT  /api/v1/folders/{id}/bookmarks/{bookmark_id}/note  write or remove the note of a bookmark
GET  /api/v1/posts                    list the posts of the workspace. The posts that need an action are first
POST /api/v1/posts                    write a post from an ad, or from the words of a person
GET  /api/v1/posts/allowance          show how many posts are left this month
GET  /api/v1/posts/products           list the products of the own shop
POST /api/v1/posts/pictures           save a picture for a post (JPG, PNG or WebP)
GET  /api/v1/posts/{id}               show one post
PUT  /api/v1/posts/{id}/words         save the words that a person changed
POST /api/v1/posts/{id}/changes       let kilat change the words: shorter, longer, a new first line, a wish, or a new post
POST /api/v1/posts/{id}/before        go back to the words before the last change
POST /api/v1/posts/{id}/claims        change, prove or remove a sentence that the shop does not say
POST /api/v1/posts/{id}/used          save that the person used the post
GET  /api/v1/posts/{id}/video         read the scenes of the video of a post
PUT  /api/v1/posts/{id}/video         save the scenes
POST /api/v1/posts/{id}/video/file    make the MP4 file from the scenes
GET  /api/v1/posts/{id}/video/file    play or download the MP4 file
GET  /api/v1/posts/{id}/video/state   read the state of the MP4 file
GET  /api/v1/posts/videos             list the new video files that nobody opened
GET  /api/v1/ads/{id}/reasons         read why an ad can work
GET  /api/v1/shared/{token}           show a shared folder, without an account
POST /api/v1/shared/{token}/likes     like a bookmark, or remove the like
POST /api/v1/shared/{token}/comments  write a comment on a bookmark
POST /api/v1/ads                      import ads as JSON
POST /api/v1/ads/csv                  import ads as CSV
GET  /api/v1/ads                      list ads, last collected first
GET  /api/v1/ads/{id}                 read one ad and its technique
GET  /api/v1/ads/{id}/versions        list the versions of one ad
GET  /api/v1/advertisers              list brands with their ad count and longest running ad
GET  /api/v1/brands/followed          list the brands that the workspace follows
POST /api/v1/brands/followed          follow a brand by its name
DELETE /api/v1/brands/followed        stop to follow a brand, with the name in brand
POST /api/v1/ads/{id}/technique       find the technique in an ad
GET  /api/v1/techniques               list techniques
POST /api/v1/videos                   make a video from a product and a technique
GET  /api/v1/videos                   list videos
GET  /api/v1/videos/{id}              get the status and script
GET  /api/v1/videos/{id}/file         download the MP4 file
GET  /api/v1/media/{key}              read a stored image, with no key
POST /api/v1/media/mirror             copy images to the media storage
```

`GET /api/v1/products` and `GET /api/v1/ads` return pages. The answer is a `PaginatorResponse` of [paginator-rs](https://github.com/maulanasdqn/paginator-rs), with the shape `{"data": [...], "meta": {"page", "per_page", "total", "total_pages", "has_next", "has_prev"}}`. The headers `X-Total-Count`, `X-Total-Pages`, `X-Current-Page` and `X-Per-Page` repeat these numbers. The UI reads the same `PaginatorResponse` type, so the API and the UI share one page shape. They accept these query parameters:

- `page`: the page number, from 1. The default is 1.
- `per_page`: the rows on each page, from 1 to 100. The default is 25.
- `source`: only the rows from one source, for example `lazada` or `meta_ads`.
- `q`: only the rows that contain this text. The search does not use case. For products, it reads the title. For ads, it reads the title, the brand and the text.

`GET /api/v1/products` also accepts these query parameters:

- `sort`: `sold` (the default) is the highest sold count first. `newest` is the newest launch date first. `price_high` and `price_low` sort by price.
- `country`: up to 3 country codes, for example `US,DE`. Without `ID`, the list leaves out Tokopedia and Lazada.
- `for_brand`: with `true`, only the products that fit the brand of the person. The products of followed shops come first. Then come products of the same type, and products of shops that sell this type.
- `launched_within_days`: only the products with a launch date in this number of days.
- `currency`: only the products with this currency, for example `USD`. A price sort without it keeps each currency together.

The lists leave out free gifts and gift cards.

`GET /api/v1/products/{id}` adds these fields to the product:

- `old_price`: the last different price, and the last day that kilat read it.
- `recent_sales`: the sold count now, minus the first sold count in the last 30 days. It is empty until kilat has two different counts.
- `shop_product_count`: the products of the shop, if kilat collected that shop.
- `ad_count` and `longest_ad_days`: the ads that lead to this product, and the days of the longest one.

Each product has the extra field `age_days`. It is the days from the launch date to now, or `null` if kilat has no launch date.

`GET /api/v1/ads` also accepts these query parameters:

- `sort`: `recent` (the default) is the last collected first. `running` is the oldest start date first, so the longest running ads come first. `newest` is the newest start date first.
- `media`: `all` (the default), `video`, or `image`.
- `domain`: only the ads with a landing page on this domain, for example `glow.com`. Do not write `www.`.
- `product`: only the ads that lead to the product with this ID.
- `country`: only the ads that a collection found in one of these countries, for example `US,DE`. Send up to 3 codes. `GET /api/v1/search` accepts the same parameter.

The list shows one row for one ad. Ads with the same source, brand, landing domain and text are versions of one ad. When an ad has no text, kilat compares the picture.

Each ad has these extra fields:

- `version_count`: the versions of this ad. `live_count` is the versions that kilat saw in the last 24 hours.
- `image_url`, `platforms`, `call_to_action` and `started_at` come from the Meta Ad Library. Google ads have `image_url` and `started_at`.
- `countries`: the countries where a collection found the ad. An imported ad has no country until the import sends one.
- `landing_domain`: the domain of the landing page, with no `www.`.
- `days_running`: the days from the first `started_at` of the versions to `last_seen_at`. An ad that ended does not get older.
- `days_since_found`: the days from the day that kilat found the ad to now. The filter `min_days` uses this day when the source gives no first day.
- `last_seen_at`: the last time that a collection found the ad.
- `days_since_seen`: the days from `last_seen_at` to now.
- `shop_id`: the shop with the same domain as `landing_domain`, if kilat collected that shop.

### Ads that fit a brand

A new person gives one website address, or a name and one sentence. `POST /api/v1/brand/site` reads the website in at most 40 seconds. It finds the name, the text, the language, the country and the product types. It also finds the logo and the colors.

kilat does not save the shop in the catalog. When the catalog already has the shop, kilat does not open the website. A workspace can read 8 websites. kilat refuses an address that points to a private network.

kilat compares the type of product, not one word. `packages/core/src/domain/product_types.tsv` holds one type in each row, with its phrases in seven languages. A coffee brand gets ads for coffee beans, and it does not get a bean bag chair. The API saves the types with each new ad.

Increase `TYPES_VERSION` when you change the file. The API then finds the types of old ads again when it starts. A person can also write a type that the file does not have.

`GET /api/v1/brand/ads` gives followed brands first, then the countries of the brand, then the longest running ads. The first 10 rows have at most 2 ads from one brand. The list leaves out the ads of the brand itself, hidden ads, and ads without a picture and text. Each row has a `reason`: `follows` or `sells`.

`GET /api/v1/advertisers` groups the ads by brand. It accepts `page`, `per_page`, `q`, `country`, `followed` and `sort`. With `followed=true` it gives only the brands that the workspace follows, and with `followed=false` only the other brands. The sort is `ads` (the default, the most ads first), `running` (the longest running ad first), or `recent` (the last collected first). Each row has `ad_count`, `video_count`, `longest_days`, `landing_domain` and `shop_id`.

A shop summary from `GET /api/v1/shops` also has `ad_count`: the ads with a landing page on the shop domain.

`GET /api/v1/shops` returns pages with the same shape and the `page`, `per_page` and `q` parameters. The search reads the shop name and the domain. It also accepts these parameters:

- `country`: only the shops from one country, for example `US`.
- `sort`: `recent` (the default) is the last collection first. `products` is the most products first. `launches` is the most products launched in the last 30 days first. `growth` is the largest change in product count in the last 30 days first. `ads` is the most ads first. `newest` is the youngest shop first.
- `niche`: only the shops with this niche, for example `Serum`.
- `for_brand`: with `true`, only the shops that sell the product types of the brand. Without a product type, the list has all shops.
- `sells`: only the shops that sell this product type, for example `Coffee beans`.
- `opened_within_days`: only the shops with a first product launch in this number of days.
- `tracked`: `true` gives only the tracked shops.

A person can follow a shop that kilat knows at once. For a new address, `POST /api/v1/shops/tracked` answers with status 202 and `waiting_for`. A new address needs a confirmed email, because kilat then opens that shop. kilat saves the address as a wish for 7 days. When the person confirms the email, kilat reads the shops of the wishes, and then follows them. The answer of `POST /api/v1/account/confirmation` names them in `followed` and `waiting`.

`GET /api/v1/shops/waiting` lists the wishes. The `state` is `email`, `reading` or `failed`. `DELETE /api/v1/shops/waiting?domain=shop.example` removes one.

Each shop in the answer has these summary fields:

- `ad_count`: the ads that lead to the shop. It is empty when kilat has no ad of the shop.
- `launch_count`: the products with a launch date in the last 30 days.
- `ranked_count`: the products with a best-seller rank.
- `product_change`: the product count now, minus the first product count in the last 30 days. It is empty until kilat has a count that is at least one day older.
- `niches`: up to 3 product types that the most products of the shop use.
- `age_days`: the age of the oldest product that kilat read. It is empty when kilat read 250 products, because older products can exist.
- `is_tracked`: `true` if the daily job collects the shop.
- `top_products`: the first 4 products in best-seller order. Products with no rank come after them, newest first.

`GET /api/v1/shops/{id}/products` accepts `page`, `per_page`, `q` and `sort`. The sort is `rank` (the default), `newest`, `price_high` or `price_low`.

One import has 1 to 500 rows. The CSV columns have the same names as the JSON fields:

- Products: `source`, `source_url`, `title`, `price`, `currency`, `sold_count`, `rating`, `shop_name`, `image_url`, `description`
- Ads: `source`, `source_url`, `title`, `brand`, `body`, `landing_url`, `video_url`, `industry`, `objective`, `like_count`, `click_rate`

`click_rate` is a percentage from 0 to 100. If you import the same `source_url` again, the row changes and the product gets a new snapshot.

The analysis needs `OPENROUTER_API_KEY`. Video production needs `OPENROUTER_API_KEY` and `BYTEPLUS_API_KEY`.

CAUTION: Set `VIDEO_DAILY_LIMIT` before you share an API key. Each video is a paid render.

### Collect from sites

`POST /api/v1/collect` starts a search of one source and answers with status 202. The worker reads the page and saves the rows, also when the caller goes away. `GET /api/v1/collect` with the same source, query and country shows the state and the number of rows.

A customer starts a search with `POST /api/v1/searches`. The search starts before the jobs of the daily list. A source that does not open gets a new try after 10 minutes, up to 4 tries. The next daily list looks one more time for a search that failed.

```sh
curl -X POST https://api.kilat.app/api/v1/collect \
  -H "X-Api-Key: $KEY" -H "Content-Type: application/json" \
  -d '{"source":"meta_ads","query":"skincare","country":"US"}'
```

`meta_ads` and `google_ads` need `country`, one code from `GET /api/v1/countries`. kilat saves it with each ad. An ad that runs in two countries stays one ad with two countries. The other sources do not read `country`.

`POST /api/v1/collect/brands` starts the next part of the daily list and answers with `started` and `left`. The list comes from the brands of the customers: their product types, the brands that they follow, and their countries. `GET /api/v1/brand/week` shows the new ads of the last 7 days and the time of the last look.

You can add your own lines to `targets` in `deploy/k8s/collect-cron.yaml`. A line has the source, a colon, the country, and the query, for example `meta_ads:US skincare`.

| Source | Query | Saves | Data |
|---|---|---|---|
| `meta_ads` | A keyword | Ads | Brand, ad text, landing URL, video URL, page category. Active ads in one country, first 30 results. |
| `google_ads` | An advertiser domain, for example `skintific.com` | Ads | Advertiser, image URL in `body`, domain in `landing_url`. One country. |
| `tokopedia` | A keyword | Products | Title, price, sold count, rating, shop, image. First 60 results. |
| `lazada` | A keyword | Products | Title, price, sold count, image. First 40 results. |
| `shopify` | A Shopify store domain, for example `allbirds.com` | A shop and its products | Shop name, currency, country, product count. Up to 250 products with price, image, launch date and best-seller rank. |

Each new collection of the same product adds a snapshot, so `GET /api/v1/products/{id}/history` shows the change in price, sold count and best-seller rank. Each collection of a shop also adds a shop snapshot with the product count.

A Shopify store does not show a sold count. The best-seller rank comes from the order of the store page `/collections/all?sort_by=best-selling`. The collector reads the public `/meta.json` and `/products.json` files of the store. A store that hides these files gives status 422.

Prices are in the minor unit of the currency. For example, `9850` in `USD` is $98.50. Prices in `IDR`, `JPY`, `KRW`, `VND`, `CLP` and `ISK` have no minor unit.

A blocked or changed page gives status 422 with the `job_id` and the reason.

The platform does not collect from Shopee or from TikTok Creative Center. Shopee sends the browser to a traffic check page. The home DNS blocks `ads.tiktok.com`. The terms of these sites, and of the 5 sources above, can forbid automated collection.

### Admin (X-Api-Key: admin key)

```
GET  /api/v1/admin/tenants
POST /api/v1/admin/tenants
PATCH /api/v1/admin/tenants/{id}
POST /api/v1/admin/tenants/{id}/regenerate-key
GET  /api/v1/admin/queue/stats
POST /api/v1/admin/queue/retry-dead
GET  /api/v1/admin/carriers
```

### Example: Make a Video

```bash
# 1. Import products from a CSV file
curl -X POST http://localhost:3002/api/v1/products/csv \
  -H "X-Api-Key: sk_your_api_key" \
  -H "Content-Type: text/csv" \
  --data-binary @products.csv

# 2. Import an ad as JSON
curl -X POST http://localhost:3002/api/v1/ads \
  -H "X-Api-Key: sk_your_api_key" \
  -H "Content-Type: application/json" \
  -d '[{"source": "manual", "source_url": "https://example.com/ad/1", "title": "Flash sale"}]'

# 3. Find the technique in the ad
curl -X POST http://localhost:3002/api/v1/ads/{ad_id}/technique \
  -H "X-Api-Key: sk_your_api_key"

# 4. Make the video
curl -X POST http://localhost:3002/api/v1/videos \
  -H "X-Api-Key: sk_your_api_key" \
  -H "Content-Type: application/json" \
  -d '{"product_id": "{product_id}", "technique_id": "{technique_id}"}'

# 5. Poll until the status is completed or failed, then download the file
curl http://localhost:3002/api/v1/videos/{video_id} \
  -H "X-Api-Key: sk_your_api_key"
curl -o video.mp4 http://localhost:3002/api/v1/videos/{video_id}/file \
  -H "X-Api-Key: sk_your_api_key"
```

A video has one of 4 statuses: `pending`, `running`, `completed`, or `failed`. If the status is `failed`, the `error` field gives the reason.

### Example: Synchronous Scrape

```bash
curl -X POST http://localhost:3002/api/v1/scrape \
  -H "X-Api-Key: sk_your_api_key" \
  -H "Content-Type: application/json" \
  -d '{
    "url": "https://example.com",
    "extract": [".title", ".content"],
    "screenshot": true
  }'
```

### Example: Async Job

```bash
# Submit
curl -X POST http://localhost:3002/api/v1/jobs \
  -H "X-Api-Key: sk_your_api_key" \
  -H "Content-Type: application/json" \
  -d '{"url": "https://example.com", "extract": [".title"]}'

# Poll
curl http://localhost:3002/api/v1/jobs/{job_id} \
  -H "X-Api-Key: sk_your_api_key"
```

## Object Storage

RustFS gives S3-compatible object storage. It runs in Docker on the vivobook host, because the cluster nodes have small disks.

- The S3 API listens on `10.77.0.1:9000`, the cluster bridge. It does not listen on the LAN or the internet.
- The console listens on `127.0.0.1:9001` on the host.
- The data is in `~/rustfs/data` on the host. The keys are in `~/rustfs/secrets`.
- Pods use the Service `rustfs.kilat.svc:9000` and the Secret `rustfs-credentials`. The Secret holds `S3_ENDPOINT`, `S3_BUCKET`, `S3_REGION`, `S3_ACCESS_KEY` and `S3_SECRET_KEY`.
- The bucket `kilat-media` exists. Use path-style addressing in S3 clients.

The API and the worker use the bucket for media:

- `videos/<video id>.mp4` holds each finished video.
- `images/<sha256 of the source link>` holds a copy of each ad and product image.

After each collection, the API copies up to 200 new images in the background. To copy more, run `POST /api/v1/media/mirror?limit=1000`. Each ad and product then has `image_key`, and the UI loads the image from `GET /api/v1/media/{image_key}`. If a copy fails, `image_key` is an empty string, and the UI uses the source link. If a source gives a new image link, kilat clears `image_key` and copies the image again.

To start RustFS again on the host, run `deploy/rustfs/run.sh`. The script keeps the keys that exist.

To open the console, run `ssh -L 9001:127.0.0.1:9001 vivobook`. Then open `http://127.0.0.1:9001`.

## Dashboard

The dashboard at `kilat.app` reads the live API. It has no sample data.

Each person logs in with an email and a password. A person gets one workspace at sign-up. The folders, the followed shops and the followed brands of a workspace are private. A workspace follows at most 20 shops and brands together. All workspaces read the same ads, shops and products from the catalog tenant.

The browser holds one session cookie. A script cannot read the cookie. The browser never gets an API key.

Set these variables on the API:

| Variable | Use |
|---|---|
| `CATALOG_API_KEY` | The API key of the catalog tenant. Without it, people with an account see no ads. |
| `STAFF_EMAILS` | The emails of the kilat team, with a comma between them. These people use the workspace of the catalog tenant and open the team pages. |
| `SIGN_UP_OPEN` | `true` lets new people make an account. The default is `false`. |
| `LAUNCH_LIST_OPEN` | `true` saves the emails of visitors while `SIGN_UP_OPEN` is `false`. The default is `false`. When you set `SIGN_UP_OPEN` to `true` and `SMTP_URL` works, kilat sends one email to each address and then deletes it. |
| `SHARE_OPEN` | `true` lets people share a folder with a link. The default is `false`. The value `false` also closes each link that people made before. |
| `PLANS_OPEN` | `true` gives each workspace a trial, a plan and credits. The default is `false`. Then a workspace has the monthly number of posts from `POST_WORKSPACE_LIMIT`. |
| `CREDITS_PER_POST` | The credits for one post. The default is 74. |
| `CREDITS_PER_VIDEO` | The credits for one video. The default is 297. |
| `CREDITS_PER_CAROUSEL` | The credits for one carousel. The default is 74. |
| `CREDITS_PER_ARTICLE` | The credits for one article. There is no default. While it is empty, kilat writes no articles and shows no button for them. |
| `CREDITS_PER_EMAIL` | The credits for each email to a company, the first one and the 2 follow-ups. There is no default. While it is empty, kilat writes no emails to companies and shows no button for them. |
| `CREDITS_PER_LOOK` | The credits for a question that a person types in "Questions". The default is 12. |
| `TRIAL_DAYS` | The days of the trial. The default is 14. The trial of a workspace starts when a person opens kilat for the first time. |
| `TRIAL_CREDITS` | The credits of the trial. The default is 500. |
| `TRIAL_SHOPS` | The number of competitors that a workspace can follow in the trial. The default is 5. |
| `ADS_AFTER_PLAN` | `true` lets a person look at ads after the trial or the plan ended. This is the default. `false` closes the ads, products, shops and searches. Then Home shows only the number of new ads, and own posts and saved ads stay open. |
| `PAYMENTS` | `closed` hides the plans from a workspace, and nobody can pay. This is the default. `fake` opens a plan without a payment, for tests on your computer only. `stripe` uses Stripe. |
| `STRIPE_KEY` | The secret key of Stripe. The API stops at the start when this is a live key and `PAYMENTS_LIVE` is not `true`. |
| `STRIPE_HOOK_SECRET` | The secret of the webhook. Stripe signs each event with it. |
| `STRIPE_PRICE_STARTER`, `STRIPE_PRICE_PRO` | The ids of the two monthly prices in Stripe. |
| `STRIPE_TAX` | `true` lets Stripe add the tax. The default is `false`. |
| `LATE_DAYS` | The days that a plan stays open after a bank refused the payment. The default is 7. |
| `PAYMENTS_LIVE` | `true` accepts a live key of Stripe. The default is `false`. |
| `STARTER_CENTS`, `STARTER_CREDITS`, `STARTER_SHOPS`, `STARTER_CHANNELS`, `STARTER_PEOPLE`, `STARTER_BRANDS` | The price in cents, the credits and the sizes of Starter. The defaults are 4900, 2000, 5, 5, 3 and 1. The price must be the same as in Stripe. |
| `PRO_CENTS`, `PRO_CREDITS`, `PRO_SHOPS`, `PRO_CHANNELS`, `PRO_PEOPLE`, `PRO_BRANDS` | The same for Pro. The defaults are 9900, 5000, 20, 8, 10 and 1. |
| `SITE_URL` | The address in the links that the API sends. The default is `http://localhost:8080`. |
| `SUPPORT_EMAIL` | The address for "Something is missing" on the page after the move from Zonehook. An empty value hides the link. |
| `BLOG_KEY` | 32 random bytes in base64. The key locks the app passwords of the WordPress sites and the secrets of the code apps. Keep it in a secret. An empty value hides WordPress and the code at log in. |
| `BLOG_LOCAL` | `true` accepts a WordPress, and pictures of a website, on your own computer over `http`. The default is `false`. Never set it in production. |
| `CLOSED_SOURCES` | The sources that kilat does not read now, with a comma between them. The names are `meta`, `google`, `tiktok`, `shopify`, `tokopedia` and `lazada`. The default is empty, and all sources are open. |
| `DISCORD_APP_ID`, `DISCORD_CLIENT_SECRET`, `DISCORD_PUBLIC_KEY` | The three values of the Discord app. Keep the second one in a secret. An empty value hides "Requests from Discord". |
| `DISCORD_PAGE_URL`, `DISCORD_API_URL` | The login page and the API of Discord. Change them only for tests with a fake Discord. |
| `SMTP_URL` | The mail server, for example `smtps://user:password@mail.example.com:465`. Keep it in a secret. |
| `MAIL_FROM` | The sender of the emails, for example `kilat <hello@example.com>`. Set it together with `SMTP_URL`. |
| `MAIL_DIR` | The folder for the emails when `SMTP_URL` is empty. The default is `./mail`. |

Stripe tries a refused bill again only when you set the rule in its dashboard:

1. Open Billing, then Revenue recovery, then Retries.
2. Switch off Smart Retries, because Stripe accepts your own rule only without it.
3. Set two tries. The first one is 3 days after the refusal. The second one is 4 days after the first try.
4. Set the status of the subscription after the last try to canceled.

kilat sends its own two emails about a refused bill. Switch off the emails of Stripe about it. When a person cancels a plan with an open bill, kilat stops the plan at once and then voids the bill. The person does not pay it.

kilat also sends one email about 3 days before a trial ends. It needs a mail server and open payments. A person can stop it in Settings or with the link in the email.

The UI server reads these variables. All of them are optional, and in the cluster they come from the same `kilat-config` as on the API:

| Variable | Use |
|---|---|
| `API_URL` | The address of the API inside the cluster, for example `http://kilat-api:3002`. With it, the UI server sends the first ads with the page. Without it, the browser loads them. |
| `POST_WRITER_OPEN` | `true` shows the words about posts on the landing page. Use the same value as on the API. |
| `SIGN_UP_OPEN` | `true` shows the sign-up form. The default is `false`, and the pages then say "New accounts open soon". Use the same value as on the API. |
| `LAUNCH_LIST_OPEN` | `true` shows the field "Your email" and the button "Tell me when it opens" while sign-up is closed. The default is `false`. Use the same value as on the API. |
| `SITE_URL` | The address of the picture that a chat shows for a link. The default is `https://kilat.app`. |
| `SUPPORT_EMAIL` | The address behind "Questions" on the landing page. An empty value hides the link. |
| `PLANS_OPEN`, `PAYMENTS` | The landing page shows the prices when `PLANS_OPEN` is `true` and `PAYMENTS` is `fake` or `stripe`. |
| `TRIAL_DAYS`, `CREDITS_PER_POST` and the variables of Starter and Pro | The numbers in the block with the prices. The UI server has no defaults for them. When one is missing, the page shows no prices. |

CAUTION: Do not set `SIGN_UP_OPEN` to `true` on a public server before `SMTP_URL` works. Without a mail server, nobody can confirm an email or set a new password.

A team member confirms the email first. The Collect, Playground, Jobs, Tenants and Metrics pages then open.

| Page | Content |
|---|---|
| Overview | The counts, the top sellers and the recent jobs. |
| Collect | Starts `POST /api/v1/collect` for one source and shows the state and the number of rows. |
| Products | The collected products in pages of 25, a source filter, a search and the snapshot history of each product. |
| Ads | The collected ads in pages of 25, a source filter, a search and links to the ad, the landing page and the video. |
| Jobs | The jobs of the tenant in pages of 25, a status filter, and the result and the raw HTML of each job. |
| Playground | Runs `POST /api/v1/scrape` for one URL and shows the raw result, the raw HTML and the screenshot. You can search the raw HTML. |
| Tenants | The tenants and their keys, and the number of launch visitors for each source. You can create a tenant. For the team. |
| Metrics | The queue and the cache. For the team. |

## Project Structure

This repository is a [moon](https://moonrepo.dev) monorepo and a Cargo workspace.

```
kilat.app/
├── .moon/                    Workspace settings and shared Rust tasks
├── moon.yml                  Repository tasks (Docker, STE, start)
├── apps/
│   ├── api/                  HTTP API, the presentation layer
│   ├── worker/               Scrape jobs and video production
│   └── ui/                   Dioxus dashboard
└── packages/
    ├── core/                 Clean architecture layers: domain, application, infrastructure, adapter
    ├── sources/              CSV import and row checks
    ├── insights/             Technique analysis and script writer
    └── video/                Video producer and Seedance client
```

## Tasks

Use `moon run <project>:<task>`. Omit the project name to run the task in each project.

| Command | Result |
|---|---|
| `moon run :check` | Compiles each project without a binary. |
| `moon run :fmt` | Formats each project. |
| `moon run :lint` | Runs clippy in each project. |
| `moon run :test` | Runs the tests in each project. |
| `moon run :build` | Builds each project. |
| `moon run :build-release` | Builds each project in release mode. |
| `moon run api:dev` | Starts the API server. |
| `moon run worker:dev` | Starts the worker. |
| `moon run ui:dev` | Builds the styles and starts the UI. |
| `moon run api:db-start` | Starts a SurrealDB server in memory on port 8000. |
| `moon run workspace:docker-up` | Starts the Docker Compose services. |
| `moon run workspace:ste` | Runs the STE checks. |
| `moon ci` | Runs the CI tasks for the changed projects. |

The GitHub Actions workflow is disabled. Run the checks on your computer before you merge.

## License

MIT
