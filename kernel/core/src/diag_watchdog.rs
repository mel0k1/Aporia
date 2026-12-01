//! A diagnostic watchdog that reports scheduler liveness.
//!
//! Every few seconds this kernel thread prints the global context switch
//! count. If the counter stops growing while the watchdog keeps printing,
//! the scheduler is alive but no task makes progress; if the watchdog stops
//! printing entirely, the machine is wedged with interrupts disabled.

use core::time::Duration;

use ostd::sync::Waiter;

use crate::{
    prelude::*,
    thread::{collect_context_switch_count, kernel_thread::ThreadOptions},
    time::wait::ManagedTimeout,
};

/// Spawns the watchdog kernel thread.
pub(super) fn spawn() {
    ThreadOptions::new(|| {
        let waiter = Waiter::new_pair().0;
        let mut last = 0usize;
        loop {
            waiter
                .pause_until_or_timeout(|| None::<()>, ManagedTimeout::new(Duration::from_secs(2)));

            let now = collect_context_switch_count();
            info!(
                "WATCHDOG: ctx_switches = {} (+{})",
                now,
                now.saturating_sub(last)
            );
            last = now;
        }
    })
    .spawn();
}
