use tracing::{Instrument, info_span, trace};

use crate::app::dispatch::{CommandFuture, CommandMiddleware, Next, request::CommandRequest};

pub(crate) struct CommandLogging;

impl CommandMiddleware for CommandLogging {
    fn handle<'a>(&'a self, request: CommandRequest, next: Next<'a>) -> CommandFuture<'a> {
        let span = info_span!(
            "command",
            name = request.command.name(),
            args = ?request.command.args(),
            author_id = %request.message.author.id,
            author = %request.message.author.display_name,
            role = ?request.message.author_role,
        );

        Box::pin(
            async move {
                trace!("handling command");
                let result = next.run(request).await;
                trace!("command pipeline finished");
                result
            }
            .instrument(span),
        )
    }
}

#[cfg(test)]
mod tests {
    use std::{
        future::Future,
        io::{self, Write},
        sync::{Arc, Mutex},
    };

    use tracing_subscriber::fmt::writer::MakeWriter;

    use super::*;
    use crate::{
        app::{
            dispatch::{CommandPipeline, Handler},
            handlers::commands::UnknownCommandHandler,
            middleware::RequireRole,
        },
        model::Role,
    };

    #[derive(Clone, Default)]
    struct Buffer {
        bytes: Arc<Mutex<Vec<u8>>>,
    }

    impl Buffer {
        fn contents(&self) -> String {
            String::from_utf8(self.bytes.lock().unwrap().clone()).unwrap()
        }
    }

    impl Write for Buffer {
        fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
            self.bytes.lock().unwrap().extend_from_slice(buffer);
            Ok(buffer.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    impl<'a> MakeWriter<'a> for Buffer {
        type Writer = Self;

        fn make_writer(&'a self) -> Self::Writer {
            self.clone()
        }
    }

    fn capture_logs(future: impl Future<Output = anyhow::Result<()>>) -> String {
        capture_logs_at(tracing::Level::TRACE, future)
    }

    fn capture_logs_at(
        level: tracing::Level,
        future: impl Future<Output = anyhow::Result<()>>,
    ) -> String {
        let buffer = Buffer::default();
        let subscriber = tracing_subscriber::fmt()
            .with_max_level(level)
            .with_ansi(false)
            .without_time()
            .with_level(false)
            .with_target(false)
            .with_writer(buffer.clone())
            .finish();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();

        tracing::subscriber::with_default(subscriber, || runtime.block_on(future)).unwrap();
        buffer.contents()
    }

    struct NoopHandler;

    impl Handler<CommandRequest> for NoopHandler {
        async fn handle(&self, _request: CommandRequest) -> anyhow::Result<()> {
            Ok(())
        }
    }

    fn assert_contains(logs: &str, expected: &[&str]) {
        for value in expected {
            assert!(logs.contains(value), "missing {value:?} in logs:\n{logs}");
        }
    }

    #[test]
    fn logs_command_context_and_completion() {
        let pipeline = CommandPipeline::new(NoopHandler).with(CommandLogging);
        let logs = capture_logs(pipeline.handle(CommandRequest::from_user(
            "!music one two",
            "42",
            Role::Vip,
        )));

        assert_contains(
            &logs,
            &[
                "handling command",
                "command pipeline finished",
                "name=\"music\"",
                "args=[\"one\", \"two\"]",
                "author_id=42",
                "author=viewer",
                "role=Vip",
            ],
        );
    }

    #[test]
    fn nested_rejection_uses_command_span() {
        let pipeline = CommandPipeline::new(NoopHandler)
            .with(CommandLogging)
            .with(RequireRole::new(Role::Moderator));
        let logs =
            capture_logs(pipeline.handle(CommandRequest::from_user("!skip", "42", Role::Viewer)));

        assert_contains(
            &logs,
            &[
                "command rejected: insufficient role",
                "required_role=Moderator",
                "actual_role=Viewer",
                "name=\"skip\"",
                "author_id=42",
            ],
        );
    }

    #[test]
    fn unknown_command_produces_one_debug_event() {
        let pipeline = CommandPipeline::new(UnknownCommandHandler).with(CommandLogging);
        let logs = capture_logs_at(
            tracing::Level::DEBUG,
            pipeline.handle(CommandRequest::from_user(
                "!some_command arg1 arg2",
                "42",
                Role::Moderator,
            )),
        );

        assert_contains(
            &logs,
            &["ignoring unknown command", "name=\"some_command\""],
        );
        assert!(
            !logs.contains("handling command"),
            "unexpected logs:\n{logs}"
        );
        assert!(
            !logs.contains("command pipeline finished"),
            "unexpected logs:\n{logs}"
        );
        assert_eq!(logs.lines().count(), 1, "unexpected logs:\n{logs}");
    }
}
