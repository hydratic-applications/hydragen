//! Shared badge child ownership, extracted from the accepted root runner.
//! No command selection, transport policy, terminal I/O, or author-runner changes.
use process_wrap::std::CommandWrap;
use std::{
    io::{self, Read, Write},
    process::{Command, ExitStatus, Stdio},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

pub(crate) const CLEANUP: Duration = Duration::from_millis(100);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Failure {
    Unavailable,
    Timeout,
    Cancelled,
    Limit,
    Cleanup,
}

#[derive(Clone, Copy)]
pub(crate) enum Stream {
    Stdout,
    Stderr,
}

pub(crate) struct Completed<T> {
    pub(crate) status: ExitStatus,
    pub(crate) outputs: Vec<T>,
}

/// Must run in an isolated owner lane with a bounded foreground receiver.
/// A kernel child that cannot acknowledge termination remains owned here; the
/// foreground never joins this lane. No later request may follow lost cleanup.
pub(crate) fn owned<T>(
    command: Command,
    stop: impl Fn() -> Option<Failure>,
    capture: impl FnMut(Box<dyn Read + Send>, Stream) -> io::Result<JoinHandle<io::Result<T>>>,
) -> Result<Completed<T>, Failure> {
    owned_inner(command, None, stop, capture)
}

/// Exact bounded stdin for one owned helper. Like `owned`, this must execute in
/// an isolated owner lane with a bounded receiver, never on the foreground.
/// Killing the owned group/job releases a blocked writer; acknowledgement includes
/// that writer. An unacknowledged kernel operation remains owned, not joined by
/// the foreground or permission to dispatch another helper.
pub(crate) fn owned_with_input<T>(
    command: Command,
    input: Vec<u8>,
    stop: impl Fn() -> Option<Failure>,
    capture: impl FnMut(Box<dyn Read + Send>, Stream) -> io::Result<JoinHandle<io::Result<T>>>,
) -> Result<Completed<T>, Failure> {
    if input.len() > 64 * 1024 {
        return Err(Failure::Limit);
    }
    owned_inner(command, Some(input), stop, capture)
}

fn owned_inner<T>(
    mut command: Command,
    input: Option<Vec<u8>>,
    stop: impl Fn() -> Option<Failure>,
    mut capture: impl FnMut(Box<dyn Read + Send>, Stream) -> io::Result<JoinHandle<io::Result<T>>>,
) -> Result<Completed<T>, Failure> {
    if let Some(failure) = stop() {
        return Err(failure);
    }
    command
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut wrapped = CommandWrap::from(command);
    #[cfg(unix)]
    wrapped.wrap(process_wrap::std::ProcessGroup::leader());
    #[cfg(windows)]
    wrapped.wrap(process_wrap::std::JobObject);
    let mut child = wrapped.spawn().map_err(|_| Failure::Unavailable)?;
    let mut captures = Vec::new();
    let mut failure = None;
    let writer = if let Some(input) = input {
        match child.stdin().take() {
            Some(mut stdin) => {
                match thread::Builder::new()
                    .name("badge-stdin".into())
                    .spawn(move || {
                        stdin.write_all(&input)?;
                        stdin.flush()
                        // Dropping stdin closes the exact payload, without a newline.
                    }) {
                    Ok(writer) => Some(writer),
                    Err(_) => {
                        failure = Some(Failure::Unavailable);
                        None
                    }
                }
            }
            None => {
                failure = Some(Failure::Unavailable);
                None
            }
        }
    } else {
        None
    };
    for (pipe, stream) in [
        (
            child
                .stdout()
                .take()
                .map(|p| Box::new(p) as Box<dyn Read + Send>),
            Stream::Stdout,
        ),
        (
            child
                .stderr()
                .take()
                .map(|p| Box::new(p) as Box<dyn Read + Send>),
            Stream::Stderr,
        ),
    ] {
        match pipe.and_then(|p| capture(p, stream).ok()) {
            Some(handle) => captures.push(handle),
            None => {
                failure = Some(Failure::Unavailable);
                break;
            }
        }
    }
    let mut status = None;
    while failure.is_none() {
        if let Some(reason) = stop() {
            failure = Some(reason);
            break;
        }
        // The Windows job wrapper's try_wait also waits for descendants. Observe
        // the direct leader first, then reach job-wide termination even when a
        // successful leader left descendants holding inherited capture pipes.
        #[cfg(windows)]
        let poll = child.inner_mut().try_wait();
        #[cfg(not(windows))]
        let poll = child.try_wait();
        match poll {
            Ok(Some(value)) => {
                status = Some(value);
                break;
            }
            Ok(None) => thread::sleep(Duration::from_millis(1)),
            Err(_) => failure = Some(Failure::Unavailable),
        }
    }
    let _ = child.start_kill();
    let until = Instant::now() + CLEANUP;
    let mut reaped = false;
    while Instant::now() < until {
        if let Ok(Some(value)) = child.try_wait() {
            status.get_or_insert(value);
            reaped = true;
        }
        if reaped
            && captures.iter().all(|h| h.is_finished())
            && writer.as_ref().is_none_or(|h| h.is_finished())
        {
            break;
        }
        thread::sleep(Duration::from_millis(1));
    }
    if !reaped {
        while !matches!(child.try_wait(), Ok(Some(_))) {
            thread::sleep(Duration::from_millis(5));
        }
        return Err(Failure::Cleanup);
    }
    if captures.iter().any(|h| !h.is_finished())
        || writer.as_ref().is_some_and(|h| !h.is_finished())
    {
        return Err(Failure::Cleanup);
    }
    let input_failed = writer.is_some_and(|handle| !matches!(handle.join(), Ok(Ok(()))));
    let mut outputs = Vec::new();
    for handle in captures {
        outputs.push(
            handle
                .join()
                .map_err(|_| Failure::Unavailable)?
                .map_err(|_| Failure::Unavailable)?,
        );
    }
    if let Some(failure) = failure {
        return Err(failure);
    }
    if input_failed {
        return Err(Failure::Unavailable);
    }
    if outputs.len() != 2 {
        return Err(Failure::Unavailable);
    }
    Ok(Completed {
        status: status.ok_or(Failure::Unavailable)?,
        outputs,
    })
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::sync::mpsc;

    fn shell(script: &str) -> Command {
        let mut command = Command::new("/bin/sh");
        command.args(["-c", script]);
        command
    }

    fn capture_bytes(
        pipe: Box<dyn Read + Send>,
        _stream: Stream,
    ) -> io::Result<JoinHandle<io::Result<Vec<u8>>>> {
        thread::Builder::new().spawn(move || {
            let mut bytes = Vec::new();
            pipe.take(128 * 1024).read_to_end(&mut bytes)?;
            Ok(bytes)
        })
    }

    fn bounded(
        work: impl FnOnce() -> Result<Completed<Vec<u8>>, Failure> + Send + 'static,
    ) -> Result<Completed<Vec<u8>>, Failure> {
        let (send, receive) = mpsc::sync_channel(1);
        thread::spawn(move || {
            let _ = send.send(work());
        });
        receive
            .recv_timeout(Duration::from_secs(3))
            .expect("owned fake process must acknowledge cleanup")
    }

    #[test]
    fn unchanged_owned_wrapper_disconnects_stdin_and_captures_both_streams() {
        let result = bounded(|| {
            owned(
                shell("cat; printf 'stdout'; printf 'stderr' >&2"),
                || None,
                capture_bytes,
            )
        })
        .unwrap();
        assert!(result.status.success());
        assert!(result.outputs.contains(&b"stdout".to_vec()));
        assert!(result.outputs.contains(&b"stderr".to_vec()));
    }

    #[test]
    fn owned_input_preserves_exact_bytes_and_closes_without_extra_newline() {
        let expected = b"literal \0 UTF-8 \xe6\x97\xa5\nlast".to_vec();
        let input = expected.clone();
        let result =
            bounded(move || owned_with_input(shell("cat"), input, || None, capture_bytes)).unwrap();
        assert!(result.status.success());
        assert!(result.outputs.contains(&expected));
    }

    #[test]
    fn owned_input_rejects_over_limit_before_command_or_capture() {
        let result: Result<Completed<Vec<u8>>, Failure> = owned_with_input(
            shell("exit 99"),
            vec![b'x'; 64 * 1024 + 1],
            || None,
            |_, _| panic!("capture must not start"),
        );
        assert!(matches!(result, Err(Failure::Limit)));
    }

    #[test]
    fn stopped_input_request_never_starts_command_or_writer() {
        let result: Result<Completed<Vec<u8>>, Failure> = owned_with_input(
            shell("exit 99"),
            b"payload".to_vec(),
            || Some(Failure::Cancelled),
            |_, _| panic!("capture must not start"),
        );
        assert!(matches!(result, Err(Failure::Cancelled)));
    }

    #[test]
    fn blocked_input_writer_and_descendants_participate_in_cleanup() {
        let result = bounded(|| {
            let deadline = Instant::now() + Duration::from_millis(300);
            owned_with_input(
                shell("sleep 10 & wait"),
                vec![b'x'; 64 * 1024],
                || (Instant::now() >= deadline).then_some(Failure::Timeout),
                capture_bytes,
            )
        });
        assert!(matches!(result, Err(Failure::Timeout | Failure::Cleanup)));
    }

    #[test]
    fn input_capture_setup_failure_still_terminates_owned_writer_and_child() {
        let result: Result<Completed<Vec<u8>>, Failure> = bounded(|| {
            owned_with_input(
                shell("sleep 10"),
                vec![b'x'; 64 * 1024],
                || None,
                |_, _| Err(io::Error::other("fixture capture unavailable")),
            )
        });
        assert!(matches!(
            result,
            Err(Failure::Unavailable | Failure::Cleanup)
        ));
    }

    #[test]
    fn unacknowledged_capture_cleanup_is_not_success_or_an_unbounded_join() {
        use std::sync::{
            Arc,
            atomic::{AtomicBool, Ordering},
        };
        struct Release(Arc<AtomicBool>);
        impl Drop for Release {
            fn drop(&mut self) {
                self.0.store(true, Ordering::Release);
            }
        }
        let release = Arc::new(AtomicBool::new(false));
        let _release_on_exit = Release(release.clone());
        let result = bounded(move || {
            owned_with_input(
                shell("cat"),
                b"exact".to_vec(),
                || None,
                |pipe, _| {
                    let release = release.clone();
                    thread::Builder::new().spawn(move || {
                        // Consume the real pipe, then deliberately withhold fixture
                        // acknowledgement until the foreground has returned.
                        let mut bytes = Vec::new();
                        pipe.take(1024).read_to_end(&mut bytes)?;
                        while !release.load(Ordering::Acquire) {
                            thread::sleep(Duration::from_millis(1));
                        }
                        Ok(bytes)
                    })
                },
            )
        });
        assert!(matches!(result, Err(Failure::Cleanup)));
    }
}
