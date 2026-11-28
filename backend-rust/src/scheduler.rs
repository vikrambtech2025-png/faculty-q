use sqlx::SqlitePool;
use tokio_cron_scheduler::{Job, JobScheduler};

pub async fn start(_pool: SqlitePool) {
    let mut sched = JobScheduler::new();
    // Placeholder: 5-min class reminder job
    let job = Job::new_async("0 * * * * *", |_uuid, _l| {
        Box::pin(async move {
            tracing::info!("Class reminder check (placeholder)");
        })
    })
    .unwrap();
    sched.add(job).unwrap();
    sched.start();
    tracing::info!("Scheduler started");
}