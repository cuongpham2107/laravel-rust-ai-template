use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::{Customer, Trip, TripSettlementItem, User};

/// Giá cuối cùng đã chốt của chuyến. Tên khách, biển số, vùng và số tiền được chép vào đây, nên sửa giá
/// hay sửa đơn về sau không làm đổi. Muốn sửa thì hủy bản này và chốt bản mới.
#[model]
pub struct TripSettlement {
    pub id: u64,
    pub trip_id: u64,
    pub customer_id: u64,
    pub base_price: Option<Decimal>,
    pub adjusted_price: Option<Decimal>,
    pub waiting_fee: Decimal,
    pub other_fees_total: Decimal,
    pub subtotal: Decimal,
    pub vat_percent: Decimal,
    pub vat_amount: Decimal,
    pub total: Decimal,
    pub customer_name: String,
    pub plate_number: Option<String>,
    pub vehicle_type: Option<String>,
    pub tonnage: Option<Decimal>,
    pub origin_zone_name: Option<String>,
    pub destination_zone_name: Option<String>,
    pub pickup_address: Option<String>,
    pub delivery_address: Option<String>,
    pub run_on: Option<Date>,
    pub settled_at: Timestamp,
    pub settled_by: Option<u64>,
    pub invoice_symbol: Option<String>,
    pub invoice_number: Option<String>,
    pub invoice_date: Option<Date>,
    pub voided_at: Option<Timestamp>,
    pub voided_by: Option<u64>,
    pub void_reason: Option<String>,
    #[default]
    pub is_migrated: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub trip: BelongsTo<Trip>,
    #[belongs_to]
    pub customer: BelongsTo<Customer>,
    #[belongs_to(foreign_key = "settled_by")]
    pub settler: BelongsTo<Option<User>>,
    #[belongs_to(foreign_key = "voided_by")]
    pub voider: BelongsTo<Option<User>>,
    #[has_many]
    pub items: HasMany<TripSettlementItem>,
}

pub struct TripSettlementPolicy;

#[policy]
impl TripSettlementPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission("ViewAny:TripSettlement").await
    }

    pub async fn view(user: &User, _settlement: &TripSettlement) -> laravel::Result<bool> {
        user.has_permission("View:TripSettlement").await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission("Create:TripSettlement").await
    }

    pub async fn update(user: &User, _settlement: &TripSettlement) -> laravel::Result<bool> {
        user.has_permission("Update:TripSettlement").await
    }

    pub async fn delete(user: &User, _settlement: &TripSettlement) -> laravel::Result<bool> {
        user.has_permission("Delete:TripSettlement").await
    }

    pub async fn settle(user: &User) -> laravel::Result<bool> {
        Ok(user.has_permission("Settle:TripSettlement").await? || user.has_permission("Create:TripSettlement").await?)
    }
}

#[factory(TripSettlement)]
pub struct TripSettlementFactory;

impl TripSettlementFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<TripSettlement> {
        create!(TripSettlement {
            trip: Trip::factory(),
            customer: Customer::factory(),
            adjusted_price: Decimal::from(1_834_000),
            waiting_fee: Decimal::from(0),
            other_fees_total: Decimal::from(0),
            subtotal: Decimal::from(1_834_000),
            vat_percent: Decimal::from(8),
            vat_amount: Decimal::from(146_720),
            total: Decimal::from(1_980_720),
            customer_name: fake.company(),
            settled_at: laravel::now(),
        })
    }

    pub fn voided(self) -> Self {
        self.state(|settlement, _| settlement.voided_at(laravel::now()).void_reason("Sai phí nâng hạ"))
    }
}
