use soroban_sdk::{contractevent, Address, Env, String};

// ── Event payloads ──────────────────────────────────────────────────────────

/// Fired once when the contract is bootstrapped.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InitializedEvent {
    pub admin: Address,
    pub stake_token: Address,
    pub reward_token: Address,
    pub reward_rate: i128,
    pub lock_period: u64,
    pub timestamp: u64,
}

/// Fired when a user deposits stake.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StakedEvent {
    pub staker: Address,
    pub amount: i128,
    pub new_total_staked: i128,
    pub timestamp: u64,
}

/// Fired when a user queues an unstake request.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnstakeRequestedEvent {
    pub request_id: u64,
    pub staker: Address,
    pub amount: i128,
    pub unlock_at: u64,
    pub timestamp: u64,
}

/// Fired when a user withdraws after the timelock expires.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WithdrawnEvent {
    pub request_id: u64,
    pub staker: Address,
    pub amount: i128,
    pub timestamp: u64,
}

/// Fired when a user claims accumulated rewards.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RewardClaimedEvent {
    pub staker: Address,
    pub amount: i128,
    pub timestamp: u64,
}

/// Fired when the admin changes the reward rate.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RewardRateSetEvent {
    pub new_rate: i128,
    pub timestamp: u64,
}

/// Fired when a reward-rate change is proposed with a delay.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RewardRateProposedEvent {
    pub new_rate: i128,
    pub effective_at: u64,
    pub timestamp: u64,
}

/// Fired when a delayed reward-rate update is applied.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RewardRateAppliedEvent {
    pub new_rate: i128,
    pub timestamp: u64,
}

/// Fired when the rate-change delay is updated.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RateChangeDelaySetEvent {
    pub delay: u64,
    pub timestamp: u64,
}

/// Fired when the admin changes the lock period.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LockPeriodSetEvent {
    pub new_period: u64,
    pub timestamp: u64,
}

/// Fired when an admin transfer is proposed.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AdminTransferProposedEvent {
    pub current_admin: Address,
    pub proposed_admin: Address,
    pub timestamp: u64,
}

/// Fired when an admin transfer is accepted.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AdminTransferAcceptedEvent {
    pub old_admin: Address,
    pub new_admin: Address,
    pub timestamp: u64,
}

/// Fired when a pending admin transfer is cancelled.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AdminTransferCancelledEvent {
    pub admin: Address,
    pub cancelled_proposed: Address,
    pub timestamp: u64,
}

/// Fired when an admin slashes a validator's staked tokens.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SlashedEvent {
    pub admin: Address,
    pub validator: Address,
    pub amount: i128,
    pub new_validator_stake: i128,
    pub new_total_staked: i128,
    pub timestamp: u64,
}

/// Fired when a stake-with-tolerance call exceeds the slippage bound.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SlippageExceededEvent {
    pub staker: Address,
    pub expected_share_bps: i128,
    pub actual_share_bps: i128,
    pub timestamp: u64,
}

/// Fired when an unauthorized action is attempted.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AccessViolationEvent {
    pub caller: Address,
    pub action: String,
    pub required_permission: String,
    pub timestamp: u64,
}

/// Fired when a slashed validator files a recovery appeal.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppealFiledEvent {
    pub appeal_id: u64,
    pub validator: Address,
    pub slash_id: u64,
    pub requested_amount: i128,
    pub timestamp: u64,
}

/// Fired when governance resolves a slash-recovery appeal.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AppealOutcome {
    Approved,
    Rejected,
}

/// Fired when governance resolves an appeal (approved or rejected).
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppealResolvedEvent {
    pub appeal_id: u64,
    pub validator: Address,
    pub slash_id: u64,
    pub approved_amount: i128,
    pub outcome: AppealOutcome,
    pub timestamp: u64,
}

// ── Publishers ──────────────────────────────────────────────────────────────

#[contractevent(topics = ["INIT"], data_format = "single-value")]
struct Initialized {
    data: InitializedEvent,
}

pub fn publish_initialized(
    env: &Env,
    admin: Address,
    stake_token: Address,
    reward_token: Address,
    reward_rate: i128,
    lock_period: u64,
) {
    Initialized {
        data: InitializedEvent {
            admin,
            stake_token,
            reward_token,
            reward_rate,
            lock_period,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["STAKED"], data_format = "single-value")]
struct Staked {
    #[topic]
    staker: Address,
    data: StakedEvent,
}

pub fn publish_staked(env: &Env, staker: Address, amount: i128, new_total_staked: i128) {
    Staked {
        staker: staker.clone(),
        data: StakedEvent {
            staker,
            amount,
            new_total_staked,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["UNSTK_REQ"], data_format = "single-value")]
struct UnstakeRequested {
    #[topic]
    staker: Address,
    data: UnstakeRequestedEvent,
}

pub fn publish_unstake_requested(
    env: &Env,
    request_id: u64,
    staker: Address,
    amount: i128,
    unlock_at: u64,
) {
    UnstakeRequested {
        staker: staker.clone(),
        data: UnstakeRequestedEvent {
            request_id,
            staker,
            amount,
            unlock_at,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["WITHDRAWN"], data_format = "single-value")]
struct Withdrawn {
    #[topic]
    staker: Address,
    data: WithdrawnEvent,
}

pub fn publish_withdrawn(env: &Env, request_id: u64, staker: Address, amount: i128) {
    Withdrawn {
        staker: staker.clone(),
        data: WithdrawnEvent {
            request_id,
            staker,
            amount,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["CLMD"], data_format = "single-value")]
struct RewardClaimed {
    #[topic]
    staker: Address,
    data: RewardClaimedEvent,
}

pub fn publish_reward_claimed(env: &Env, staker: Address, amount: i128) {
    RewardClaimed {
        staker: staker.clone(),
        data: RewardClaimedEvent {
            staker,
            amount,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["RWD_RATE"], data_format = "single-value")]
struct RewardRateSet {
    data: RewardRateSetEvent,
}

pub fn publish_reward_rate_set(env: &Env, new_rate: i128) {
    RewardRateSet {
        data: RewardRateSetEvent {
            new_rate,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["RATE_PROP"], data_format = "single-value")]
struct RewardRateProposed {
    data: RewardRateProposedEvent,
}

pub fn publish_reward_rate_proposed(env: &Env, new_rate: i128, effective_at: u64) {
    RewardRateProposed {
        data: RewardRateProposedEvent {
            new_rate,
            effective_at,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["RATE_APLY"], data_format = "single-value")]
struct RewardRateApplied {
    data: RewardRateAppliedEvent,
}

pub fn publish_reward_rate_applied(env: &Env, new_rate: i128) {
    RewardRateApplied {
        data: RewardRateAppliedEvent {
            new_rate,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["RATE_DLY"], data_format = "single-value")]
struct RateChangeDelaySet {
    data: RateChangeDelaySetEvent,
}

pub fn publish_rate_change_delay_set(env: &Env, delay: u64) {
    RateChangeDelaySet {
        data: RateChangeDelaySetEvent {
            delay,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["LOCK_SET"], data_format = "single-value")]
struct LockPeriodSet {
    data: LockPeriodSetEvent,
}

pub fn publish_lock_period_set(env: &Env, new_period: u64) {
    LockPeriodSet {
        data: LockPeriodSetEvent {
            new_period,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["ADM_PROP"], data_format = "single-value")]
struct AdminTransferProposed {
    #[topic]
    current_admin: Address,
    data: AdminTransferProposedEvent,
}

pub fn publish_admin_transfer_proposed(env: &Env, current_admin: Address, proposed_admin: Address) {
    AdminTransferProposed {
        current_admin: current_admin.clone(),
        data: AdminTransferProposedEvent {
            current_admin,
            proposed_admin,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["ADM_ACPT"], data_format = "single-value")]
struct AdminTransferAccepted {
    #[topic]
    new_admin: Address,
    data: AdminTransferAcceptedEvent,
}

pub fn publish_admin_transfer_accepted(env: &Env, old_admin: Address, new_admin: Address) {
    AdminTransferAccepted {
        new_admin: new_admin.clone(),
        data: AdminTransferAcceptedEvent {
            old_admin,
            new_admin,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["ADM_CNCL"], data_format = "single-value")]
struct AdminTransferCancelled {
    #[topic]
    admin: Address,
    data: AdminTransferCancelledEvent,
}

pub fn publish_admin_transfer_cancelled(env: &Env, admin: Address, cancelled_proposed: Address) {
    AdminTransferCancelled {
        admin: admin.clone(),
        data: AdminTransferCancelledEvent {
            admin,
            cancelled_proposed,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["SLASHED"], data_format = "single-value")]
struct Slashed {
    #[topic]
    validator: Address,
    data: SlashedEvent,
}

pub fn publish_slashed(
    env: &Env,
    admin: Address,
    validator: Address,
    amount: i128,
    new_validator_stake: i128,
    new_total_staked: i128,
) {
    Slashed {
        validator: validator.clone(),
        data: SlashedEvent {
            admin,
            validator,
            amount,
            new_validator_stake,
            new_total_staked,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["SLIP_EXC"], data_format = "single-value")]
struct SlippageExceeded {
    #[topic]
    staker: Address,
    data: SlippageExceededEvent,
}

pub fn publish_slippage_exceeded(
    env: &Env,
    staker: Address,
    expected_share_bps: i128,
    actual_share_bps: i128,
) {
    SlippageExceeded {
        staker: staker.clone(),
        data: SlippageExceededEvent {
            staker,
            expected_share_bps,
            actual_share_bps,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["ACC_VIOL"], data_format = "single-value")]
struct AccessViolation {
    #[topic]
    caller: Address,
    #[topic]
    action: String,
    data: AccessViolationEvent,
}

pub fn publish_access_violation(
    env: &Env,
    caller: Address,
    action: String,
    required_permission: String,
) {
    AccessViolation {
        caller: caller.clone(),
        action: action.clone(),
        data: AccessViolationEvent {
            caller,
            action,
            required_permission,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["APL_FILE"], data_format = "single-value")]
struct AppealFiled {
    #[topic]
    validator: Address,
    data: AppealFiledEvent,
}

pub fn publish_appeal_filed(
    env: &Env,
    appeal_id: u64,
    validator: Address,
    slash_id: u64,
    requested_amount: i128,
) {
    AppealFiled {
        validator: validator.clone(),
        data: AppealFiledEvent {
            appeal_id,
            validator,
            slash_id,
            requested_amount,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["APL_RES"], data_format = "single-value")]
struct AppealResolved {
    #[topic]
    validator: Address,
    data: AppealResolvedEvent,
}

pub fn publish_appeal_resolved(
    env: &Env,
    appeal_id: u64,
    validator: Address,
    slash_id: u64,
    approved_amount: i128,
    status: crate::AppealStatus,
) {
    let outcome = match status {
        crate::AppealStatus::Approved => AppealOutcome::Approved,
        _ => AppealOutcome::Rejected,
    };

    AppealResolved {
        validator: validator.clone(),
        data: AppealResolvedEvent {
            appeal_id,
            validator,
            slash_id,
            approved_amount,
            outcome,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

/// Fired when a reporter deposits a bond and submits a slash allegation.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EvidenceSubmittedEvent {
    pub evidence_id: u64,
    pub reporter: Address,
    pub requested_amount: i128,
    pub bond: i128,
    pub timestamp: u64,
}

/// Fired when governance confirms or rejects an allegation.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EvidenceResolvedEvent {
    pub evidence_id: u64,
    pub reviewer: Address,
    pub confirmed: bool,
    pub slash_id: u64,
    pub timestamp: u64,
}

#[contractevent(topics = ["EVD_SUB"], data_format = "single-value")]
struct EvidenceSubmitted {
    #[topic]
    evidence_id: u64,
    data: EvidenceSubmittedEvent,
}

pub fn publish_evidence_submitted(
    env: &Env,
    evidence_id: u64,
    reporter: Address,
    requested_amount: i128,
    bond: i128,
) {
    EvidenceSubmitted {
        evidence_id,
        data: EvidenceSubmittedEvent {
            evidence_id,
            reporter,
            requested_amount,
            bond,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["EVD_RES"], data_format = "single-value")]
struct EvidenceResolved {
    #[topic]
    evidence_id: u64,
    data: EvidenceResolvedEvent,
}

pub fn publish_evidence_resolved(
    env: &Env,
    evidence_id: u64,
    reviewer: Address,
    confirmed: bool,
    slash_id: u64,
) {
    EvidenceResolved {
        evidence_id,
        data: EvidenceResolvedEvent {
            evidence_id,
            reviewer,
            confirmed,
            slash_id,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["UNDELEG"], data_format = "single-value")]
struct Undelegated {
    #[topic]
    provider: Address,
    #[topic]
    delegator: Address,
    amount: i128,
}

pub fn publish_undelegated(env: &Env, provider: Address, delegator: Address, amount: i128) {
    Undelegated {
        provider,
        delegator,
        amount,
    }
    .publish(env);
}
