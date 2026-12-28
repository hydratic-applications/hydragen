//! Narrow CLI-only facts retained inside io::Error, never recovered from prose.

use std::fmt;
use std::io;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CompletionChannel {
    Output,
    Terminal,
}

#[derive(Debug)]
pub(crate) enum CliIoError {
    CurrentDirectory {
        source: io::Error,
    },
    DirectoryName {
        directory: PathBuf,
        reason: crate::name_suggestion::Unavailability,
    },
    Input {
        source: io::Error,
    },
    AddInput {
        source: io::Error,
    },
    AddCancellationFeedback {
        source: io::Error,
    },
    CancellationFeedback {
        source: io::Error,
    },
    InitCompletion {
        path: PathBuf,
        channel: CompletionChannel,
        source: io::Error,
    },
}

impl CliIoError {
    pub fn into_io(self) -> io::Error {
        let kind = match &self {
            Self::DirectoryName { .. } => io::ErrorKind::InvalidInput,
            Self::CurrentDirectory { source }
            | Self::Input { source }
            | Self::AddInput { source }
            | Self::AddCancellationFeedback { source }
            | Self::CancellationFeedback { source }
            | Self::InitCompletion { source, .. } => source.kind(),
        };
        io::Error::new(kind, self)
    }
}

impl fmt::Display for CliIoError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&super::operations::io_context(self).body())
    }
}

impl std::error::Error for CliIoError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::DirectoryName {
                reason: crate::name_suggestion::Unavailability::InvalidCandidate(source),
                ..
            } => Some(source),
            Self::DirectoryName { .. } => None,
            Self::CurrentDirectory { source }
            | Self::Input { source }
            | Self::AddInput { source }
            | Self::AddCancellationFeedback { source }
            | Self::CancellationFeedback { source }
            | Self::InitCompletion { source, .. } => Some(source),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    #[test]
    fn input_and_cancellation_errors_preserve_causes_and_route_specific_recovery() {
        for (error, headline, recovery) in [
            (
                CliIoError::Input {
                    source: io::Error::new(io::ErrorKind::BrokenPipe, "terminal\x1b[2J\nfailed"),
                },
                "Could not collect initialisation input.",
                "supply input flags",
            ),
            (
                CliIoError::AddInput {
                    source: io::Error::new(io::ErrorKind::BrokenPipe, "terminal\x1b[2J\nfailed"),
                },
                "Could not collect layer answers.",
                "--answers VALUE",
            ),
            (
                CliIoError::AddCancellationFeedback {
                    source: io::Error::new(io::ErrorKind::BrokenPipe, "terminal\x1b[2J\nfailed"),
                },
                "Layer addition was cancelled, but cancellation feedback failed.",
                "terminal output destination",
            ),
            (
                CliIoError::CancellationFeedback {
                    source: io::Error::new(io::ErrorKind::BrokenPipe, "terminal\x1b[2J\nfailed"),
                },
                "Initialisation was cancelled, but cancellation feedback failed.",
                "terminal output destination",
            ),
        ] {
            let cause = error.source().unwrap().downcast_ref::<io::Error>().unwrap();
            assert_eq!(cause.kind(), io::ErrorKind::BrokenPipe);
            assert_eq!(cause.to_string(), "terminal\x1b[2J\nfailed");
            let body = error.to_string();
            assert!(body.starts_with(headline), "{body}");
            assert!(body.contains(r"Cause: terminal\x1b[2J\nfailed"));
            assert!(body.contains(recovery), "{body}");
            assert_eq!(body.matches("No files were changed.").count(), 1);
            let wrapped = error.into_io();
            assert_eq!(wrapped.kind(), io::ErrorKind::BrokenPipe);
            assert_eq!(crate::diagnostics::error_message(&wrapped), body);
        }
    }
}
