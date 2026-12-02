use crate::model::{RewardId, RewardRedemption};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Reward {
    Unknown(RewardId),
}

/// ID награды генерирует Twitch при создании её в панели канала,
/// поэтому пересозданная награда получит новый ID и станет Unknown.
impl From<&RewardId> for Reward {
    fn from(id: &RewardId) -> Self {
        Self::Unknown(id.clone())
    }
}

#[derive(Debug, Clone)]
pub(crate) struct RewardRequest {
    pub reward: Reward,
    pub redemption: RewardRedemption,
}

impl From<RewardRedemption> for RewardRequest {
    fn from(redemption: RewardRedemption) -> Self {
        Self {
            reward: Reward::from(&redemption.reward_id),
            redemption,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{User, UserId};

    #[test]
    fn preserves_domain_reward_id() {
        let request = RewardRequest::from(RewardRedemption {
            user: User {
                id: UserId::from("user-1"),
                display_name: "viewer".to_owned(),
            },
            reward_id: RewardId::from("reward-1"),
            reward_title: "Hydrate".to_owned(),
            cost: 100,
            user_input: None,
        });

        assert_eq!(request.redemption.reward_id, RewardId::from("reward-1"));
        assert!(matches!(
            request.reward,
            Reward::Unknown(id) if id == RewardId::from("reward-1")
        ));
    }
}
