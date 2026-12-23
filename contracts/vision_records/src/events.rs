use crate::appointment::AppointmentType;
use crate::audit::{AccessAction, AccessResult, AuditEntry};
use crate::circuit_breaker::PauseScope;
use crate::emergency::EmergencyCondition;
use crate::errors::{ErrorCategory, ErrorContext, ErrorSeverity};
use crate::{AccessLevel, RecordType, Role, VerificationStatus};
use soroban_sdk::{contractevent, symbol_short, Address, BytesN, Env, String, Symbol, Vec};

/// Event published when the contract is initialized.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InitializedEvent {
    pub admin: Address,
    pub timestamp: u64,
}

/// Event published when an admin transfer is proposed.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AdminTransferProposedEvent {
    pub current_admin: Address,
    pub proposed_admin: Address,
    pub timestamp: u64,
}

/// Event published when an admin transfer is accepted.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AdminTransferAcceptedEvent {
    pub old_admin: Address,
    pub new_admin: Address,
    pub timestamp: u64,
}

/// Event published when a pending admin transfer is cancelled.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AdminTransferCancelledEvent {
    pub admin: Address,
    pub cancelled_proposed: Address,
    pub timestamp: u64,
}

/// Event published when a new user is registered.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UserRegisteredEvent {
    pub user: Address,
    pub role: Role,
    pub name: String,
    pub timestamp: u64,
}

/// Event published when a new vision record is added.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecordAddedEvent {
    pub record_id: u64,
    pub patient: Address,
    pub provider: Address,
    pub record_type: RecordType,
    pub timestamp: u64,
}

/// Event published when access is granted to a record.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AccessGrantedEvent {
    pub patient: Address,
    pub grantee: Address,
    pub level: AccessLevel,
    pub duration_seconds: u64,
    pub expires_at: u64,
    pub timestamp: u64,
}

/// Event published when access is granted to a specific record.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecordAccessGrantedEvent {
    pub patient: Address,
    pub grantee: Address,
    pub record_id: u64,
    pub level: AccessLevel,
    pub duration_seconds: u64,
    pub expires_at: u64,
    pub timestamp: u64,
}

/// Event published when access is revoked.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AccessRevokedEvent {
    pub patient: Address,
    pub grantee: Address,
    pub timestamp: u64,
}

/// Event published when revoking a grantee's access cascades to delegations they issued.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CascadingRevocationEvent {
    pub patient: Address,
    pub revoked_grantee: Address,
    pub delegatee: Address,
    pub is_scoped: bool,
    pub timestamp: u64,
}

/// Event published when an expired access grant is purged.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AccessExpiredEvent {
    pub patient: Address,
    pub grantee: Address,
    pub expired_at: u64,
    pub purged_at: u64,
}

/// Event published when retention period is set for a data class.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RetentionPeriodSetEvent {
    pub admin: Address,
    pub record_type: RecordType,
    pub retention_seconds: u64,
    pub timestamp: u64,
}

/// Event published when an expired record is purged from storage.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecordPurgedEvent {
    pub record_id: u64,
    pub timestamp: u64,
}

/// Event published when a batch of records is added.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BatchRecordsAddedEvent {
    pub provider: Address,
    pub count: u32,
    pub timestamp: u64,
}

/// Event published when a batch of access grants is made.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BatchAccessGrantedEvent {
    pub patient: Address,
    pub count: u32,
    pub timestamp: u64,
}

/// Event published when circuit breaker is enabled.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContractPausedEvent {
    pub caller: Address,
    pub scope: PauseScope,
    pub timestamp: u64,
}

/// Event published when circuit breaker is disabled.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContractResumedEvent {
    pub caller: Address,
    pub scope: PauseScope,
    pub timestamp: u64,
}

/// Event published when an unauthorized or denied action is attempted.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AccessViolationEvent {
    pub caller: Address,
    pub action: String,
    pub required_permission: String,
    pub timestamp: u64,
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

#[contractevent(topics = ["INIT"], data_format = "single-value")]
struct Initialized {
    data: InitializedEvent,
}

pub fn publish_initialized(env: &Env, admin: Address) {
    Initialized {
        data: InitializedEvent {
            admin,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["USR_REG"], data_format = "single-value")]
struct UserRegistered {
    #[topic]
    user: Address,
    data: UserRegisteredEvent,
}

/// Publishes an event when a new user is registered.
/// This event includes the user address, role, name, and registration timestamp.
pub fn publish_user_registered(env: &Env, user: Address, role: Role, name: String) {
    UserRegistered {
        user: user.clone(),
        data: UserRegisteredEvent {
            user,
            role,
            name,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["REC_ADD"], data_format = "single-value")]
struct RecordAdded {
    #[topic]
    patient: Address,
    #[topic]
    provider: Address,
    data: RecordAddedEvent,
}

/// Publishes an event when a new vision record is added.
/// This event includes the record ID, patient, provider, record type, and timestamp.
pub fn publish_record_added(
    env: &Env,
    record_id: u64,
    patient: Address,
    provider: Address,
    record_type: RecordType,
) {
    RecordAdded {
        patient: patient.clone(),
        provider: provider.clone(),
        data: RecordAddedEvent {
            record_id,
            patient,
            provider,
            record_type,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["ACC_GRT"], data_format = "single-value")]
struct AccessGranted {
    #[topic]
    patient: Address,
    #[topic]
    grantee: Address,
    data: AccessGrantedEvent,
}

/// Publishes an event when access is granted to a record.
/// This event includes patient, grantee, access level, duration, expiration, and timestamp.
pub fn publish_access_granted(
    env: &Env,
    patient: Address,
    grantee: Address,
    level: AccessLevel,
    duration_seconds: u64,
    expires_at: u64,
) {
    AccessGranted {
        patient: patient.clone(),
        grantee: grantee.clone(),
        data: AccessGrantedEvent {
            patient,
            grantee,
            level,
            duration_seconds,
            expires_at,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["REC_GRT"], data_format = "single-value")]
struct RecordAccessGranted {
    #[topic]
    patient: Address,
    #[topic]
    grantee: Address,
    #[topic]
    record_id: u64,
    data: RecordAccessGrantedEvent,
}

pub fn publish_record_access_granted(
    env: &Env,
    patient: Address,
    grantee: Address,
    record_id: u64,
    level: AccessLevel,
    duration_seconds: u64,
    expires_at: u64,
) {
    RecordAccessGranted {
        patient: patient.clone(),
        grantee: grantee.clone(),
        record_id,
        data: RecordAccessGrantedEvent {
            patient,
            grantee,
            record_id,
            level,
            duration_seconds,
            expires_at,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

/// Publishes an event when access to a record is revoked.
/// This event includes the patient, grantee, and revocation timestamp.
/// Event published when a record is archived (soft-deleted).
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecordArchivedEvent {
    pub record_id: u64,
    pub patient: Address,
    pub actor: Address,
    pub reason: String,
    pub timestamp: u64,
}

/// Event published when an archived record is restored.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecordRestoredEvent {
    pub record_id: u64,
    pub patient: Address,
    pub actor: Address,
    pub timestamp: u64,
}

#[contractevent(topics = ["REC_ARCH"], data_format = "single-value")]
struct RecordArchived {
    #[topic]
    patient: Address,
    #[topic]
    record_id: u64,
    data: RecordArchivedEvent,
}

pub fn publish_record_archived(
    env: &Env,
    record_id: u64,
    patient: Address,
    actor: Address,
    reason: String,
) {
    RecordArchived {
        patient: patient.clone(),
        record_id,
        data: RecordArchivedEvent {
            record_id,
            patient,
            actor,
            reason,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["REC_REST"], data_format = "single-value")]
struct RecordRestored {
    #[topic]
    patient: Address,
    #[topic]
    record_id: u64,
    data: RecordRestoredEvent,
}

pub fn publish_record_restored(env: &Env, record_id: u64, patient: Address, actor: Address) {
    RecordRestored {
        patient: patient.clone(),
        record_id,
        data: RecordRestoredEvent {
            record_id,
            patient,
            actor,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["ACC_REV"], data_format = "single-value")]
struct AccessRevoked {
    #[topic]
    patient: Address,
    #[topic]
    grantee: Address,
    data: AccessRevokedEvent,
}

pub fn publish_access_revoked(env: &Env, patient: Address, grantee: Address) {
    AccessRevoked {
        patient: patient.clone(),
        grantee: grantee.clone(),
        data: AccessRevokedEvent {
            patient,
            grantee,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["CASC_REV"], data_format = "single-value")]
struct CascadingRevocation {
    #[topic]
    patient: Address,
    #[topic]
    revoked_grantee: Address,
    #[topic]
    delegatee: Address,
    data: CascadingRevocationEvent,
}

pub fn publish_cascading_revocation(
    env: &Env,
    patient: Address,
    revoked_grantee: Address,
    delegatee: Address,
    is_scoped: bool,
) {
    CascadingRevocation {
        patient: patient.clone(),
        revoked_grantee: revoked_grantee.clone(),
        delegatee: delegatee.clone(),
        data: CascadingRevocationEvent {
            patient,
            revoked_grantee,
            delegatee,
            is_scoped,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["BATCH_R"], data_format = "single-value")]
struct BatchRecordsAdded {
    #[topic]
    provider: Address,
    data: BatchRecordsAddedEvent,
}

pub fn publish_batch_records_added(env: &Env, provider: Address, count: u32) {
    BatchRecordsAdded {
        provider: provider.clone(),
        data: BatchRecordsAddedEvent {
            provider,
            count,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["PAUSE"], data_format = "single-value")]
struct ContractPaused {
    data: ContractPausedEvent,
}

pub fn publish_contract_paused(env: &Env, caller: Address, scope: PauseScope) {
    ContractPaused {
        data: ContractPausedEvent {
            caller,
            scope,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["RESUME"], data_format = "single-value")]
struct ContractResumed {
    data: ContractResumedEvent,
}

pub fn publish_contract_resumed(env: &Env, caller: Address, scope: PauseScope) {
    ContractResumed {
        data: ContractResumedEvent {
            caller,
            scope,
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

#[contractevent(topics = ["ACC_EXP"], data_format = "single-value")]
struct AccessExpired {
    #[topic]
    patient: Address,
    #[topic]
    grantee: Address,
    data: AccessExpiredEvent,
}

pub fn publish_access_expired(env: &Env, patient: Address, grantee: Address, expired_at: u64) {
    AccessExpired {
        patient: patient.clone(),
        grantee: grantee.clone(),
        data: AccessExpiredEvent {
            patient,
            grantee,
            expired_at,
            purged_at: env.ledger().timestamp(),
        },
    }
    .publish(env);
}
/// Event published when a new provider is registered.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProviderRegisteredEvent {
    pub provider: Address,
    pub name: String,
    pub provider_id: u64,
    pub timestamp: u64,
}

/// Event published when an eye examination is added to a record.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExaminationAddedEvent {
    pub record_id: u64,
    pub provider: Address,
    pub patient: Address,
    pub timestamp: u64,
}

/// Event published when an eye examination is updated.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExaminationUpdatedEvent {
    pub record_id: u64,
    pub provider: Address,
    pub outcome: Symbol,
    pub timestamp: u64,
}

/// Event published when an examination correction creates a new immutable version.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExaminationAmendedEvent {
    pub record_id: u64,
    pub provider: Address,
    pub version: u64,
    pub hash: BytesN<32>,
    pub previous_hash: BytesN<32>,
    pub timestamp: u64,
}

/// Event published when an examination undergoes a lifecycle state transition.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExaminationStateTransitionedEvent {
    pub record_id: u64,
    pub actor: Address,
    pub from_state: Symbol,
    pub to_state: Symbol,
    pub timestamp: u64,
}

/// Event published when a provider's verification status is updated.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProviderVerifiedEvent {
    pub provider: Address,
    pub verifier: Address,
    pub status: VerificationStatus,
    pub timestamp: u64,
}

/// Event published when provider information is updated.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProviderUpdatedEvent {
    pub provider: Address,
    pub timestamp: u64,
}

#[contractevent(topics = ["PROV_REG"], data_format = "single-value")]
struct ProviderRegistered {
    #[topic]
    provider: Address,
    data: ProviderRegisteredEvent,
}

/// Publishes an event when a new provider is registered.
/// This event includes the provider address, name, provider ID, and registration timestamp.
pub fn publish_provider_registered(env: &Env, provider: Address, name: String, provider_id: u64) {
    ProviderRegistered {
        provider: provider.clone(),
        data: ProviderRegisteredEvent {
            provider,
            name,
            provider_id,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["PROV_VER"], data_format = "single-value")]
struct ProviderVerified {
    #[topic]
    provider: Address,
    #[topic]
    verifier: Address,
    data: ProviderVerifiedEvent,
}

/// Publishes an event when a provider's verification status is updated.
/// This event includes the provider, verifier, new status, and verification timestamp.
pub fn publish_provider_verified(
    env: &Env,
    provider: Address,
    verifier: Address,
    status: VerificationStatus,
) {
    ProviderVerified {
        provider: provider.clone(),
        verifier: verifier.clone(),
        data: ProviderVerifiedEvent {
            provider,
            verifier,
            status,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["PROV_UPD"], data_format = "single-value")]
struct ProviderUpdated {
    #[topic]
    provider: Address,
    data: ProviderUpdatedEvent,
}

/// Publishes an event when a provider's profile is updated.
pub fn publish_provider_updated(env: &Env, provider: Address) {
    ProviderUpdated {
        provider: provider.clone(),
        data: ProviderUpdatedEvent {
            provider,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["BATCH_A"], data_format = "single-value")]
struct BatchAccessGranted {
    #[topic]
    patient: Address,
    data: BatchAccessGrantedEvent,
}

pub fn publish_batch_access_granted(env: &Env, patient: Address, count: u32) {
    BatchAccessGranted {
        patient: patient.clone(),
        data: BatchAccessGrantedEvent {
            patient,
            count,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["EXAM_ADD"], data_format = "single-value")]
struct ExaminationAdded {
    #[topic]
    record_id: u64,
    #[topic]
    provider: Address,
    data: ExaminationAddedEvent,
}

/// Publishes a detailed event when an examination is added.
/// This event includes the record ID, provider, patient, and timestamp.
pub fn publish_examination_added(env: &Env, record_id: u64, provider: Address, patient: Address) {
    ExaminationAdded {
        record_id,
        provider: provider.clone(),
        data: ExaminationAddedEvent {
            record_id,
            provider,
            patient,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["EXAM_UPD"], data_format = "single-value")]
struct ExaminationUpdated {
    #[topic]
    record_id: u64,
    #[topic]
    provider: Address,
    data: ExaminationUpdatedEvent,
}

/// Publishes an event when an examination is updated.
pub fn publish_examination_updated(env: &Env, record_id: u64, provider: Address, outcome: Symbol) {
    ExaminationUpdated {
        record_id,
        provider: provider.clone(),
        data: ExaminationUpdatedEvent {
            record_id,
            provider,
            outcome,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["AMENDED"], data_format = "single-value")]
struct ExaminationAmended {
    #[topic]
    record_id: u64,
    #[topic]
    version: u64,
    data: ExaminationAmendedEvent,
}

pub fn publish_examination_amended(
    env: &Env,
    record_id: u64,
    provider: Address,
    version: u64,
    hash: BytesN<32>,
    previous_hash: BytesN<32>,
) {
    ExaminationAmended {
        record_id,
        version,
        data: ExaminationAmendedEvent {
            record_id,
            provider,
            version,
            hash,
            previous_hash,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["EXAM_TRN"], data_format = "single-value")]
struct ExaminationStateTransitioned {
    #[topic]
    record_id: u64,
    #[topic]
    actor: Address,
    data: ExaminationStateTransitionedEvent,
}

/// Publishes an event when an examination undergoes a state transition.
pub fn publish_examination_state_transitioned(
    env: &Env,
    record_id: u64,
    actor: Address,
    from_state: Symbol,
    to_state: Symbol,
) {
    ExaminationStateTransitioned {
        record_id,
        actor: actor.clone(),
        data: ExaminationStateTransitionedEvent {
            record_id,
            actor,
            from_state,
            to_state,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

/// Event published when access is granted via meta-transaction.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MetaAccessGrantedEvent {
    pub patient: Address,
    pub grantee: Address,
    pub level: AccessLevel,
    pub relayer: Address,
    pub expires_at: u64,
    pub nonce: u64,
    pub timestamp: u64,
}

#[contractevent(topics = ["META_GRT"], data_format = "single-value")]
struct MetaAccessGranted {
    #[topic]
    patient: Address,
    #[topic]
    grantee: Address,
    data: MetaAccessGrantedEvent,
}

/// Publishes an event when access is granted via meta-transaction.
pub fn publish_meta_access_granted(
    env: &Env,
    patient: Address,
    grantee: Address,
    level: AccessLevel,
    relayer: Address,
    expires_at: u64,
    nonce: u64,
) {
    MetaAccessGranted {
        patient: patient.clone(),
        grantee: grantee.clone(),
        data: MetaAccessGrantedEvent {
            patient,
            grantee,
            level,
            relayer,
            expires_at,
            nonce,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

/// Event published when consent is granted by a patient.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConsentGrantedEvent {
    pub patient: Address,
    pub grantee: Address,
    pub consent_type: crate::ConsentType,
    pub granted_at: u64,
    pub expires_at: u64,
    pub duration_seconds: u64,
    pub timestamp: u64,
}

/// Event published when consent is revoked by a patient.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConsentRevokedEvent {
    pub patient: Address,
    pub grantee: Address,
    pub revoked_at: u64,
    pub timestamp: u64,
}

/// Event published when consent expires.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConsentExpiredEvent {
    pub patient: Address,
    pub grantee: Address,
    pub consent_type: crate::ConsentType,
    pub expired_at: u64,
    pub timestamp: u64,
}

/// Event published when consent terms or duration are updated.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConsentUpdatedEvent {
    pub patient: Address,
    pub grantee: Address,
    pub consent_type: crate::ConsentType,
    pub old_expires_at: u64,
    pub new_expires_at: u64,
    pub timestamp: u64,
}

#[contractevent(topics = ["CST_GRT"], data_format = "single-value")]
struct ConsentGranted {
    #[topic]
    patient: Address,
    #[topic]
    grantee: Address,
    data: ConsentGrantedEvent,
}

/// Publishes a detailed event when consent is granted.
pub fn publish_consent_granted(
    env: &Env,
    patient: Address,
    grantee: Address,
    consent_type: crate::ConsentType,
    granted_at: u64,
    expires_at: u64,
    duration_seconds: u64,
) {
    ConsentGranted {
        patient: patient.clone(),
        grantee: grantee.clone(),
        data: ConsentGrantedEvent {
            patient,
            grantee,
            consent_type,
            granted_at,
            expires_at,
            duration_seconds,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["CST_REV"], data_format = "single-value")]
struct ConsentRevoked {
    #[topic]
    patient: Address,
    #[topic]
    grantee: Address,
    data: ConsentRevokedEvent,
}

/// Publishes a detailed event when consent is revoked.
pub fn publish_consent_revoked(env: &Env, patient: Address, grantee: Address, revoked_at: u64) {
    ConsentRevoked {
        patient: patient.clone(),
        grantee: grantee.clone(),
        data: ConsentRevokedEvent {
            patient,
            grantee,
            revoked_at,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["CST_EXP"], data_format = "single-value")]
struct ConsentExpired {
    #[topic]
    patient: Address,
    #[topic]
    grantee: Address,
    data: ConsentExpiredEvent,
}

/// Publishes a detailed event when consent expires.
pub fn publish_consent_expired(
    env: &Env,
    patient: Address,
    grantee: Address,
    consent_type: crate::ConsentType,
    expired_at: u64,
) {
    ConsentExpired {
        patient: patient.clone(),
        grantee: grantee.clone(),
        data: ConsentExpiredEvent {
            patient,
            grantee,
            consent_type,
            expired_at,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["CST_UPD"], data_format = "single-value")]
struct ConsentUpdated {
    #[topic]
    patient: Address,
    #[topic]
    grantee: Address,
    data: ConsentUpdatedEvent,
}

/// Publishes a detailed event when consent is updated.
pub fn publish_consent_updated(
    env: &Env,
    patient: Address,
    grantee: Address,
    consent_type: crate::ConsentType,
    old_expires_at: u64,
    new_expires_at: u64,
) {
    ConsentUpdated {
        patient: patient.clone(),
        grantee: grantee.clone(),
        data: ConsentUpdatedEvent {
            patient,
            grantee,
            consent_type,
            old_expires_at,
            new_expires_at,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

/// Event published when a patient profile is created.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProfileCreatedEvent {
    pub patient: Address,
    pub timestamp: u64,
}

/// Event published when a patient profile is updated.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProfileUpdatedEvent {
    pub patient: Address,
    pub timestamp: u64,
}

#[contractevent(topics = ["PROF_CRT"], data_format = "single-value")]
struct ProfileCreated {
    #[topic]
    patient: Address,
    data: ProfileCreatedEvent,
}

pub fn publish_profile_created(env: &Env, patient: Address) {
    ProfileCreated {
        patient: patient.clone(),
        data: ProfileCreatedEvent {
            patient,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["PROF_UPD"], data_format = "single-value")]
struct ProfileUpdated {
    #[topic]
    patient: Address,
    data: ProfileUpdatedEvent,
}

pub fn publish_profile_updated(env: &Env, patient: Address) {
    ProfileUpdated {
        patient: patient.clone(),
        data: ProfileUpdatedEvent {
            patient,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

/// Event published when an error occurs.
/// This event includes error code, category, severity, message, user, resource ID, retryable flag, and timestamp.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ErrorEvent {
    pub error_code: u32,
    pub category: ErrorCategory,
    pub severity: ErrorSeverity,
    pub message: String,
    pub user: Option<Address>,
    pub resource_id: Option<String>,
    pub retryable: bool,
    pub timestamp: u64,
}

#[contractevent(topics = ["ERROR"], data_format = "single-value")]
struct Error {
    #[topic]
    category: ErrorCategory,
    #[topic]
    severity: ErrorSeverity,
    data: ErrorEvent,
}

/// Publishes an error event for monitoring and indexing.
/// This event includes error code, category, severity, message, user, resource ID, retryable flag, and timestamp.
pub fn publish_error(env: &Env, error_code: u32, context: ErrorContext) {
    Error {
        category: context.category.clone(),
        severity: context.severity.clone(),
        data: ErrorEvent {
            error_code,
            category: context.category,
            severity: context.severity,
            message: context.message,
            user: context.user,
            resource_id: context.resource_id,
            retryable: context.retryable,
            timestamp: context.timestamp,
        },
    }
    .publish(env);
}

/// Event published when emergency access is granted.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EmergencyAccessGrantedEvent {
    pub access_id: u64,
    pub patient: Address,
    pub requester: Address,
    pub condition: EmergencyCondition,
    pub expires_at: u64,
    pub timestamp: u64,
}

/// Event published when emergency access is revoked.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EmergencyAccessRevokedEvent {
    pub access_id: u64,
    pub patient: Address,
    pub revoker: Address,
    pub timestamp: u64,
}

/// Event published when emergency contacts are notified.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EmergencyContactNotifiedEvent {
    pub access_id: u64,
    pub patient: Address,
    pub contact: Address,
    pub timestamp: u64,
}

/// Event published when emergency access is used to access records.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EmergencyAccessUsedEvent {
    pub access_id: u64,
    pub patient: Address,
    pub requester: Address,
    pub record_id: Option<u64>,
    pub timestamp: u64,
}

/// Event published when emergency access is expired during background cleanup.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EmergencyAccessExpiredEvent {
    pub access_id: u64,
    pub patient: Address,
    pub timestamp: u64,
}

/// Event published when patient insurance information is updated.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InsuranceUpdatedEvent {
    pub patient: Address,
    pub caller: Address,
    pub provider_hash: String,
    pub policy_id_hash: String,
    pub group_id_hash: String,
    pub timestamp: u64,
}

/// Event published when patient insurance information is cleared/removed.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InsuranceClearedEvent {
    pub patient: Address,
    pub caller: Address,
    pub timestamp: u64,
}

#[contractevent(topics = ["EMRG_GRT"], data_format = "single-value")]
struct EmergencyAccessGranted {
    #[topic]
    patient: Address,
    #[topic]
    requester: Address,
    data: EmergencyAccessGrantedEvent,
}

/// Publishes an event when emergency access is granted.
pub fn publish_emergency_access_granted(
    env: &Env,
    access_id: u64,
    patient: Address,
    requester: Address,
    condition: EmergencyCondition,
    expires_at: u64,
) {
    EmergencyAccessGranted {
        patient: patient.clone(),
        requester: requester.clone(),
        data: EmergencyAccessGrantedEvent {
            access_id,
            patient,
            requester,
            condition,
            expires_at,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["EMRG_REV"], data_format = "single-value")]
struct EmergencyAccessRevoked {
    #[topic]
    patient: Address,
    #[topic]
    revoker: Address,
    data: EmergencyAccessRevokedEvent,
}

/// Publishes an event when emergency access is revoked.
pub fn publish_emergency_access_revoked(
    env: &Env,
    access_id: u64,
    patient: Address,
    revoker: Address,
) {
    EmergencyAccessRevoked {
        patient: patient.clone(),
        revoker: revoker.clone(),
        data: EmergencyAccessRevokedEvent {
            access_id,
            patient,
            revoker,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["EMRG_NOT"], data_format = "single-value")]
struct EmergencyContactNotified {
    #[topic]
    patient: Address,
    #[topic]
    contact: Address,
    data: EmergencyContactNotifiedEvent,
}

/// Publishes an event when an emergency contact is notified.
pub fn publish_emergency_contact_notified(
    env: &Env,
    access_id: u64,
    patient: Address,
    contact: Address,
) {
    EmergencyContactNotified {
        patient: patient.clone(),
        contact: contact.clone(),
        data: EmergencyContactNotifiedEvent {
            access_id,
            patient,
            contact,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["EMRG_USE"], data_format = "single-value")]
struct EmergencyAccessUsed {
    #[topic]
    patient: Address,
    #[topic]
    requester: Address,
    data: EmergencyAccessUsedEvent,
}

/// Publishes an event when emergency access is used to access records.
pub fn publish_emergency_access_used(
    env: &Env,
    access_id: u64,
    patient: Address,
    requester: Address,
    record_id: Option<u64>,
) {
    EmergencyAccessUsed {
        patient: patient.clone(),
        requester: requester.clone(),
        data: EmergencyAccessUsedEvent {
            access_id,
            patient,
            requester,
            record_id,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["EMRG_EXP"], data_format = "single-value")]
struct EmergencyAccessExpired {
    #[topic]
    patient: Address,
    data: EmergencyAccessExpiredEvent,
}

/// Publishes an event when an emergency access grant passes its expiration time.
pub fn publish_emergency_access_expired(env: &Env, access_id: u64, patient: Address) {
    EmergencyAccessExpired {
        patient: patient.clone(),
        data: EmergencyAccessExpiredEvent {
            access_id,
            patient,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["INS_UPD"], data_format = "single-value")]
struct InsuranceUpdated {
    #[topic]
    patient: Address,
    #[topic]
    caller: Address,
    data: InsuranceUpdatedEvent,
}

/// Publishes an event when patient insurance information is updated.
pub fn publish_insurance_updated(
    env: &Env,
    patient: Address,
    caller: Address,
    provider_hash: String,
    policy_id_hash: String,
    group_id_hash: String,
) {
    InsuranceUpdated {
        patient: patient.clone(),
        caller: caller.clone(),
        data: InsuranceUpdatedEvent {
            patient,
            caller,
            provider_hash,
            policy_id_hash,
            group_id_hash,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["INS_CLR"], data_format = "single-value")]
struct InsuranceCleared {
    #[topic]
    patient: Address,
    #[topic]
    caller: Address,
    data: InsuranceClearedEvent,
}

/// Publishes an event when patient insurance information is cleared or removed.
pub fn publish_insurance_cleared(env: &Env, patient: Address, caller: Address) {
    InsuranceCleared {
        patient: patient.clone(),
        caller: caller.clone(),
        data: InsuranceClearedEvent {
            patient,
            caller,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

/// Event published when an appointment is created/scheduled.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppointmentScheduledEvent {
    pub appointment_id: u64,
    pub patient: Address,
    pub provider: Address,
    pub appointment_type: AppointmentType,
    pub scheduled_at: u64,
    pub timestamp: u64,
}

/// Event published when an appointment is confirmed.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppointmentConfirmedEvent {
    pub appointment_id: u64,
    pub patient: Address,
    pub provider: Address,
    pub confirmed_by: Address,
    pub timestamp: u64,
}

/// Event published when an appointment is cancelled.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppointmentCancelledEvent {
    pub appointment_id: u64,
    pub patient: Address,
    pub provider: Address,
    pub cancelled_by: Address,
    pub timestamp: u64,
}

/// Event published when an appointment is rescheduled.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppointmentRescheduledEvent {
    pub appointment_id: u64,
    pub patient: Address,
    pub provider: Address,
    pub old_scheduled_at: u64,
    pub new_scheduled_at: u64,
    pub rescheduled_by: Address,
    pub timestamp: u64,
}

/// Event published when an appointment is completed.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppointmentCompletedEvent {
    pub appointment_id: u64,
    pub patient: Address,
    pub provider: Address,
    pub completed_by: Address,
    pub timestamp: u64,
}

/// Event published when an appointment reminder is sent.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppointmentReminderEvent {
    pub appointment_id: u64,
    pub patient: Address,
    pub provider: Address,
    pub scheduled_at: u64,
    pub timestamp: u64,
}

/// Event published when an appointment is verified.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppointmentVerifiedEvent {
    pub appointment_id: u64,
    pub patient: Address,
    pub provider: Address,
    pub verifier: Address,
    pub timestamp: u64,
}

#[contractevent(topics = ["APPT_SCH"], data_format = "single-value")]
struct AppointmentScheduled {
    #[topic]
    patient: Address,
    #[topic]
    provider: Address,
    data: AppointmentScheduledEvent,
}

/// Publishes an event when an appointment is scheduled.
pub fn publish_appointment_scheduled(
    env: &Env,
    appointment_id: u64,
    patient: Address,
    provider: Address,
    appointment_type: AppointmentType,
    scheduled_at: u64,
) {
    AppointmentScheduled {
        patient: patient.clone(),
        provider: provider.clone(),
        data: AppointmentScheduledEvent {
            appointment_id,
            patient,
            provider,
            appointment_type,
            scheduled_at,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["APPT_CFM"], data_format = "single-value")]
struct AppointmentConfirmed {
    #[topic]
    patient: Address,
    #[topic]
    provider: Address,
    data: AppointmentConfirmedEvent,
}

/// Publishes an event when an appointment is confirmed.
pub fn publish_appointment_confirmed(
    env: &Env,
    appointment_id: u64,
    patient: Address,
    provider: Address,
    confirmed_by: Address,
) {
    AppointmentConfirmed {
        patient: patient.clone(),
        provider: provider.clone(),
        data: AppointmentConfirmedEvent {
            appointment_id,
            patient,
            provider,
            confirmed_by,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["APPT_CNL"], data_format = "single-value")]
struct AppointmentCancelled {
    #[topic]
    patient: Address,
    #[topic]
    provider: Address,
    data: AppointmentCancelledEvent,
}

/// Publishes an event when an appointment is cancelled.
pub fn publish_appointment_cancelled(
    env: &Env,
    appointment_id: u64,
    patient: Address,
    provider: Address,
    cancelled_by: Address,
) {
    AppointmentCancelled {
        patient: patient.clone(),
        provider: provider.clone(),
        data: AppointmentCancelledEvent {
            appointment_id,
            patient,
            provider,
            cancelled_by,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["APPT_RSCH"], data_format = "single-value")]
struct AppointmentRescheduled {
    #[topic]
    patient: Address,
    #[topic]
    provider: Address,
    data: AppointmentRescheduledEvent,
}

/// Publishes an event when an appointment is rescheduled.
pub fn publish_appointment_rescheduled(
    env: &Env,
    appointment_id: u64,
    patient: Address,
    provider: Address,
    old_scheduled_at: u64,
    new_scheduled_at: u64,
    rescheduled_by: Address,
) {
    AppointmentRescheduled {
        patient: patient.clone(),
        provider: provider.clone(),
        data: AppointmentRescheduledEvent {
            appointment_id,
            patient,
            provider,
            old_scheduled_at,
            new_scheduled_at,
            rescheduled_by,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["APPT_CMP"], data_format = "single-value")]
struct AppointmentCompleted {
    #[topic]
    patient: Address,
    #[topic]
    provider: Address,
    data: AppointmentCompletedEvent,
}

/// Publishes an event when an appointment is completed.
pub fn publish_appointment_completed(
    env: &Env,
    appointment_id: u64,
    patient: Address,
    provider: Address,
    completed_by: Address,
) {
    AppointmentCompleted {
        patient: patient.clone(),
        provider: provider.clone(),
        data: AppointmentCompletedEvent {
            appointment_id,
            patient,
            provider,
            completed_by,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["APPT_RMD"], data_format = "single-value")]
struct AppointmentReminder {
    #[topic]
    patient: Address,
    #[topic]
    provider: Address,
    data: AppointmentReminderEvent,
}

/// Publishes an event when an appointment reminder is sent.
pub fn publish_appointment_reminder(
    env: &Env,
    appointment_id: u64,
    patient: Address,
    provider: Address,
    scheduled_at: u64,
) {
    AppointmentReminder {
        patient: patient.clone(),
        provider: provider.clone(),
        data: AppointmentReminderEvent {
            appointment_id,
            patient,
            provider,
            scheduled_at,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["APPT_VER"], data_format = "single-value")]
struct AppointmentVerified {
    #[topic]
    patient: Address,
    #[topic]
    provider: Address,
    data: AppointmentVerifiedEvent,
}

/// Publishes an event when an appointment is verified.
pub fn publish_appointment_verified(
    env: &Env,
    appointment_id: u64,
    patient: Address,
    provider: Address,
    verifier: Address,
) {
    AppointmentVerified {
        patient: patient.clone(),
        provider: provider.clone(),
        data: AppointmentVerifiedEvent {
            appointment_id,
            patient,
            provider,
            verifier,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

/// Event published when an audit log entry is created.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuditLogEntryEvent {
    pub entry_id: u64,
    pub actor: Address,
    pub patient: Option<Address>,
    pub record_id: Option<u64>,
    pub action: AccessAction,
    pub result: AccessResult,
    pub reason: Option<String>,
    pub timestamp: u64,
}

#[contractevent(topics = ["AUDIT"], data_format = "single-value")]
struct AuditLogEntry {
    #[topic]
    actor: Address,
    #[topic]
    patient: Option<Address>,
    data: AuditLogEntryEvent,
}

/// Publishes an audit log entry event.
pub fn publish_audit_log_entry(env: &Env, entry: &AuditEntry) {
    AuditLogEntry {
        actor: entry.actor.clone(),
        patient: entry.patient.clone(),
        data: AuditLogEntryEvent {
            entry_id: entry.id,
            actor: entry.actor.clone(),
            patient: entry.patient.clone(),
            record_id: entry.record_id,
            action: entry.action.clone(),
            result: entry.result.clone(),
            reason: entry.reason.clone(),
            timestamp: entry.timestamp,
        },
    }
    .publish(env);
}

/// Event published when rate limit is exceeded.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RateLimitExceededEvent {
    pub address: Address,
    pub operation: String,
    pub current_count: u32,
    pub max_requests: u32,
    pub reset_at: u64,
    pub timestamp: u64,
}

/// Event published when rate limit configuration is updated.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RateLimitConfigUpdatedEvent {
    pub operation: String,
    pub max_requests: u32,
    pub window_seconds: u64,
    pub updated_by: Address,
    pub timestamp: u64,
}

/// Event published when rate limit bypass is granted or revoked.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RateLimitBypassUpdatedEvent {
    pub address: Address,
    pub bypass_enabled: bool,
    pub updated_by: Address,
    pub timestamp: u64,
}

#[contractevent(topics = ["RL_EXCD"], data_format = "single-value")]
struct RateLimitExceeded {
    #[topic]
    address: Address,
    #[topic]
    operation: String,
    data: RateLimitExceededEvent,
}

/// Publishes a rate limit exceeded event.
pub fn publish_rate_limit_exceeded(
    env: &Env,
    address: Address,
    operation: String,
    current_count: u32,
    max_requests: u32,
    reset_at: u64,
) {
    RateLimitExceeded {
        address: address.clone(),
        operation: operation.clone(),
        data: RateLimitExceededEvent {
            address: address.clone(),
            operation: operation.clone(),
            current_count,
            max_requests,
            reset_at,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["RL_CONFIG"], data_format = "single-value")]
struct RateLimitConfigUpdated {
    #[topic]
    operation: String,
    data: RateLimitConfigUpdatedEvent,
}

/// Publishes a rate limit configuration updated event.
pub fn publish_rate_limit_config_updated(
    env: &Env,
    operation: String,
    max_requests: u32,
    window_seconds: u64,
    updated_by: Address,
) {
    RateLimitConfigUpdated {
        operation: operation.clone(),
        data: RateLimitConfigUpdatedEvent {
            operation: operation.clone(),
            max_requests,
            window_seconds,
            updated_by: updated_by.clone(),
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["RL_BYPASS"], data_format = "single-value")]
struct RateLimitBypassUpdated {
    #[topic]
    address: Address,
    data: RateLimitBypassUpdatedEvent,
}

/// Publishes a rate limit bypass updated event.
pub fn publish_rate_limit_bypass_updated(
    env: &Env,
    address: Address,
    bypass_enabled: bool,
    updated_by: Address,
) {
    RateLimitBypassUpdated {
        address: address.clone(),
        data: RateLimitBypassUpdatedEvent {
            address: address.clone(),
            bypass_enabled,
            updated_by: updated_by.clone(),
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

/// Event published when an access policy is created.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PolicyCreatedEvent {
    pub policy_id: String,
    pub created_by: Address,
    pub timestamp: u64,
}

/// Event published when a user credential is set.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CredentialSetEvent {
    pub user: Address,
    pub credential: crate::CredentialType,
    pub set_by: Address,
    pub timestamp: u64,
}

/// Event published when a record sensitivity level is set.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SensitivitySetEvent {
    pub record_id: u64,
    pub sensitivity: crate::SensitivityLevel,
    pub set_by: Address,
    pub timestamp: u64,
}

#[contractevent(topics = ["POL_CRT"], data_format = "single-value")]
struct PolicyCreated {
    data: PolicyCreatedEvent,
}

/// Publishes an event when an access policy is created.
pub fn publish_policy_created(env: &Env, policy_id: String, created_by: Address) {
    PolicyCreated {
        data: PolicyCreatedEvent {
            policy_id,
            created_by,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["CRED_SET"], data_format = "single-value")]
struct CredentialSet {
    #[topic]
    user: Address,
    data: CredentialSetEvent,
}

/// Publishes an event when a user credential is set.
pub fn publish_credential_set(
    env: &Env,
    user: Address,
    credential: crate::CredentialType,
    set_by: Address,
) {
    CredentialSet {
        user: user.clone(),
        data: CredentialSetEvent {
            user,
            credential,
            set_by,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["SENS_SET"], data_format = "single-value")]
struct SensitivitySet {
    #[topic]
    record_id: u64,
    data: SensitivitySetEvent,
}

/// Publishes an event when a record sensitivity level is set.
pub fn publish_sensitivity_set(
    env: &Env,
    record_id: u64,
    sensitivity: crate::SensitivityLevel,
    set_by: Address,
) {
    SensitivitySet {
        record_id,
        data: SensitivitySetEvent {
            record_id,
            sensitivity,
            set_by,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

/// Event published when a custom permission is granted to a user.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PermissionGrantedEvent {
    pub user: Address,
    pub permission: crate::Permission,
    pub granted_by: Address,
    pub timestamp: u64,
}

/// Event published when a custom permission is revoked from a user.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PermissionRevokedEvent {
    pub user: Address,
    pub permission: crate::Permission,
    pub revoked_by: Address,
    pub timestamp: u64,
}

/// Event published when a user delegates a role to another user.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoleDelegatedEvent {
    pub delegator: Address,
    pub delegatee: Address,
    pub role: Role,
    pub expires_at: u64,
    pub timestamp: u64,
}

/// Event published when an ACL group is created or its permissions replaced.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AclGroupCreatedEvent {
    pub group_name: String,
    pub permissions: Vec<crate::Permission>,
    pub created_by: Address,
    pub timestamp: u64,
}

/// Event published when a user joins or leaves an ACL group.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AclGroupMembershipEvent {
    pub user: Address,
    pub group_name: String,
    pub changed_by: Address,
    pub timestamp: u64,
}

#[contractevent(topics = ["PERM_GRT"], data_format = "single-value")]
struct PermissionGranted {
    #[topic]
    user: Address,
    data: PermissionGrantedEvent,
}

/// Publishes an event when a custom permission is granted.
pub fn publish_permission_granted(
    env: &Env,
    user: Address,
    permission: crate::Permission,
    granted_by: Address,
) {
    PermissionGranted {
        user: user.clone(),
        data: PermissionGrantedEvent {
            user,
            permission,
            granted_by,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["PERM_REV"], data_format = "single-value")]
struct PermissionRevoked {
    #[topic]
    user: Address,
    data: PermissionRevokedEvent,
}

/// Publishes an event when a custom permission is revoked.
pub fn publish_permission_revoked(
    env: &Env,
    user: Address,
    permission: crate::Permission,
    revoked_by: Address,
) {
    PermissionRevoked {
        user: user.clone(),
        data: PermissionRevokedEvent {
            user,
            permission,
            revoked_by,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["ROLE_DEL"], data_format = "single-value")]
struct RoleDelegated {
    #[topic]
    delegator: Address,
    #[topic]
    delegatee: Address,
    data: RoleDelegatedEvent,
}

/// Publishes an event when a role is delegated.
pub fn publish_role_delegated(
    env: &Env,
    delegator: Address,
    delegatee: Address,
    role: Role,
    expires_at: u64,
) {
    RoleDelegated {
        delegator: delegator.clone(),
        delegatee: delegatee.clone(),
        data: RoleDelegatedEvent {
            delegator,
            delegatee,
            role,
            expires_at,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["GRP_CRT"], data_format = "single-value")]
struct AclGroupCreated {
    #[topic]
    group_name: String,
    data: AclGroupCreatedEvent,
}

/// Publishes an event when an ACL group is created or its permissions replaced.
pub fn publish_acl_group_created(
    env: &Env,
    group_name: String,
    permissions: Vec<crate::Permission>,
    created_by: Address,
) {
    AclGroupCreated {
        group_name: group_name.clone(),
        data: AclGroupCreatedEvent {
            group_name,
            permissions,
            created_by,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

/// Publishes an event when a user is added to an ACL group.
pub fn publish_acl_group_member_added(
    env: &Env,
    user: Address,
    group_name: String,
    changed_by: Address,
) {
    publish_acl_group_membership(env, symbol_short!("GRP_ADD"), user, group_name, changed_by);
}

/// Publishes an event when a user is removed from an ACL group.
pub fn publish_acl_group_member_removed(
    env: &Env,
    user: Address,
    group_name: String,
    changed_by: Address,
) {
    publish_acl_group_membership(env, symbol_short!("GRP_REM"), user, group_name, changed_by);
}

#[contractevent(topics = [], data_format = "single-value")]
struct AclGroupMembership {
    #[topic]
    action: soroban_sdk::Symbol,
    #[topic]
    user: Address,
    #[topic]
    group_name: String,
    data: AclGroupMembershipEvent,
}

fn publish_acl_group_membership(
    env: &Env,
    action: soroban_sdk::Symbol,
    user: Address,
    group_name: String,
    changed_by: Address,
) {
    AclGroupMembership {
        action,
        user: user.clone(),
        group_name: group_name.clone(),
        data: AclGroupMembershipEvent {
            user,
            group_name,
            changed_by,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

// ── Prescription State Events ─────────────────────────────────────────────

/// Event published when a prescription is created.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PrescriptionCreatedEvent {
    pub prescription_id: u64,
    pub patient: Address,
    pub provider: Address,
    pub issued_at: u64,
    pub expires_at: u64,
    pub exam_record_id: u64,
    pub timestamp: u64,
}

/// Event published when a prescription undergoes a state transition.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PrescriptionStateTransitionEvent {
    pub prescription_id: u64,
    pub from_state: retinax_common::state_machine::LifecycleState,
    pub to_state: retinax_common::state_machine::LifecycleState,
    pub actor: Address,
    pub timestamp: u64,
}

/// Event published when a prescription is verified by an authorized entity.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PrescriptionVerifiedEvent {
    pub prescription_id: u64,
    pub patient: Address,
    pub verifier: Address,
    pub timestamp: u64,
}

/// Event published when a prescription is updated via OCC.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PrescriptionUpdatedEvent {
    pub prescription_id: u64,
    pub provider: Address,
    pub version: u64,
    pub timestamp: u64,
}

#[contractevent(topics = ["RX_CRT"], data_format = "single-value")]
struct PrescriptionCreated {
    #[topic]
    prescription_id: u64,
    #[topic]
    patient: Address,
    #[topic]
    provider: Address,
    data: PrescriptionCreatedEvent,
}

/// Publishes an event when a prescription is created.
pub fn publish_prescription_created(
    env: &Env,
    prescription_id: u64,
    patient: Address,
    provider: Address,
    issued_at: u64,
    expires_at: u64,
    exam_record_id: Option<u64>,
) {
    PrescriptionCreated {
        prescription_id,
        patient: patient.clone(),
        provider: provider.clone(),
        data: PrescriptionCreatedEvent {
            prescription_id,
            patient,
            provider,
            issued_at,
            expires_at,
            exam_record_id: exam_record_id.unwrap_or(0),
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["RX_TRN"], data_format = "single-value")]
struct PrescriptionStateTransition {
    #[topic]
    prescription_id: u64,
    #[topic]
    actor: Address,
    data: PrescriptionStateTransitionEvent,
}

/// Publishes an event when a prescription state transition occurs.
pub fn publish_prescription_state_transition(
    env: &Env,
    prescription_id: u64,
    from_state: retinax_common::state_machine::LifecycleState,
    to_state: retinax_common::state_machine::LifecycleState,
    actor: Address,
) {
    PrescriptionStateTransition {
        prescription_id,
        actor: actor.clone(),
        data: PrescriptionStateTransitionEvent {
            prescription_id,
            from_state,
            to_state,
            actor,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["RX_VRF"], data_format = "single-value")]
struct PrescriptionVerified {
    #[topic]
    prescription_id: u64,
    #[topic]
    patient: Address,
    #[topic]
    verifier: Address,
    data: PrescriptionVerifiedEvent,
}

/// Publishes an event when a prescription is verified.
pub fn publish_prescription_verified(
    env: &Env,
    prescription_id: u64,
    patient: Address,
    verifier: Address,
) {
    PrescriptionVerified {
        prescription_id,
        patient: patient.clone(),
        verifier: verifier.clone(),
        data: PrescriptionVerifiedEvent {
            prescription_id,
            patient,
            verifier,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["RX_UPD"], data_format = "single-value")]
struct PrescriptionUpdated {
    #[topic]
    prescription_id: u64,
    #[topic]
    provider: Address,
    data: PrescriptionUpdatedEvent,
}

/// Publishes an event when a prescription is updated.
pub fn publish_prescription_updated(
    env: &Env,
    prescription_id: u64,
    provider: Address,
    version: u64,
) {
    PrescriptionUpdated {
        prescription_id,
        provider: provider.clone(),
        data: PrescriptionUpdatedEvent {
            prescription_id,
            provider,
            version,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["RET_SET"], data_format = "single-value")]
struct RetentionPeriodSet {
    #[topic]
    admin: Address,
    data: RetentionPeriodSetEvent,
}

/// Publishes an event when retention period is configured for a data class.
pub fn publish_retention_period_set(
    env: &Env,
    admin: Address,
    record_type: RecordType,
    retention_seconds: u64,
) {
    RetentionPeriodSet {
        admin: admin.clone(),
        data: RetentionPeriodSetEvent {
            admin,
            record_type,
            retention_seconds,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["REC_PURG"], data_format = "single-value")]
struct RecordPurged {
    #[topic]
    record_id: u64,
    data: RecordPurgedEvent,
}

/// Publishes an event when an expired record is purged from storage.
pub fn publish_record_purged(env: &Env, record_id: u64) {
    RecordPurged {
        record_id,
        data: RecordPurgedEvent {
            record_id,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

/// Event published when guardian access is granted.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GuardianAccessGrantedEvent {
    pub dependent: Address,
    pub guardian: Address,
    pub scope: crate::access_grants::GuardianScope,
    pub expires_at: Option<u64>,
    pub timestamp: u64,
}

/// Event published when guardian access is revoked.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GuardianAccessRevokedEvent {
    pub dependent: Address,
    pub guardian: Address,
    pub timestamp: u64,
}

/// Event published when control is transferred from guardians to dependent.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GuardianControlTransferredEvent {
    pub dependent: Address,
    pub timestamp: u64,
}

#[contractevent(topics = ["GRD_GRT"], data_format = "single-value")]
struct GuardianAccessGranted {
    #[topic]
    dependent: Address,
    #[topic]
    guardian: Address,
    data: GuardianAccessGrantedEvent,
}

/// Publishes an event when guardian access is granted.
pub fn publish_guardian_access_granted(
    env: &Env,
    dependent: Address,
    guardian: Address,
    scope: crate::access_grants::GuardianScope,
    expires_at: Option<u64>,
) {
    GuardianAccessGranted {
        dependent: dependent.clone(),
        guardian: guardian.clone(),
        data: GuardianAccessGrantedEvent {
            dependent,
            guardian,
            scope,
            expires_at,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["GRD_REV"], data_format = "single-value")]
struct GuardianAccessRevoked {
    #[topic]
    dependent: Address,
    #[topic]
    guardian: Address,
    data: GuardianAccessRevokedEvent,
}

/// Publishes an event when guardian access is revoked.
pub fn publish_guardian_access_revoked(env: &Env, dependent: Address, guardian: Address) {
    GuardianAccessRevoked {
        dependent: dependent.clone(),
        guardian: guardian.clone(),
        data: GuardianAccessRevokedEvent {
            dependent,
            guardian,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}

#[contractevent(topics = ["GRD_TRNS"], data_format = "single-value")]
struct GuardianControlTransferred {
    #[topic]
    dependent: Address,
    data: GuardianControlTransferredEvent,
}

/// Publishes an event when control is transferred from guardians.
pub fn publish_guardian_control_transferred(env: &Env, dependent: Address) {
    GuardianControlTransferred {
        dependent: dependent.clone(),
        data: GuardianControlTransferredEvent {
            dependent,
            timestamp: env.ledger().timestamp(),
        },
    }
    .publish(env);
}
