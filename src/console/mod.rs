mod inspire;

use laravel::schedule::{self, Schedule};

use crate::actions::km_cycles;
use crate::services::gps;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();

    schedule
        .call(sync_eup_gps)
        .name("sync-eup-gps")
        .every_thirty_seconds()
        .on_one_runner();

    schedule
        .call(km_cycles::close_due_cycles)
        .name("close-vehicle-km-cycles")
        .monthly_on(23, "05:00")
        .on_one_runner();
}

/// Lịch `sync-eup-gps`: bọc `services::gps::sync_eup_positions` để khớp kiểu `schedule.call`.
pub async fn sync_eup_gps() -> laravel::Result<()> {
    gps::sync_eup_positions().await.map(drop)
}
