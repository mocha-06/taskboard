mod inspire;
mod taskboard;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule
        .call(taskboard::prune_guests)
        .name("taskboard:prune-guests")
        .every_minute();
}
