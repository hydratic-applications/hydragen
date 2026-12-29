//! Display-only path context. No filesystem observations or lexical `..` reduction.

use std::borrow::Cow;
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
        let root = comparison_path(root);
        let path = comparison_path(path);
        let root = root.as_ref();
        let path = path.as_ref();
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
                .is_some_and(|invocation| comparison_path(invocation) != comparison_path(root))
        })
    }
}

/// Compare ordinary Windows disk paths with canonical verbatim disk paths
/// without filesystem access. This is only a display projection: ambiguous
/// Win32 names, non-ASCII components, device paths and navigation stay opaque.
fn comparison_path(path: &Path) -> Cow<'_, Path> {
    #[cfg(windows)]
    {
        use std::path::Prefix;
        let mut components = path.components();
        if let Some(Component::Prefix(prefix)) = components.next()
            && let Prefix::VerbatimDisk(drive) = prefix.kind()
            && components.next() == Some(Component::RootDir)
        {
            let mut result = PathBuf::from(format!("{}:\\", char::from(drive)));
            for component in components {
                let Component::Normal(value) = component else {
                    return Cow::Borrowed(path);
                };
                let Some(value) = value.to_str() else {
                    return Cow::Borrowed(path);
                };
                // Deliberately bounded to ordinary ASCII names. No trimming,
                // case folding, dot reduction or device-name interpretation.
                let stem = value.split('.').next().unwrap_or("");
                if value.is_empty()
                    || value.ends_with(['.', ' '])
                    || !value
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || b"-_. ".contains(&byte))
                    || ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"]
                        .iter()
                        .any(|name| stem.eq_ignore_ascii_case(name))
                    || (stem.len() == 4
                        && (stem[..3].eq_ignore_ascii_case("COM")
                            || stem[..3].eq_ignore_ascii_case("LPT"))
                        && matches!(stem.as_bytes()[3], b'1'..=b'9'))
                {
                    return Cow::Borrowed(path);
                }
                result.push(value);
            }
            return Cow::Owned(result);
        }
    }
    Cow::Borrowed(path)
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
    fn canonical_disk_prefixes_share_only_unambiguous_display_context() {
        let root = Path::new(r"\\?\C:\work\app");
        let context = PathContext::new(Some(root), Some(Path::new(r"C:\work\app")));
        assert!(context.base_context().is_none());
        assert_eq!(
            context.path(Path::new(r"C:\work\app"), PathRole::FileSystem),
            "."
        );
        assert_eq!(
            context.path(
                Path::new(r"C:\work\app\src\answers.json"),
                PathRole::FileSystem
            ),
            r"src\answers.json"
        );
        assert_eq!(
            context.path(Path::new(r"C:\work\rules"), PathRole::ResolvedIdentity),
            r"..\rules"
        );
        for path in [
            r"\\?\C:\work\app\..",
            r"\\?\C:\work\app\literal.",
            r"\\?\C:\work\app\literal ",
            r"\\?\C:\work\app\NUL.txt",
            r"\\?\C:\work\app\COM1",
            r"\\?\C:\work\app\配置",
            r"\\?\UNC\server\share\app",
            r"\\.\C:\work\app",
        ] {
            let path = Path::new(path);
            assert_eq!(comparison_path(path), Cow::Borrowed(path));
        }
        let different = PathContext::new(Some(root), Some(Path::new(r"C:\work\app\src")));
        assert_eq!(different.base_context(), Some(root));
        assert_eq!(
            context.path(Path::new(r"C:\work\application"), PathRole::FileSystem),
            r"C:\work\application"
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
