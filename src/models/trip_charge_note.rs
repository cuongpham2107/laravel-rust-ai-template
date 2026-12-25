use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::TripCharge;

/// Phiếu giao hàng của chuyến và số kg tính cước.
#[model]
pub struct TripChargeNote {
    pub id: u64,
    pub trip_charge_id: u64,
    pub sequence: i16,
    pub number: Option<String>,
    pub actual_kg: Option<Decimal>,
    pub chargeable_kg: Option<Decimal>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub trip_charge: BelongsTo<TripCharge>,
}

#[factory(TripChargeNote)]
pub struct TripChargeNoteFactory;

impl TripChargeNoteFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<TripChargeNote> {
        create!(TripChargeNote {
            trip_charge: TripCharge::factory(),
            sequence: 1,
            chargeable_kg: Decimal::from(1_500),
        })
    }
}
