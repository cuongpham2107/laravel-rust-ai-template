mod inspire;

use laravel::schedule::{self, Schedule};
use laravel::time::ToSpan;

use crate::actions::shifts;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();

    schedule
        .call(async || -> laravel::Result<()> {
            shifts::auto_end_due().await?;
            Ok(())
        })
        .name("auto-end-driver-shifts")
        .every_thirty_minutes()
        .without_overlapping_for(25.minutes())
        .on_one_runner();
}
