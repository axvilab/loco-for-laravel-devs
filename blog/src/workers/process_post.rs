//! Runs after every post save (create, update, publish toggle) and from the
//! `publish_scheduled` task:
//!
//! 1. render the Markdown once and cache it in `posts.body_html`, compute
//!    `reading_minutes`;
//! 2. if the post is live and subscribers haven't been told yet, claim the
//!    notification atomically and queue a `NewPost` email for every
//!    subscriber. Each email is its own job with its own retries.
use std::time::Duration;

use loco_rs::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    models::{posts, subscribers},
    notifiers::new_post::NewPost,
};

pub struct Worker {
    pub ctx: AppContext,
}

/// Job arguments are serialized into the queue: pass ids, not models.
#[derive(Deserialize, Debug, Serialize)]
pub struct WorkerArgs {
    pub post_id: i64,
}

#[async_trait]
impl BackgroundWorker<WorkerArgs> for Worker {
    fn build(ctx: &AppContext) -> Self {
        Self { ctx: ctx.clone() }
    }

    fn class_name() -> String {
        "ProcessPost".to_string()
    }

    fn tags() -> Vec<String> {
        Vec::new()
    }

    /// Laravel's `$tries = 4`: the first run plus 3 retries. Safe to repeat:
    /// rendering is idempotent and the notification is claimed only once.
    /// Applies with the persistent queue (`BackgroundQueue` mode) only.
    fn max_retries() -> u32 {
        3
    }

    /// Laravel's `$backoff`: 10 s before the first retry, then 20 s, 40 s.
    fn retry_backoff() -> Duration {
        Duration::from_secs(10)
    }

    async fn perform(&self, args: WorkerArgs) -> Result<()> {
        let db = &self.ctx.db;
        let post = match posts::Model::find_by_id(db, args.post_id).await {
            Ok(post) => post,
            // deleted before the job ran: nothing to do, not a failure
            Err(ModelError::EntityNotFound) => return Ok(()),
            Err(e) => return Err(e.into()),
        };

        let post = post.refresh_derived(db).await?;
        // body_html / reading time changed: drop the cached pages. The cache
        // is in the database, so this reaches the web server too.
        crate::views::page_cache::invalidate(&self.ctx.cache).await;
        tracing::info!(
            post_id = post.id,
            minutes = post.reading_minutes,
            "post processed"
        );

        if post.is_published() && posts::Model::claim_notification(db, post.id).await? {
            let subs = subscribers::Model::all(db).await?;
            let mut queued = 0;
            for sub in &subs {
                // never fails: a delivery that can't be queued is logged
                let report = NewPost::new(&self.ctx, sub, &post)?
                    .deliver_later(&self.ctx)
                    .await;
                queued += report.accepted;
            }
            tracing::info!(post_id = post.id, queued, "subscribers notified");
        }
        Ok(())
    }
}
