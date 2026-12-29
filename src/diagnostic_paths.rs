//! Display-only path context. No filesystem observations or lexical `..` reduction.

use std::path::{Component, Path, PathBuf};

use crate::diagnostic_body::DiagnosticText as Text;
use hydragen::diagnostic_text::display;

#[derive(Clone, Copy)]
pub(crate) enum PathRole {
    FileSystem,
    /// Already resolved identities may be compared component by component.
    ResolvedIdentity,
    /// Recovery must retain an outside target's actual spelling.
    Recovery,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct PathContext {
    root: Option<PathBuf>,
    invocation: Option<PathBuf>,
}

impl PathContext {
    pub(crate) fn new(root: Option<&Path>, invocation: Option<&Path>) -> Self {
        Self {
            root: root.map(Path::to_owned),
            invocation: invocation.map(Path::to_owned),
        }
    }

    pub(crate) fn selected(path: &Path) -> Self {
        Self::new(path.parent(), None)
    }

    pub(crate) fn path(&self, path: &Path, role: PathRole) -> String {
        let shown = self.value(path, role);
        display(shown.display()).to_string()
    }

    pub(crate) fn value(&self, path: &Path, role: PathRole) -> PathBuf {
        self.relative(path, role).unwrap_or_else(|| path.to_owned())
    }

    fn relative(&self, path: &Path, role: PathRole) -> Option<PathBuf> {
        let root = self.root.as_deref()?;
        if root.as_os_str().is_empty() || has_parent(root) {
            return None;
        }
        if let Ok(relative) = path.strip_prefix(root) {
            return Some(if relative.as_os_str().is_empty() {
                PathBuf::from(".")
            } else {
                relative.to_owned()
            });
        }
        // Only already-resolved identities justify walking upwards. Unresolved
        // aliases, foreign native volumes and recovery locations stay unchanged.
        if !matches!(role, PathRole::ResolvedIdentity)
            || !root.is_absolute()
            || !path.is_absolute()
            || has_parent(path)
        {
            return None;
        }
        let base: Vec<_> = root.components().collect();
        let target: Vec<_> = path.components().collect();
        let common = base.iter().zip(&target).take_while(|(a, b)| a == b).count();
        if common == 0
            || base[..common]
                .iter()
                .all(|part| matches!(part, Component::Prefix(_) | Component::RootDir))
        {
            return None;
        }
        let mut relative = PathBuf::new();
        for part in &base[common..] {
            if !matches!(part, Component::Normal(_)) {
                return None;
            }
            relative.push("..");
        }
        for part in &target[common..] {
            relative.push(part.as_os_str());
        }
        Some(relative)
    }

    pub(crate) fn explain(&self, model: &mut crate::diagnostic_body::Diagnostic) {
        if let Some(root) = self.base_context() {
            model.details.insert(
                0,
                Text::prose("Paths are relative to layer root '")
                    .then_literal(display(root.display()).to_string())
                    .then_prose("'."),
            );
        }
    }

    pub(crate) fn base_context(&self) -> Option<&Path> {
        self.root.as_deref().filter(|root| {
            self.invocation
                .as_deref()
                .is_some_and(|invocation| invocation != *root)
        })
    }
}

fn has_parent(path: &Path) -> bool {
    path.components()
        .any(|part| matches!(part, Component::ParentDir))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn self_nested_and_component_prefix_paths_use_the_layer_root() {
        let context = PathContext::new(
            Some(Path::new("/work/app")),
            Some(Path::new("/work/app/src")),
        );
        assert_eq!(
            context.path(Path::new("/work/app/layer.yaml"), PathRole::FileSystem),
            "layer.yaml"
        );
        assert_eq!(
            context.path(Path::new("/work/app/src/file"), PathRole::FileSystem),
            "src/file"
        );
        assert_eq!(
            context.path(
                Path::new("/work/application/layer.yaml"),
                PathRole::FileSystem
            ),
            "/work/application/layer.yaml"
        );
        let mut model = crate::diagnostic_body::Diagnostic::new("Failure.");
        context.explain(&mut model);
        assert_eq!(
            model
                .body()
                .matches("Paths are relative to layer root '/work/app'.")
                .count(),
            1
        );
    }

    #[cfg(unix)]
    #[test]
    fn resolved_siblings_are_relative_but_unknown_aliases_and_recovery_stay_absolute() {
        let context = PathContext::new(Some(Path::new("/work/app")), None);
        let sibling = Path::new("/work/rules/layer.yaml");
        assert_eq!(
            context.path(sibling, PathRole::ResolvedIdentity),
            "../rules/layer.yaml"
        );
        for role in [PathRole::FileSystem, PathRole::Recovery] {
            assert_eq!(context.path(sibling, role), "/work/rules/layer.yaml");
        }
        assert_eq!(
            context.path(
                Path::new("/work/app/link/../layer.yaml"),
                PathRole::FileSystem
            ),
            "link/../layer.yaml"
        );
        assert_eq!(
            context.path(
                Path::new("/elsewhere/link/../layer.yaml"),
                PathRole::ResolvedIdentity
            ),
            "/elsewhere/link/../layer.yaml"
        );
        assert_eq!(
            PathContext::default().path(sibling, PathRole::FileSystem),
            "/work/rules/layer.yaml"
        );
        let uncertain = PathContext::new(Some(Path::new("/work/alias/../app")), None);
        assert_eq!(
            uncertain.path(sibling, PathRole::ResolvedIdentity),
            "/work/rules/layer.yaml"
        );
    }

    #[test]
    fn hostile_leaves_are_escaped_once_without_touching_reference_or_metadata_values() {
        let context = PathContext::new(Some(Path::new("/work/app")), None);
        let reference = "/work/app/\x1b[2J\nliteral";
        assert_eq!(
            context.path(Path::new(reference), PathRole::FileSystem),
            "\\x1b[2J\\nliteral"
        );
        // References and metadata never enter the filesystem-path adapter.
        assert_eq!(
            display(reference).to_string(),
            "/work/app/\\x1b[2J\\nliteral"
        );
    }

    #[cfg(windows)]
    #[test]
    fn native_cross_volume_paths_are_not_forced_relative() {
        let context = PathContext::new(Some(Path::new(r"C:\work\app")), None);
        assert_eq!(
            context.path(
                Path::new(r"D:\rules\layer.yaml"),
                PathRole::ResolvedIdentity
            ),
            r"D:\rules\layer.yaml"
        );
    }
}
