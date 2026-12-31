//! Native foreground guards shared by author waiting and post-write handoff.
//! The caller is the only input owner. Infallible cliclack spinner operations
//! cannot expose every output failure; fallible plain-output/restoration errors
//! are retained separately from the operation that first failed.
use std::io;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WaitLabel {
    AuthorSuggestions,
    ClipboardCopy,
    BadgeMetadata,
}

impl WaitLabel {
    fn text(self) -> &'static str {
        match self {
            Self::AuthorSuggestions => "Finding author suggestions…",
            Self::ClipboardCopy => "Attempting clipboard copy…",
            Self::BadgeMetadata => "Finding repository metadata…",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TerminalAction {
    EnterRawMode,
    StartIndicator,
    PollInput,
    ReadInput,
    Disclosure,
    CopyChoice,
    EditInput,
    RetryChoice,
    Feedback,
    ClearIndicator,
    RestoreTerminal,
}

#[derive(Debug)]
pub(super) struct TerminalIssue {
    pub(super) action: TerminalAction,
    pub(super) source: io::Error,
}

#[derive(Debug, Default)]
pub(super) struct TerminalCleanupFailures {
    pub(super) indicator_clear: Option<io::Error>,
    pub(super) terminal_restore: Option<io::Error>,
    pub(super) cancellation_feedback: Option<io::Error>,
}

impl TerminalCleanupFailures {
    pub(super) fn is_empty(&self) -> bool {
        self.indicator_clear.is_none()
            && self.terminal_restore.is_none()
            && self.cancellation_feedback.is_none()
    }
}

#[derive(Debug)]
pub(super) struct TerminalFailure {
    pub(super) primary: TerminalIssue,
    pub(super) cleanup: TerminalCleanupFailures,
}

impl TerminalFailure {
    fn new(action: TerminalAction, source: io::Error) -> Self {
        Self {
            primary: TerminalIssue { action, source },
            cleanup: Default::default(),
        }
    }

    /// Compatibility adapter for the old author constructors: a failed explicit
    /// cleanup used to take precedence over their original construction failure.
    pub(super) fn into_legacy(self) -> io::Error {
        self.cleanup
            .terminal_restore
            .or(self.cleanup.indicator_clear)
            .unwrap_or(self.primary.source)
    }
}

pub(super) struct WaitIndicator {
    native: Option<cliclack::ProgressBar>,
    plain_line: bool,
}

impl WaitIndicator {
    #[cfg(test)]
    pub(super) fn is_idle_for_tests(&self) -> bool {
        self.native.is_none() && !self.plain_line
    }
    pub(super) fn start_preserving(
        label: WaitLabel,
        pending: bool,
        basic: bool,
    ) -> Result<Self, TerminalFailure> {
        Self::start_with(label, pending, basic, || {
            console::Term::stderr().write_line(&format!("│  {}", label.text()))?;
            #[cfg(test)]
            fault(Fault::Write)?;
            Ok(())
        })
    }

    pub(super) fn start_with(
        label: WaitLabel,
        pending: bool,
        basic: bool,
        write_plain: impl FnOnce() -> io::Result<()>,
    ) -> Result<Self, TerminalFailure> {
        let mut guard = Self {
            native: pending.then(|| {
                let spinner = cliclack::spinner();
                spinner.start(label.text());
                spinner
            }),
            plain_line: pending && basic,
        };
        if guard.plain_line
            && let Err(source) = write_plain()
        {
            let mut failure = TerminalFailure::new(TerminalAction::StartIndicator, source);
            failure.cleanup.indicator_clear = guard.clear().err();
            return Err(failure);
        }
        Ok(guard)
    }

    pub(super) fn clear(&mut self) -> io::Result<()> {
        if let Some(spinner) = &self.native {
            spinner.clear();
        }
        if self.plain_line {
            let result = console::Term::stderr().clear_last_lines(1);
            if result.is_ok() {
                self.plain_line = false;
            }
            result?;
        }
        #[cfg(test)]
        fault(Fault::Clear)?;
        Ok(())
    }
}

impl Drop for WaitIndicator {
    fn drop(&mut self) {
        let _ = self.clear();
    }
}

#[cfg(not(windows))]
pub(super) struct RawMode {
    restore: bool,
}

#[cfg(not(windows))]
impl RawMode {
    pub(super) fn enter_preserving() -> Result<Self, TerminalFailure> {
        Self::enter_with(|| {
            crossterm::terminal::enable_raw_mode()?;
            #[cfg(test)]
            fault(Fault::Enable)?;
            Ok(())
        })
    }

    pub(super) fn enter_with(
        enable: impl FnOnce() -> io::Result<()>,
    ) -> Result<Self, TerminalFailure> {
        let restore = !crossterm::terminal::is_raw_mode_enabled()
            .map_err(|source| TerminalFailure::new(TerminalAction::EnterRawMode, source))?;
        let mut guard = Self { restore };
        if restore && let Err(source) = enable() {
            let mut failure = TerminalFailure::new(TerminalAction::EnterRawMode, source);
            failure.cleanup.terminal_restore = guard.restore().err();
            return Err(failure);
        }
        Ok(guard)
    }

    pub(super) fn restore(&mut self) -> io::Result<()> {
        if self.restore {
            crossterm::terminal::disable_raw_mode()?;
            self.restore = false;
        }
        // Inject only after real restoration, so PTYs still prove actual modes.
        #[cfg(test)]
        fault(Fault::Restore)?;
        Ok(())
    }
}

#[cfg(windows)]
pub(super) struct RawMode {
    handle: windows_sys::Win32::Foundation::HANDLE,
    mode: u32,
    restore: bool,
}

#[cfg(windows)]
impl RawMode {
    pub(super) fn enter_preserving() -> Result<Self, TerminalFailure> {
        use windows_sys::Win32::System::Console::{GetConsoleMode, GetStdHandle, STD_INPUT_HANDLE};
        // SAFETY: borrowed console handle and valid output pointer.
        let handle = unsafe { GetStdHandle(STD_INPUT_HANDLE) };
        let mut mode = 0;
        if unsafe { GetConsoleMode(handle, &mut mode) } == 0 {
            return Err(TerminalFailure::new(
                TerminalAction::EnterRawMode,
                io::Error::last_os_error(),
            ));
        }
        let mut guard = Self {
            handle,
            mode,
            restore: true,
        };
        let enabled = crossterm::terminal::enable_raw_mode().and_then(|()| {
            #[cfg(test)]
            fault(Fault::Enable)?;
            Ok(())
        });
        if let Err(source) = enabled {
            let mut failure = TerminalFailure::new(TerminalAction::EnterRawMode, source);
            failure.cleanup.terminal_restore = guard.restore().err();
            return Err(failure);
        }
        Ok(guard)
    }

    pub(super) fn restore(&mut self) -> io::Result<()> {
        use windows_sys::Win32::System::Console::SetConsoleMode;
        if self.restore {
            // SAFETY: restore exactly the original mode of the borrowed handle.
            if unsafe { SetConsoleMode(self.handle, self.mode) } == 0 {
                return Err(io::Error::last_os_error());
            }
            self.restore = false;
        }
        #[cfg(test)]
        fault(Fault::Restore)?;
        Ok(())
    }
}

impl Drop for RawMode {
    fn drop(&mut self) {
        let _ = self.restore();
    }
}

// Private, one-shot test faults, never a release environment protocol. Real
// cleanup precedes the injected error so the parent can inspect terminal state.
#[cfg(test)]
#[derive(Clone, Copy)]
pub(super) enum Fault {
    Clear,
    Restore,
    Enable,
    Write,
}

#[cfg(test)]
thread_local! {
    static CLEAR: std::cell::RefCell<Option<io::Error>> = const { std::cell::RefCell::new(None) };
    static RESTORE: std::cell::RefCell<Option<io::Error>> = const { std::cell::RefCell::new(None) };
    static ENABLE: std::cell::RefCell<Option<io::Error>> = const { std::cell::RefCell::new(None) };
    static WRITE: std::cell::RefCell<Option<io::Error>> = const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
pub(super) fn inject(kind: Fault, error: io::Error) {
    match kind {
        Fault::Clear => CLEAR.with(|slot| *slot.borrow_mut() = Some(error)),
        Fault::Restore => RESTORE.with(|slot| *slot.borrow_mut() = Some(error)),
        Fault::Enable => ENABLE.with(|slot| *slot.borrow_mut() = Some(error)),
        Fault::Write => WRITE.with(|slot| *slot.borrow_mut() = Some(error)),
    }
}

#[cfg(test)]
fn fault(kind: Fault) -> io::Result<()> {
    let error = match kind {
        Fault::Clear => CLEAR.with(|slot| slot.borrow_mut().take()),
        Fault::Restore => RESTORE.with(|slot| slot.borrow_mut().take()),
        Fault::Enable => ENABLE.with(|slot| slot.borrow_mut().take()),
        Fault::Write => WRITE.with(|slot| slot.borrow_mut().take()),
    };
    error.map_or(Ok(()), Err)
}
