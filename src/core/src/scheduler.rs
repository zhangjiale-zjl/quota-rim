use crate::{
    config::Config,
    constants::*,
    model::*,
    providers::{ProviderError, QuotaProvider, TIMEOUT},
};
use std::{collections::HashMap, sync::Arc, time::Duration};
use tokio::{
    task::JoinSet,
    time::{Instant, sleep_until, timeout},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trigger {
    Poll,
    Manual,
    Hover,
}

struct Schedule {
    source: Arc<dyn QuotaProvider>,
    interval: Duration,
    due: Instant,
    stale: Instant,
    delay: Duration,
}

impl Schedule {
    fn advance(&mut self, ok: bool, trigger: Trigger) {
        const GROWTH: u32 = 2;
        let now = Instant::now();
        if ok || trigger == Trigger::Manual {
            self.delay = self.interval
        }
        self.due = now + self.delay;
        self.stale = if ok { now + STALE_AFTER } else { self.due };
        if !ok {
            self.delay = self
                .delay
                .saturating_mul(GROWTH)
                .clamp(self.interval, BACKOFF_CAP.max(self.interval))
        }
    }
}

pub struct Scheduler {
    tasks: Vec<Schedule>,
    current: AppSnapshot,
}

impl Scheduler {
    pub fn new(config: &Config, clients: Vec<Arc<dyn QuotaProvider>>) -> Self {
        let mut available: HashMap<_, _> = clients.into_iter().map(|c| (c.source(), c)).collect();
        let now = Instant::now();
        let mut current = AppSnapshot::default();
        let mut tasks = vec![];
        for id in config.ordered_enabled() {
            let Some(source) = available.remove(&id) else {
                continue;
            };
            let seconds = if id.kind() == ProviderKind::Subscription {
                config.poll_seconds
            } else {
                config.api_poll_seconds
            };
            let interval = Duration::from_secs(seconds.clamp(MIN_INTERVAL, MAX_INTERVAL));
            tasks.push(Schedule {
                source,
                interval,
                due: now,
                stale: now,
                delay: interval,
            });
            current
                .providers
                .push(ProviderSnapshot::new(id, HealthStatus::Pending));
        }
        Self { tasks, current }
    }

    pub fn snapshot(&self) -> &AppSnapshot {
        &self.current
    }

    pub async fn wait_until_due(&self) {
        if let Some(next) = self.tasks.iter().map(|slot| slot.due).min() {
            sleep_until(next).await
        } else {
            std::future::pending().await
        }
    }

    pub async fn refresh(&mut self, trigger: Trigger, mut publish: impl FnMut(&AppSnapshot)) {
        let mut running = JoinSet::new();
        let now = Instant::now();
        let mut slots = HashMap::new();
        for (index, entry) in self.tasks.iter().enumerate() {
            if trigger != Trigger::Manual
                && now < entry.due
                && (trigger != Trigger::Hover || now <= entry.stale)
            {
                continue;
            }
            let client = entry.source.clone();
            let task = running.spawn(async move {
                timeout(PROVIDER_TIMEOUT, client.fetch())
                    .await
                    .unwrap_or(Err(TIMEOUT))
            });
            slots.insert(task.id(), index);
        }
        while let Some(event) = running.join_next_with_id().await {
            let (key, result) =
                event.unwrap_or_else(|e| (e.id(), Err(ProviderError::failure("采集任务异常结束"))));
            let i = slots[&key];
            self.tasks[i].advance(result.is_ok(), trigger);
            let row = &mut self.current.providers[i];
            *row = result.unwrap_or_else(|error| error.snapshot(row.id));
            self.current.updated_at = Some(row.fetched_at);
            publish(&self.current);
        }
    }
}
