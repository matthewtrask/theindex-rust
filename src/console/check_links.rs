use laravel::console::{Console, command};
use laravel::container::Inject;
use laravel::model::update;

use crate::link_checker::{self, HostResolver};
use crate::models::Index;

/// Check index links for availability and parking pages.
#[command("indexes:check-links")]
async fn check_links(
    /// Check a single index by ID.
    #[arg(long)]
    id: Option<u64>,
    resolver: Inject<HostResolver>,
    console: &mut Console,
) -> laravel::Result<()> {
    // entries an admin manually delisted keep their status
    let mut query = Index::query().filter(Index::status_locked.eq(false));

    if let Some(id) = id {
        query = query.filter(Index::id.eq(id));
    }

    for mut index in query.order_by(Index::id).get().await? {
        let status = link_checker::check(&index.url, &resolver).await;

        update!(index {
            status: status,
            last_checked_at: laravel::now(),
        })
        .await?;

        console.line(format!("{}: {:?}", index.name, status));
    }

    Ok(())
}
