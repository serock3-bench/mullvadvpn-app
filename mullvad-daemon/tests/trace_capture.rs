use std::{fs::File, path::PathBuf};

use bin_tracer_format::file::TraceReader;
use bin_tracer_format::model::{Action, Level};
use mullvad_daemon::logging::init_logger_with_trace;

#[test]
fn logger_captures_and_finishes_bin_tracer_trace() {
    let path = PathBuf::from(format!(
        "{}/mullvad-daemon-trace-test-{}.trace",
        std::env::temp_dir().display(),
        std::process::id()
    ));
    let _ = std::fs::remove_file(&path);

    let handle = init_logger_with_trace(log::LevelFilter::Trace, None, false, Some(path.as_path()))
        .expect("initialize logger with trace");
    assert!(handle.is_trace_capturing());

    log::error!("trace capture integration test message");

    handle.finish_trace_capture().expect("finish trace capture");
    assert!(!handle.is_trace_capturing());

    let mut reader = TraceReader::open(File::open(&path).expect("open trace")).expect("read trace");
    let records = reader.read_all_records().expect("decode records");
    let events: Vec<_> = records
        .iter()
        .filter_map(|record| match &record.action {
            Action::Event { metadata_id, .. } => Some((*metadata_id, record)),
            _ => None,
        })
        .collect();
    assert!(!events.is_empty(), "trace should contain an event");
    let callsites = reader.callsites();
    assert!(
        events
            .iter()
            .any(|(metadata_id, _)| callsites[*metadata_id as usize].level == Level::Error),
        "trace should contain an error event"
    );

    let _ = std::fs::remove_file(&path);
}
