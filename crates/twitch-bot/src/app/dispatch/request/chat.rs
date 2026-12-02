use crate::{
    app::command::{Command, NotACommand},
    model::ChatMessage,
};

#[derive(Debug, Clone)]
pub(crate) enum ChatRequest {
    Plain(PlainMessageRequest),
    Command(CommandRequest),
}

impl From<ChatMessage> for ChatRequest {
    fn from(message: ChatMessage) -> Self {
        match message.text.parse() {
            Ok(command) => Self::Command(CommandRequest { message, command }),
            Err(NotACommand) => Self::Plain(PlainMessageRequest { message }),
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct PlainMessageRequest {
    pub message: ChatMessage,
}

#[derive(Debug, Clone)]
pub(crate) struct CommandRequest {
    pub message: ChatMessage,
    pub command: Command,
}

#[cfg(test)]
impl CommandRequest {
    pub fn from_viewer(text: &str) -> Self {
        match ChatRequest::from(ChatMessage::from_viewer(text)) {
            ChatRequest::Command(request) => request,
            ChatRequest::Plain(_) => panic!("{text} is not a command"),
        }
    }

    pub fn from_user(text: &str, user_id: &str, role: crate::model::Role) -> Self {
        let mut request = Self::from_viewer(text);
        request.message.author.id = user_id.into();
        request.message.author_role = role;
        request
    }
}
