# Lexicon

This file is the project dictionary for STE and STE-C (rule C9.1).
Each word in it has one meaning in the whole project.
The STE checker reads the tables in this file.

Add a row when you use a new domain word.
A word in the "Technical nouns" table or the "Technical verbs" table overrides the words-to-avoid list of the standard.

## Technical nouns

| Word | Meaning |
|---|---|
| brand turn | One round of the ad list in which each brand shows 2 cards or fewer. The list mixes the first 200 cards in brand turns. |
| long press | A press on a button that a person keeps down until the button fills. It starts a destructive action. A short press opens a question. |
| tenant | A registered user account that holds an API key, rate limits, and usage records. |
| person | A human who logs in with an email and a password. |
| workspace | The private part of a tenant: its folders, its followed shops and its followed brands. |
| membership | The link between a person and a workspace. |
| owner | A person who sees the payment of a workspace. The first person of a workspace is its owner. |
| editor | A person who writes, plans and posts in a workspace, and does not see its payment. |
| move | The copy of a Zonehook workspace into kilat. `moves` keeps its numbers. |
| moved work | The part of a post that came from a Zonehook draft: its type, its parts and its files. |
| part | A group of pages. The browser loads the program of a part when a person opens one of its pages. |
| fixed post | A moved post that a person can read and copy, but not change in kilat. |
| session | The time between log in and log out. The API keeps the hash of its token. |
| team | The people who run kilat. Their emails are in `STAFF_EMAILS`. |
| catalog | The ads, shops and products that all workspaces read. One tenant owns them. |
| product type | One of the types in `product_types.tsv`, such as Coffee beans. kilat finds it in seven languages. |
| fit | The state of an ad that shows a product type of the brand, or that comes from a followed brand. |
| rival | A brand that sells the same product type. The setup offers it as a competitor. |
| opening | How an ad or a post starts: a price or a gift, a customer who talks, a question, or a number. The words are in `opening_words.tsv`. |
| buyer question | A question that people ask in public comments about a product. kilat counts the comments and links each one. |
| team | The people who can open the brands of one account: the owner and the persons that the owner invited. |
| invite | A link in an email that lets one person join a team. It works for 7 days, one time. |
| launch visitor | A person who left an email while sign-up was closed. kilat sends one email when sign-up opens, and then deletes the address. |
| site picture | A large picture that kilat finds on the website of a brand. kilat saves it as an own picture only when a post uses it. |
| yes | The answer of the owner or a guest that lets one planned post go out. It is for one text, one picture and one list of places. `yes_key` is the hash of these. |
| yes rule | The choice of the owner about who says yes: nobody, the team or the guest. With "guest", the posts of the owner wait too. |
| held post | A planned post that has no yes. It does not go out. |
| guest | A person with no account who says yes or no to the posts of one brand by email. |
| code | The secret part of a link in an email. The database keeps only its hash. |
| missed post | A held post whose time is over. A person chooses a new day. |
| own question | A question that a person types in "Questions". kilat looks for it on YouTube for credits. |
| setup | The steps that a new person takes from an address to three ideas. |
| voice | Two short lines about a brand: who buys from it and how its text sounds. The model writes them one time for each website. |
| left out | The words and topics that a brand never uses in a post. |
| subject | What a post is about when the brand has no products: one sentence, the price on the site and the pictures that the person added. |
| service | A brand with no known product type and no goods on its site, such as an app or an agency. |
| search topic | The product type and the country that kilat uses to find the first ads for a brand. |
| look | One read of a source for a word or a brand name. `looked_at` is the time of the last look that worked. |
| daily list | The searches that kilat starts each night. It comes from the products, the followed brands and the countries of all brands. |
| name topic | A search topic that has the name of a followed brand. kilat saves only the ads of this brand. |
| offer | One sentence that says what the brand sells and who buys it. |
| job | A unit of work that the queue tracks from creation to completion or failure. |
| carrier | A remote browser service endpoint that runs scrape requests. |
| profile | A browser fingerprint configuration that the scraper uses to avoid detection. |
| scrape | A single page-fetch operation that extracts content from a URL. |
| queue | The RabbitMQ queues that hold pending, delayed and dead jobs. |
| webhook | An HTTP callback that the system sends to a tenant URL when a job finishes. |
| proxy | A network relay that routes browser traffic through a different IP address. |
| selector | A CSS selector string that identifies which page elements to extract. |
| workflow | An ordered list of browser actions that run before extraction. |
| post | The words and the picture that a person puts on a social network. kilat writes the words for one product. |
| phone | One browser on a phone that gets a message when it is time to post. It belongs to one log in, and a log out removes it. |
| sender key | The key that shows a push service that a message comes from kilat. The API makes it one time and saves it in SurrealDB. |
| plan | The place and the time for one post. A person posts it at that time, and kilat reminds that person. |
| blog | The WordPress site of a workspace. kilat puts posts there by itself. |
| delivery | The tries to put one post on a blog, with the problem of the last try. |
| loss | The reason why no answer comes: the connection or the server. |
| band | The line above the menu that says that kilat waits for an answer. |
| claim | A sentence of a post that the facts of the shop do not show. The person must change it, prove it or remove it. |
| doubt | The reason why the price in a claim can be wrong: it changed, kilat could not read it, or the product is gone. |
| choices | The sizes, colors and materials that a shop has for one product. |
| extra color | A product with the name of a different product in the same shop. Lists show one row for all of them, with the number of versions. |
| proof | The answer that makes a claim true: a link, or the word of the owner for a sentence of the owner. |
| promise | A sentence about health or money. It needs a link, also when the owner wrote it. |
| first line | The bold words at the top of a post. |
| last line | The bold words at the end of a post. They tell the reader the next step. |
| reasons | Three sentences about an ad: how it starts, why people buy, and what it asks. |
| wish | One line that a person writes to say what must change in a post. The person sends it to kilat, or the owner sends it to the editor. |
| allowance | The number of posts that a workspace can still make in this month. |
| credit | The unit that a workspace pays for work with. A post costs 74 credits. A search costs none. |
| credit period | The time that the credits of a plan are for: 14 days for the trial. |
| credit use | The credits that one piece of work takes. kilat holds them at the start, and it gives them back when the work gives nothing. |
| offer | One plan with its price, its credits and its sizes. kilat has two: Starter and Pro. |
| subscription | The plan that a workspace pays for each month. The payment service holds it, and kilat has a copy. |
| checkout | The page of the payment service where a person writes the card number. |
| move | The change from one plan to the other plan. A move to Pro starts at once. A move to Starter starts at the next bill. |
| busy answer | A `503` answer with `Retry-After` from Cosmium. All scrape slots of the pod are full. The worker waits and tries again. |
| page pile | The rows of all pages that a list loaded, in page order. A new first page clears it. |
| page end | The status line under a list. When it comes into view, the list loads the next page. |
| circuit breaker | A fault-tolerance mechanism that stops requests to a failing carrier. |
| dedup | A short-lived lock in SurrealDB that coalesces duplicate in-flight requests for the same URL. |
| throttle | A per-domain rate limiter in worker memory that caps requests to one origin. |
| metrics | Counters that track jobs processed, failed, timed out, and cache performance. |
| cache | A SurrealDB table of recent scrape results with an expiry time, keyed by URL and parameters. |
| video ticket | One message from the video queue: the video id, and whether RabbitMQ sent it before. |
| delay queue | A RabbitMQ queue with a fixed message expiry that sends each job back to the job queue when the time ends. |
| rate window | A counter in memory that allows a set number of actions for each key in one minute. |
| usage | A per-tenant record of bytes transferred and requests made in a billing period. |
| collector | The code for one source site that builds a scrape job and reads products or ads from its result. |
| collection | One run of a collector for one query. |
| epoch | A Unix timestamp measured in seconds since 1970-01-01. |
| constant | A fixed value that does not change at runtime. |
| product | An item that a shop sells, with its price and sold count. |
| stock | The part of a product that says if a buyer can buy it now. A product with no size left is sold out. |
| size | One version of a product in a shop, with its own price and stock. |
| stock stop | The reason that a planned post waits: its product is sold out. A person selects the next step. |
| snapshot | The price, sold count and sales rank of a product, or the product count of a shop, at one time. |
| shop | An online store that a collector reads, such as a Shopify store, with its own products. |
| store | The SurrealDB connection that the repositories share. |
| sales rank | The place of a product in the best-seller order of its shop. Rank 1 sells the most. |
| place move | The change of the sales rank of a product in one week, or a new product with a high rank. |
| search text | The words of a row in small letters without accents. The search reads this text. |
| shop summary | A shop with its launch count, ranked count, product change and top products. |
| media store | The storage for images and videos: an S3 bucket in RustFS, or a local folder. |
| image key | The path of a copied image in the media store. |
| small picture | A copy of an image that is 640 pixels wide or less. The lists show it. kilat builds it when somebody asks for it the first time. |
| product age | The days from the launch date of a product to now. |
| launch count | The number of products of a shop with a launch date in the last 30 days. |
| meta page | The Facebook page that runs the Meta ads of a shop. kilat finds its page id from the Facebook link of the shop. |
| page id | The number of a Meta page. The Ad Library shows all active ads of a page by this number. |
| facebook handle | The first path part of the Facebook link of a shop, for example `drinkolipop`. |
| page search | A Meta ad search for all active ads of one page id, in the country of the shop. |
| stock return | The day a product came back after 3 or more days sold out, and the number of days it was sold out. |
| tiktok handle | The account name in the TikTok link of a shop, without the @, for example `drinkolipop`. |
| tiktok profile | The public numbers of a TikTok account on one day: followers, likes, videos, and the newest videos. |
| follower change | The change in followers between the first and the last TikTok profile in 84 days. |
| shop watch | The daily Meta ad search for one tracked shop. It is a page search if kilat knows the page id. Else it is a search by name and a search for the page id. It also reads the tiktok profile of the shop. |
| shop figures | The weekly ad counts, the weekly new products, and the price spread of a shop for the last 12 weeks. |
| ad week | The number of live ads and new ads of a shop in one week, from Monday. |
| launch week | The number of products of a shop with a launch date in one week, from Monday. |
| country count | The number of ads of a shop that target one country in the last 12 weeks. An ad counts once for each country. |
| price spread | The lowest, highest, and average price of the priced products of a shop. Gift cards do not count. |
| site stack | The theme, apps, ad pixels, and social links that kilat finds on the home page of a shop. |
| site trace | The raw signs that the shop script reads on a home page: script addresses, pixel keys, marks, links, and the theme. |
| stack sign | One row of `stack_signs.tsv`. It joins a script address, mark, pixel key, or app id to an app or pixel name. |
| pixel | A script of an ad network that counts the visitors of a shop, such as the Meta pixel. |
| pixel key | The app id and the configuration key names of one Shopify web pixel. kilat does not keep the values. |
| extension handle | The app name in the address of a Shopify app extension, without the version. |
| social link | A link from a shop home page to its page on a social network. |
| product change | The product count of a shop now, minus its first product count in the last 30 days. |
| country | A place where the buyers of a brand live, with a code of 2 letters such as US. |
| market | The countries that a workspace chooses, up to 3. The lists show the ads that run there. |
| version | One of the ads that share a source, a brand, a landing domain and a text. The list shows them as one card. |
| folder | A named list of bookmarks that a tenant makes. The screens call it a board. |
| board | The word for a folder on the screens. |
| added ad | An ad that a person adds from a screenshot or a link. Only its workspace can read it. |
| screenshot | A picture of a screen that a person makes on a phone or a computer. |
| idea | The word for a bookmark on the screens. |
| note | The text that a tenant writes on one bookmark. |
| project | A named board of cards with its own statuses and labels. |
| project card | One company or one issue in a project. It has a number that never changes. |
| smaller issue | An issue that is one step of a main card. It has its own number, person and day. |
| main card | A project card that has smaller issues. |
| card email | An email that kilat writes to the company of one card. Only a person sends it. |
| closed address | An email address whose owner said no. kilat writes no email to it for this account. |
| postal address | The street address of a brand. Each card email ends with it. |
| status type | The fixed meaning of a status: waiting, active, done or closed. |
| card event | One note or one change of a project card, with its person and its time. |
| label | A colored word that a person puts on a project card. |
| share link | A secret address that opens one folder for people without an account. |
| answer | A like or a comment that a visitor of a share link leaves on one bookmark. |
| stopped ad | An ad that the source no longer shows. The last day in the source is more than 3 days before our last check. |
| bookmark | A shop, an ad, or a product that a tenant saves in a folder. The same item is saved one time in each folder. |
| tracked shop | A shop that a tenant marks to collect every day. |
| niche | A product type that many products of a shop share, such as Serum. A shop has up to 3 niches. |
| shop age | The days from the first product launch of a shop to now. |
| product card | A short form of a product in a shop summary: title, price, image and sales rank. |
| connection | The API URL, the API key and the admin key that the dashboard keeps in the browser. |
| ad | A published advertisement that a tenant imports for analysis. |
| advertiser | A brand that runs ads. kilat groups the ads by the brand name. |
| letter | The parts that each email about posts has: the receiver, the brand and the stop link. |
| daily reader | A person who gets the daily email about posts. |
| carousel | The 2 to 6 pictures with words that one post shows in place of its one picture. |
| article | A page of 400 to 700 words for the website of a brand. kilat writes it from one post or one question. |
| card | One picture of a carousel: large words, small words, a color and maybe a photo. |
| batch | The one to five posts of one week that kilat writes one after the other. `post_batches` keeps the last one. |
| week idea | A post that kilat proposes, with the fact that it comes from. `hidden_ideas` keeps the ones that a person removed. |
| weekly posts | The one to four posts that kilat writes each Monday for a workspace. `weekly_posts` keeps the number, the places and the next Monday. |
| clean post | A post that a person planned or posted with no change of the words. |
| wish | The address of a new shop that a person wants to follow before the email is confirmed. |
| followed brand | A brand that a workspace follows by its name, because the catalog has no shop for it. |
| removed brand | A brand that the owner took out of the account. For 30 days, the owner can bring it back with all its posts. |
| landing domain | The domain of the landing page of an ad, with no `www.`. It links an ad to a shop. |
| days running | The days from the start date of an ad to now. A long-running ad usually sells. |
| technique | A reusable marketing method that the analysis finds in an ad. |
| script | The scene, narration, and caption text of one video. |
| job options | The priority, the retry limit, and the optional start time of a new job. |
| job query | The status filter, the limit, and the offset for a list of jobs. |
| job outcome | The end of a job for a webhook: a scrape result, or an error message. |
| proxy endpoint | The host, the port, and the password of the proxy server. |
| render | A paid task at the video service that turns a script into a video file. |
| late bill | A bill that the bank of the person refused. The plan stays open for `LATE_DAYS` after it. |
| scene | One picture with words for 3 to 12 seconds. A video of a post has 1 to 5 scenes. |
| video words | The sentences of the scenes and of the video file of one post, with the sentences that need a check. |
| video file | The MP4 file of the scenes of one post. It has a state: waiting, running, ready or failed. |
| draft | The fields of a record before the system saves it. |
| health | A status report that shows whether the service is alive and ready. |

## Technical verbs

| Word | Meaning |
|---|---|
| pay | Send the amount of a bill to the payment service. |
| scrape | Fetch a page, run selectors, and return the extracted content. |
| acquire | Take a lock. If another holder has it, return false. |
| release | Give a lock back, so that another holder can take it. |
| ack | Tell RabbitMQ that a worker finished a delivery, so RabbitMQ deletes it. |
| declare | Make a RabbitMQ queue with its arguments if it does not exist. |
| decode | Change percent-encoded text back to plain text. |
| publish | Send a message to a RabbitMQ queue and wait for the broker to confirm it. |
| take | Use one unit of a limit, or remove an item and return it. |
| enqueue | Add a job to the RabbitMQ job queue for later processing. |
| dequeue | Take the next job from the RabbitMQ job queue for processing. |
| retry | Move a failed or dead job back to the pending queue. |
| crawl | Discover links on a page and create one job per discovered URL. |
| rotate | Choose a different carrier or profile for the next attempt. |
| select | Choose one carrier, profile or item from a list by a rule, such as a weight or a geo match. |
| coalesce | Merge duplicate in-flight requests into one and share the result. |
| throttle | Delay or reject a request to stay within a per-domain rate limit. |
| validate | Check scraped content for signs of blocking or empty responses. |
| flush | Remove all entries from a cache or queue. |
| report | Return a status or metrics summary to the caller. |
| extract | Pull structured data from a page using selectors. |
| deliver | Send a webhook payload to a tenant endpoint. |
| detect | Identify a condition such as a CAPTCHA or a block page. |
| analyze | Find the marketing technique in an ad. |
| produce | Make a video from a product and a technique. |
| render | Turn a script into a video file. |
| fold | Write a text in small letters without accents, so that "Café" and "cafe" are equal. |
| import | Save products or ads that a tenant supplies. |
| claim | Take one pending video so that no other worker takes it. A redelivered video can also take a running video back. |
| complete | Mark a job as finished and store its result. |
| submit | Send a job or a render request to the service that runs it. |
| record | Add one usage row or one metric event to the totals. |
| regenerate | Replace a tenant API key with a new random key. |
| scroll | Move the browser view to an element or to the top of the page. |
| use | Read shared state in a Dioxus component through a hook. Dioxus hook names start with `use_`. |
| restore | Bring back a row that a person deleted. |
| post | Send a planned post to its place, such as a blog or a social account. |
| hold | Keep a planned post back until it gets a yes. |
| watch | Ask the API again and again until a state changes, then show the new state. |

## Approved abbreviations

| Word | Meaning |
|---|---|
| api | Application programming interface. |
| url | Uniform resource locator. |
| id | Identifier. |
| config | Configuration. |
| ctx | Context. |
| err | Error. |
| rpm | Requests per minute. |
| ttl | Time to live, in seconds. |
| ms | Milliseconds. |
| html | HyperText Markup Language. |
| css | Cascading Style Sheets. |
| http | HyperText Transfer Protocol. |
| json | JavaScript Object Notation. |
| pr | Pull request. |
| ci | Continuous integration. |

## Words to avoid

| Word | Use instead |
|---|---|
| client | Use `tenant` for a user account, `carrier` for a browser service, and the struct name for code. |
| handler | Name the function after the action it performs. |
| manager | Name the struct after what it manages, such as `ProfileRotator` or `ProxySelector`. |
| helper | Move the logic into the caller or give the function a verb name. |
| utils | Split into focused modules named after each function. |
| data | Use `request`, `response`, `payload`, or the domain noun. |
| info | Use `details`, `summary`, or the domain noun. |
