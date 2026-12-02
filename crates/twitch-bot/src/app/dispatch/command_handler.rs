use std::{future::Future, pin::Pin};

use crate::app::dispatch::{Handler, request::CommandRequest};

pub(crate) type CommandFuture<'a> = Pin<Box<dyn Future<Output = anyhow::Result<()>> + Send + 'a>>;

pub(crate) trait DynCommandHandler: Send + Sync {
    fn handle_command(&self, request: CommandRequest) -> CommandFuture<'_>;
}

impl<H> DynCommandHandler for H
where
    H: Handler<CommandRequest>,
{
    fn handle_command(&self, request: CommandRequest) -> CommandFuture<'_> {
        Box::pin(Handler::handle(self, request))
    }
}
