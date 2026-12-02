use crate::app::dispatch::{CommandFuture, DynCommandHandler, Handler, request::CommandRequest};

pub(crate) trait CommandMiddleware: Send + Sync + 'static {
    fn handle<'a>(&'a self, request: CommandRequest, next: Next<'a>) -> CommandFuture<'a>;
}

pub(crate) struct Next<'a> {
    middlewares: &'a [Box<dyn CommandMiddleware>],
    handler: &'a dyn DynCommandHandler,
}

impl<'a> Next<'a> {
    fn new(
        middlewares: &'a [Box<dyn CommandMiddleware>],
        handler: &'a dyn DynCommandHandler,
    ) -> Self {
        Self {
            middlewares,
            handler,
        }
    }

    pub fn run(self, request: CommandRequest) -> CommandFuture<'a> {
        let Self {
            middlewares,
            handler,
        } = self;

        match middlewares.split_first() {
            Some((middleware, remaining)) => middleware.handle(
                request,
                Self {
                    middlewares: remaining,
                    handler,
                },
            ),
            None => handler.handle_command(request),
        }
    }
}

pub(crate) struct CommandPipeline<H> {
    handler: H,
    middlewares: Vec<Box<dyn CommandMiddleware>>,
}

impl<H> CommandPipeline<H> {
    pub fn new(handler: H) -> Self {
        Self {
            handler,
            middlewares: Vec::new(),
        }
    }

    pub fn with<M>(mut self, middleware: M) -> Self
    where
        M: CommandMiddleware,
    {
        self.middlewares.push(Box::new(middleware));
        self
    }
}

impl<H> Handler<CommandRequest> for CommandPipeline<H>
where
    H: Handler<CommandRequest>,
{
    async fn handle(&self, request: CommandRequest) -> anyhow::Result<()> {
        Next::new(&self.middlewares, &self.handler)
            .run(request)
            .await
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use anyhow::bail;

    use super::*;
    use crate::app::dispatch::CommandRouter;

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

    struct RecordingMiddleware {
        label: &'static str,
        calls: Calls,
    }

    impl CommandMiddleware for RecordingMiddleware {
        fn handle<'a>(&'a self, request: CommandRequest, next: Next<'a>) -> CommandFuture<'a> {
            Box::pin(async move {
                self.calls.lock().unwrap().push(self.label);
                next.run(request).await
            })
        }
    }

    fn handler(label: &'static str, calls: &Calls) -> RecordingHandler {
        RecordingHandler {
            label,
            calls: calls.clone(),
        }
    }

    fn middleware(label: &'static str, calls: &Calls) -> RecordingMiddleware {
        RecordingMiddleware {
            label,
            calls: calls.clone(),
        }
    }

    #[tokio::test]
    async fn runs_middleware_in_registration_order() {
        let calls = Calls::default();
        let pipeline = CommandPipeline::new(handler("handler", &calls))
            .with(middleware("first", &calls))
            .with(middleware("second", &calls));

        pipeline
            .handle(CommandRequest::from_viewer("!music"))
            .await
            .unwrap();

        assert_eq!(*calls.lock().unwrap(), ["first", "second", "handler"]);
    }

    struct StopMiddleware;

    impl CommandMiddleware for StopMiddleware {
        fn handle<'a>(&'a self, _request: CommandRequest, _next: Next<'a>) -> CommandFuture<'a> {
            Box::pin(async { Ok(()) })
        }
    }

    #[tokio::test]
    async fn middleware_can_stop_the_chain() {
        let calls = Calls::default();
        let pipeline = CommandPipeline::new(handler("handler", &calls))
            .with(middleware("before", &calls))
            .with(StopMiddleware)
            .with(middleware("after", &calls));

        pipeline
            .handle(CommandRequest::from_viewer("!music"))
            .await
            .unwrap();

        assert_eq!(*calls.lock().unwrap(), ["before"]);
    }

    struct FailingMiddleware;

    impl CommandMiddleware for FailingMiddleware {
        fn handle<'a>(&'a self, _request: CommandRequest, _next: Next<'a>) -> CommandFuture<'a> {
            Box::pin(async { Err(anyhow::anyhow!("middleware failed")) })
        }
    }

    struct FailingHandler;

    impl Handler<CommandRequest> for FailingHandler {
        async fn handle(&self, _request: CommandRequest) -> anyhow::Result<()> {
            bail!("handler failed")
        }
    }

    #[tokio::test]
    async fn propagates_middleware_errors() {
        let result = CommandPipeline::new(FailingHandler)
            .with(FailingMiddleware)
            .handle(CommandRequest::from_viewer("!music"))
            .await;

        assert_eq!(result.unwrap_err().to_string(), "middleware failed");
    }

    #[tokio::test]
    async fn propagates_handler_errors() {
        let calls = Calls::default();
        let result = CommandPipeline::new(FailingHandler)
            .with(middleware("middleware", &calls))
            .handle(CommandRequest::from_viewer("!music"))
            .await;

        assert_eq!(result.unwrap_err().to_string(), "handler failed");
        assert_eq!(*calls.lock().unwrap(), ["middleware"]);
    }

    #[tokio::test]
    async fn supports_global_and_per_command_middleware() {
        let calls = Calls::default();
        let music =
            CommandPipeline::new(handler("music", &calls)).with(middleware("local", &calls));
        let router = CommandRouter::new(handler("unknown", &calls))
            .register("music", music)
            .register("skip", handler("skip", &calls));
        let commands = CommandPipeline::new(router).with(middleware("global", &calls));

        for text in ["!music", "!skip"] {
            commands
                .handle(CommandRequest::from_viewer(text))
                .await
                .unwrap();
        }

        assert_eq!(
            *calls.lock().unwrap(),
            ["global", "local", "music", "global", "skip"]
        );
    }
}
