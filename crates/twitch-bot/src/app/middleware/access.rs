use std::collections::HashSet;

use tracing::debug;

use crate::{
    app::dispatch::{CommandFuture, CommandMiddleware, Next, request::CommandRequest},
    model::{Role, UserId},
};

pub(crate) struct RequireRole {
    minimum: Role,
}

impl RequireRole {
    pub fn new(minimum: Role) -> Self {
        Self { minimum }
    }
}

impl CommandMiddleware for RequireRole {
    fn handle<'a>(&'a self, request: CommandRequest, next: Next<'a>) -> CommandFuture<'a> {
        Box::pin(async move {
            if request.message.author_role >= self.minimum {
                return next.run(request).await;
            }

            debug!(
                command = request.command.name(),
                author_id = %request.message.author.id,
                author = %request.message.author.display_name,
                required_role = ?self.minimum,
                actual_role = ?request.message.author_role,
                "command rejected: insufficient role"
            );
            Ok(())
        })
    }
}

pub(crate) struct RequireUsers {
    allowed: HashSet<UserId>,
}

impl RequireUsers {
    pub fn new(user_ids: impl IntoIterator<Item = UserId>) -> Self {
        Self {
            allowed: user_ids.into_iter().collect(),
        }
    }
}

impl CommandMiddleware for RequireUsers {
    fn handle<'a>(&'a self, request: CommandRequest, next: Next<'a>) -> CommandFuture<'a> {
        Box::pin(async move {
            if self.allowed.contains(&request.message.author.id) {
                return next.run(request).await;
            }

            debug!(
                command = request.command.name(),
                author_id = %request.message.author.id,
                author = %request.message.author.display_name,
                "command rejected: user is not allowed"
            );
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::*;
    use crate::app::dispatch::{CommandPipeline, Handler};

    type Calls = Arc<Mutex<Vec<&'static str>>>;

    struct RecordingHandler {
        calls: Calls,
    }

    impl Handler<CommandRequest> for RecordingHandler {
        async fn handle(&self, _request: CommandRequest) -> anyhow::Result<()> {
            self.calls.lock().unwrap().push("handled");
            Ok(())
        }
    }

    #[tokio::test]
    async fn role_middleware_allows_only_minimum_role_and_above() {
        let calls = Calls::default();
        let pipeline = CommandPipeline::new(RecordingHandler {
            calls: calls.clone(),
        })
        .with(RequireRole::new(Role::Moderator));

        for role in [Role::Viewer, Role::Moderator, Role::Broadcaster] {
            pipeline
                .handle(CommandRequest::from_user("!skip", "1", role))
                .await
                .unwrap();
        }

        assert_eq!(*calls.lock().unwrap(), ["handled", "handled"]);
    }

    #[tokio::test]
    async fn user_middleware_checks_only_twitch_id() {
        let calls = Calls::default();
        let pipeline = CommandPipeline::new(RecordingHandler {
            calls: calls.clone(),
        })
        .with(RequireUsers::new([UserId::from("42")]));

        for user_id in ["42", "7"] {
            pipeline
                .handle(CommandRequest::from_user("!skip", user_id, Role::Viewer))
                .await
                .unwrap();
        }

        let mut renamed = CommandRequest::from_user("!skip", "42", Role::Viewer);
        renamed.message.author.display_name = "renamed".to_owned();
        pipeline.handle(renamed).await.unwrap();

        assert_eq!(*calls.lock().unwrap(), ["handled", "handled"]);
    }
}
