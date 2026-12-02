use anyhow::Context;
use twitch_sdk::helix::HelixClient;

use crate::{
    app::ports::MessageSink,
    model::{ChatTarget, UserId},
};

#[derive(Clone)]
pub struct TwitchChatSink {
    helix: HelixClient,
    sender_id: UserId,
}

impl TwitchChatSink {
    pub fn new(helix: HelixClient, sender_id: UserId) -> Self {
        Self { helix, sender_id }
    }
}

impl MessageSink for TwitchChatSink {
    async fn send(&self, target: &ChatTarget, message: &str) -> anyhow::Result<()> {
        Box::pin(self.helix.send_chat_message(
            target.broadcaster_id.as_str(),
            self.sender_id.as_str(),
            message,
        ))
        .await
        .context("failed to send message")
    }
}
