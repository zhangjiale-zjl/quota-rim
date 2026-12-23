use crate::{Backend, Reply, status::Status};
use quota_rim_core::{
    config::Config,
    model::AppSnapshot,
    providers::QuotaProvider,
    scheduler::{Scheduler, Trigger},
};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::watch;

pub struct Plan {
    config: Config,
    sources: Vec<Arc<dyn QuotaProvider>>,
}

impl Plan {
    pub fn prepare(c: &Config) -> Reply<Arc<Self>> {
        let sources = if c.enabled.is_empty() {
            vec![]
        } else {
            crate::services::providers(c)?
        };
        Ok(Arc::new(Self {
            config: c.clone(),
            sources,
        }))
    }

    pub fn engine(&self) -> Scheduler {
        Scheduler::new(&self.config, self.sources.clone())
    }
}

// The channel holds just the latest plan and counters. A burst consumes constant space.
#[derive(Clone)]
pub struct Demand {
    pub plan: Arc<Plan>,
    pub manual: u64,
    pub stopped: bool,
}

impl Demand {
    pub fn initial(plan: Arc<Plan>) -> Self {
        Self {
            plan,
            manual: 0,
            stopped: false,
        }
    }

    pub fn refresh(&mut self) {
        self.manual = self.manual.wrapping_add(1);
    }

    pub fn trigger(&self, previous: &Self) -> Trigger {
        if self.manual != previous.manual || !Arc::ptr_eq(&self.plan, &previous.plan) {
            Trigger::Manual
        } else {
            Trigger::Hover
        }
    }
}

pub type Inbox = watch::Receiver<Demand>;

fn publish(app: &AppHandle, plan: &Arc<Plan>, data: &AppSnapshot, status: &mut Status) {
    let state = app.state::<Backend>();
    if let Some((config, locale)) = state.accept(plan, data) {
        let _ = app.emit("quota-updated", data);
        status.render(app, data, &config, locale);
    }
}

pub async fn run(app: AppHandle, mut rx: Inbox) {
    let state = app.state::<Backend>();
    state.ready.notified().await;
    let mut status = Status::default();
    let mut seen = rx.borrow_and_update().clone();
    let mut schedule = seen.plan.engine();
    let mut reason = if seen.manual != 0 {
        Trigger::Manual
    } else {
        Trigger::Poll
    };
    loop {
        if seen.stopped {
            return;
        }
        // Changing plans cancels in-flight fetches, including child processes owned by them.
        let mut cancel = rx.clone();
        tokio::select! {
            biased;
            _ = cancel.wait_for(|d| d.stopped || !Arc::ptr_eq(&d.plan, &seen.plan)) => {}
            _ = schedule.refresh(reason, |data| publish(&app, &seen.plan, data, &mut status)) => {
                if reason == Trigger::Manual && rx.borrow().manual == seen.manual {
                    let _ = app.emit("refresh-finished", ());
                }
            }
        }
        tokio::select! {
            biased;
            change = rx.changed() => {
                if change.is_err() {
                    return;
                }
                let next = rx.borrow_and_update().clone();
                if next.stopped {
                    return;
                }
                reason = next.trigger(&seen);
                if !Arc::ptr_eq(&next.plan, &seen.plan) {
                    schedule = next.plan.engine();
                    publish(&app, &next.plan, schedule.snapshot(), &mut status);
                }
                seen = next;
            }
            _ = schedule.wait_until_due() => reason = Trigger::Poll,
        }
    }
}
