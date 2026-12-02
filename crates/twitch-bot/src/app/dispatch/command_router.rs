use std::{
    collections::{HashMap, hash_map::Entry},
    future::Future,
    pin::Pin,
};

use crate::app::dispatch::{Handler, request::CommandRequest};

type CommandFuture<'a> = Pin<Box<dyn Future<Output = anyhow::Result<()>> + Send + 'a>>;

trait DynCommandHandler: Send + Sync {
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

pub(crate) struct CommandRouter<U> {
    handlers: HashMap<String, Box<dyn DynCommandHandler>>,
    unknown: U,
}

impl<U> CommandRouter<U> {
    pub fn new(unknown: U) -> Self {
        Self {
            handlers: HashMap::new(),
            unknown,
        }
    }

    pub fn register<H>(mut self, name: impl Into<String>, handler: H) -> Self
    where
        H: Handler<CommandRequest>,
    {
        match self.handlers.entry(name.into()) {
            Entry::Vacant(entry) => {
                entry.insert(Box::new(handler));
            }
            Entry::Occupied(entry) => {
                panic!("command `{}` is already registered", entry.key());
            }
        }
        self
    }
}

impl<U> Handler<CommandRequest> for CommandRouter<U>
where
    U: Handler<CommandRequest>,
{
    async fn handle(&self, request: CommandRequest) -> anyhow::Result<()> {
        match self.handlers.get(request.command.name()) {
            Some(handler) => handler.handle_command(request).await,
            None => self.unknown.handle(request).await,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::*;

    type Calls = Arc<Mutex<Vec<&'static str>>>;

    struct RecordingHandler {
        label: &'static str,
        calls: Calls,
    }

    impl Handler<CommandRequest> for RecordingHandler {
        async fn handle(&self, _request: CommandRequest) -> anyhow::Result<()> {
            self.calls.lock().unwrap().push(self.label);
            Ok(())
        }
    }

    #[tokio::test]
    async fn dispatches_registered_commands_and_falls_back_to_unknown() {
        let calls = Calls::default();
        let handler = |label| RecordingHandler {
            label,
            calls: calls.clone(),
        };
        let router = CommandRouter::new(handler("unknown"))
            .register("music", handler("music"))
            .register("skip", handler("skip"));

        for text in ["!music", "!skip please", "!discord"] {
            router
                .handle(CommandRequest::from_viewer(text))
                .await
                .unwrap();
        }

        assert_eq!(*calls.lock().unwrap(), ["music", "skip", "unknown"]);
    }

    #[test]
    #[should_panic(expected = "command `music` is already registered")]
    fn rejects_duplicate_command_names() {
        let calls = Calls::default();
        let handler = |label| RecordingHandler {
            label,
            calls: calls.clone(),
        };

        let _router = CommandRouter::new(handler("unknown"))
            .register("music", handler("music"))
            .register("music", handler("duplicate"));
    }
}
