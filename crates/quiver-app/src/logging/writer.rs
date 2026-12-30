use std::io;
use std::sync::Arc;
use std::time::SystemTime;

use log::Level;

use super::batch::Batch;
use super::line;
use super::log_file::LogFile;
use super::waiting_lines::WaitingLines;

const THREAD: &str = "quiver-log";

pub(super) fn start(
    lines: Arc<WaitingLines>,
    file: LogFile,
) -> io::Result<()> {
    std::thread::Builder::new()
        .name(THREAD.to_owned())
        .spawn(move || loop {
            write_next(&lines, &file, SystemTime::now);
        })?;
    Ok(())
}

fn write_next(
    lines: &WaitingLines,
    file: &LogFile,
    now: impl Fn() -> SystemTime,
) {
    let Batch {
        lines: mut batch,
        missing,
    } = lines.take();
    let kept = batch.len();
    if missing > 0 {
        batch.push(gap(missing, now()));
    }
    let written = file.append(&batch);
    lines.written(match written == batch.len() {
        true => 0,
        false => missing + kept - written,
    });
}

fn gap(
    missing: usize,
    now: SystemTime,
) -> String {
    line::of(
        now,
        Level::Warn,
        module_path!(),
        &format!("lines missing before this one: {missing}"),
    )
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::*;

    fn write(
        lines: &WaitingLines,
        folder: &Path,
    ) {
        write_next(lines, &LogFile::in_folder(folder), || {
            SystemTime::UNIX_EPOCH
        });
    }

    #[test]
    fn a_gap_in_the_file_says_how_many_lines_are_missing() {
        let home = tempfile::tempdir().unwrap();
        let folder = home.path().join("quiver");
        let lines = WaitingLines::default();

        fs::write(&folder, "in the way").unwrap();
        for line in ["one", "two"] {
            lines.add(line.to_owned());
        }
        write(&lines, &folder);

        lines.add("three".to_owned());
        write(&lines, &folder);

        fs::remove_file(&folder).unwrap();
        for line in ["four", "five"] {
            lines.add(line.to_owned());
            write(&lines, &folder);
        }

        assert_eq!(
            fs::read_to_string(folder.join("quiver.log")).unwrap(),
            "four\n\
             1970-01-01T00:00:00.000Z WARN quiver_app::logging::writer: \
             lines missing before this one: 3\n\
             five\n"
        );
    }
}
