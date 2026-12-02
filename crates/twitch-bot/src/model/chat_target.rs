use crate::model::UserId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatTarget {
    pub broadcaster_id: UserId,
}
