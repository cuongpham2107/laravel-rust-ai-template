use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::{CargoType, Customer, FreightRate, Trip, TripChargeFee, TripChargeNote, TripChargeWait, User};

/// Cước tạm tính của chuyến, tính lại được cho đến khi chốt thành `TripSettlement`.
#[model]
pub struct TripCharge {
    pub id: u64,
    pub trip_id: u64,
    pub customer_id: u64,
    pub freight_rate_id: Option<u64>,
    pub price_code: Option<String>,
    #[default]
    pub cargo_type: CargoType,
    #[default]
    pub rate_type: String,
    pub surcharge_type: Option<String>,
    pub chargeable_tonnage: Option<Decimal>,
    #[default]
    pub is_return_load: bool,
    #[default]
    pub return_load_percent: Decimal,
    #[default]
    pub is_cancelled_trip: bool,
    #[default]
    pub cancel_trip_percent: Decimal,
    pub base_price: Option<Decimal>,
    #[default]
    pub fuel_adjustment_percent: Decimal,
    pub adjusted_price: Option<Decimal>,
    #[default]
    pub waiting_minutes: i32,
    #[default]
    pub waiting_fee: Decimal,
    #[default]
    pub other_fees_total: Decimal,
    #[default]
    pub subtotal: Decimal,
    #[default]
    pub vat_percent: Decimal,
    #[default]
    pub vat_amount: Decimal,
    #[default]
    pub total: Decimal,
    pub note: Option<String>,
    pub manually_updated_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub trip: BelongsTo<Trip>,
    #[belongs_to]
    pub customer: BelongsTo<Customer>,
    #[belongs_to]
    pub freight_rate: BelongsTo<Option<FreightRate>>,
    #[has_many]
    pub notes: HasMany<TripChargeNote>,
    #[has_many]
    pub waits: HasMany<TripChargeWait>,
    #[has_many]
    pub fees: HasMany<TripChargeFee>,
}

pub struct TripChargePolicy;

#[policy]
impl TripChargePolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission("ViewAny:TripCharge").await
    }

    pub async fn view(user: &User, _charge: &TripCharge) -> laravel::Result<bool> {
        user.has_permission("View:TripCharge").await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission("Create:TripCharge").await
    }

    pub async fn update(user: &User, _charge: &TripCharge) -> laravel::Result<bool> {
        user.has_permission("Update:TripCharge").await
    }

    pub async fn delete(user: &User, _charge: &TripCharge) -> laravel::Result<bool> {
        user.has_permission("Delete:TripCharge").await
    }
}

#[factory(TripCharge)]
pub struct TripChargeFactory;

impl TripChargeFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<TripCharge> {
        create!(TripCharge {
            trip: Trip::factory(),
            customer: Customer::factory(),
        })
    }
}
