//! Inactive post-write manual UI. No installer, provider, remote or dispatch
//! work starts here. One borrowed GuidedSession owns every native control.
use std::{fmt, io, time::Duration};

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use hydragen::{
    badges::install::{self, HandoffChecker, ReadmeVerification, VerificationReason},
    diagnostic_text::display,
};

use super::{
    GuidedSession,
    foreground_wait::{
        RawMode, TerminalAction, TerminalCleanupFailures, TerminalFailure, TerminalIssue,
        WaitIndicator, WaitLabel,
    },
};
use crate::{
    badge_clipboard::{
        CleanupState, ClipboardSession, CopyAttempt, CopyFailure, CopyObservation, CopyState,
        StopReason,
    },
    diagnostic_body::Diagnostic,
};

#[derive(Debug)]
pub(super) struct HandoffState {
    installed: install::Installed,
    latest_verification: Option<ReadmeVerification>,
    final_copy: Option<CopyObservation>,
}

impl HandoffState {
    pub(super) fn installed(&self) -> &install::Installed {
        &self.installed
    }
    pub(super) fn latest_verification(&self) -> Option<&ReadmeVerification> {
        self.latest_verification.as_ref()
    }
    pub(super) fn final_copy(&self) -> Option<CopyObservation> {
        self.final_copy
    }
    pub(super) fn into_installed(self) -> install::Installed {
        self.installed
    }
    /// Transfer execution history and later observations without conflating them.
    pub(super) fn into_parts(
        self,
    ) -> (
        install::Installed,
        Option<ReadmeVerification>,
        Option<CopyObservation>,
    ) {
        (self.installed, self.latest_verification, self.final_copy)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Disposition {
    Verified,
    ContinuedUnverified,
}

#[derive(Debug)]
pub(super) struct HandoffCompletion {
    state: HandoffState,
    disposition: Disposition,
}

impl HandoffCompletion {
    pub(super) fn state(&self) -> &HandoffState {
        &self.state
    }
    pub(super) fn disposition(&self) -> Disposition {
        self.disposition
    }
    pub(super) fn into_state(self) -> HandoffState {
        self.state
    }
}

#[derive(Debug)]
pub(super) enum HandoffCause {
    InvalidContext(install::ManualHandoffUnavailable),
    UnsafeSnippet,
    Verification(install::VerificationError),
    Terminal(TerminalIssue),
    Cancelled { input: Option<io::Error> },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CancelDelivery {
    NotAttempted,
    Delivered,
    Failed,
}

pub(super) struct HandoffFailure {
    state: HandoffState,
    cause: HandoffCause,
    cleanup: TerminalCleanupFailures,
    cancellation_delivery: CancelDelivery,
}

impl HandoffFailure {
    pub(super) fn state(&self) -> &HandoffState {
        &self.state
    }
    pub(super) fn cause(&self) -> &HandoffCause {
        &self.cause
    }
    pub(super) fn cleanup(&self) -> &TerminalCleanupFailures {
        &self.cleanup
    }
    pub(super) fn cancellation_delivery(&self) -> CancelDelivery {
        self.cancellation_delivery
    }
    pub(super) fn into_state(self) -> HandoffState {
        self.state
    }
    pub(super) fn is_reported_cancellation(&self) -> bool {
        matches!(self.cause, HandoffCause::Cancelled { .. })
            && self.cleanup.is_empty()
            && self.cancellation_delivery == CancelDelivery::Delivered
    }
    pub(super) fn diagnostic(&self) -> Diagnostic {
        self.diagnostic_in(&crate::diagnostic_paths::PathContext::default())
    }

    pub(crate) fn diagnostic_in(&self, paths: &crate::diagnostic_paths::PathContext) -> Diagnostic {
        use crate::diagnostic_body::DiagnosticText as Text;
        let headline = match &self.cause {
            HandoffCause::InvalidContext(_) => {
                "This installation did not execute a manual README handoff."
            }
            HandoffCause::UnsafeSnippet => {
                "The prepared badge snippet contains unsafe terminal controls."
            }
            HandoffCause::Verification(_) => "Could not verify the manually edited README.",
            HandoffCause::Terminal(_) => "Could not complete README handoff interaction.",
            HandoffCause::Cancelled { .. } if self.cleanup.is_empty() => {
                "Support badge setup cancelled."
            }
            HandoffCause::Cancelled { .. } => {
                "Support badge setup was cancelled, but terminal cleanup or feedback failed."
            }
        };
        let mut model = Diagnostic::new(Text::prose(headline));
        match &self.cause {
            HandoffCause::Verification(error) => {
                let nested = crate::diagnostics::badge_verification_diagnostic(error, paths);
                model.details.push(nested.summary);
                model.details.extend(nested.details);
                if let Some(state) = nested.state {
                    model.details.push(state);
                }
            }
            HandoffCause::Terminal(issue) => {
                model.details.push(
                    Text::prose("Could not ")
                        .then_prose(action_text(issue.action))
                        .then_prose("."),
                );
                model
                    .details
                    .field("Cause:", display(&issue.source).to_string());
            }
            _ => (),
        }
        for (label, error) in [
            ("Indicator cleanup:", &self.cleanup.indicator_clear),
            ("Terminal restoration:", &self.cleanup.terminal_restore),
            (
                "Cancellation feedback:",
                &self.cleanup.cancellation_feedback,
            ),
        ] {
            if let Some(error) = error {
                model.details.field(label, display(error).to_string());
            }
        }
        crate::diagnostics::badge_ledger_details(
            &self.state.installed.ledger,
            paths,
            &mut model.details,
        );
        model.state = Some(Text::prose(
            "Remote settings were not changed by this local step.",
        ));
        model.correction = Some(Text::prose(
            "Inspect the retained files and output destination before continuing; manual README edits were not undone.",
        ));
        model
    }
}

impl fmt::Debug for HandoffFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HandoffFailure")
            .field("cause", &self.cause)
            .field("cleanup", &self.cleanup)
            .field("cancellation_delivery", &self.cancellation_delivery)
            .finish_non_exhaustive()
    }
}

impl fmt::Display for HandoffFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.diagnostic().body())
    }
}

impl std::error::Error for HandoffFailure {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.cause {
            HandoffCause::Verification(error) => Some(error),
            HandoffCause::Terminal(issue) => Some(&issue.source),
            HandoffCause::Cancelled { input: Some(error) } => Some(error),
            _ => None,
        }
    }
}

#[derive(Debug)]
struct WorkFailure {
    cause: HandoffCause,
    cleanup: TerminalCleanupFailures,
}

impl WorkFailure {
    fn cause(cause: HandoffCause) -> Self {
        Self {
            cause,
            cleanup: Default::default(),
        }
    }
    fn terminal(action: TerminalAction, source: io::Error) -> Self {
        Self::cause(HandoffCause::Terminal(TerminalIssue { action, source }))
    }
}

impl From<TerminalFailure> for WorkFailure {
    fn from(failure: TerminalFailure) -> Self {
        Self {
            cause: HandoffCause::Terminal(failure.primary),
            cleanup: failure.cleanup,
        }
    }
}

/// The only production entry. Construction of `clipboard` is inert; only an
/// affirmative native action reaches begin_explicit_copy.
/// The caller must already have selected the eligible guided route; this is not
/// an alternative to the invocation's noninteractive policy.
pub(super) fn run(
    installed: install::Installed,
    session: &mut GuidedSession,
    clipboard: ClipboardSession,
) -> Result<HandoffCompletion, HandoffFailure> {
    run_with(
        installed,
        session,
        NativeCopyBackend {
            session: clipboard,
            active: None,
        },
        install::verify_manual,
    )
}

/// Exact combined-command test driver only. It exercises the same native
/// controls and read-only verifier, with no desktop helper route at all.
#[cfg(test)]
pub(super) fn run_inert_fixture(
    installed: install::Installed,
    session: &mut GuidedSession,
) -> Result<HandoffCompletion, HandoffFailure> {
    struct Inert;
    impl CopyBackend for Inert {
        fn begin(&mut self, _: &str) -> Result<(), CopyFailure> {
            Err(CopyFailure::HelperUnavailable)
        }
        fn poll(&mut self) -> Option<CopyObservation> {
            None
        }
        fn stop(&mut self, _: StopReason) -> Option<CopyObservation> {
            None
        }
        fn close(&mut self) -> Option<CopyObservation> {
            None
        }
    }
    run_with(installed, session, Inert, install::verify_manual)
}

trait CopyBackend {
    fn begin(&mut self, snippet: &str) -> Result<(), CopyFailure>;
    fn poll(&mut self) -> Option<CopyObservation>;
    fn stop(&mut self, reason: StopReason) -> Option<CopyObservation>;
    fn close(&mut self) -> Option<CopyObservation>;
}

struct NativeCopyBackend {
    session: ClipboardSession,
    active: Option<CopyAttempt>,
}

impl CopyBackend for NativeCopyBackend {
    fn begin(&mut self, snippet: &str) -> Result<(), CopyFailure> {
        self.active = Some(self.session.begin_explicit_copy(snippet)?);
        Ok(())
    }
    fn poll(&mut self) -> Option<CopyObservation> {
        self.active.as_ref().map(CopyAttempt::poll)
    }
    fn stop(&mut self, reason: StopReason) -> Option<CopyObservation> {
        self.active.as_ref().map(|attempt| attempt.stop(reason))
    }
    fn close(&mut self) -> Option<CopyObservation> {
        self.session.close()
    }
}

fn retain(slot: &mut Option<CopyObservation>, observation: Option<CopyObservation>) {
    if observation.is_some() {
        *slot = observation;
    }
}

fn run_with<B: CopyBackend>(
    installed: install::Installed,
    session: &mut GuidedSession,
    mut clipboard: B,
    mut verify: impl FnMut(
        &install::VerificationRequest,
    ) -> Result<ReadmeVerification, install::VerificationError>,
) -> Result<HandoffCompletion, HandoffFailure> {
    let mut latest_verification = None;
    let mut final_copy = None;
    let result = interact(
        &installed,
        session,
        &mut clipboard,
        &mut latest_verification,
        &mut final_copy,
        &mut verify,
    );
    finalize(
        installed,
        &mut clipboard,
        latest_verification,
        final_copy,
        result,
        |message| {
            deliver(session, TerminalAction::Feedback, || {
                cliclack::outro_cancel(message)
            })
        },
    )
}

fn finalize<B: CopyBackend>(
    installed: install::Installed,
    clipboard: &mut B,
    latest_verification: Option<ReadmeVerification>,
    mut final_copy: Option<CopyObservation>,
    result: Result<Disposition, WorkFailure>,
    report_cancel: impl FnOnce(&str) -> io::Result<()>,
) -> Result<HandoffCompletion, HandoffFailure> {
    // All terminal guard cleanup is attempted inside interact/wait_startup before
    // reaching here, even when construction or an earlier cleanup operation failed.
    let reason = if matches!(
        &result,
        Err(WorkFailure {
            cause: HandoffCause::Cancelled { .. },
            ..
        })
    ) {
        StopReason::Cancelled
    } else {
        StopReason::HandoffExit
    };
    retain(&mut final_copy, clipboard.stop(reason));
    retain(&mut final_copy, clipboard.close());
    let state = HandoffState {
        installed,
        latest_verification,
        final_copy,
    };
    match result {
        Ok(disposition) => Ok(HandoffCompletion { state, disposition }),
        Err(mut failure) => {
            let cancellation_delivery = if matches!(failure.cause, HandoffCause::Cancelled { .. }) {
                let message = format!(
                    "Support badge setup cancelled.\n{}\nManual README edits were not undone.",
                    ledger_text(&state.installed)
                );
                match report_cancel(&message) {
                    Ok(()) => CancelDelivery::Delivered,
                    Err(error) => {
                        failure.cleanup.cancellation_feedback = Some(error);
                        CancelDelivery::Failed
                    }
                }
            } else {
                CancelDelivery::NotAttempted
            };
            Err(HandoffFailure {
                state,
                cause: failure.cause,
                cleanup: failure.cleanup,
                cancellation_delivery,
            })
        }
    }
}

fn interact<B: CopyBackend>(
    installed: &install::Installed,
    session: &mut GuidedSession,
    clipboard: &mut B,
    latest: &mut Option<ReadmeVerification>,
    last_copy: &mut Option<CopyObservation>,
    verify: &mut impl FnMut(
        &install::VerificationRequest,
    ) -> Result<ReadmeVerification, install::VerificationError>,
) -> Result<Disposition, WorkFailure> {
    let view = installed
        .manual_handoff_view()
        .map_err(|error| WorkFailure::cause(HandoffCause::InvalidContext(error)))?;
    if !safe_snippet(view.snippet()) {
        return Err(WorkFailure::cause(HandoffCause::UnsafeSnippet));
    }
    let paths = if view.intended_readme_paths().len() == 1 {
        format!(
            "README: {}",
            display(view.intended_readme_paths()[0].display())
        )
    } else {
        format!(
            "README candidates:\n{}",
            view.intended_readme_paths()
                .iter()
                .map(|path| format!("  {}", display(path.display())))
                .collect::<Vec<_>>()
                .join("\n")
        )
    };
    info(
        session,
        TerminalAction::Disclosure,
        &format!(
            "Add this linked Hydragen support badge to your README.\n\n{paths}\n{}\n\nEdit the README in your editor. Hydragen will only read it when you check.",
            view.snippet()
        ),
    )?;
    begin_control(session, TerminalAction::CopyChoice);
    let copy = cliclack::confirm("Attempt to copy the snippet to your clipboard?")
        .initial_value(false)
        .interact();
    let copy = native_input(session, TerminalAction::CopyChoice, copy)?;
    if copy {
        copy_once(session, clipboard, view.snippet(), last_copy)?;
    }
    loop {
        observe_boundary(session, clipboard, last_copy)?;
        begin_control(session, TerminalAction::EditInput);
        let entered: io::Result<String> = {
            let _completion =
                session.action_completion(super::ActionCompletion::ReadmeCheckRequested);
            cliclack::input("Press Enter to check the README")
                .required(false)
                .interact()
        };
        native_input(session, TerminalAction::EditInput, entered)?;
        observe_boundary(session, clipboard, last_copy)?;
        let observation = verify(view.verification_request())
            .map_err(|error| WorkFailure::cause(HandoffCause::Verification(error)))?;
        *latest = Some(observation);
        if matches!(latest, Some(ReadmeVerification::Verified { .. })) {
            return Ok(Disposition::Verified);
        }
        let reason = match latest.as_ref().expect("just observed") {
            ReadmeVerification::Unverified { reason } => reason,
            _ => unreachable!(),
        };
        warning(session, unverified_message(reason))?;
        loop {
            observe_boundary(session, clipboard, last_copy)?;
            let retry = retry_safe(*last_copy);
            if !retry {
                info(
                    session,
                    TerminalAction::Feedback,
                    "Clipboard helper cleanup could not be confirmed.\nFurther clipboard attempts are unavailable in this handoff.",
                )?;
            }
            begin_control(session, TerminalAction::RetryChoice);
            let mut selector = cliclack::select("What would you like to do?")
                .item(Next::Continue, "Continue unverified", "")
                .item(Next::Edit, "Edit and check again", "")
                .initial_value(Next::Continue);
            if retry {
                selector = selector.item(Next::Copy, "Attempt clipboard copy again", "");
            }
            match native_input(session, TerminalAction::RetryChoice, selector.interact())? {
                Next::Continue => {
                    warning(session, continuation_message(reason, view.checker()))?;
                    return Ok(Disposition::ContinuedUnverified);
                }
                Next::Edit => break,
                Next::Copy => {
                    retain(last_copy, clipboard.stop(StopReason::Retry));
                    if last_copy.is_none_or(|value| value.cleanup == CleanupState::Acknowledged) {
                        copy_once(session, clipboard, view.snippet(), last_copy)?;
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Next {
    Continue,
    Edit,
    Copy,
}

fn native_input<T>(
    session: &GuidedSession,
    action: TerminalAction,
    result: io::Result<T>,
) -> Result<T, WorkFailure> {
    result.map_err(|source| {
        if session.handoff_cancel_observed() && bare_interrupted(&source) {
            WorkFailure::cause(HandoffCause::Cancelled {
                input: Some(source),
            })
        } else {
            WorkFailure::terminal(action, source)
        }
    })
}

fn begin_control(session: &mut GuidedSession, action: TerminalAction) {
    session.begin_handoff_control();
    #[cfg(test)]
    TEST_CONTROL.with(|slot| {
        if let Some(observe) = slot.borrow_mut().as_mut() {
            observe(action);
        }
    });
    #[cfg(not(test))]
    let _ = action;
}

fn bare_interrupted(error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::Interrupted
        && error.raw_os_error().is_none()
        && error.get_ref().is_none()
}

fn safe_snippet(snippet: &str) -> bool {
    let mut chars = snippet.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\r' {
            if chars.next() != Some('\n') {
                return false;
            }
        } else if ch != '\n' && (ch.is_control() || ('\u{7f}'..='\u{9f}').contains(&ch)) {
            return false;
        }
    }
    true
}

fn retry_safe(observation: Option<CopyObservation>) -> bool {
    observation.is_none_or(|value| {
        matches!(
            value.cleanup,
            CleanupState::NotRequested | CleanupState::Acknowledged
        )
    })
}

fn copy_once<B: CopyBackend>(
    session: &mut GuidedSession,
    clipboard: &mut B,
    snippet: &str,
    last: &mut Option<CopyObservation>,
) -> Result<(), WorkFailure> {
    if let Err(reason) = clipboard.begin(snippet) {
        warning(
            session,
            &format!(
                "Clipboard copy could not complete ({}). Select and copy the snippet above instead.",
                copy_failure_text(reason)
            ),
        )?;
        return Ok(());
    }
    retain(last, clipboard.poll());
    if last.is_some_and(|value| value.state == CopyState::Starting) {
        wait_startup(session, clipboard, last)?;
    }
    if let Some(observation) = *last {
        copy_feedback(session, observation)?;
    }
    Ok(())
}

fn wait_startup<B: CopyBackend>(
    session: &mut GuidedSession,
    clipboard: &mut B,
    last: &mut Option<CopyObservation>,
) -> Result<(), WorkFailure> {
    // The backend owns the non-renewing startup deadline. No extra wait budget.
    let mut raw = RawMode::enter_preserving().map_err(WorkFailure::from)?;
    retain(last, clipboard.poll());
    let pending = last.is_some_and(|value| value.state == CopyState::Starting);
    let indicator = WaitIndicator::start_preserving(
        WaitLabel::ClipboardCopy,
        pending,
        session.presentation.basic,
    );
    let mut result = match indicator {
        Ok(mut indicator) => {
            let mut result = (|| {
                loop {
                    retain(last, clipboard.poll());
                    if !last.is_some_and(|value| value.state == CopyState::Starting) {
                        return Ok(());
                    }
                    if poll_events(Duration::from_millis(20))
                        .map_err(|error| WorkFailure::terminal(TerminalAction::PollInput, error))?
                    {
                        let event = event::read().map_err(|error| {
                            WorkFailure::terminal(TerminalAction::ReadInput, error)
                        })?;
                        #[cfg(test)]
                        TEST_EVENT.with(|slot| {
                            if let Some(observe) = slot.borrow_mut().as_mut() {
                                observe(&event);
                            }
                        });
                        // Consume only keys actually observed in this wait. No
                        // universal purge or race-free handover is promised.
                        if let Event::Key(key) = event
                            && key.kind != KeyEventKind::Release
                            && (key.code == KeyCode::Esc
                                || (matches!(key.code, KeyCode::Char('c' | 'C'))
                                    && key.modifiers.contains(KeyModifiers::CONTROL)))
                        {
                            return Err(WorkFailure::cause(HandoffCause::Cancelled {
                                input: None,
                            }));
                        }
                    }
                }
            })();
            if result.is_err() {
                let reason = if matches!(
                    &result,
                    Err(WorkFailure {
                        cause: HandoffCause::Cancelled { .. },
                        ..
                    })
                ) {
                    StopReason::Cancelled
                } else {
                    StopReason::HandoffExit
                };
                retain(last, clipboard.stop(reason));
            }
            if let Err(error) = indicator.clear() {
                add_cleanup(&mut result, TerminalAction::ClearIndicator, error);
            }
            result
        }
        Err(failure) => {
            retain(last, clipboard.stop(StopReason::HandoffExit));
            Err(failure.into())
        }
    };
    if let Err(error) = raw.restore() {
        add_cleanup(&mut result, TerminalAction::RestoreTerminal, error);
    }
    result
}

fn add_cleanup(result: &mut Result<(), WorkFailure>, action: TerminalAction, error: io::Error) {
    match result {
        Ok(()) => *result = Err(WorkFailure::terminal(action, error)),
        Err(failure) => match action {
            TerminalAction::ClearIndicator => failure.cleanup.indicator_clear = Some(error),
            TerminalAction::RestoreTerminal => failure.cleanup.terminal_restore = Some(error),
            _ => unreachable!(),
        },
    }
}

fn observe_boundary<B: CopyBackend>(
    session: &GuidedSession,
    clipboard: &mut B,
    last: &mut Option<CopyObservation>,
) -> Result<(), WorkFailure> {
    let before = *last;
    retain(last, clipboard.poll());
    if *last != before
        && let Some(observation) = *last
    {
        copy_feedback(session, observation)?;
    }
    Ok(())
}

fn copy_feedback(session: &GuidedSession, observation: CopyObservation) -> Result<(), WorkFailure> {
    if matches!(observation.cleanup, CleanupState::Uncertain) {
        return warning(
            session,
            "Clipboard helper cleanup could not be confirmed. No further clipboard helper will be started in this handoff.",
        );
    }
    let message = match observation.state {
        CopyState::AttemptedUnverified => {
            "Clipboard copy attempted; clipboard contents were not verified.\nIf your clipboard needs a running helper, paste now: its lease ends within 120 seconds of the attempt and may end sooner when this handoff closes."
        }
        CopyState::LeaseExpired => {
            "The clipboard helper’s paste window expired. Clipboard availability is no longer assured; copy the snippet above or explicitly attempt copying again."
        }
        CopyState::Failed(_) => {
            "Clipboard copy could not complete. Select and copy the snippet above instead."
        }
        CopyState::HelperExited { .. } => {
            "The clipboard helper exited; clipboard contents and continued availability were not verified."
        }
        CopyState::Starting | CopyState::Stopped(_) => return Ok(()),
    };
    info(session, TerminalAction::Feedback, message)
}

fn unverified_message(reason: &VerificationReason) -> &'static str {
    match reason {
        VerificationReason::Missing => "The linked Hydragen support badge was not detected.",
        VerificationReason::Stale => {
            "The README badge declaration does not match the expected declaration."
        }
        _ => "The README badge could not be verified.",
    }
}

fn continuation_message(reason: &VerificationReason, checker: HandoffChecker) -> &'static str {
    match (reason, checker) {
        (_, HandoffChecker::None) => "README insertion remains unverified.",
        (VerificationReason::Missing | VerificationReason::Stale, _) => {
            "README insertion remains unverified. The installed consistency check will fail until the README badge is corrected."
        }
        _ => {
            "README insertion remains unverified. The installed consistency check may fail; README correctness has not been established."
        }
    }
}

fn copy_failure_text(reason: CopyFailure) -> &'static str {
    match reason {
        CopyFailure::NoDisplayRoute => "no display route is available",
        CopyFailure::HelperUnavailable | CopyFailure::SystemExecutableUnavailable => {
            "the clipboard helper is unavailable"
        }
        CopyFailure::UnsupportedPlatform => "this platform has no clipboard helper",
        CopyFailure::PayloadLimit | CopyFailure::EmbeddedNul => {
            "the snippet cannot be sent faithfully"
        }
        CopyFailure::CleanupUncertain
        | CopyFailure::CleanupPending
        | CopyFailure::ActiveAttempt => "previous helper cleanup is incomplete",
        _ => "the clipboard attempt could not complete",
    }
}

fn action_text(action: TerminalAction) -> &'static str {
    match action {
        TerminalAction::EnterRawMode => "prepare foreground terminal input",
        TerminalAction::StartIndicator => "show the clipboard indicator",
        TerminalAction::PollInput | TerminalAction::ReadInput => "read foreground terminal input",
        TerminalAction::Disclosure => "display the manual insertion instructions",
        TerminalAction::CopyChoice => "read the clipboard choice",
        TerminalAction::EditInput => "read the README check request",
        TerminalAction::RetryChoice => "read the handoff choice",
        TerminalAction::Feedback => "deliver handoff feedback",
        TerminalAction::ClearIndicator => "clear the clipboard indicator",
        TerminalAction::RestoreTerminal => "restore the terminal",
    }
}

fn ledger_text(installed: &install::Installed) -> String {
    let ledger = &installed.ledger;
    let mut lines = vec![match &ledger.layer_manifest {
        install::LayerState::Created(path) => format!(
            "Layer manifest already created: {}",
            display(path.display())
        ),
        install::LayerState::ReadOnly(path) => format!(
            "Existing layer manifest left unchanged: {}",
            display(path.display())
        ),
    }];
    lines.extend(
        ledger
            .created_directories
            .iter()
            .map(|path| format!("Directory already created: {}", display(path.display()))),
    );
    for record in ledger.caller.iter().chain(&ledger.readme) {
        let state = match record.state {
            install::FileState::Pending => "Pending",
            install::FileState::Current => "Already current",
            install::FileState::Created => "Already created",
            install::FileState::Updated => "Already updated",
            install::FileState::Partial => "Partially created",
            install::FileState::Manual => "Manual README insertion pending or unverified",
        };
        lines.push(format!("{state}: {}", display(record.path.display())));
    }
    lines.join("\n")
}

fn deliver(
    session: &GuidedSession,
    action: TerminalAction,
    output: impl FnOnce() -> io::Result<()>,
) -> io::Result<()> {
    session.invocation.begin(&mut io::stderr().lock())?;
    #[cfg(test)]
    test_fault(action)?;
    #[cfg(not(test))]
    let _ = action;
    output()?;
    io::Write::flush(&mut io::stderr().lock())
}

fn info(session: &GuidedSession, action: TerminalAction, message: &str) -> Result<(), WorkFailure> {
    deliver(session, action, || cliclack::log::info(message))
        .map_err(|source| WorkFailure::terminal(action, source))
}

fn warning(session: &GuidedSession, message: &str) -> Result<(), WorkFailure> {
    deliver(session, TerminalAction::Feedback, || {
        cliclack::log::warning(message)
    })
    .map_err(|source| WorkFailure::terminal(TerminalAction::Feedback, source))
}

fn poll_events(timeout: Duration) -> io::Result<bool> {
    #[cfg(test)]
    if let Some(result) =
        TEST_POLL.with(|slot| slot.borrow_mut().as_mut().map(|poll| poll(timeout)))
    {
        return result;
    }
    event::poll(timeout)
}

#[cfg(test)]
type TestPoll = Box<dyn FnMut(Duration) -> io::Result<bool>>;
#[cfg(test)]
thread_local! {
    static TEST_POLL: std::cell::RefCell<Option<TestPoll>> = const { std::cell::RefCell::new(None) };
    static TEST_OUTPUT: std::cell::RefCell<Option<(TerminalAction, io::Error)>> = const { std::cell::RefCell::new(None) };
    static TEST_EVENT: std::cell::RefCell<Option<TestEvent>> = const { std::cell::RefCell::new(None) };
    static TEST_CONTROL: std::cell::RefCell<Option<TestControl>> = const { std::cell::RefCell::new(None) };
}
#[cfg(test)]
type TestEvent = Box<dyn FnMut(&Event)>;
#[cfg(test)]
type TestControl = Box<dyn FnMut(TerminalAction)>;
#[cfg(test)]
fn test_fault(action: TerminalAction) -> io::Result<()> {
    TEST_OUTPUT.with(|slot| {
        if slot.borrow().as_ref().is_some_and(|(at, _)| *at == action) {
            return Err(slot.borrow_mut().take().unwrap().1);
        }
        Ok(())
    })
}

#[cfg(all(test, unix))]
#[path = "badge_handoff_terminal.rs"]
mod terminal_tests;
#[cfg(test)]
#[path = "badge_handoff_checks.rs"]
mod tests;
