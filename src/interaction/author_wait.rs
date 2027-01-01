//! The foreground alone reads keys between native cliclack prompts.
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};

use crate::author_discovery::{Choice, Preparation, Status};

pub(super) fn snapshot(
    preparation: &Preparation,
    cancelled: &AtomicBool,
    basic: bool,
) -> io::Result<Vec<Choice>> {
    preparation.enter_author();
    if preparation.status() == Status::Pending
        && let Err(error) = wait(preparation, cancelled, basic)
    {
        // Close publication immediately; the owning handle performs bounded
        // process cleanup on exit. Never add its cleanup budget to this wait loop.
        let _ = preparation.close_and_snapshot();
        return Err(error);
    }
    // Also surface Fatal and any fatal error racing the last status check.
    preparation.close_and_snapshot()
}

fn wait(preparation: &Preparation, cancelled: &AtomicBool, basic: bool) -> io::Result<()> {
    let mut raw = RawMode::enter()?;
    let result = (|| {
        let mut spinner = Spinner::new(preparation.status() == Status::Pending, basic)?;
        let result = (|| {
            while preparation.status() == Status::Pending {
                if poll_events(Duration::from_millis(20))?
                    && let Event::Key(key) = event::read()?
                    && key.kind != KeyEventKind::Release
                    && (key.code == KeyCode::Esc
                        || (matches!(key.code, KeyCode::Char('c' | 'C'))
                            && key.modifiers.contains(KeyModifiers::CONTROL)))
                {
                    cancelled.store(true, Ordering::Relaxed);
                    return Err(io::ErrorKind::Interrupted.into());
                }
            }
            Ok(())
        })();
        spinner
            .clear()
            .map_err(|error| wait_failure("clear the author loading indicator", error))?;
        result
    })();
    // A restoration error is an operational error, even after an observed key.
    // Explicit restoration is fallible; Drop is only a best-effort backup.
    raw.restore()
        .map_err(|error| wait_failure("restore the terminal after author waiting", error))?;
    result
}

fn poll_events(timeout: Duration) -> io::Result<bool> {
    #[cfg(all(test, unix))]
    if let Some(result) =
        TEST_POLL.with(|poll| poll.borrow_mut().as_mut().map(|poll| poll(timeout)))
    {
        return result;
    }
    event::poll(timeout)
}

// The terminal driver retains its real PTY so cleanup and restoration remain
// observable. Only the foreground poll result is injectable, only in unit builds;
// no release environment switch or competing terminal reader is introduced.
#[cfg(all(test, unix))]
type TestPoll = Box<dyn FnMut(Duration) -> io::Result<bool>>;

#[cfg(all(test, unix))]
thread_local! {
    static TEST_POLL: std::cell::RefCell<Option<TestPoll>> = const { std::cell::RefCell::new(None) };
}

#[cfg(all(test, unix))]
pub(super) struct TestPollScope;

#[cfg(all(test, unix))]
pub(super) fn inject_poll_for_tests(poll: TestPoll) -> TestPollScope {
    TEST_POLL.with(|slot| {
        assert!(slot.borrow().is_none());
        *slot.borrow_mut() = Some(poll);
    });
    TestPollScope
}

#[cfg(all(test, unix))]
impl Drop for TestPollScope {
    fn drop(&mut self) {
        TEST_POLL.with(|slot| *slot.borrow_mut() = None);
    }
}

// Only these fallible operations are replaceable in controlled PTY unit tests.
// Cleanup still uses the real console/crossterm operations and the same guard.
#[cfg(all(test, unix))]
type TestRawEnable = Box<dyn FnOnce() -> io::Result<()>>;

#[cfg(all(test, unix))]
thread_local! {
    static TEST_PLAIN_WRITE_ERROR: std::cell::RefCell<Option<io::Error>> = const { std::cell::RefCell::new(None) };
    static TEST_RAW_ENABLE: std::cell::RefCell<Option<TestRawEnable>> = const { std::cell::RefCell::new(None) };
}

#[cfg(all(test, unix))]
pub(super) struct TestTerminalOperations;

#[cfg(all(test, unix))]
pub(super) fn inject_terminal_operations_for_tests(
    plain_write_error: Option<io::Error>,
    raw_enable: Option<TestRawEnable>,
) -> TestTerminalOperations {
    TEST_PLAIN_WRITE_ERROR.with(|slot| {
        assert!(slot.borrow().is_none());
        *slot.borrow_mut() = plain_write_error;
    });
    TEST_RAW_ENABLE.with(|slot| {
        assert!(slot.borrow().is_none());
        *slot.borrow_mut() = raw_enable;
    });
    TestTerminalOperations
}

#[cfg(all(test, unix))]
impl Drop for TestTerminalOperations {
    fn drop(&mut self) {
        TEST_PLAIN_WRITE_ERROR.with(|slot| *slot.borrow_mut() = None);
        TEST_RAW_ENABLE.with(|slot| *slot.borrow_mut() = None);
    }
}

fn write_plain_wait_line() -> io::Result<()> {
    #[cfg(all(test, unix))]
    if let Some(error) = TEST_PLAIN_WRITE_ERROR.with(|slot| slot.borrow_mut().take()) {
        return Err(error);
    }
    console::Term::stderr().write_line("│  Finding author suggestions…")
}

#[cfg(not(windows))]
fn enable_wait_raw_mode() -> io::Result<()> {
    #[cfg(all(test, unix))]
    if let Some(enable) = TEST_RAW_ENABLE.with(|slot| slot.borrow_mut().take()) {
        return enable();
    }
    crossterm::terminal::enable_raw_mode()
}

fn wait_failure(action: &str, error: io::Error) -> io::Error {
    // Keep an operational Interrupted distinguishable from the bare Interrupted
    // returned for an observed key, even if clearing/restoring failed after it.
    io::Error::new(error.kind(), format!("Could not {action}: {error}"))
}

struct Spinner {
    guard: super::foreground_wait::WaitIndicator,
}

impl Spinner {
    fn new(pending: bool, basic: bool) -> io::Result<Self> {
        super::foreground_wait::WaitIndicator::start_with(
            super::foreground_wait::WaitLabel::AuthorSuggestions,
            pending,
            basic,
            write_plain_wait_line,
        )
        .map(|guard| Self { guard })
        .map_err(super::foreground_wait::TerminalFailure::into_legacy)
    }

    fn clear(&mut self) -> io::Result<()> {
        self.guard.clear()
    }
}

impl Drop for Spinner {
    fn drop(&mut self) {
        let _ = self.clear();
    }
}

struct RawMode {
    guard: super::foreground_wait::RawMode,
}

impl RawMode {
    fn enter() -> io::Result<Self> {
        #[cfg(not(windows))]
        let result = super::foreground_wait::RawMode::enter_with(enable_wait_raw_mode);
        #[cfg(windows)]
        let result = super::foreground_wait::RawMode::enter_preserving();
        result
            .map(|guard| Self { guard })
            .map_err(super::foreground_wait::TerminalFailure::into_legacy)
    }

    fn restore(&mut self) -> io::Result<()> {
        self.guard.restore()
    }
}

impl Drop for RawMode {
    fn drop(&mut self) {
        let _ = self.restore();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn terminal_operation_overrides_are_one_shot_and_scoped_even_when_unused() {
        let directory = tempfile::tempdir().unwrap();
        let error = std::fs::File::open(directory.path().join("missing")).unwrap_err();
        let kind = error.kind();
        let code = error.raw_os_error();
        {
            let _scope = inject_terminal_operations_for_tests(
                Some(error),
                Some(Box::new(|| {
                    Err(io::Error::new(io::ErrorKind::Interrupted, "enable failed"))
                })),
            );
            let error = write_plain_wait_line().unwrap_err();
            assert_eq!(error.kind(), kind);
            assert_eq!(error.raw_os_error(), code);
            let error = enable_wait_raw_mode().unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::Interrupted);
            assert_eq!(error.to_string(), "enable failed");
            TEST_PLAIN_WRITE_ERROR.with(|slot| assert!(slot.borrow().is_none()));
            TEST_RAW_ENABLE.with(|slot| assert!(slot.borrow().is_none()));
        }
        let invoked = std::rc::Rc::new(std::cell::Cell::new(false));
        let callback_invoked = invoked.clone();
        {
            let _scope = inject_terminal_operations_for_tests(
                Some(io::ErrorKind::BrokenPipe.into()),
                Some(Box::new(move || {
                    callback_invoked.set(true);
                    Ok(())
                })),
            );
        }
        assert!(!invoked.get());
        TEST_PLAIN_WRITE_ERROR.with(|slot| assert!(slot.borrow().is_none()));
        TEST_RAW_ENABLE.with(|slot| assert!(slot.borrow().is_none()));
    }

    #[cfg(unix)]
    #[test]
    fn injected_poll_scope_releases_its_callback_and_can_be_reinstalled() {
        use std::cell::Cell;
        use std::rc::Rc;

        let calls = Rc::new(Cell::new(0));
        let observed = calls.clone();
        {
            let _scope = inject_poll_for_tests(Box::new(move |timeout| {
                assert_eq!(timeout, Duration::from_millis(20));
                observed.set(observed.get() + 1);
                Ok(true)
            }));
            assert!(poll_events(Duration::from_millis(20)).unwrap());
            assert_eq!(calls.get(), 1);
        }
        TEST_POLL.with(|slot| assert!(slot.borrow().is_none()));
        let _scope = inject_poll_for_tests(Box::new(|_| Ok(false)));
        assert!(!poll_events(Duration::ZERO).unwrap());
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn already_ready_wait_indicator_has_no_native_or_plain_output_to_clear() {
        for basic in [false, true] {
            let mut spinner = Spinner::new(false, basic).unwrap();
            assert!(spinner.guard.is_idle_for_tests());
            spinner.clear().unwrap();
            spinner.clear().unwrap();
            assert!(spinner.guard.is_idle_for_tests());
        }
    }

    #[test]
    fn terminal_interruption_after_an_observed_key_is_not_reported_as_deliberate_cancellation() {
        for action in [
            "clear the author loading indicator",
            "restore the terminal after author waiting",
        ] {
            let failure = wait_failure(action, io::ErrorKind::Interrupted.into());
            assert!(failure.get_ref().is_some());
            let error = super::super::finish_input::<()>(Err(failure), true, || {
                panic!("an operational terminal failure must not become a cancellation report")
            })
            .unwrap_err();
            assert!(!super::super::is_reported_cancellation(&error));
            assert!(error.to_string().contains(action));
        }
    }
}
