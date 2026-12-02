use anyhow::Context;

use crate::app::{
    dispatch::{Handler, request::CommandRequest},
    ports::MessageSink,
};

const GIT_RESPONSE: &str = "GitHub: https://github.com/BeInBloom | Codeberg: https://codeberg.org/";

pub(crate) struct GitHandler<S> {
    sender: S,
}

impl<S> GitHandler<S> {
    pub fn new(sender: S) -> Self {
        Self { sender }
    }
}

impl<S> Handler<CommandRequest> for GitHandler<S>
where
    S: MessageSink,
{
    async fn handle(&self, request: CommandRequest) -> anyhow::Result<()> {
        self.sender
            .send(&request.message.target, GIT_RESPONSE)
            .await
            .context("failed to send git response")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::ports::testing::RecordingSink;

    #[tokio::test]
    async fn replies_with_git_links() {
        let sink = RecordingSink::default();
        let handler = GitHandler::new(sink.clone());

        let result = handler.handle(CommandRequest::from_viewer("!git")).await;

        assert!(result.is_ok());
        assert_eq!(sink.messages(), [GIT_RESPONSE]);
    }
}
