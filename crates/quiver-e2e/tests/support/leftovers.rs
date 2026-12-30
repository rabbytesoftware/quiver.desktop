use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use super::events::process_end::wait_for_end_of;
use super::procs::kill;

const OF_QUIVER: &str = "quiver";

pub fn end_everything_in(home: &Path) {
    let (quiver, _) = processes_in(home);
    end(&quiver);
    let (quiver, arrows) = processes_in(home);
    end(&quiver);
    end(&arrows);
}

pub fn arrows_running_in(home: &Path) -> Vec<u32> {
    processes_in(home).1
}

fn end(processes: &[u32]) {
    for pid in processes {
        kill(*pid);
    }
    for pid in processes {
        wait_for_end_of(*pid);
    }
}

fn processes_in(home: &Path) -> (Vec<u32>, Vec<u32>) {
    let entries = std::fs::read_dir("/proc").expect("the process table");
    let paths = entries.flatten().map(|entry| entry.path());
    let own = std::fs::metadata("/proc/self").expect("this process").uid();
    let all: Vec<(u32, PathBuf)> = paths
        .filter(|path| path.metadata().is_ok_and(|process| process.uid() == own))
        .filter_map(|path| Some((path.file_name()?.to_str()?.parse().ok()?, path)))
        .filter(|(_, path)| lives_in(path, home))
        .collect();
    let (quiver, arrows): (Vec<_>, Vec<_>) = all.into_iter().partition(|(_, path)| is_quiver(path));
    let pids = |of: Vec<(u32, PathBuf)>| of.into_iter().map(|(pid, _)| pid).collect();
    (pids(quiver), pids(arrows))
}

fn lives_in(
    process: &Path,
    home: &Path,
) -> bool {
    let works_there =
        std::fs::read_link(process.join("cwd")).is_ok_and(|cwd| cwd.starts_with(home));
    let wanted = format!("HOME={}", home.display());
    let environment = std::fs::read(process.join("environ")).unwrap_or_default();
    let mut variables = environment.split(|byte| *byte == 0);
    works_there || variables.any(|variable| variable == wanted.as_bytes())
}

fn is_quiver(process: &Path) -> bool {
    let name = std::fs::read_to_string(process.join("comm")).unwrap_or_default();
    name.starts_with(OF_QUIVER)
}
