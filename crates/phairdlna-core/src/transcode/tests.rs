use super::*;
use crate::config::Config;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

#[test]
fn defaults_and_empty_configuration_keep_transcoding_off() {
    let config = Config::default();
    assert!(!config.transcode.enabled);
    assert_eq!(config.transcode.command, None);
    assert_eq!(config.transcode.target_audio_codec.as_deref(), Some("ac3"));
    assert_eq!(config.transcode.max_process_duration_seconds, 18000);

    let parsed = Config::parse("").expect("empty config has safe defaults");
    assert_eq!(parsed.transcode, config.transcode);
}

#[test]
fn audio_remux_arguments_keep_each_value_as_an_argv_entry() {
    use std::path::Path;
    assert_eq!(
        build_audio_remux_args(Path::new("/media/a b.mkv"), None, "ac3"),
        vec![
            "-protocol_whitelist",
            "file",
            "-i",
            "/media/a b.mkv",
            "-map",
            "0:v:0",
            "-map",
            "0:a:0",
            "-sn",
            "-c:v",
            "copy",
            "-c:a",
            "ac3",
            "-ar",
            "48000",
            "-af",
            "aformat=channel_layouts=mono|stereo|3.0|4.0|5.0|5.1",
            "-f",
            "mpegts",
            "-"
        ]
    );
    assert_eq!(
        build_audio_remux_args(Path::new("movie.mkv"), Some(12.5), "aac")[..4],
        ["-protocol_whitelist", "file", "-ss", "12.5"]
    );
}

#[test]
fn transcode_configuration_round_trips_and_rejects_unknown_fields() {
    let parsed = Config::parse(
        "[transcode]\nenabled = true\ncommand = '/opt/homebrew/bin/ffmpeg'\ntarget_audio_codec = 'aac'\nmax_process_duration_seconds = 12\n",
    )
    .expect("valid transcoding configuration");
    let rendered = parsed.render().expect("configuration serializes");
    let round_trip = Config::parse(&rendered).expect("rendered configuration parses");
    assert_eq!(parsed.transcode, round_trip.transcode);
    assert!(Config::parse("[transcode]\nenabled = false\nunknown = true\n").is_err());
}

#[cfg(unix)]
#[test]
fn argv_values_are_passed_without_shell_interpretation() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let literal = directory.path().join("literal; touch injected");
    let argument = literal.to_str().expect("temporary path is UTF-8");
    let config = TranscodeSection {
        enabled: true,
        command: Some("/usr/bin/touch".to_owned()),
        ..TranscodeSection::default()
    };
    let child = TranscodeRunner::new(&config)
        .spawn(&[argument])
        .expect("start executable directly");
    child
        .wait(&AtomicBool::new(false))
        .expect("child exits successfully");
    assert!(
        literal.exists(),
        "metacharacters remain part of one argv value"
    );
    assert!(!directory.path().join("injected").exists());
}

#[cfg(unix)]
#[test]
fn cancellation_kills_and_reaps_the_child() {
    let config = TranscodeSection {
        enabled: true,
        command: Some("/bin/sleep".to_owned()),
        max_process_duration_seconds: 10,
        ..TranscodeSection::default()
    };
    let child = TranscodeRunner::new(&config)
        .spawn(&["10"])
        .expect("start sleeping child");
    let cancelled = AtomicBool::new(true);
    assert!(matches!(
        child.wait(&cancelled),
        Err(TranscodeError::Cancelled)
    ));
}

#[test]
fn disabled_missing_and_timeout_fail_explicitly() {
    let disabled = TranscodeRunner::new(&TranscodeSection::default());
    assert!(matches!(disabled.spawn(&[]), Err(TranscodeError::Disabled)));

    let missing = TranscodeSection {
        enabled: true,
        ..TranscodeSection::default()
    };
    assert!(matches!(
        TranscodeRunner::new(&missing).spawn(&[]),
        Err(TranscodeError::MissingCommand)
    ));

    #[cfg(unix)]
    {
        let timed = TranscodeSection {
            enabled: true,
            command: Some("/bin/sleep".to_owned()),
            max_process_duration_seconds: 0,
            ..TranscodeSection::default()
        };
        let child = TranscodeRunner::new(&timed)
            .spawn(&["10"])
            .expect("start child");
        assert!(matches!(
            child.wait(&AtomicBool::new(false)),
            Err(TranscodeError::TimedOut)
        ));
    }
}

#[test]
fn missing_executable_has_a_readable_error() {
    let configured = TranscodeSection {
        enabled: true,
        command: Some("/path/that/does/not/exist".to_owned()),
        max_process_duration_seconds: Duration::from_secs(2).as_secs(),
        ..TranscodeSection::default()
    };
    let error = TranscodeRunner::new(&configured)
        .spawn(&[])
        .expect_err("missing binary is not silently ignored");
    assert!(error.to_string().contains("could not start"));
}
