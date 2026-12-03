use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::Click;

/// Entries added within this many days get a "new" label on the public site.
pub const NEW_FOR_DAYS: i64 = 30;

/// ISO 639-1 codes offered for an entry's language. A missing language means English.
pub const LANGUAGES: [(&str, &str); 25] = [
    ("ar", "Arabic"),
    ("zh", "Chinese"),
    ("cs", "Czech"),
    ("nl", "Dutch"),
    ("en", "English"),
    ("fi", "Finnish"),
    ("fr", "French"),
    ("de", "German"),
    ("he", "Hebrew"),
    ("hi", "Hindi"),
    ("hu", "Hungarian"),
    ("id", "Indonesian"),
    ("it", "Italian"),
    ("ja", "Japanese"),
    ("ko", "Korean"),
    ("no", "Norwegian"),
    ("fa", "Persian"),
    ("pl", "Polish"),
    ("pt", "Portuguese"),
    ("ro", "Romanian"),
    ("ru", "Russian"),
    ("es", "Spanish"),
    ("sv", "Swedish"),
    ("tr", "Turkish"),
    ("uk", "Ukrainian"),
];

pub fn language_name(code: &str) -> &str {
    LANGUAGES
        .iter()
        .find(|(known, _)| *known == code)
        .map_or(code, |(_, name)| name)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    CuratedDirectories,
    RssFeedAggregators,
    SearchEngines,
    RandomDiscovery,
    ConstraintBasedClubs,
    IndiewebInfrastructure,
}

impl Category {
    pub const ALL: [Category; 6] = [
        Category::CuratedDirectories,
        Category::RssFeedAggregators,
        Category::SearchEngines,
        Category::RandomDiscovery,
        Category::ConstraintBasedClubs,
        Category::IndiewebInfrastructure,
    ];

    pub fn value(self) -> &'static str {
        match self {
            Category::CuratedDirectories => "curated_directories",
            Category::RssFeedAggregators => "rss_feed_aggregators",
            Category::SearchEngines => "search_engines",
            Category::RandomDiscovery => "random_discovery",
            Category::ConstraintBasedClubs => "constraint_based_clubs",
            Category::IndiewebInfrastructure => "indieweb_infrastructure",
        }
    }

    pub fn from_value(value: &str) -> Option<Category> {
        Category::ALL.into_iter().find(|category| category.value() == value)
    }

    pub fn label(self) -> &'static str {
        match self {
            Category::CuratedDirectories => "Curated Directories",
            Category::RssFeedAggregators => "RSS & Feed Aggregators",
            Category::SearchEngines => "Search Engines",
            Category::RandomDiscovery => "Random Discovery",
            Category::ConstraintBasedClubs => "Constraint-Based Clubs",
            Category::IndiewebInfrastructure => "IndieWeb Infrastructure",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Category::CuratedDirectories => {
                "Human-maintained lists of blogs and personal sites. Good for submitting your own site or browsing by topic."
            }
            Category::RssFeedAggregators => {
                "Feed-centric indexes that surface posts from indie blogs in real time. Good for following the small web like a stream."
            }
            Category::SearchEngines => {
                "Actually crawl and index the small web. Good for finding specific content or authors."
            }
            Category::RandomDiscovery => {
                "Send you somewhere unexpected. Good for when you want to find something new without knowing what you're looking for."
            }
            Category::ConstraintBasedClubs => {
                "Indexes defined by a technical or creative constraint (page weight, no JS, dark theme, etc.). Good for finding deliberately minimal sites."
            }
            Category::IndiewebInfrastructure => {
                "Webrings, /now pages, webmention networks, and other connective tissue of the IndieWeb. Good for plugging into the broader community."
            }
        }
    }

    // warm: amber, orange, rose — cool: sky, indigo, cyan
    pub fn label_class(self) -> &'static str {
        match self {
            Category::CuratedDirectories => "text-amber-600 dark:text-amber-400",
            Category::RssFeedAggregators => "text-sky-600 dark:text-sky-400",
            Category::SearchEngines => "text-indigo-600 dark:text-indigo-400",
            Category::RandomDiscovery => "text-orange-600 dark:text-orange-400",
            Category::ConstraintBasedClubs => "text-cyan-700 dark:text-cyan-400",
            Category::IndiewebInfrastructure => "text-rose-600 dark:text-rose-400",
        }
    }

    pub fn active_filter_class(self) -> &'static str {
        match self {
            Category::CuratedDirectories => "bg-amber-600 text-white border-amber-600",
            Category::RssFeedAggregators => "bg-sky-600 text-white border-sky-600",
            Category::SearchEngines => "bg-indigo-600 text-white border-indigo-600",
            Category::RandomDiscovery => "bg-orange-600 text-white border-orange-600",
            Category::ConstraintBasedClubs => "bg-cyan-700 text-white border-cyan-700",
            Category::IndiewebInfrastructure => "bg-rose-600 text-white border-rose-600",
        }
    }

    pub fn link_hover_class(self) -> &'static str {
        match self {
            Category::CuratedDirectories => "hover:text-amber-700 dark:hover:text-amber-400",
            Category::RssFeedAggregators => "hover:text-sky-700 dark:hover:text-sky-400",
            Category::SearchEngines => "hover:text-indigo-700 dark:hover:text-indigo-400",
            Category::RandomDiscovery => "hover:text-orange-700 dark:hover:text-orange-400",
            Category::ConstraintBasedClubs => "hover:text-cyan-700 dark:hover:text-cyan-400",
            Category::IndiewebInfrastructure => "hover:text-rose-700 dark:hover:text-rose-400",
        }
    }
}

/// What templates need to render a category: its value plus its display text and classes.
#[derive(Clone, Debug, Serialize)]
pub struct CategoryView {
    pub value: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub label_class: &'static str,
    pub active_filter_class: &'static str,
    pub link_hover_class: &'static str,
}

impl From<Category> for CategoryView {
    fn from(category: Category) -> Self {
        CategoryView {
            value: category.value(),
            label: category.label(),
            description: category.description(),
            label_class: category.label_class(),
            active_filter_class: category.active_filter_class(),
            link_hover_class: category.link_hover_class(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum IndexStatus {
    #[default]
    Active,
    Inactive,
    Dead,
}

impl IndexStatus {
    pub const ALL: [IndexStatus; 3] = [IndexStatus::Active, IndexStatus::Inactive, IndexStatus::Dead];
}

#[model(table = "indexes")]
pub struct Index {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub url: String,
    pub description: String,
    pub category: Category,
    #[default]
    pub accepts_submissions: bool,
    pub language: Option<String>,
    #[default]
    pub status: IndexStatus,
    #[default]
    pub status_locked: bool,
    pub last_checked_at: Option<Timestamp>,
    pub submitted_by: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub clicks: HasMany<Click>,
}

impl Index {
    pub fn is_new(&self) -> bool {
        !self.created_at.plus(NEW_FOR_DAYS.days()).is_past()
    }

    pub fn language_name(&self) -> Option<&str> {
        self.language.as_deref().map(language_name)
    }
}

#[factory(Index)]
pub struct IndexFactory;

impl IndexFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Index> {
        create!(Index {
            name: fake.company(),
            slug: fake.unique().slug(),
            url: fake.url(),
            description: fake.sentence(),
            category: Category::CuratedDirectories,
            accepts_submissions: true,
            status: IndexStatus::Active,
        })
    }
}
