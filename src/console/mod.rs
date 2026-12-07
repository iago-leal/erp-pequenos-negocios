mod inspire;
mod subscriptions;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();

    // 11:00 UTC is 08:00 in Brasília, so a declined card is seen during the working day.
    schedule.command("subscription:renew").daily_at("11:00");
    schedule.command("subscription:reconcile").hourly();
}
