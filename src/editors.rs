//! Installed code editors (v1 `dock/editors.ts` at
//! `4dcaca7`: detection, default pick, and opening a
//! file at a line; `environment/EditorAction.tsx` at
//! `2f5f43a`: opening a folder, another machine's
//! folder over its saved SSH route included). macOS looks for app bundles,
//! Windows the usual install paths, Linux the
//! command-line tool on the login shell's PATH (the
//! fallback folders answer first, the login shell
//! refreshes the list once it replies); off macOS
//! "Default app" is always offered. Opening goes
//! through each editor's URL scheme or command-line
//! tool so the file lands at the caret's line; editors
//! without either open the file. Never through a
//! shell, and never a Windows `.cmd` shim.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Once, OnceLock, RwLock};
use std::time::{Duration, Instant};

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

fn env_var(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

/// The inherited PATH folders (v1 `inheritedPath`
/// split, empties dropped).
fn inherited_dirs(path: Option<&str>) -> Vec<PathBuf> {
    path.map(|path| {
        std::env::split_paths(path)
            .filter(|dir| !dir.as_os_str().is_empty())
            .collect()
    })
    .unwrap_or_default()
}

/// Where Linux editors may be (v1 `linuxDirs` over
/// `pathPlan`): the login shell's folders first, then
/// the known fallback folders, then the inherited
/// PATH, duplicates dropped in first-seen order.
fn linux_dirs(login: &[PathBuf], home: Option<&str>, inherited: &[PathBuf]) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    let mut push = |dir: PathBuf| {
        if !dirs.contains(&dir) {
            dirs.push(dir);
        }
    };
    for dir in login {
        push(dir.clone());
    }
    if let Some(home) = home {
        for tail in [".local/bin", ".cargo/bin", ".bun/bin"] {
            push(PathBuf::from(home).join(tail));
        }
    }
    for dir in [
        "/home/linuxbrew/.linuxbrew/bin",
        "/snap/bin",
        "/usr/local/bin",
    ] {
        push(PathBuf::from(dir));
    }
    for dir in inherited {
        push(dir.clone());
    }
    dirs
}

/// The login shell's PATH answer (v1 `loginShellPath`
/// settle): a non-empty reply splits on `:` with
/// empties dropped; anything else keeps the inherited
/// folders.
fn parse_login_path(text: &str, inherited: &[PathBuf]) -> Vec<PathBuf> {
    let dirs: Vec<PathBuf> = text
        .trim()
        .split(':')
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from)
        .collect();
    if dirs.is_empty() {
        inherited.to_vec()
    } else {
        dirs
    }
}

/// Ask the login shell for its PATH (v1 `pathPlan`
/// shell + `loginShellPath`): `$SHELL -ilc` printing
/// `$PATH`, 5s before the shell is killed and the
/// inherited folders stand. A desktop-launched app
/// has a thin PATH, so an editor a shell profile adds
/// is only found through this.
fn login_shell_dirs(shell: Option<String>, inherited: &[PathBuf]) -> Vec<PathBuf> {
    let Some(shell) = shell.filter(|shell| Path::new(shell).exists()) else {
        return inherited.to_vec();
    };
    let spawned = Command::new(&shell)
        .args(["-ilc", "printf '%s' \"$PATH\""])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    let Ok(mut child) = spawned else {
        return inherited.to_vec();
    };
    let reader = child.stdout.take().map(|mut out| {
        std::thread::spawn(move || {
            let mut text = String::new();
            let _ = out.read_to_string(&mut text);
            text
        })
    });
    let deadline = Instant::now() + Duration::from_secs(5);
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(25));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    let text = reader
        .and_then(|reader| reader.join().ok())
        .unwrap_or_default();
    if status.is_some_and(|status| status.success()) {
        parse_login_path(&text, inherited)
    } else {
        inherited.to_vec()
    }
}

/// The editors installed here, in fixed order (v1
/// `installedEditors`). Linux answers from the
/// fallback folders first, then refreshes once the
/// login shell replies, so an already-open panel
/// gains the editors only its PATH knows; the next
/// paint reads the refreshed list.
pub(crate) fn installed_editors() -> Vec<Editor> {
    static FOUND: OnceLock<RwLock<Vec<Editor>>> = OnceLock::new();
    static REFRESH: Once = Once::new();
    let found = FOUND.get_or_init(|| {
        let roots: Vec<PathBuf> = if cfg!(target_os = "macos") {
            let mut roots = vec![PathBuf::from("/Applications")];
            if let Some(home) = env_var("HOME") {
                roots.push(PathBuf::from(home).join("Applications"));
            }
            roots.push(PathBuf::from("/System/Applications"));
            roots
        } else if cfg!(target_os = "windows") {
            Vec::new()
        } else {
            linux_dirs(
                &[],
                env_var("HOME").as_deref(),
                &inherited_dirs(env_var("PATH").as_deref()),
            )
        };
        RwLock::new(detect(std::env::consts::OS, env_var, &roots, |path| {
            path.exists()
        }))
    });
    if cfg!(target_os = "linux") {
        REFRESH.call_once(|| {
            let shell = env_var("SHELL");
            let home = env_var("HOME");
            let inherited = inherited_dirs(env_var("PATH").as_deref());
            std::thread::spawn(move || {
                let login = login_shell_dirs(shell, &inherited);
                let roots = linux_dirs(&login, home.as_deref(), &inherited);
                let refreshed = detect("linux", env_var, &roots, |path| path.exists());
                if let Some(lock) = FOUND.get() {
                    match lock.write() {
                        Ok(mut guard) => *guard = refreshed,
                        Err(poisoned) => *poisoned.into_inner() = refreshed,
                    }
                }
            });
        });
    }
    match found.read() {
        Ok(guard) => guard.clone(),
        Err(poisoned) => poisoned.into_inner().clone(),
    }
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

/// Percent-encode like JS `encodeURI` (keeps the URI
/// punctuation) or `encodeURIComponent` (keeps only
/// unreserved marks), over UTF-8 bytes.
fn encode_js(text: &str, extra_keep: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        let keep = byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
            )
            || extra_keep.as_bytes().contains(&byte);
        if keep {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// JS `encodeURI`: URI punctuation stays.
fn encode_uri(text: &str) -> String {
    encode_js(text, ";/?:@&=+$,#")
}

/// JS `encodeURIComponent`: only unreserved marks stay.
fn encode_component(text: &str) -> String {
    encode_js(text, "")
}

/// `vscode://file/C:/Users/ada/a.ts:12:1`: a Windows
/// path needs the slash after `file` and forward
/// slashes (v1 `editorUrl`).
fn editor_url(scheme: &str, file: &str, line: usize, platform: &str) -> String {
    if platform == "windows" {
        format!(
            "{scheme}://file/{}:{line}:1",
            encode_uri(&file.replace('\\', "/"))
        )
    } else {
        format!("{scheme}://file{}:{line}:1", encode_uri(file))
    }
}

/// How one editor opens one file (v1 `openInEditor`):
/// launch a program directly, or hand a target (the
/// file, or a scheme URL on Windows) to the system's
/// opener (`copy_file::open_file`, v1 `openTarget`).
#[derive(Debug, PartialEq, Eq)]
enum Plan {
    Launch(String, Vec<String>),
    OpenTarget(String),
}

fn launch(command: impl Into<String>, args: Vec<String>) -> Plan {
    Plan::Launch(command.into(), args)
}

/// Pure open plan (v1 `openInEditor` arms): `exists`
/// decides the macOS bundle-CLI fallback.
fn plan(
    platform: &str,
    editor: &Editor,
    file: &str,
    line: usize,
    exists: impl Fn(&Path) -> bool,
) -> Plan {
    let line = line.max(1);
    let app = editor.app.to_string_lossy().into_owned();
    match platform {
        "macos" => match editor.id {
            "vscode" | "cursor" | "windsurf" => {
                launch("open", vec![editor_url(editor.id, file, line, platform)])
            }
            "zed" => {
                let cli = editor.app.join("Contents/MacOS/cli");
                if exists(&cli) {
                    launch(
                        cli.to_string_lossy().into_owned(),
                        vec![format!("{file}:{line}")],
                    )
                } else {
                    launch("open", vec!["-a".into(), app, file.into()])
                }
            }
            "xcode" => launch(
                "/usr/bin/xed",
                vec!["--line".into(), line.to_string(), file.into()],
            ),
            "sublime" => {
                let cli = editor.app.join("Contents/SharedSupport/bin/subl");
                if exists(&cli) {
                    launch(
                        cli.to_string_lossy().into_owned(),
                        vec![format!("{file}:{line}")],
                    )
                } else {
                    launch("open", vec!["-a".into(), app, file.into()])
                }
            }
            "nova" => launch(
                "open",
                vec![format!(
                    "nova://open?path={}&line={line}",
                    encode_component(file)
                )],
            ),
            "bbedit" => launch(
                "open",
                vec![format!(
                    "x-bbedit://open?url={}&line={line}",
                    encode_component(&format!("file://{file}"))
                )],
            ),
            "textmate" => launch(
                "open",
                vec![format!(
                    "txmt://open?url={}&line={line}",
                    encode_component(&format!("file://{file}"))
                )],
            ),
            "intellij" | "webstorm" => launch(
                "open",
                vec![
                    "-na".into(),
                    app,
                    "--args".into(),
                    "--line".into(),
                    line.to_string(),
                    file.into(),
                ],
            ),
            // TextEdit (and anything unknown): the file,
            // no line.
            _ => launch("open", vec!["-a".into(), app, file.into()]),
        },
        "windows" => match editor.id {
            "vscode" | "cursor" | "windsurf" => {
                Plan::OpenTarget(editor_url(editor.id, file, line, platform))
            }
            "zed" | "sublime" => launch(app, vec![format!("{file}:{line}")]),
            _ => Plan::OpenTarget(file.to_owned()),
        },
        _ => match editor.id {
            "vscode" | "cursor" | "windsurf" => {
                launch(app, vec!["--goto".into(), format!("{file}:{line}")])
            }
            "zed" | "sublime" => launch(app, vec![format!("{file}:{line}")]),
            "intellij" | "webstorm" => {
                launch(app, vec!["--line".into(), line.to_string(), file.into()])
            }
            _ => Plan::OpenTarget(file.to_owned()),
        },
    }
}

/// How one editor opens one folder on this machine
/// (v1 EditorAction local arm): the file plan's
/// editors without the line — scheme URL for the VS
/// Code family, the CLI/app handed the folder for
/// the rest, the system opener for Default app.
fn folder_plan(
    platform: &str,
    editor: &Editor,
    folder: &str,
    exists: impl Fn(&Path) -> bool,
) -> Plan {
    let app = editor.app.to_string_lossy().into_owned();
    match platform {
        "macos" => match editor.id {
            "vscode" | "cursor" | "windsurf" => launch(
                "open",
                vec![format!("{}://file{}", editor.id, encode_uri(folder))],
            ),
            "zed" => {
                let cli = editor.app.join("Contents/MacOS/cli");
                if exists(&cli) {
                    launch(cli.to_string_lossy().into_owned(), vec![folder.into()])
                } else {
                    launch("open", vec!["-a".into(), app, folder.into()])
                }
            }
            "sublime" => {
                let cli = editor.app.join("Contents/SharedSupport/bin/subl");
                if exists(&cli) {
                    launch(cli.to_string_lossy().into_owned(), vec![folder.into()])
                } else {
                    launch("open", vec!["-a".into(), app, folder.into()])
                }
            }
            "intellij" | "webstorm" => launch(
                "open",
                vec!["-na".into(), app, "--args".into(), folder.into()],
            ),
            _ => launch("open", vec!["-a".into(), app, folder.into()]),
        },
        "windows" => match editor.id {
            "vscode" | "cursor" | "windsurf" => Plan::OpenTarget(format!(
                "{}://file/{}",
                editor.id,
                encode_uri(&folder.replace('\\', "/"))
            )),
            "zed" | "sublime" => launch(app, vec![folder.into()]),
            _ => Plan::OpenTarget(folder.to_owned()),
        },
        _ => match editor.id {
            "default" => Plan::OpenTarget(folder.to_owned()),
            _ => launch(app, vec![folder.into()]),
        },
    }
}

/// The folder as a remote path in an editor URI:
/// forward slashes, a leading slash (a Windows
/// drive path gains one), URI-encoded.
fn remote_path(folder: &str) -> String {
    let folder = folder.replace('\\', "/");
    let folder = if folder.starts_with('/') {
        folder
    } else {
        format!("/{folder}")
    };
    encode_uri(&folder)
}

/// How one editor opens another machine's folder
/// over SSH (v1 EditorAction remote arm): the VS
/// Code family takes its `vscode-remote/ssh-remote+`
/// authority URI, Zed an `ssh://` folder argument.
/// Editors with no SSH folder mode refuse by name —
/// the caller toasts it, never a silent local open
/// of a path that only exists on the other machine.
fn remote_folder_plan(
    platform: &str,
    editor: &Editor,
    route: &crate::machines_rpc::SshRoute,
    folder: &str,
    exists: impl Fn(&Path) -> bool,
) -> Result<Plan, String> {
    let authority = route.authority();
    let app = editor.app.to_string_lossy().into_owned();
    match editor.id {
        "vscode" | "cursor" | "windsurf" => {
            let uri = format!(
                "{}://vscode-remote/ssh-remote+{authority}{}",
                editor.id,
                remote_path(folder)
            );
            Ok(match platform {
                "macos" => launch("open", vec![uri]),
                "windows" => Plan::OpenTarget(uri),
                _ => launch(app, vec!["--folder-uri".into(), uri]),
            })
        }
        "zed" => {
            let target = format!("ssh://{authority}{}", remote_path(folder));
            Ok(if platform == "macos" {
                let cli = editor.app.join("Contents/MacOS/cli");
                if exists(&cli) {
                    launch(cli.to_string_lossy().into_owned(), vec![target])
                } else {
                    launch("open", vec!["-a".into(), app, target])
                }
            } else {
                launch(app, vec![target])
            })
        }
        _ => Err(format!(
            "{} can't open a folder over SSH. Pick Visual Studio Code, Cursor, Windsurf or Zed.",
            editor.name
        )),
    }
}

/// Open `folder` in `editor` (v1 EditorAction local
/// arm). The caller remembers the pick as the
/// default and toasts a failure.
pub(crate) fn open_folder(editor: &Editor, folder: &str) -> Result<(), String> {
    run_plan(
        editor,
        folder_plan(std::env::consts::OS, editor, folder, |path| path.exists()),
    )
}

/// Open another machine's `folder` in `editor` over
/// its saved SSH `route` (v1 EditorAction remote
/// arm, 2f5f43a). Same pick/toast contract as
/// [`open_folder`].
pub(crate) fn open_remote_folder(
    editor: &Editor,
    route: &crate::machines_rpc::SshRoute,
    folder: &str,
) -> Result<(), String> {
    let plan = remote_folder_plan(std::env::consts::OS, editor, route, folder, |path| {
        path.exists()
    })?;
    run_plan(editor, plan)
}

/// Open `file` (absolute) at `line` in `editor` (v1
/// `openInEditor`): spawn detached, never a shell.
/// The caller remembers the pick as the default (v1
/// `setDefaultEditor` rides the same press).
pub(crate) fn open_in_editor(editor: &Editor, file: &str, line: usize) -> Result<(), String> {
    run_plan(
        editor,
        plan(std::env::consts::OS, editor, file, line, |path| {
            path.exists()
        }),
    )
}

/// Run one open plan: spawn detached, never a shell.
fn run_plan(editor: &Editor, plan: Plan) -> Result<(), String> {
    match plan {
        Plan::OpenTarget(target) => crate::copy_file::open_file(&target).map_err(|_| {
            format!(
                "Unable to open {}. Check your default apps, then try again.",
                editor.name
            )
        }),
        Plan::Launch(command, args) => {
            let mut builder = Command::new(&command);
            builder
                .args(&args)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                // CREATE_NO_WINDOW (v1 `windowsHide`).
                builder.creation_flags(0x0800_0000);
            }
            builder.spawn().map(|_| ()).map_err(|_| {
                format!(
                    "Unable to open {}. Check that it is installed, then try again.",
                    editor.name
                )
            })
        }
    }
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
    fn linux_dirs_login_first_then_fallback_then_inherited() {
        let inherited = inherited_dirs(Some("/usr/bin:/opt/tools:"));
        assert_eq!(
            inherited,
            [PathBuf::from("/usr/bin"), PathBuf::from("/opt/tools")]
        );
        // v1 `linuxDirs`: login folders lead, the known
        // fallback folders follow, inherited last,
        // duplicates keep their first place.
        let login = vec![
            PathBuf::from("/home/ada/.local/bin"),
            PathBuf::from("/opt/tools"),
        ];
        assert_eq!(
            linux_dirs(&login, Some("/home/ada"), &inherited),
            [
                PathBuf::from("/home/ada/.local/bin"),
                PathBuf::from("/opt/tools"),
                PathBuf::from("/home/ada/.cargo/bin"),
                PathBuf::from("/home/ada/.bun/bin"),
                PathBuf::from("/home/linuxbrew/.linuxbrew/bin"),
                PathBuf::from("/snap/bin"),
                PathBuf::from("/usr/local/bin"),
                PathBuf::from("/usr/bin"),
            ]
        );
        // The login answer trims and drops empties; an
        // empty answer keeps the inherited folders.
        assert_eq!(
            parse_login_path(" /a::/b\n", &inherited),
            [PathBuf::from("/a"), PathBuf::from("/b")]
        );
        assert_eq!(parse_login_path("  \n", &inherited), inherited);
        // No shell to ask: inherited stands.
        assert_eq!(login_shell_dirs(None, &inherited), inherited);
        assert_eq!(
            login_shell_dirs(Some("/no/such/shell".into()), &inherited),
            inherited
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

    #[test]
    fn open_plan_lands_at_the_line_per_platform() {
        let editor = |id: &'static str, app: &str| Editor {
            id,
            name: id,
            app: PathBuf::from(app),
        };
        // Windows VS Code family: scheme URL, slashes
        // flipped, spaces encoded; never the .cmd shim.
        assert_eq!(
            plan(
                "windows",
                &editor("vscode", r"C:\Code\Code.exe"),
                r"C:\Users\ada\my file.ts",
                12,
                |_| true,
            ),
            Plan::OpenTarget("vscode://file/C:/Users/ada/my%20file.ts:12:1".into())
        );
        // Windows Zed runs its exe with file:line;
        // Default app hands the file to the system.
        assert_eq!(
            plan(
                "windows",
                &editor("zed", r"C:\Zed\zed.exe"),
                r"C:\a.ts",
                0,
                |_| true
            ),
            Plan::Launch(r"C:\Zed\zed.exe".into(), vec![r"C:\a.ts:1".into()])
        );
        assert_eq!(
            plan("linux", &DEFAULT_APP, "/home/ada/a.ts", 3, |_| true),
            Plan::OpenTarget("/home/ada/a.ts".into())
        );
        // Linux tools take --goto / --line / file:line.
        assert_eq!(
            plan(
                "linux",
                &editor("cursor", "/usr/bin/cursor"),
                "/a.ts",
                7,
                |_| true
            ),
            Plan::Launch(
                "/usr/bin/cursor".into(),
                vec!["--goto".into(), "/a.ts:7".into()]
            )
        );
        assert_eq!(
            plan(
                "linux",
                &editor("intellij", "/usr/bin/idea"),
                "/a.ts",
                7,
                |_| true
            ),
            Plan::Launch(
                "/usr/bin/idea".into(),
                vec!["--line".into(), "7".into(), "/a.ts".into()]
            )
        );
        // macOS Zed: bundle CLI when present, else the
        // app opens the file without a line.
        let zed = editor("zed", "/Applications/Zed.app");
        assert_eq!(
            plan("macos", &zed, "/a.ts", 7, |_| true),
            Plan::Launch(
                "/Applications/Zed.app/Contents/MacOS/cli".into(),
                vec!["/a.ts:7".into()]
            )
        );
        assert_eq!(
            plan("macos", &zed, "/a.ts", 7, |_| false),
            Plan::Launch(
                "open".into(),
                vec!["-a".into(), "/Applications/Zed.app".into(), "/a.ts".into()]
            )
        );
        // Nova encodes the whole path as a component.
        assert_eq!(
            plan(
                "macos",
                &editor("nova", "/Applications/Nova.app"),
                "/a b.ts",
                2,
                |_| true
            ),
            Plan::Launch(
                "open".into(),
                vec!["nova://open?path=%2Fa%20b.ts&line=2".into()]
            )
        );
    }

    #[test]
    fn folder_and_remote_folder_plans() {
        let editor = |id: &'static str, app: &str| Editor {
            id,
            name: id,
            app: PathBuf::from(app),
        };
        let route = crate::machines_rpc::SshRoute {
            user: "ada".into(),
            host: "dev-box".into(),
            port: Some(2222),
        };
        // Local folder: scheme URI without a line on
        // Windows, the CLI handed the folder on Linux,
        // Default app to the system opener.
        assert_eq!(
            folder_plan(
                "windows",
                &editor("cursor", r"C:\Cursor\Cursor.exe"),
                r"C:\Users\ada\my proj",
                |_| true,
            ),
            Plan::OpenTarget("cursor://file/C:/Users/ada/my%20proj".into())
        );
        assert_eq!(
            folder_plan(
                "linux",
                &editor("zed", "/usr/bin/zed"),
                "/home/ada/p",
                |_| true
            ),
            Plan::Launch("/usr/bin/zed".into(), vec!["/home/ada/p".into()])
        );
        assert_eq!(
            folder_plan("linux", &DEFAULT_APP, "/home/ada/p", |_| true),
            Plan::OpenTarget("/home/ada/p".into())
        );
        // Remote folder: VS Code family authority URI
        // (port spelled, spaces encoded), Zed ssh://
        // argument, per platform launch shape.
        assert_eq!(
            remote_folder_plan(
                "windows",
                &editor("vscode", r"C:\Code\Code.exe"),
                &route,
                "/home/ada/my proj",
                |_| true,
            ),
            Ok(Plan::OpenTarget(
                "vscode://vscode-remote/ssh-remote+ada@dev-box:2222/home/ada/my%20proj".into()
            ))
        );
        assert_eq!(
            remote_folder_plan(
                "linux",
                &editor("windsurf", "/usr/bin/windsurf"),
                &route,
                "/srv/app",
                |_| true,
            ),
            Ok(Plan::Launch(
                "/usr/bin/windsurf".into(),
                vec![
                    "--folder-uri".into(),
                    "windsurf://vscode-remote/ssh-remote+ada@dev-box:2222/srv/app".into(),
                ]
            ))
        );
        assert_eq!(
            remote_folder_plan(
                "macos",
                &editor("zed", "/Applications/Zed.app"),
                &route,
                "/srv/app",
                |_| true,
            ),
            Ok(Plan::Launch(
                "/Applications/Zed.app/Contents/MacOS/cli".into(),
                vec!["ssh://ada@dev-box:2222/srv/app".into()]
            ))
        );
        // A Windows folder on the other machine gains
        // its leading slash in the URI.
        assert_eq!(
            remote_folder_plan(
                "macos",
                &editor("vscode", "/Applications/Visual Studio Code.app"),
                &route,
                r"C:\work\app",
                |_| true,
            ),
            Ok(Plan::Launch(
                "open".into(),
                vec!["vscode://vscode-remote/ssh-remote+ada@dev-box:2222/C:/work/app".into()]
            ))
        );
        // Editors with no SSH folder mode refuse by
        // name instead of opening the path locally.
        let refused = remote_folder_plan(
            "linux",
            &editor("sublime", "/usr/bin/subl"),
            &route,
            "/srv/app",
            |_| true,
        )
        .unwrap_err();
        assert!(
            refused.contains("sublime can't open a folder over SSH"),
            "{refused}"
        );
        assert!(remote_folder_plan("linux", &DEFAULT_APP, &route, "/srv/app", |_| true).is_err());
    }
}
