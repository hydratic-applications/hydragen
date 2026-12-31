//! Explicit-install enforcement consent and final terminal delivery.
//! No helper, remote phase, availability gate or installation starts here.
use std::{
    fmt,
    io::{self, Write},
};

use super::GuidedSession;
use crate::badge_interrupt::InvocationInterruptOwner;

pub(crate) const LABEL: &str = "Make this badge check required on GitHub?";
const DISCLOSURE: &str = "This adds or reuses a narrow required GitHub Actions badge check for the default branch. It also constrains direct pushes. Existing protections are preserved; this does not enable Actions, change permissions, commit or push files, or prove workflow execution.\nThis needs existing authorised gh access with repository admin rights, Administration: write and the necessary read permissions, plus a GitHub plan that supports rulesets for this repository. Being signed in alone is not enough. Hydragen will not log in, change accounts, or request broader permissions.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Decision {
    Declined,
    Accepted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stage {
    Disclosure,
    Choice,
}

#[derive(Debug)]
pub(crate) enum Failure {
    /// No feedback has been delivered: the command owns write-aware reporting.
    Cancelled {
        input: Option<io::Error>,
    },
    Terminal {
        stage: Stage,
        source: io::Error,
    },
}

impl Failure {
    pub(crate) fn is_cancelled(&self) -> bool {
        matches!(self, Self::Cancelled { .. })
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Cancelled { .. } => "Support badge setup cancelled.",
            Self::Terminal {
                stage: Stage::Disclosure,
                ..
            } => "Could not deliver the required-check disclosure.",
            Self::Terminal {
                stage: Stage::Choice,
                ..
            } => "Could not read the required-check choice.",
        })
    }
}

impl std::error::Error for Failure {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Cancelled { input: Some(error) } | Self::Terminal { source: error, .. } => {
                Some(error)
            }
            _ => None,
        }
    }
}

/// The caller establishes native-policy and fresh-readiness eligibility first.
/// Borrow the retained session; do not create a second terminal/input owner.
pub(crate) fn ask(
    session: &mut GuidedSession,
    owner: &InvocationInterruptOwner,
) -> Result<Decision, Failure> {
    check_signal(owner)?;
    deliver(session, || cliclack::log::info(DISCLOSURE)).map_err(|source| Failure::Terminal {
        stage: Stage::Disclosure,
        source,
    })?;
    check_signal(owner)?;
    session.begin_handoff_control();
    let input = cliclack::confirm(LABEL).initial_value(false).interact();
    let decision = interpret(input, session.handoff_cancel_observed())?;
    check_signal(owner)?;
    Ok(decision)
}

fn check_signal(owner: &InvocationInterruptOwner) -> Result<(), Failure> {
    if owner.signal_requested() {
        Err(Failure::Cancelled { input: None })
    } else {
        Ok(())
    }
}

fn interpret(input: io::Result<bool>, freshly_cancelled: bool) -> Result<Decision, Failure> {
    match input {
        Ok(true) => Ok(Decision::Accepted),
        Ok(false) => Ok(Decision::Declined),
        Err(source)
            if freshly_cancelled
                && source.kind() == io::ErrorKind::Interrupted
                && source.raw_os_error().is_none()
                && source.get_ref().is_none() =>
        {
            Err(Failure::Cancelled {
                input: Some(source),
            })
        }
        Err(source) => Err(Failure::Terminal {
            stage: Stage::Choice,
            source,
        }),
    }
}

/// `message` is already composed/styled from typed command facts. This is the
/// only successful guided outro; the command retains facts if writing fails.
pub(crate) fn finish(session: &GuidedSession, message: &str) -> io::Result<()> {
    deliver(session, || cliclack::outro(message))
}

/// Command-owned post-write cancellation includes the actual retained ledger.
/// Success is acknowledged only after both feedback and flushing succeed.
pub(crate) fn cancel(session: &GuidedSession, message: &str) -> io::Result<()> {
    deliver(session, || cliclack::outro_cancel(message))
}

fn deliver(session: &GuidedSession, write: impl FnOnce() -> io::Result<()>) -> io::Result<()> {
    session.invocation.begin(&mut io::stderr().lock())?;
    write()?;
    io::stderr().lock().flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn consent_discloses_access_and_plan_requirements_without_permission_expansion() {
        for requirement in [
            "existing authorised gh access",
            "repository admin rights",
            "Administration: write",
            "necessary read permissions",
            "GitHub plan that supports rulesets for this repository",
            "Being signed in alone is not enough",
            "will not log in, change accounts, or request broader permissions",
        ] {
            assert!(
                DISCLOSURE.contains(requirement),
                "missing consent requirement: {requirement}"
            );
        }
        assert!(DISCLOSURE.contains("constrains direct pushes"));
        assert!(DISCLOSURE.contains("Existing protections are preserved"));
        assert!(DISCLOSURE.contains("does not enable Actions"));
    }

    #[test]
    fn no_is_a_decline_not_cancellation_or_remote_authority() {
        assert_eq!(interpret(Ok(false), false).unwrap(), Decision::Declined);
        assert_eq!(interpret(Ok(true), false).unwrap(), Decision::Accepted);
    }

    #[test]
    fn cancellation_requires_both_fresh_observation_and_bare_interruption() {
        assert!(
            interpret(Err(io::ErrorKind::Interrupted.into()), true)
                .unwrap_err()
                .is_cancelled()
        );
        assert!(
            !interpret(Err(io::ErrorKind::Interrupted.into()), false)
                .unwrap_err()
                .is_cancelled()
        );
        assert!(
            !interpret(
                Err(io::Error::new(io::ErrorKind::Interrupted, "unexpected")),
                true
            )
            .unwrap_err()
            .is_cancelled()
        );
        #[cfg(unix)]
        assert!(
            !interpret(Err(io::Error::from_raw_os_error(libc::EINTR)), true)
                .unwrap_err()
                .is_cancelled()
        );
    }
}
