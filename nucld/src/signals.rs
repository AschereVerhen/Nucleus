use crate::prelude::*;
use nix::{
    sys::signal::{self, SigSet, pthread_sigmask},
    unistd::Pid,
};
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};
use std::sync::atomic::{AtomicBool, Ordering};

pub static GOT_TERMINATE: AtomicBool = AtomicBool::new(false);
pub static GOT_SIGCHLD: AtomicBool = AtomicBool::new(false);

extern "C" fn handle_sigterm(_: i32) {
    GOT_TERMINATE.store(true, Ordering::SeqCst);
}

extern "C" fn reap_children(_: i32) {
    GOT_SIGCHLD.store(true, Ordering::SeqCst);
}

extern "C" fn ignore_sigint(_: i32) {}

extern "C" fn ignore_sigquit(_: i32) {}

pub fn handle_signals() -> NuclResult<SigSet> {
    //Handler for sigterm:
    unsafe { signal::signal(signal::SIGTERM, signal::SigHandler::Handler(handle_sigterm))? }; //Need
    //to pass a functional pointer-equivalent.
    //Handle SIGCHILD:
    unsafe { signal::signal(signal::SIGCHLD, signal::SigHandler::Handler(reap_children))? };
    //Ignore SIGINT and SIGQUIT
    unsafe { signal::signal(signal::SIGINT, signal::SigHandler::Handler(ignore_sigint))? };
    unsafe { signal::signal(signal::SIGQUIT, signal::SigHandler::Handler(ignore_sigquit))? };
    let mut sigset = SigSet::empty();
    sigset.add(signal::SIGTERM);
    sigset.add(signal::SIGCHLD);

    pthread_sigmask(signal::SigmaskHow::SIG_BLOCK, Some(&sigset), None)?;

    Ok(sigset)
}

pub fn terminate(howto: nix::sys::reboot::RebootMode) -> NuclResult<()> {
    //This function is to trigger a termination of every units...
    //
    let running_units = RunningRegistry::get_all_units()?;
    let pids: Vec<Pid> = running_units
        .par_iter()
        .filter_map(|s| RunningRegistry::get_unit(s))
        .filter_map(|u| RunningRegistry::get_pid_of(u))
        .map(|pid| Pid::from_raw(pid as i32))
        .collect();

    for &pid in &pids {
        let _ = signal::kill(pid, signal::SIGTERM);
    }

    std::thread::sleep(std::time::Duration::from_millis(500));
    for &pid in &pids {
        let _ = signal::kill(pid, signal::SIGKILL);
    }

    let _ = std::fs::remove_file("/tmp/nuclinit/nucld.lock");

    nix::sys::reboot::reboot(howto)?;

    Ok(())
}
