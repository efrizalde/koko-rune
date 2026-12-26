//! Installed code editors (v1 `dock/editors.ts` at
//! `6b5042c`, detection + default pick only; opening
//! files in one is the dock lane's slice). macOS looks
//! for app bundles, Windows the usual install paths,
//! Linux the command-line tool on PATH; off macOS
//! "Default app" is always offered.

use std::path::PathBuf;
use std::sync::OnceLock;

/// One detected editor (v1 `Editor`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Editor {
    pub id: &'static str,
    pub name: &'static str,
    /// Bundle/executable found on disk; empty for
    /// "Default app".
    pub app: PathBuf,
}

const DEFAULT_APP: Editor = Editor {
    id: "default",
    name: "Default app",
    app: PathBuf::new(),
};

/// macOS bundles in v1 order.
const MAC_BUNDLES: &[(&str, &str, &[&str])] = &[
    ("vscode", "Visual Studio Code", &["Visual Studio Code.app"]),
    ("cursor", "Cursor", &["Cursor.app"]),
    ("windsurf", "Windsurf", &["Windsurf.app"]),
    ("zed", "Zed", &["Zed.app", "Zed Preview.app"]),
    ("xcode", "Xcode", &["Xcode.app", "Xcode-beta.app"]),
    ("sublime", "Sublime Text", &["Sublime Text.app"]),
    ("nova", "Nova", &["Nova.app"]),
    ("bbedit", "BBEdit", &["BBEdit.app"]),
    ("textmate", "TextMate", &["TextMate.app"]),
    (
        "intellij",
        "IntelliJ IDEA",
        &["IntelliJ IDEA.app", "IntelliJ IDEA CE.app"],
    ),
    ("webstorm", "WebStorm", &["WebStorm.app"]),
    ("textedit", "TextEdit", &["TextEdit.app"]),
];

/// Windows install locations (`%NAME%` from the env).
const WINDOWS_EXES: &[(&str, &str, &[&str])] = &[
    (
        "vscode",
        "Visual Studio Code",
        &[
            r"%LOCALAPPDATA%\Programs\Microsoft VS Code\Code.exe",
            r"%ProgramFiles%\Microsoft VS Code\Code.exe",
        ],
    ),
    (
        "cursor",
        "Cursor",
        &[
            r"%LOCALAPPDATA%\Programs\cursor\Cursor.exe",
            r"%LOCALAPPDATA%\Programs\Cursor\Cursor.exe",
        ],
    ),
    (
        "windsurf",
        "Windsurf",
        &[r"%LOCALAPPDATA%\Programs\Windsurf\Windsurf.exe"],
    ),
    ("zed", "Zed", &[r"%LOCALAPPDATA%\Programs\Zed\zed.exe"]),
    (
        "sublime",
        "Sublime Text",
        &[r"%ProgramFiles%\Sublime Text\subl.exe"],
    ),
];

/// Linux command-line tools in v1 order.
const LINUX_COMMANDS: &[(&str, &str, &str)] = &[
    ("vscode", "Visual Studio Code", "code"),
    ("cursor", "Cursor", "cursor"),
    ("windsurf", "Windsurf", "windsurf"),
    ("zed", "Zed", "zed"),
    ("sublime", "Sublime Text", "subl"),
    ("intellij", "IntelliJ IDEA", "idea"),
    ("webstorm", "WebStorm", "webstorm"),
];

fn expand_windows(template: &str, env: impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let mut out = String::new();
    let mut rest = template;
    while let Some(open) = rest.find('%') {
        out.push_str(&rest[..open]);
        let close = rest[open + 1..].find('%')? + open + 1;
        out.push_str(&env(&rest[open + 1..close])?);
        rest = &rest[close + 1..];
    }
    out.push_str(rest);
    Some(PathBuf::from(out))
}

/// Pure detection core (v1 `detectEditors` + the macOS
/// bundle walk): `exists` and the search roots come in.
fn detect(
    platform: &str,
    env: impl Fn(&str) -> Option<String>,
    roots: &[PathBuf],
    exists: impl Fn(&std::path::Path) -> bool,
) -> Vec<Editor> {
    if platform == "macos" {
        return MAC_BUNDLES
            .iter()
            .filter_map(|(id, name, bundles)| {
                bundles
                    .iter()
                    .flat_map(|bundle| roots.iter().map(move |root| root.join(bundle)))
                    .find(|candidate| exists(candidate))
                    .map(|app| Editor { id, name, app })
            })
            .collect();
    }
    let mut found: Vec<Editor> = if platform == "windows" {
        WINDOWS_EXES
            .iter()
            .filter_map(|(id, name, exes)| {
                exes.iter()
                    .filter_map(|exe| expand_windows(exe, &env))
                    .find(|candidate| exists(candidate))
                    .map(|app| Editor { id, name, app })
            })
            .collect()
    } else {
        LINUX_COMMANDS
            .iter()
            .filter_map(|(id, name, command)| {
                roots
                    .iter()
                    .map(|dir| dir.join(command))
                    .find(|candidate| exists(candidate))
                    .map(|app| Editor { id, name, app })
            })
            .collect()
    };
    found.push(DEFAULT_APP);
    found
}

/// The editors installed here, in fixed order, probed
/// once per launch (v1 `installedEditors`).
pub(crate) fn installed_editors() -> &'static [Editor] {
    static FOUND: OnceLock<Vec<Editor>> = OnceLock::new();
    FOUND.get_or_init(|| {
        let env = |name: &str| std::env::var(name).ok().filter(|v| !v.is_empty());
        let roots: Vec<PathBuf> = if cfg!(target_os = "macos") {
            let mut roots = vec![PathBuf::from("/Applications")];
            if let Some(home) = env("HOME") {
                roots.push(PathBuf::from(home).join("Applications"));
            }
            roots.push(PathBuf::from("/System/Applications"));
            roots
        } else if cfg!(target_os = "windows") {
            Vec::new()
        } else {
            let mut dirs: Vec<PathBuf> = env("PATH")
                .map(|path| std::env::split_paths(&path).collect())
                .unwrap_or_default();
            if let Some(home) = env("HOME") {
                dirs.push(PathBuf::from(home).join(".local/bin"));
            }
            dirs.push(PathBuf::from("/snap/bin"));
            dirs
        };
        detect(std::env::consts::OS, env, &roots, |path| path.exists())
    })
}

/// The editor "Open files in" shows (v1
/// `defaultEditor`): the saved pick, else the first
/// real editor, else the first entry.
pub(crate) fn default_editor<'a>(editors: &'a [Editor], saved: Option<&str>) -> Option<&'a Editor> {
    editors
        .iter()
        .find(|editor| Some(editor.id) == saved)
        .or_else(|| {
            editors
                .iter()
                .find(|editor| editor.id != "textedit" && editor.id != "default")
        })
        .or_else(|| editors.first())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_detection_expands_env_and_appends_default() {
        let env = |name: &str| match name {
            "LOCALAPPDATA" => Some(r"C:\Users\ada\AppData\Local".to_owned()),
            _ => None,
        };
        let found = detect("windows", env, &[], |path| {
            path.to_string_lossy().contains("Cursor.exe")
        });
        let ids: Vec<&str> = found.iter().map(|e| e.id).collect();
        assert_eq!(ids, ["cursor", "default"]);
    }

    #[test]
    fn linux_detection_walks_path_dirs() {
        let roots = vec![
            PathBuf::from("/usr/bin"),
            PathBuf::from("/home/ada/.local/bin"),
        ];
        let found = detect(
            "linux",
            |_| None,
            &roots,
            |path| path.ends_with("zed") || path.ends_with("code"),
        );
        let ids: Vec<&str> = found.iter().map(|e| e.id).collect();
        assert_eq!(ids, ["vscode", "zed", "default"]);
        assert_eq!(
            default_editor(&found, Some("zed")).map(|e| e.id),
            Some("zed")
        );
        assert_eq!(
            default_editor(&found, Some("gone")).map(|e| e.id),
            Some("vscode")
        );
    }

    #[test]
    fn macos_detection_has_no_default_app() {
        let roots = vec![PathBuf::from("/Applications")];
        let found = detect(
            "macos",
            |_| None,
            &roots,
            |path| path.ends_with("Zed Preview.app") || path.ends_with("TextEdit.app"),
        );
        let ids: Vec<&str> = found.iter().map(|e| e.id).collect();
        assert_eq!(ids, ["zed", "textedit"]);
        // TextEdit alone is still the fallback pick.
        assert_eq!(
            default_editor(&found[1..], None).map(|e| e.id),
            Some("textedit")
        );
    }
}
