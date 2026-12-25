use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{TripSettlement, WaitingMode};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SettlementItemKind {
    Freight,
    Waiting,
    Fee,
}

/// Một dòng tiền trong bản chốt: cước, giờ chờ hoặc phí khác.
#[model]
pub struct TripSettlementItem {
    pub id: u64,
    pub trip_settlement_id: u64,
    pub kind: SettlementItemKind,
    pub description: String,
    pub waiting_mode: Option<WaitingMode>,
    pub quantity: Option<Decimal>,
    pub unit_price: Option<Decimal>,
    pub amount: Decimal,
    pub created_at: Timestamp,

    #[belongs_to]
    pub trip_settlement: BelongsTo<TripSettlement>,
}

#[factory(TripSettlementItem)]
pub struct TripSettlementItemFactory;

impl TripSettlementItemFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<TripSettlementItem> {
        create!(TripSettlementItem {
            trip_settlement: TripSettlement::factory(),
            kind: SettlementItemKind::Freight,
            description: "Cước vận chuyển",
            amount: Decimal::from(1_294_000),
        })
    }
}
