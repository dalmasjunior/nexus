//! Market Offers and Debts (Milestone 12).
//!
//! Terms are Event-derived State. There is no currency; a historical "price"
//! is only the settled `ExchangeCompleted` pair of batch identities.

use nexus_core::{BoundaryId, EntityId, ScheduleId};
use serde::{Deserialize, Serialize};

use crate::entity::EntityKind;

/// Open barter Offer terms keyed by Offer Entity identity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarketOfferRecord {
    /// Offer Entity identity.
    pub offer_id: EntityId,
    /// Entity that published the Offer.
    pub offerer_id: EntityId,
    /// Held batch currently offered.
    pub offered_batch_id: EntityId,
    /// Requested material kind name (`WoodBatch`).
    pub requested_kind: String,
    /// Market Boundary where the Offer is posted.
    pub boundary_id: BoundaryId,
}

/// Outstanding deferred payment obligation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DebtRecord {
    /// Debt Entity identity.
    pub debt_id: EntityId,
    /// Entity that owes payment.
    pub debtor_id: EntityId,
    /// Entity awaiting payment.
    pub creditor_id: EntityId,
    /// Batch identity that must be transferred on repay.
    pub owed_batch_id: EntityId,
    /// Due reevaluation schedule.
    pub schedule_id: ScheduleId,
    /// Boundary where the Debt was created.
    pub boundary_id: BoundaryId,
}

impl MarketOfferRecord {
    /// Returns true when `kind` matches the Offer request.
    #[must_use]
    pub fn accepts_kind(&self, kind: EntityKind) -> bool {
        match kind {
            EntityKind::WoodBatch => self.requested_kind.eq_ignore_ascii_case("WoodBatch"),
            _ => false,
        }
    }
}
