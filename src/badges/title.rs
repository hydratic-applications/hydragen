//! Read-only, bounded project-title evidence. Optional metadata is data, never
//! executable configuration. Disagreement is not resolved by ecosystem priority.

use std::{fmt, path::Path};

use crate::layer_manifest::schema;

use super::{files, placement::usable_literal_title};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    PackageJson,
    CargoToml,
    PyprojectToml,
}

impl Source {
    pub fn filename(self) -> &'static str {
        match self {
            Self::PackageJson => "package.json",
            Self::CargoToml => "Cargo.toml",
            Self::PyprojectToml => "pyproject.toml",
        }
    }
}

#[derive(Debug)]
pub enum Unavailable {
    File(files::Error),
    InvalidUtf8,
    Malformed,
    /// Includes absent, inherited, dynamic, wrong-type, blank or multiline names.
    NoUsableDirectName,
}

#[derive(Debug)]
pub enum Observation {
    Usable { source: Source, value: String },
    Unavailable { source: Source, reason: Unavailable },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectTitle {
    pub value: String,
    pub sources: Vec<Source>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Evidence {
    Project(ProjectTitle),
    /// Caller has already corroborated this repository name.
    Repository,
    Layer,
}

#[derive(Debug)]
pub struct Resolution {
    pub value: String,
    pub evidence: Evidence,
    pub observations: Vec<Observation>,
}

#[derive(Debug)]
pub enum Error {
    Schema(schema::Error),
    Conflict {
        titles: Vec<ProjectTitle>,
        observations: Vec<Observation>,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Schema(error) => error.fmt(f),
            Self::Conflict { .. } => f.write_str(
                "Direct project names disagree; review the project metadata before creating a README.",
            ),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Schema(error) => Some(error),
            Self::Conflict { .. } => None,
        }
    }
}

fn direct_name(source: Source, text: &str) -> Result<Option<String>, Unavailable> {
    match source {
        Source::PackageJson => {
            let data = crate::layer_manifest::decode_json_value(text)
                .map_err(|_| Unavailable::Malformed)?;
            Ok(data.get("name").and_then(|v| v.as_str()).map(str::to_owned))
        }
        Source::CargoToml | Source::PyprojectToml => {
            let data: toml::Value = toml::from_str(text).map_err(|_| Unavailable::Malformed)?;
            let section = if source == Source::CargoToml {
                "package"
            } else {
                "project"
            };
            // Python dynamic declarations do not establish a literal name.
            if source == Source::PyprojectToml
                && data
                    .get(section)
                    .and_then(|v| v.get("dynamic"))
                    .and_then(|v| v.as_array())
                    .is_some_and(|values| values.iter().any(|v| v.as_str() == Some("name")))
            {
                return Ok(None);
            }
            Ok(data
                .get(section)
                .and_then(|v| v.get("name"))
                .and_then(|v| v.as_str())
                .map(str::to_owned))
        }
    }
}

fn observe(root: &Path, source: Source) -> Observation {
    let result = (|| {
        let snapshot =
            files::read_snapshot(root, Path::new(source.filename()), files::MAX_SOURCE_BYTES)
                .map_err(Unavailable::File)?;
        let text = std::str::from_utf8(snapshot.bytes()).map_err(|_| Unavailable::InvalidUtf8)?;
        direct_name(source, text)?
            .filter(|value| usable_literal_title(value))
            .ok_or(Unavailable::NoUsableDirectName)
    })();
    match result {
        Ok(value) => Observation::Usable { source, value },
        Err(reason) => Observation::Unavailable { source, reason },
    }
}

/// Schema readiness precedes all optional reads. Only when no explicit title is
/// usable may repository then layer fallback apply; conflicts never permit it.
/// The repository argument
/// grants no origin-discovery authority and must already be corroborated by the
/// caller. Placement still proves literal rendering of the selected title.
pub fn resolve(
    root: &Path,
    corroborated_repository_name: Option<&str>,
    layer_name: &str,
) -> Result<Resolution, Error> {
    resolve_ready(
        root,
        corroborated_repository_name,
        layer_name,
        schema::ensure_ready,
    )
}

fn resolve_ready(
    root: &Path,
    repository_name: Option<&str>,
    layer_name: &str,
    ready: impl FnOnce() -> Result<(), schema::Error>,
) -> Result<Resolution, Error> {
    ready().map_err(Error::Schema)?;
    let observations: Vec<_> = [
        Source::PackageJson,
        Source::CargoToml,
        Source::PyprojectToml,
    ]
    .into_iter()
    .map(|source| observe(root, source))
    .collect();
    let mut titles: Vec<ProjectTitle> = Vec::new();
    for observation in &observations {
        if let Observation::Usable { source, value } = observation {
            if let Some(title) = titles.iter_mut().find(|title| title.value == *value) {
                title.sources.push(*source);
            } else {
                titles.push(ProjectTitle {
                    value: value.clone(),
                    sources: vec![*source],
                });
            }
        }
    }
    if titles.len() > 1 {
        return Err(Error::Conflict {
            titles,
            observations,
        });
    }
    let (value, evidence) = if let Some(title) = titles.pop() {
        (title.value.clone(), Evidence::Project(title))
    } else if let Some(repository) = repository_name.filter(|name| usable_literal_title(name)) {
        (repository.to_owned(), Evidence::Repository)
    } else {
        schema::validate_field("name", layer_name).map_err(Error::Schema)?;
        (layer_name.to_owned(), Evidence::Layer)
    };
    Ok(Resolution {
        value,
        evidence,
        observations,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setup_failure_precedes_optional_files_and_fallback() {
        let error = resolve_ready(Path::new("/absent"), None, "not valid", || {
            Err(schema::Error::Setup {
                message: "injected setup failure".into(),
                detail: None,
            })
        })
        .unwrap_err();
        assert!(matches!(error, Error::Schema(schema::Error::Setup { .. })));
    }

    #[test]
    fn direct_readers_never_inherit_or_execute() {
        assert_eq!(
            direct_name(
                Source::CargoToml,
                "[workspace.package]\nname='inherited'\n[package]\nname.workspace=true"
            )
            .unwrap(),
            None
        );
        assert_eq!(
            direct_name(
                Source::PyprojectToml,
                "[project]\nname='literal'\ndynamic=['name']"
            )
            .unwrap(),
            None
        );
        assert_eq!(
            direct_name(Source::PackageJson, r#"{"name":{"script":"touch marker"}}"#).unwrap(),
            None
        );
    }
}
