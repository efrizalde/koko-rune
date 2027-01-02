//! Copy a file itself from file menus (v1 a267c76,
//! `platform/os.ts` `clipboardFileCommands` +
//! `writeClipboardFile` + `copyFileRefusal`, and
//! `transcript/threadFiles.ts` `actOnThreadFile` copy arm).
//! macOS writes the file URL object Finder pastes, Windows
//! a file drop list, Linux a `text/uri-list` (the type KDE
//! and chat apps read; xsel cannot name a type, so it is
//! not offered). The path rides stdin only; scripts are
//! fixed text. Folders, missing files and Koko state files
//! are refused with a plain reason. Remote files are not
//! downloaded here: the dock reads the local project, and
//! the chat/edited/video menus that can name a remote file
//! are not ported yet (docs/delta-141-b.md). The open arm
//! (`open_file`, v1 `openTarget`/`windowsTarget` at
//! 4dcaca7) lives here too: the same local-path seam,
//! with Windows runnables revealed instead of run and
//! network/device/other-scheme targets refused.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Host family the clipboard commands are spelled for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Macos,
    Windows,
    Linux,
}

/// Linux display server (clipboard writer order, v1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Display {
    Wayland,
    X11,
}

impl Display {
    fn current() -> Self {
        if std::env::var_os("WAYLAND_DISPLAY").is_some() {
            Self::Wayland
        } else {
            Self::X11
        }
    }
}

/// PowerShell apartment (file drop needs STA, v1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Apartment {
    Sta,
    Mta,
}

impl Platform {
    pub fn current() -> Self {
        if cfg!(target_os = "macos") {
            Self::Macos
        } else if cfg!(windows) {
            Self::Windows
        } else {
            Self::Linux
        }
    }

    fn sep(self) -> char {
        match self {
            Self::Windows => '\\',
            _ => '/',
        }
    }
}

/// One OS invocation (v1 `Cmd` subset).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cmd {
    pub command: String,
    pub args: Vec<String>,
    /// Windows: hand `args` over unquoted (Explorer's
    /// `/select,"path"` carries its own quotes, v1
    /// `verbatim`).
    pub verbatim: bool,
}

fn cmd(command: &str, args: &[&str]) -> Cmd {
    Cmd {
        command: command.to_owned(),
        args: args.iter().map(|arg| (*arg).to_owned()).collect(),
        verbatim: false,
    }
}

const MAC_FILE_CLIPBOARD: &str = "ObjC.import('AppKit');var data=$.NSFileHandle.fileHandleWithStandardInput.readDataToEndOfFile;var file=ObjC.unwrap($.NSString.alloc.initWithDataEncoding(data,$.NSUTF8StringEncoding));var pb=$.NSPasteboard.generalPasteboard;pb.clearContents;if(!pb.writeObjects($.NSArray.arrayWithObject($.NSURL.fileURLWithPath(file))))throw new Error('pasteboard refused the file');";

const UTF8_IO: &str = "[Console]::InputEncoding=[Text.UTF8Encoding]::new($false);[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false);";

/// PowerShell without quoting trouble: `-EncodedCommand` is
/// the fixed script as base64 UTF-16LE (v1 `powershell`).
fn powershell(script: &str, apartment: Apartment) -> Cmd {
    let mut args = vec!["-NoProfile".to_owned(), "-NonInteractive".to_owned()];
    if apartment == Apartment::Sta {
        args.push("-STA".to_owned());
    }
    args.push("-ExecutionPolicy".to_owned());
    args.push("Bypass".to_owned());
    args.push("-EncodedCommand".to_owned());
    args.push(base64_utf16le(script));
    Cmd {
        command: "powershell.exe".to_owned(),
        args,
        verbatim: false,
    }
}

fn base64_utf16le(text: &str) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let bytes: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            chunk.get(1).copied().unwrap_or(0),
            chunk.get(2).copied().unwrap_or(0),
        ];
        out.push(TABLE[usize::from(b[0] >> 2)] as char);
        out.push(TABLE[usize::from(((b[0] & 3) << 4) | (b[1] >> 4))] as char);
        out.push(if chunk.len() > 1 {
            TABLE[usize::from(((b[1] & 15) << 2) | (b[2] >> 6))] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[usize::from(b[2] & 63)] as char
        } else {
            '='
        });
    }
    out
}

/// Writers that put a file itself on the clipboard, in
/// try order (v1 `clipboardFileCommands`).
pub fn clipboard_file_commands(platform: Platform, display: Display) -> Vec<Cmd> {
    match platform {
        Platform::Macos => vec![cmd(
            "osascript",
            &["-l", "JavaScript", "-e", MAC_FILE_CLIPBOARD],
        )],
        Platform::Windows => vec![powershell(
            &format!(
                "{UTF8_IO}$p=[Console]::In.ReadToEnd();Add-Type -AssemblyName System.Windows.Forms;$l=New-Object System.Collections.Specialized.StringCollection;[void]$l.Add($p);$d=New-Object System.Windows.Forms.DataObject;$d.SetFileDropList($l);[System.Windows.Forms.Clipboard]::SetDataObject($d,$true)"
            ),
            Apartment::Sta,
        )],
        Platform::Linux => {
            let wl = cmd("wl-copy", &["--type", "text/uri-list"]);
            let xclip = cmd(
                "xclip",
                &["-selection", "clipboard", "-t", "text/uri-list", "-in"],
            );
            if display == Display::Wayland {
                vec![wl, xclip]
            } else {
                vec![xclip, wl]
            }
        }
    }
}

/// Plain-text writers, for the Copy relative/absolute path
/// items beside Copy file (v1 `clipboardWriteCommands`).
pub fn clipboard_text_commands(platform: Platform, display: Display) -> Vec<Cmd> {
    match platform {
        Platform::Macos => vec![cmd("pbcopy", &[])],
        Platform::Windows => vec![powershell(
            &format!(
                "{UTF8_IO}$t=[Console]::In.ReadToEnd();if($t.Length -eq 0){{Set-Clipboard -Value $null}}else{{Set-Clipboard -Value $t}}"
            ),
            Apartment::Mta,
        )],
        Platform::Linux => {
            let wl = cmd("wl-copy", &[]);
            let xclip = cmd("xclip", &["-selection", "clipboard", "-in"]);
            let xsel = cmd("xsel", &["--clipboard", "--input"]);
            if display == Display::Wayland {
                vec![wl, xclip, xsel]
            } else {
                vec![xclip, xsel, wl]
            }
        }
    }
}

/// `file:///…` with every byte outside the unreserved set
/// escaped (v1 `fileUri`: `encodeURIComponent` per segment).
pub fn file_uri(file: &str) -> String {
    let mut out = String::from("file://");
    for (at, segment) in file.split('/').enumerate() {
        if at > 0 {
            out.push('/');
        }
        for byte in segment.bytes() {
            match byte {
                b'A'..=b'Z'
                | b'a'..=b'z'
                | b'0'..=b'9'
                | b'-'
                | b'_'
                | b'.'
                | b'!'
                | b'~'
                | b'*'
                | b'\''
                | b'('
                | b')' => out.push(byte as char),
                _ => out.push_str(&format!("%{byte:02X}")),
            }
        }
    }
    out
}

/// Environment the state-dir spelling reads (v1
/// `OsContext` subset); tests spell their own.
#[derive(Debug, Clone, Default)]
pub struct Env {
    pub home: String,
    pub appdata: Option<String>,
    pub local_appdata: Option<String>,
    pub xdg_config_home: Option<String>,
    pub xdg_cache_home: Option<String>,
    pub koko_client_config_dir: Option<String>,
    /// Windows `PATHEXT` (v1 `runnableExtensions`).
    pub pathext: Option<String>,
}

impl Env {
    fn current() -> Self {
        let var = |name: &str| std::env::var(name).ok().filter(|value| !value.is_empty());
        Self {
            home: var("HOME")
                .or_else(|| var("USERPROFILE"))
                .unwrap_or_default(),
            appdata: var("APPDATA"),
            local_appdata: var("LOCALAPPDATA"),
            xdg_config_home: var("XDG_CONFIG_HOME"),
            xdg_cache_home: var("XDG_CACHE_HOME"),
            koko_client_config_dir: var("KOKO_CLIENT_CONFIG_DIR"),
            pathext: var("PATHEXT"),
        }
    }
}

fn join(platform: Platform, parts: &[&str]) -> String {
    let sep = platform.sep();
    let mut out = String::new();
    for part in parts {
        if part.is_empty() {
            continue;
        }
        if !out.is_empty() && !out.ends_with(sep) {
            out.push(sep);
        }
        out.push_str(part);
    }
    out
}

/// The folder an app keeps settings in (v1 `appConfigDir`).
fn app_config_dir(platform: Platform, env: &Env, app: &str) -> String {
    match platform {
        Platform::Macos => join(platform, &[&env.home, "Library/Application Support", app]),
        Platform::Windows => {
            let base = env
                .appdata
                .clone()
                .unwrap_or_else(|| join(platform, &[&env.home, "AppData", "Roaming"]));
            join(platform, &[&base, app])
        }
        Platform::Linux => {
            let base = env
                .xdg_config_home
                .clone()
                .filter(|dir| dir.starts_with('/'))
                .unwrap_or_else(|| join(platform, &[&env.home, ".config"]));
            join(platform, &[&base, app])
        }
    }
}

/// The folder an app keeps disposable files in (v1
/// `appCacheDir`).
fn app_cache_dir(platform: Platform, env: &Env, app: &str) -> String {
    match platform {
        Platform::Macos => join(platform, &[&env.home, "Library/Caches", app]),
        Platform::Windows => {
            let base = env
                .local_appdata
                .clone()
                .unwrap_or_else(|| join(platform, &[&env.home, "AppData", "Local"]));
            join(platform, &[&base, app])
        }
        Platform::Linux => {
            let base = env
                .xdg_cache_home
                .clone()
                .filter(|dir| dir.starts_with('/'))
                .unwrap_or_else(|| join(platform, &[&env.home, ".cache"]));
            join(platform, &[&base, app])
        }
    }
}

/// Koko state folders a copied file must never come from:
/// v1's list (`~/.koko`, gpuix/desktop config+local+cache)
/// plus this app's own `KokoRune` folders.
fn state_dirs(platform: Platform, env: &Env) -> Vec<String> {
    let config = |app: &str| {
        env.koko_client_config_dir
            .clone()
            .unwrap_or_else(|| app_config_dir(platform, env, app))
    };
    let local = |app: &str| {
        env.koko_client_config_dir.clone().unwrap_or_else(|| {
            if platform == Platform::Windows {
                app_cache_dir(platform, env, app)
            } else {
                app_config_dir(platform, env, app)
            }
        })
    };
    vec![
        join(platform, &[&env.home, ".koko"]),
        config("koko-gpuix"),
        config("dev.koko.desktop"),
        local("koko-gpuix"),
        app_cache_dir(platform, env, "koko-gpuix"),
        app_cache_dir(platform, env, "dev.koko.desktop"),
        config("KokoRune"),
        local("KokoRune"),
        app_cache_dir(platform, env, "KokoRune"),
    ]
}

/// Why this file must not be copied as a file, or `None`
/// (v1 `copyFileRefusal`). App state and credentials
/// never ride the clipboard.
pub fn copy_file_refusal(file: &str, platform: Platform, env: &Env) -> Option<String> {
    let sep = platform.sep();
    let inside = state_dirs(platform, env)
        .iter()
        .any(|dir| file == dir || file.starts_with(&format!("{dir}{sep}")));
    inside.then(|| "That file is inside Koko's own state folder, so it was not copied.".to_owned())
}

fn clipboard_tools(platform: Platform, display: Display) -> &'static str {
    match platform {
        Platform::Linux if display == Display::Wayland => "wl-clipboard (wl-copy, wl-paste)",
        Platform::Linux => "xclip or xsel",
        _ => "the system clipboard",
    }
}

fn run_first(commands: &[Cmd], input: &str, missing: &str) -> Result<(), String> {
    let mut last_error = missing.to_owned();
    for command in commands {
        match run_one(command, input) {
            Ok(()) => return Ok(()),
            Err(reason) => last_error = reason,
        }
    }
    Err(last_error)
}

fn run_one(command: &Cmd, input: &str) -> Result<(), String> {
    let mut child = Command::new(&command.command)
        .args(&command.args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| error.to_string())?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(input.as_bytes())
            .map_err(|error| error.to_string())?;
    }
    // v1 timeout: 5s. xclip/wl-copy fork to hold the
    // selection, so the parent exits well before this.
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(Some(status)) => return Err(format!("{} exited with {status}", command.command)),
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(10));
            }
            Ok(None) => {
                if let Err(reason) = child.kill() {
                    eprintln!("clipboard writer kill failed: {reason}");
                }
                return Err(format!("{} did not finish", command.command));
            }
            Err(error) => return Err(error.to_string()),
        }
    }
}

/// Put `file` on the clipboard as a file (v1
/// `writeClipboardFile`); the path rides stdin, a
/// `text/uri-list` on Linux.
pub fn write_clipboard_file(file: &str) -> Result<(), String> {
    let platform = Platform::current();
    let input = if platform == Platform::Linux {
        format!("{}\r\n", file_uri(file))
    } else {
        file.to_owned()
    };
    run_first(
        &clipboard_file_commands(platform, Display::current()),
        &input,
        &format!(
            "Copying needs {}. Install it, then try again.",
            clipboard_tools(platform, Display::current())
        ),
    )
}

/// Put plain text on the clipboard (Copy path items).
pub fn write_clipboard_text(text: &str) -> Result<(), String> {
    let platform = Platform::current();
    run_first(
        &clipboard_text_commands(platform, Display::current()),
        text,
        &format!(
            "Copying needs {}. Install it, then try again.",
            clipboard_tools(platform, Display::current())
        ),
    )
}

/// Notice for one text copy (v1 `copyText` after
/// `977ea21`): success stays silent, as v1 shows no
/// toast for it, but a failed copy says so instead of
/// reading as copied. `what` names the thing copied
/// ("the relative path"); `None` keeps any notice
/// already showing.
pub fn copy_failure_notice(what: &str, result: Result<(), String>) -> Option<String> {
    result
        .err()
        .map(|reason| format!("Couldn't copy {what}. {reason}"))
}

/// The Copy file action over one absolute local path (v1
/// `actOnThreadFile` copy arm): refusal sentences are
/// v1's; success is its toast, one line for the notice
/// pill.
pub fn copy_file(file: &str) -> Result<String, String> {
    let info = std::fs::metadata(file).map_err(|_| {
        "That file is not on this computer any more, so nothing was copied.".to_owned()
    })?;
    if !info.is_file() {
        return Err("Only a file can be copied this way, not a folder.".to_owned());
    }
    if let Some(refusal) = copy_file_refusal(file, Platform::current(), &Env::current()) {
        return Err(refusal);
    }
    write_clipboard_file(file)?;
    let name = Path::new(file).file_name().map_or_else(
        || file.to_owned(),
        |name| name.to_string_lossy().into_owned(),
    );
    Ok(format!("File copied — {name} pastes as a file now."))
}

/// Files Windows runs, installs or loads when "opened"
/// instead of showing them (v1 `RUNNABLE_EXTENSIONS`:
/// PATHEXT plus the shell's script and link types).
const RUNNABLE_EXTENSIONS: [&str; 33] = [
    ".com",
    ".exe",
    ".bat",
    ".cmd",
    ".vbs",
    ".vbe",
    ".js",
    ".jse",
    ".wsf",
    ".wsh",
    ".msc",
    ".cpl",
    ".lnk",
    ".url",
    ".hta",
    ".scr",
    ".msi",
    ".msp",
    ".ps1",
    ".psm1",
    ".psc1",
    ".reg",
    ".scf",
    ".appref-ms",
    ".application",
    ".gadget",
    ".pif",
    ".jar",
    ".inf",
    ".library-ms",
    ".settingcontent-ms",
    ".diagcab",
    ".dll",
];

/// What opening a target on Windows means (v1
/// `WindowsTarget`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WindowsTarget {
    Link(String),
    Open(String),
    Reveal(String),
}

/// Decide what opening `target` on Windows means (v1
/// `windowsTarget`, 4dcaca7): a web/mail/phone/editor
/// link goes to its handler; a path on a local drive
/// opens with its default app, except programs, scripts
/// and shortcuts, which are shown in Explorer instead of
/// run. Network paths (which send the user's NTLM hash
/// to the host) and device paths are refused, as is any
/// other scheme. The refusal sentences are v1's.
pub fn windows_target(target: &str, pathext: Option<&str>) -> Result<WindowsTarget, String> {
    // A scheme has two or more characters; `C:` is a drive.
    let scheme = target.split(':').next().filter(|head| {
        head.len() >= 2
            && target[head.len()..].starts_with(':')
            && head.chars().enumerate().all(|(at, ch)| {
                if at == 0 {
                    ch.is_ascii_alphabetic()
                } else {
                    ch.is_ascii_alphanumeric() || matches!(ch, '+' | '.' | '-')
                }
            })
    });
    if let Some(scheme) = scheme {
        if [
            "http", "https", "mailto", "tel", "vscode", "cursor", "windsurf",
        ]
        .iter()
        .any(|link| scheme.eq_ignore_ascii_case(link))
        {
            return Ok(WindowsTarget::Link(target.to_owned()));
        }
        return Err(
            "Koko opens web, email, phone and editor links only. Open this one from the program that owns it."
                .to_owned(),
        );
    }
    let file = target.replace('/', "\\");
    if file.starts_with("\\\\") {
        return Err(
            "Koko doesn\u{2019}t open network or device paths. Copy the file to this computer, then open it."
                .to_owned(),
        );
    }
    let drive = file.as_bytes();
    if !(drive.len() > 2 && drive[0].is_ascii_alphabetic() && drive[1] == b':' && drive[2] == b'\\')
    {
        return Err("Open files by their full path, such as C:\\Users\\you\\notes.md.".to_owned());
    }
    if file[2..].contains(':')
        || file
            .chars()
            .any(|ch| matches!(ch, '"' | '<' | '>' | '|' | '*' | '?') || (ch as u32) < 0x20)
    {
        return Err(
            "This path has characters Windows doesn\u{2019}t allow in file names. Rename the file, then try again."
                .to_owned(),
        );
    }
    // Windows ignores trailing dots and spaces, so
    // `payload.exe.` is `payload.exe`.
    let name = file
        .trim_end_matches(['.', ' '])
        .rsplit('\\')
        .next()
        .unwrap_or_default();
    let ext = name
        .rfind('.')
        .filter(|at| *at > 0)
        .map(|at| name[at..].to_ascii_lowercase());
    let runnable = ext.is_some_and(|ext| {
        RUNNABLE_EXTENSIONS.contains(&ext.as_str())
            || pathext.is_some_and(|pathext| {
                pathext
                    .split(';')
                    .any(|held| held.trim().eq_ignore_ascii_case(&ext))
            })
    });
    if runnable {
        Ok(WindowsTarget::Reveal(file))
    } else {
        Ok(WindowsTarget::Open(file))
    }
}

/// What opens a file with its default app, in the order
/// to try (v1 `openCommands`, 4dcaca7). On Windows a
/// link goes through `url.dll`, never cmd.exe, so `&`
/// in a link cannot start another command; files go to
/// Explorer, which opens them without parsing the name
/// as a link; a runnable file is revealed, not run.
pub fn open_commands(
    platform: Platform,
    target: &str,
    pathext: Option<&str>,
) -> Result<Vec<Cmd>, String> {
    match platform {
        Platform::Macos => Ok(vec![cmd("open", &[target])]),
        Platform::Windows => match windows_target(target, pathext)? {
            WindowsTarget::Link(link) => Ok(vec![cmd(
                "rundll32.exe",
                &["url.dll,FileProtocolHandler", &link],
            )]),
            WindowsTarget::Reveal(file) => Ok(vec![Cmd {
                command: "explorer.exe".to_owned(),
                // `/select,` ends at the first comma unless
                // the path is quoted; a Windows path never
                // holds a quote of its own (v1 verbatim).
                args: vec![format!("/select,\"{file}\"")],
                verbatim: true,
            }]),
            WindowsTarget::Open(file) => Ok(vec![cmd("explorer.exe", &[&file])]),
        },
        Platform::Linux => Ok(vec![
            cmd("xdg-open", &[target]),
            cmd("gio", &["open", target]),
        ]),
    }
}

/// Menu label for revealing a file (v1 `osLabels().reveal`,
/// 4dcaca7).
pub fn reveal_label(platform: Platform) -> &'static str {
    match platform {
        Platform::Macos => "Reveal in Finder",
        Platform::Windows => "Show in Explorer",
        Platform::Linux => "Show in Files",
    }
}

/// What selects a file in the file manager, in the order
/// to try (v1 `revealCommands`, 4dcaca7). Explorer exits
/// 1 even when it worked, so the runner ignores its exit
/// on Windows. A link is refused on Windows: showing a
/// file needs a path on this computer.
pub fn reveal_commands(
    platform: Platform,
    file: &str,
    pathext: Option<&str>,
) -> Result<Vec<Cmd>, String> {
    match platform {
        Platform::Macos => Ok(vec![cmd("open", &["-R", file])]),
        Platform::Windows => match windows_target(file, pathext)? {
            WindowsTarget::Link(_) => {
                Err("Showing a file needs a path on this computer.".to_owned())
            }
            WindowsTarget::Open(file) | WindowsTarget::Reveal(file) => Ok(vec![Cmd {
                command: "explorer.exe".to_owned(),
                // `/select,` ends at the first comma unless
                // the path is quoted; a Windows path never
                // holds a quote of its own (v1 verbatim).
                args: vec![format!("/select,\"{file}\"")],
                verbatim: true,
            }]),
        },
        Platform::Linux => {
            // FileManager1 selects the item in Nautilus,
            // Dolphin, Nemo, Thunar and others; a desktop
            // without it just opens the folder (v1).
            let dir = file.rsplit_once('/').map_or(
                ".",
                |(dir, _)| {
                    if dir.is_empty() { "/" } else { dir }
                },
            );
            Ok(vec![
                cmd(
                    "dbus-send",
                    &[
                        "--session",
                        "--print-reply",
                        "--dest=org.freedesktop.FileManager1",
                        "--type=method_call",
                        "/org/freedesktop/FileManager1",
                        "org.freedesktop.FileManager1.ShowItems",
                        &format!("array:string:{}", file_uri(file)),
                        "string:",
                    ],
                ),
                cmd("xdg-open", &[dir]),
                cmd("gio", &["open", dir]),
            ])
        }
    }
}

fn spawn_open(command: &Cmd) -> std::io::Result<std::process::Child> {
    let mut builder = Command::new(&command.command);
    #[cfg(windows)]
    if command.verbatim {
        use std::os::windows::process::CommandExt;
        for arg in &command.args {
            builder.raw_arg(arg);
        }
    }
    #[cfg(not(windows))]
    builder.args(&command.args);
    #[cfg(windows)]
    if !command.verbatim {
        builder.args(&command.args);
    }
    builder
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
}

/// Open `file` in its default app (v1 `actOnThreadFile`
/// open arm over `openTarget`, local path): the
/// deliberate step behind "Open outside Koko" for held
/// archives/office documents and the file menu's Open.
pub fn open_file(file: &str) -> Result<(), String> {
    let platform = Platform::current();
    let commands = open_commands(platform, file, Env::current().pathext.as_deref())?;
    let missing = if platform == Platform::Linux {
        "Opening links needs xdg-open (xdg-utils). Install it, then try again."
    } else {
        "Unable to open this. Check your default apps, then try again."
    };
    run_open_commands(platform, &commands, missing)
}

/// Show `file` selected in the file manager (v1
/// `actOnThreadFile` reveal arm over `revealPath`, local
/// path): a file deleted since it was listed opens its
/// folder instead (v1 ENOENT arm); other failures keep
/// their reason.
pub fn reveal_file(file: &str) -> Result<(), String> {
    match std::fs::metadata(file) {
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let parent = Path::new(file)
                .parent()
                .map(|dir| dir.to_string_lossy().into_owned())
                .filter(|dir| !dir.is_empty())
                .unwrap_or_else(|| ".".to_owned());
            return open_file(&parent);
        }
        Err(error) => return Err(error.to_string()),
    }
    let platform = Platform::current();
    let commands = reveal_commands(platform, file, Env::current().pathext.as_deref())?;
    let missing = if platform == Platform::Linux {
        "Showing a file needs a file manager that supports FileManager1 or xdg-open. Install xdg-utils, then try again."
    } else {
        "Unable to show the file."
    };
    run_open_commands(platform, &commands, missing)
}

/// Run opener/reveal commands in order (v1 `runCommands`):
/// Explorer exits 1 even when it opened or selected the
/// file, so on Windows only "did not start" is a failure
/// (v1 `ignoreExit`); elsewhere the exit decides, with
/// v1's 10s timeout.
fn run_open_commands(platform: Platform, commands: &[Cmd], missing: &str) -> Result<(), String> {
    let mut last_error = missing.to_owned();
    for command in commands {
        let mut child = match spawn_open(command) {
            Ok(child) => child,
            Err(error) => {
                last_error = error.to_string();
                continue;
            }
        };
        if platform == Platform::Windows {
            return Ok(());
        }
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            match child.try_wait() {
                Ok(Some(status)) if status.success() => return Ok(()),
                Ok(Some(status)) => {
                    last_error = format!("{} exited with {status}", command.command);
                    break;
                }
                Ok(None) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(10));
                }
                Ok(None) => {
                    if let Err(reason) = child.kill() {
                        eprintln!("opener kill failed: {reason}");
                    }
                    last_error = format!("{} did not finish", command.command);
                    break;
                }
                Err(error) => {
                    last_error = error.to_string();
                    break;
                }
            }
        }
    }
    Err(last_error)
}

/// Absolute path for a project-relative file, or the file
/// itself when already absolute (v1 `absoluteThreadFile`
/// local arm, project root). `None` when no root is known.
pub fn absolute_file(root: &str, file: &str) -> Option<String> {
    if Path::new(file).is_absolute() {
        return Some(file.to_owned());
    }
    if root.is_empty() {
        return None;
    }
    Some(
        PathBuf::from(root)
            .join(file)
            .to_string_lossy()
            .into_owned(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode(cmd: &Cmd) -> String {
        // Test-only base64 decode of the -EncodedCommand.
        let encoded = cmd.args.last().unwrap();
        let value = |byte: u8| match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => 0,
        };
        let mut bytes = Vec::new();
        for chunk in encoded.as_bytes().chunks(4) {
            let v: Vec<u8> = chunk.iter().map(|byte| value(*byte)).collect();
            bytes.push((v[0] << 2) | (v[1] >> 4));
            if chunk[2] != b'=' {
                bytes.push(((v[1] & 15) << 4) | (v[2] >> 2));
            }
            if chunk[3] != b'=' {
                bytes.push(((v[2] & 3) << 6) | v[3]);
            }
        }
        let units: Vec<u16> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u16::from_le_bytes(*pair))
            .collect();
        String::from_utf16(&units).unwrap()
    }

    #[test]
    fn copying_a_file_writes_the_file_itself_per_platform_path_on_stdin_only() {
        // v1 os.test.ts (a267c76).
        let mac = clipboard_file_commands(Platform::Macos, Display::X11);
        assert_eq!(mac[0].command, "osascript");
        assert!(mac[0].args.last().unwrap().contains("writeObjects"));
        assert!(mac[0].args.last().unwrap().contains("fileURLWithPath"));
        assert!(!mac[0].args.join(" ").contains("/Users/ada/out/report.pdf"));
        let win = clipboard_file_commands(Platform::Windows, Display::X11);
        assert!(win[0].args.iter().any(|arg| arg == "-STA"));
        assert!(decode(&win[0]).contains("SetFileDropList"));
        assert!(decode(&win[0]).contains("SetDataObject($d,$true)"));
        let linux: Vec<Vec<String>> = clipboard_file_commands(Platform::Linux, Display::X11)
            .iter()
            .map(|cmd| {
                let mut row = vec![cmd.command.clone()];
                row.extend(cmd.args.iter().cloned());
                row
            })
            .collect();
        assert_eq!(
            linux,
            vec![
                vec![
                    "xclip",
                    "-selection",
                    "clipboard",
                    "-t",
                    "text/uri-list",
                    "-in"
                ],
                vec!["wl-copy", "--type", "text/uri-list"],
            ]
        );
        assert_eq!(
            clipboard_file_commands(Platform::Linux, Display::Wayland)[0].command,
            "wl-copy"
        );
    }

    #[test]
    fn app_state_files_are_refused_project_files_are_not() {
        // v1 os.test.ts (a267c76), plus this app's folders.
        let mac = Env {
            home: "/Users/ada".to_owned(),
            ..Env::default()
        };
        assert!(
            copy_file_refusal("/Users/ada/.koko/daemon.token", Platform::Macos, &mac)
                .unwrap()
                .contains("state folder")
        );
        assert!(
            copy_file_refusal(
                "/Users/ada/Library/Application Support/koko-gpuix/app.json",
                Platform::Macos,
                &mac
            )
            .is_some()
        );
        let win = Env {
            home: "C:\\Users\\ada".to_owned(),
            ..Env::default()
        };
        assert!(
            copy_file_refusal(
                "C:\\Users\\ada\\AppData\\Roaming\\koko-gpuix\\app.json",
                Platform::Windows,
                &win
            )
            .is_some()
        );
        assert!(
            copy_file_refusal(
                "C:\\Users\\ada\\AppData\\Local\\KokoRune\\data\\token",
                Platform::Windows,
                &win
            )
            .is_some()
        );
        let linux = Env {
            home: "/home/ada".to_owned(),
            ..Env::default()
        };
        assert!(
            copy_file_refusal(
                "/home/ada/.config/koko-gpuix/app.json",
                Platform::Linux,
                &linux
            )
            .is_some()
        );
        assert_eq!(
            copy_file_refusal("/Users/ada/work/out/report.pdf", Platform::Macos, &mac),
            None
        );
        assert_eq!(
            copy_file_refusal("/Users/ada/.koko-notes/report.pdf", Platform::Macos, &mac),
            None
        );
    }

    #[test]
    fn copy_file_refuses_missing_and_folders_with_v1_sentences() {
        // v1 threadFiles.verify.ts (5b5d139) refusals.
        assert_eq!(
            copy_file("/definitely/not/here/report.pdf").unwrap_err(),
            "That file is not on this computer any more, so nothing was copied."
        );
        let dir = std::env::temp_dir();
        assert_eq!(
            copy_file(&dir.to_string_lossy()).unwrap_err(),
            "Only a file can be copied this way, not a folder."
        );
        assert_eq!(
            file_uri("/home/ada/my report#.pdf"),
            "file:///home/ada/my%20report%23.pdf"
        );
        assert_eq!(
            absolute_file("/work/app", "src/lib.rs").as_deref(),
            Some("/work/app/src/lib.rs")
        );
        assert_eq!(absolute_file("", "src/lib.rs"), None);
    }

    #[test]
    fn failed_text_copy_says_so_and_success_stays_silent() {
        // v1 977ea21: a failed copy must not read as
        // copied; the success arm keeps v1's no-toast.
        assert_eq!(copy_failure_notice("the relative path", Ok(())), None);
        assert_eq!(
            copy_failure_notice(
                "the relative path",
                Err("Copying needs xclip. Install it, then try again.".to_owned()),
            )
            .as_deref(),
            Some(
                "Couldn't copy the relative path. \
                 Copying needs xclip. Install it, then try again."
            )
        );
    }

    #[test]
    fn windows_open_reveals_runnables_and_refuses_unsafe_targets() {
        // v1 os.ts windowsTarget/openCommands (4dcaca7).
        assert_eq!(
            windows_target("C:\\Users\\ada\\report.docx", None),
            Ok(WindowsTarget::Open(
                "C:\\Users\\ada\\report.docx".to_owned()
            ))
        );
        // Forward slashes normalise; trailing dots/spaces
        // do not disguise a runnable.
        assert_eq!(
            windows_target("C:/Users/ada/payload.exe. ", None),
            Ok(WindowsTarget::Reveal(
                "C:\\Users\\ada\\payload.exe. ".to_owned()
            ))
        );
        // PATHEXT extends the runnable set.
        assert_eq!(
            windows_target("C:\\tools\\run.xyz", Some(".XYZ;.EXE")),
            Ok(WindowsTarget::Reveal("C:\\tools\\run.xyz".to_owned()))
        );
        assert_eq!(
            windows_target("https://example.com/a?b=1&c=2", None),
            Ok(WindowsTarget::Link(
                "https://example.com/a?b=1&c=2".to_owned()
            ))
        );
        for refused in [
            "file:///C:/secret",
            "ms-msdt:/id",
            "\\\\host\\share\\report.docx",
            "\\\\?\\C:\\report.docx",
            "report.docx",
            "C:\\Users\\ada\\bad:name.docx",
        ] {
            assert!(
                windows_target(refused, None).is_err(),
                "{refused} must be refused"
            );
        }
        let reveal = open_commands(Platform::Windows, "C:\\tools\\setup.msi", None).unwrap();
        assert_eq!(reveal[0].command, "explorer.exe");
        assert_eq!(reveal[0].args, vec!["/select,\"C:\\tools\\setup.msi\""]);
        assert!(reveal[0].verbatim);
        let link = open_commands(Platform::Windows, "https://example.com/?a=1&b=2", None).unwrap();
        assert_eq!(link[0].command, "rundll32.exe");
        assert_eq!(
            open_commands(Platform::Macos, "/Users/ada/report.docx", None).unwrap()[0].args,
            vec!["/Users/ada/report.docx"]
        );
        let linux = open_commands(Platform::Linux, "/home/ada/report.docx", None).unwrap();
        assert_eq!(linux[0].command, "xdg-open");
        assert_eq!(linux[1].command, "gio");
    }

    #[test]
    fn reveal_commands_select_the_file_per_platform() {
        // v1 os.ts revealCommands/osLabels (4dcaca7).
        assert_eq!(reveal_label(Platform::Macos), "Reveal in Finder");
        assert_eq!(reveal_label(Platform::Windows), "Show in Explorer");
        assert_eq!(reveal_label(Platform::Linux), "Show in Files");
        assert_eq!(
            reveal_commands(Platform::Macos, "/Users/ada/report.docx", None).unwrap()[0].args,
            vec!["-R", "/Users/ada/report.docx"]
        );
        // A plain document is selected, not opened; a link
        // is refused with v1's sentence.
        let win = reveal_commands(Platform::Windows, "C:\\Users\\ada\\report.docx", None).unwrap();
        assert_eq!(win[0].command, "explorer.exe");
        assert_eq!(win[0].args, vec!["/select,\"C:\\Users\\ada\\report.docx\""]);
        assert!(win[0].verbatim);
        assert_eq!(
            reveal_commands(Platform::Windows, "https://example.com/report.docx", None),
            Err("Showing a file needs a path on this computer.".to_owned())
        );
        let linux = reveal_commands(Platform::Linux, "/home/ada/my report.docx", None).unwrap();
        assert_eq!(linux[0].command, "dbus-send");
        assert!(
            linux[0]
                .args
                .iter()
                .any(|arg| arg == "array:string:file:///home/ada/my%20report.docx")
        );
        assert_eq!(linux[1].args, vec!["/home/ada"]);
        assert_eq!(linux[2].args, vec!["open", "/home/ada"]);
    }
}
