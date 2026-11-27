//! "New post" email to one subscriber, Laravel's `NewPostPublished`
//! notification sent with `ShouldQueue`.
#![allow(non_upper_case_globals)]

use loco_rs::notifications::{Channel, EmailContent, Message};
use loco_rs::prelude::*;
use serde::Serialize;

use crate::{
    data::settings::Settings,
    models::{posts, subscribers},
};

static template: Dir<'_> = include_dir!("src/notifiers/new_post");

/// Everything the email needs, rendered when the notification is created:
/// the delivery job carries the finished email, not ids to look up again.
#[derive(Debug, Clone, Serialize)]
pub struct NewPost {
    pub email: String,
    pub title: String,
    pub excerpt: String,
    pub url: String,
    pub reading_minutes: Option<i64>,
    pub unsubscribe_url: String,
}

impl NewPost {
    /// # Errors
    /// When `settings:` is missing from the config.
    pub fn new(
        ctx: &AppContext,
        subscriber: &subscribers::Model,
        post: &posts::Model,
    ) -> Result<Self> {
        let base = Settings::from_context(ctx)?.base_url;
        Ok(Self {
            email: subscriber.email.clone(),
            title: post.title.clone(),
            excerpt: post.excerpt(),
            url: format!("{base}{}", crate::views::posts::post_url(&post.slug)),
            reading_minutes: post.reading_minutes,
            unsubscribe_url: format!("{base}/unsubscribe/{}", subscriber.token),
        })
    }
}

impl Notifier for NewPost {
    fn message(&self) -> Message {
        Message::new(format!("New post: {}", self.title)).url(&self.url)
    }

    /// Laravel's `via()`. One channel here; Slack or a webhook would be one
    /// more line, each delivered and retried on its own.
    fn channels(&self, _ctx: &AppContext) -> Vec<Channel> {
        vec![Channel::email_to(&self.email)]
    }

    /// Our own templates instead of the default email built from `message()`.
    fn email(&self, _message: &Message) -> Result<EmailContent> {
        EmailContent::from_template(&template, self)
    }
}
