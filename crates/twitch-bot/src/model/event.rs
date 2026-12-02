use crate::model::{ChatTarget, RewardId, Role, UserId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    pub id: UserId,
    pub display_name: String,
}

#[derive(Debug, Clone)]
pub struct ChatMessage {
    pub author: User,
    #[allow(dead_code, reason = "read when role middleware is wired")]
    pub author_role: Role,
    pub target: ChatTarget,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct RewardRedemption {
    pub user: User,
    pub reward_id: RewardId,
    pub reward_title: String,
    pub cost: u32,
    pub user_input: Option<String>,
}

#[derive(Debug, Clone)]
pub enum Event {
    ChatMessage(ChatMessage),
    RewardRedemption(RewardRedemption),
}

#[cfg(test)]
impl ChatMessage {
    pub fn from_viewer(text: &str) -> Self {
        Self {
            author: User {
                id: UserId::from("1"),
                display_name: "viewer".to_owned(),
            },
            author_role: Role::Viewer,
            target: ChatTarget {
                broadcaster_id: UserId::from("2"),
            },
            text: text.to_owned(),
        }
    }
}
