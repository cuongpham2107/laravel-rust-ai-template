mod driver_shifts;
mod orders;
mod overtime_registrations;
mod roles;
mod staff_accounts;
mod trips;
mod vehicle_maintenance_jobs;

pub use driver_shifts::DriverShiftResource;
pub use orders::OrderResource;
pub use overtime_registrations::OvertimeRegistrationResource;
pub use roles::RoleResource;
pub use staff_accounts::StaffAccountResource;
pub use trips::TripResource;
pub use vehicle_maintenance_jobs::VehicleMaintenanceJobResource;
