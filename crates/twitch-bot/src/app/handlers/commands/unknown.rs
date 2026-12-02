use tracing::debug;

use crate::app::dispatch::{Handler, request::CommandRequest};

pub(crate) struct UnknownCommandHandler;

impl Handler<CommandRequest> for UnknownCommandHandler {
    async fn handle(&self, request: CommandRequest) -> anyhow::Result<()> {
        debug!(
            command = request.command.name(),
            args = ?request.command.args(),
            author_id = %request.message.author.id,
            author = %request.message.author.display_name,
            "ignoring unknown command"
        );

        Ok(())
    }
}
