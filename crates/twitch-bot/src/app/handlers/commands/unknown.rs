use tracing::debug;

use crate::app::dispatch::{Handler, request::CommandRequest};

pub(crate) struct UnknownCommandHandler;

impl Handler<CommandRequest> for UnknownCommandHandler {
    async fn handle(&self, _request: CommandRequest) -> anyhow::Result<()> {
        debug!("ignoring unknown command");

        Ok(())
    }
}
