use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Category, Index, IndexStatus, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    if !User::query()
        .filter(User::email.eq("admin@theindex.fyi"))
        .exists()
        .await?
    {
        create!(User {
            name: "Admin",
            email: "admin@theindex.fyi",
            email_verified_at: laravel::now(),
            password: "changeme",
            is_admin: true,
        })
        .await?;
    }

    indexes().await
}

#[seeder]
pub async fn indexes() -> laravel::Result<()> {
    for entry in ENTRIES {
        if Index::query().filter(Index::slug.eq(entry.slug)).exists().await? {
            continue;
        }

        create!(Index {
            name: entry.name,
            slug: entry.slug,
            url: entry.url,
            description: entry.description,
            category: entry.category,
            accepts_submissions: entry.accepts_submissions,
            status: IndexStatus::Active,
        })
        .await?;
    }

    Ok(())
}

struct Entry {
    name: &'static str,
    slug: &'static str,
    url: &'static str,
    description: &'static str,
    category: Category,
    accepts_submissions: bool,
}

#[rustfmt::skip]
const ENTRIES: [Entry; 39] = [
    Entry { name: "ooh.directory", slug: "oohdirectory", url: "https://ooh.directory", description: "Yahoo-style taxonomy of 2,300+ blogs by topic", category: Category::CuratedDirectories, accepts_submissions: true },
    Entry { name: "Blogscroll", slug: "blogscroll", url: "https://blogscroll.com", description: "Open directory of personal sites maintained on GitHub", category: Category::CuratedDirectories, accepts_submissions: true },
    Entry { name: "Ye Olde Blogroll", slug: "ye-olde-blogroll", url: "https://blogroll.org", description: "Human-curated list of 1,000+ personal and independent blogs", category: Category::CuratedDirectories, accepts_submissions: true },
    Entry { name: "Blogroll Club", slug: "blogroll-club", url: "https://blogroll.club", description: "Home for everyone's blogrolls and post rolls", category: Category::CuratedDirectories, accepts_submissions: true },
    Entry { name: "Indieseek", slug: "indieseek", url: "https://indieseek.xyz", description: "Searchable human-curated indie web directory", category: Category::CuratedDirectories, accepts_submissions: true },
    Entry { name: "PersonalSit.es", slug: "personalsites", url: "https://personalsit.es", description: "Directory of personal sites submitted by their owners", category: Category::CuratedDirectories, accepts_submissions: true },
    Entry { name: "Blogosphere", slug: "blogosphere", url: "https://blogosphere.app", description: "Aggregates 1,000+ independent and personal blogs", category: Category::CuratedDirectories, accepts_submissions: true },
    Entry { name: "Blogs Are Back", slug: "blogs-are-back", url: "https://www.blogsareback.com/explore", description: "Hand-curated directory of indie blogs", category: Category::CuratedDirectories, accepts_submissions: true },
    Entry { name: "Minifeed", slug: "minifeed", url: "https://minifeed.net", description: "Small personal web feed aggregator", category: Category::CuratedDirectories, accepts_submissions: true },
    Entry { name: "Mataroa Collection", slug: "mataroa-collection", url: "https://collection.mataroa.blog", description: "Directory of blogs hosted on Mataroa", category: Category::CuratedDirectories, accepts_submissions: true },
    Entry { name: "Web Jamboree", slug: "web-jamboree", url: "https://www.webjamboree.net", description: "Directory of links to help navigate the web", category: Category::CuratedDirectories, accepts_submissions: true },
    Entry { name: "The Big List of Personal Websites", slug: "the-big-list-of-personal-websites", url: "http://biglist.terraaeon.com", description: "Flat list of personal sites", category: Category::CuratedDirectories, accepts_submissions: true },
    Entry { name: "HN Personal Websites", slug: "hn-personal-websites", url: "https://hnpwd.github.io", description: "Personal sites of Hacker News users", category: Category::CuratedDirectories, accepts_submissions: false },
    Entry { name: "blogs.hn", slug: "blogshn", url: "https://blogs.hn", description: "Tiny tech blog directory", category: Category::CuratedDirectories, accepts_submissions: true },
    Entry { name: "refined.blog", slug: "refinedblog", url: "https://refined.blog", description: "Personal software blogs with HN scores as quality signal, OPML export", category: Category::CuratedDirectories, accepts_submissions: false },
    Entry { name: "blogblog.es", slug: "blogbloges", url: "https://blogblog.es", description: "Blog directory for Spanish-language writers", category: Category::CuratedDirectories, accepts_submissions: true },
    Entry { name: "powRSS", slug: "powrss", url: "https://powrss.com", description: "Public RSS aggregator with shuffle and random features", category: Category::RssFeedAggregators, accepts_submissions: true },
    Entry { name: "feedle", slug: "feedle", url: "https://feedle.world", description: "Search engine for RSS feeds from blogs and podcasts", category: Category::RssFeedAggregators, accepts_submissions: true },
    Entry { name: "Scour", slug: "scour", url: "https://scour.ing", description: "Surfaces posts from feeds based on stated interests", category: Category::RssFeedAggregators, accepts_submissions: true },
    Entry { name: "RSS.Social", slug: "rsssocial", url: "https://rss.social", description: "RSS-based social discovery", category: Category::RssFeedAggregators, accepts_submissions: true },
    Entry { name: "indieblog.page", slug: "indieblogpage", url: "https://indieblog.page", description: "Random indie blog button; 4,900+ sites indexed", category: Category::RssFeedAggregators, accepts_submissions: true },
    Entry { name: "Search My Site", slug: "search-my-site", url: "https://searchmysite.net", description: "Search posts from 3,400+ independent sites", category: Category::SearchEngines, accepts_submissions: true },
    Entry { name: "Marginalia Search", slug: "marginalia-search", url: "https://marginalia-search.com", description: "Search engine for content-rich, non-commercial, lightweight sites", category: Category::SearchEngines, accepts_submissions: true },
    Entry { name: "Wiby", slug: "wiby", url: "https://wiby.me", description: "Search engine for older-style pages reminiscent of the early web", category: Category::SearchEngines, accepts_submissions: true },
    Entry { name: "Kagi Small Web", slug: "kagi-small-web", url: "https://kagi.com/smallweb", description: "Discovers personal blogs, indie YouTube channels, and webcomics", category: Category::SearchEngines, accepts_submissions: false },
    Entry { name: "blogsearch.io", slug: "blogsearchio", url: "https://blogsearch.io", description: "Blog-focused search engine", category: Category::SearchEngines, accepts_submissions: true },
    Entry { name: "Blog of the Day", slug: "blog-of-the-day", url: "https://blogofthe.day", description: "A different IndieWeb blog featured every day, with RSS feed", category: Category::RandomDiscovery, accepts_submissions: true },
    Entry { name: "The Forest", slug: "the-forest", url: "https://theforest.link", description: "Get lost on the web — random site discovery", category: Category::RandomDiscovery, accepts_submissions: true },
    Entry { name: "Read Something Interesting", slug: "read-something-interesting", url: "https://www.readsomethinginteresting.com", description: "Surfaces great writing from around the web", category: Category::RandomDiscovery, accepts_submissions: false },
    Entry { name: "512KB Club", slug: "512kb-club", url: "https://512kb.club", description: "Sites under 512 kilobytes", category: Category::ConstraintBasedClubs, accepts_submissions: true },
    Entry { name: "250KB Club", slug: "250kb-club", url: "https://250kb.club", description: "Sites under 250 kilobytes", category: Category::ConstraintBasedClubs, accepts_submissions: true },
    Entry { name: "1MB Club", slug: "1mb-club", url: "https://1mb.club", description: "Sites under 1 megabyte", category: Category::ConstraintBasedClubs, accepts_submissions: true },
    Entry { name: "no-js.club", slug: "no-jsclub", url: "https://no-js.club/members/", description: "Sites with no JavaScript", category: Category::ConstraintBasedClubs, accepts_submissions: true },
    Entry { name: "Dark Theme Club", slug: "dark-theme-club", url: "https://darktheme.club", description: "Sites using dark themes by default", category: Category::ConstraintBasedClubs, accepts_submissions: true },
    Entry { name: "IndieWeb Directory", slug: "indieweb-directory", url: "https://indieweb.org/directory", description: "The IndieWeb wiki's index of personal sites", category: Category::IndiewebInfrastructure, accepts_submissions: true },
    Entry { name: "omg.lol directory", slug: "omglol-directory", url: "https://home.omg.lol", description: "Directory of personal/IndieWeb sites via omg.lol", category: Category::IndiewebInfrastructure, accepts_submissions: true },
    Entry { name: "Now Now Now", slug: "now-now-now", url: "https://nownownow.com", description: "Directory of people with /now pages, by Derek Sivers", category: Category::IndiewebInfrastructure, accepts_submissions: true },
    Entry { name: "uses.tech", slug: "usestech", url: "https://uses.tech", description: "Directory of /uses pages", category: Category::IndiewebInfrastructure, accepts_submissions: true },
    Entry { name: "IndieWeb Webring", slug: "indieweb-webring", url: "https://xn--sr8hvo.ws", description: "Webring of IndieWeb community members", category: Category::IndiewebInfrastructure, accepts_submissions: true },
];
