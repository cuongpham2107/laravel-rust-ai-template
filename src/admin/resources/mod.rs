mod areas;
mod customers;
mod documents;
mod drivers;
mod fee_rates;
mod fee_types;
mod freight_rates;
mod locations;
mod roles;
mod route_travel_times;
mod staff_accounts;
mod vehicles;
mod waiting_fee_rates;
mod zones;

use halogen::Panel;

use crate::models::User;

pub use crate::actions::pricing_admin::{FeeRatePlaceRow, WaitingFeeTierRow};
pub use areas::AreaResource;
pub use customers::{CustomerInput, CustomerResource};
pub use documents::{DocumentResource, ImportDocumentsAction, ImportDocumentsInput};
pub use drivers::{DriverInput, DriverResource};
pub use fee_rates::{FeeRateInput, FeeRateResource};
pub use fee_types::FeeTypeResource;
pub use freight_rates::{
    FreightRateInput, FreightRateResource, ImportFreightRatesAction, ImportFreightRatesInput,
};
pub use locations::LocationResource;
pub use roles::RoleResource;
pub use route_travel_times::{
    ImportRouteTravelTimesAction, ImportRouteTravelTimesInput, RouteTravelTimeResource,
};
pub use staff_accounts::StaffAccountResource;
pub use vehicles::{CreateVehicleOwner, VehicleResource};
pub use waiting_fee_rates::{WaitingFeeRateInput, WaitingFeeRateResource};
pub use zones::ZoneResource;

/// Đăng ký 7 resource danh mục nền tảng và 5 resource bảng giá/định mức vào Halogen panel.
pub fn register_master_and_pricing(panel: Panel<User, halogen::Admin>) -> Panel<User, halogen::Admin> {
    panel
        .resource::<AreaResource>()
        .resource::<ZoneResource>()
        .resource::<LocationResource>()
        .resource::<CustomerResource>()
        .resource::<VehicleResource>()
        .resource::<DocumentResource>()
        .resource::<DriverResource>()
        .resource::<FreightRateResource>()
        .resource::<WaitingFeeRateResource>()
        .resource::<FeeTypeResource>()
        .resource::<FeeRateResource>()
        .resource::<RouteTravelTimeResource>()
}
