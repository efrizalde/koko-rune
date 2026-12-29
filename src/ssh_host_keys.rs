//! SSH host-key trust (v1 `environments/hostKeys.ts` +
//! `ssh.ts` config walk, judge `fcd3d08`): every ssh run
//! checks strictly against KokoRune's own store beside the
//! person's `known_hosts`, so ssh itself matches hashed
//! names, `[host]:port`, patterns, negation and `@revoked`.
//! A refusal becomes a fingerprint question in the
//! add-machine dialog; trust is recorded only in our store,
//! bound to the confirmed fingerprint. The person's
//! `known_hosts` is never written. Deviation from v1: the
//! store lives in our own app root (`KokoRune/
//! ssh_known_hosts`, never v1's config dir), matching the
//! bundled-kokod identity split.

use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Why ssh refused the offered key (v1 `HostKeyState`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostKeyState {
    /// First contact: no key on record.
    Unknown,
    /// A different key is on record.
    Changed,
    /// The offered key is marked `@revoked`.
    Revoked,
}

/// A key already on record (v1 `RecordedKey`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedKey {
    /// Key type as ssh names it (`ssh-ed25519`, …).
    pub key_type: String,
    /// `SHA256:…` fingerprint, ssh-keygen form.
    pub fingerprint: String,
    /// From the person's own `known_hosts` (else ours).
    pub yours: bool,
}

/// ssh refused the host key (v1 `HostKeyProblem`).
/// `options` + `destination` repeat the connection for the
/// trust step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostKeyProblem {
    /// Unknown / changed / revoked.
    pub state: HostKeyState,
    /// Host as ssh named it (`[10.0.0.4]:2222` keeps form).
    pub host: String,
    /// Offered key type (`ssh-ed25519`, …).
    pub key_type: String,
    /// Offered `SHA256:…` fingerprint.
    pub fingerprint: String,
    /// Recorded keys beside a changed one, deduped.
    pub recorded: Vec<RecordedKey>,
    /// Connection options to repeat for trust.
    pub options: Vec<String>,
    /// Destination to repeat for trust.
    pub destination: String,
    /// Negotiated host-key algorithm, when ssh named one.
    pub algorithm: Option<String>,
}

impl HostKeyProblem {
    /// The one-line problem sentence (v1 constructor copy).
    pub fn message(&self) -> String {
        match self.state {
            HostKeyState::Unknown => format!(
                "Koko has not trusted the SSH host key for {} yet. Add the machine over SSH to check its fingerprint.",
                self.host
            ),
            HostKeyState::Changed => format!(
                "The SSH host key for {} changed. Check the machine, then add it over SSH to compare fingerprints.",
                self.host
            ),
            HostKeyState::Revoked => format!(
                "The SSH host key for {} is revoked. Koko will not connect to it.",
                self.host
            ),
        }
    }
}

/// Our own store (v1 `sshHostKeyStore`, own app root).
pub fn store_path() -> PathBuf {
    std::env::var_os("KOKO_SSH_KNOWN_HOSTS")
        .filter(|v| !v.is_empty())
        .map_or_else(
            || crate::bundle::app_root().join("ssh_known_hosts"),
            PathBuf::from,
        )
}

/// A path inside an ssh `-o` value (v1 `sshOptionPath`):
/// quoted for spaces, forward slashes for Windows OpenSSH.
pub fn ssh_option_path(file: &Path) -> String {
    format!("\"{}\"", file.display().to_string().replace('\\', "/"))
}

/// Strict arguments for every ssh run (v1 `sshArguments`):
/// our store beside the system lists as the global file
/// (the person's own file still applies by default), never
/// `accept-new`, never `UpdateHostKeys`.
pub fn ssh_arguments(store: &Path, port: Option<u16>) -> Vec<String> {
    let mut files = vec![ssh_option_path(store)];
    if !cfg!(windows) {
        files.push("/etc/ssh/ssh_known_hosts".to_owned());
        files.push("/etc/ssh/ssh_known_hosts2".to_owned());
    }
    let mut args: Vec<String> = [
        "-o",
        "BatchMode=yes",
        "-o",
        "StrictHostKeyChecking=yes",
        "-o",
        &format!("GlobalKnownHostsFile={}", files.join(" ")),
        "-o",
        "UpdateHostKeys=no",
        "-o",
        "ConnectTimeout=15",
        "-o",
        "ServerAliveInterval=15",
        "-o",
        "ServerAliveCountMax=3",
        "-o",
        "LogLevel=ERROR",
    ]
    .iter()
    .map(|arg| (*arg).to_owned())
    .collect();
    if let Some(port) = port {
        args.push("-p".to_owned());
        args.push(port.to_string());
    }
    args
}

/// ssh's own words for a refused host key (v1
/// `refusedHostKey`, any log level).
pub fn refused_host_key(stderr: &str) -> bool {
    let lower = stderr.to_lowercase();
    [
        "host key verification failed",
        "remote host identification has changed",
        "revoked host key",
        "host key is known for",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

/// `ssh-keygen -l` form (v1 `fingerprintOf`): SHA256 of
/// the key blob, base64 without padding.
pub fn fingerprint_of(base64_key: &str) -> Option<String> {
    let blob = crate::terminal::base64_decode(base64_key)?;
    let digest = ring::digest::digest(&ring::digest::SHA256, &blob);
    Some(format!(
        "SHA256:{}",
        crate::terminal::base64_encode(digest.as_ref()).trim_end_matches('=')
    ))
}

struct Entry {
    marker: Option<String>,
    hosts: String,
    key_type: String,
    key: String,
}

fn parse_entry(line: &str) -> Option<Entry> {
    let mut fields = line.split_whitespace();
    let first = fields.next()?;
    if first.starts_with('#') {
        return None;
    }
    let (marker, hosts) = if first.starts_with('@') {
        (Some(first.to_owned()), fields.next()?)
    } else {
        (None, first)
    };
    Some(Entry {
        marker,
        hosts: hosts.to_owned(),
        key_type: fields.next()?.to_owned(),
        key: fields.next()?.to_owned(),
    })
}

/// A host field names `host` exactly, plain or hashed
/// (`|1|salt|hash`, HMAC-SHA1 as ssh writes it). Patterns
/// are left to ssh (v1 `names`).
fn names(hosts: &str, host: &str) -> bool {
    hosts.split(',').any(|pattern| {
        if let Some(rest) = pattern.strip_prefix("|1|")
            && let Some((salt, hash)) = rest.split_once('|')
            && let Some(salt) = crate::terminal::base64_decode(salt)
        {
            let key = ring::hmac::Key::new(ring::hmac::HMAC_SHA1_FOR_LEGACY_USE_ONLY, &salt);
            let tag = ring::hmac::sign(&key, host.as_bytes());
            return crate::terminal::base64_encode(tag.as_ref()) == hash;
        }
        pattern.eq_ignore_ascii_case(host)
    })
}

/// Reads the store (v1 `readHostKeyStore`): missing is
/// empty; present-but-unreadable fails, so every host does
/// not turn "unknown".
pub fn read_store(file: &Path) -> Result<String, String> {
    match std::fs::read_to_string(file) {
        Ok(text) => Ok(text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(_) => Err(format!(
            "Koko cannot read its SSH host key list at {}. Fix its permissions, then try again.",
            file.display()
        )),
    }
}

/// Reads ssh's verbose refusal (v1 `readRefusal`). `None`
/// when ssh did not refuse a host key.
pub fn read_refusal(
    stderr: &str,
    options: Vec<String>,
    destination: String,
    store: &Path,
) -> Option<HostKeyProblem> {
    let offered = stderr.lines().find_map(|line| {
        let rest = line.split("Server host key: ").nth(1)?;
        let mut parts = rest.split_whitespace();
        let key_type = parts.next()?;
        let fingerprint = parts.next()?;
        fingerprint
            .starts_with("SHA256:")
            .then(|| (key_type.to_owned(), fingerprint.to_owned()))
    })?;
    let algorithm = stderr.lines().find_map(|line| {
        line.split("kex: host key algorithm: ")
            .nth(1)
            .and_then(|rest| rest.split_whitespace().next())
            .map(str::to_owned)
    });
    let find_host = |needle: &str, tail: &str| -> Option<String> {
        stderr.lines().find_map(|line| {
            let rest = line.split(needle).nth(1)?;
            let host = rest.split_whitespace().next()?;
            rest[host.len()..].contains(tail).then(|| host.to_owned())
        })
    };
    let revoked = find_host("host key for ", "is marked as revoked")
        .or_else(|| find_host("The ED25519 host key for ", "is marked as revoked"));
    // v1 regex: /host key for (\S+) is marked as revoked/i
    // — the type word sits before "host key", so the plain
    // needle above covers it; keep the state split exact.
    let changed = find_host("Host key for ", "has changed");
    let unknown = stderr.lines().find_map(|line| {
        let rest = line.split(" host key is known for ").nth(1)?;
        let host = rest.split_whitespace().next()?;
        rest[host.len()..].contains(" and").then(|| host.to_owned())
    });
    let host = revoked.clone().or_else(|| changed.clone()).or(unknown)?;
    let mut recorded: Vec<RecordedKey> = Vec::new();
    if changed.is_some() && revoked.is_none() {
        for line in stderr.lines() {
            let Some(rest) = line.split(" key in ").nth(1) else {
                continue;
            };
            if !line.contains("Offending ") {
                continue;
            }
            let Some((file, number)) = rest.rsplit_once(':') else {
                continue;
            };
            let Ok(number) = number.trim().parse::<usize>() else {
                continue;
            };
            let text = std::fs::read_to_string(file).unwrap_or_default();
            let Some(entry) = text
                .lines()
                .nth(number.saturating_sub(1))
                .and_then(parse_entry)
            else {
                continue;
            };
            if entry.marker.is_some() {
                continue;
            }
            let Some(fingerprint) = fingerprint_of(&entry.key) else {
                continue;
            };
            let key = RecordedKey {
                key_type: entry.key_type,
                fingerprint,
                yours: Path::new(file) != store,
            };
            if !recorded
                .iter()
                .any(|item| item.fingerprint == key.fingerprint)
            {
                recorded.push(key);
            }
        }
    }
    Some(HostKeyProblem {
        state: if revoked.is_some() {
            HostKeyState::Revoked
        } else if changed.is_some() {
            HostKeyState::Changed
        } else {
            HostKeyState::Unknown
        },
        host,
        key_type: offered.0,
        fingerprint: offered.1,
        recorded,
        options,
        destination,
        algorithm,
    })
}

/// Nothing below logs in (v1 `NO_SIGN_IN`).
const NO_SIGN_IN: [&str; 16] = [
    "-o",
    "BatchMode=yes",
    "-o",
    "PubkeyAuthentication=no",
    "-o",
    "PasswordAuthentication=no",
    "-o",
    "KbdInteractiveAuthentication=no",
    "-o",
    "GSSAPIAuthentication=no",
    "-o",
    "HostbasedAuthentication=no",
    "-o",
    "ControlMaster=no",
    "-o",
    "ControlPath=none",
];

fn run_quiet(args: &[String]) -> Result<String, String> {
    let ssh = std::env::var_os("KOKO_SSH").filter(|v| !v.is_empty());
    let mut command = std::process::Command::new(ssh.as_deref().unwrap_or("ssh".as_ref()));
    let output = command
        .args(args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .output()
        .map_err(|_| "Start ssh; install OpenSSH and make sure `ssh` is on PATH".to_owned())?;
    let mut stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    stderr.truncate(65_536);
    Ok(stderr)
}

/// After ssh refused a key: ask again verbosely, without
/// signing in (v1 `inspectHostKey`). Overrides go first;
/// ssh keeps the first value it reads for an option.
pub fn inspect_host_key(
    options: Vec<String>,
    destination: String,
    store: &Path,
) -> Result<Option<HostKeyProblem>, String> {
    let mut args: Vec<String> = ["-o", "LogLevel=DEBUG1"]
        .iter()
        .map(|arg| (*arg).to_owned())
        .collect();
    args.extend(NO_SIGN_IN.iter().map(|arg| (*arg).to_owned()));
    args.extend(options.iter().cloned());
    args.push(destination.clone());
    args.push("true".to_owned());
    let stderr = run_quiet(&args)?;
    let problem = read_refusal(&stderr, options, destination, store);
    if let Some(problem) = &problem
        && problem.state != HostKeyState::Revoked
    {
        read_store(store)?;
    }
    Ok(problem)
}

/// Records the confirmed key (v1 `trustHostKey`): the
/// machine is asked again and must show the same
/// fingerprint, else nothing is saved.
pub fn trust_host_key(problem: &HostKeyProblem, store: &Path) -> Result<(), String> {
    if problem.state == HostKeyState::Revoked {
        return Err(problem.message());
    }
    let dir = std::env::temp_dir().join(format!("koko-host-key-{}", std::process::id()));
    drop(std::fs::remove_dir_all(&dir));
    std::fs::create_dir_all(&dir).map_err(|_| {
        "Koko could not create a temporary folder to check the host key.".to_owned()
    })?;
    let seen = dir.join("seen");
    let mut args: Vec<String> = [
        "-o".to_owned(),
        "StrictHostKeyChecking=accept-new".to_owned(),
        "-o".to_owned(),
        format!("UserKnownHostsFile={}", ssh_option_path(&seen)),
        "-o".to_owned(),
        format!(
            "GlobalKnownHostsFile={}",
            ssh_option_path(&dir.join("none"))
        ),
        "-o".to_owned(),
        "HashKnownHosts=no".to_owned(),
        "-o".to_owned(),
        "CheckHostIP=no".to_owned(),
        "-o".to_owned(),
        "UpdateHostKeys=no".to_owned(),
    ]
    .to_vec();
    if let Some(algorithm) = &problem.algorithm {
        args.push("-o".to_owned());
        args.push(format!("HostKeyAlgorithms={algorithm}"));
    }
    args.extend(NO_SIGN_IN.iter().map(|arg| (*arg).to_owned()));
    args.extend(problem.options.iter().cloned());
    args.push(problem.destination.clone());
    args.push("true".to_owned());
    let result = run_quiet(&args).and_then(|_| {
        let text = std::fs::read_to_string(&seen).unwrap_or_default();
        let entry = text
            .lines()
            .filter_map(parse_entry)
            .find(|entry| fingerprint_of(&entry.key).as_deref() == Some(&problem.fingerprint));
        match entry {
            Some(entry) => record_host_key(&entry.hosts, &entry.key_type, &entry.key, store),
            None => Err(format!(
                "{} showed a different key this time, so nothing was saved. Check the machine, then try again.",
                problem.host
            )),
        }
    });
    drop(std::fs::remove_dir_all(&dir));
    result
}

/// One writer at a time (v1 `withStoreLock`): a lock left
/// by a crash expires after 30 seconds.
fn with_store_lock<T>(
    file: &Path,
    action: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    let lock = PathBuf::from(format!("{}.lock", file.display()));
    for attempt in 0..=40 {
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&lock)
        {
            Ok(handle) => {
                drop(handle);
                break;
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                let stale = std::fs::metadata(&lock)
                    .and_then(|info| info.modified())
                    .ok()
                    .and_then(|modified| modified.elapsed().ok())
                    .is_some_and(|age| age.as_secs() > 30);
                if stale {
                    drop(std::fs::remove_file(&lock));
                    continue;
                }
                if attempt >= 40 {
                    return Err(
                        "Another Koko window is saving SSH host keys. Try again.".to_owned()
                    );
                }
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            Err(error) => return Err(error.to_string()),
        }
    }
    let result = action();
    drop(std::fs::remove_file(&lock));
    result
}

/// Replaces the host's entry for this key type, keeps
/// every other line and marker, writes atomically and
/// owner-only (v1 `recordHostKey`).
pub fn record_host_key(host: &str, key_type: &str, key: &str, file: &Path) -> Result<(), String> {
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            drop(std::fs::set_permissions(
                parent,
                std::fs::Permissions::from_mode(0o700),
            ));
        }
    }
    with_store_lock(file, || {
        let kept: Vec<String> = read_store(file)?
            .lines()
            .filter(|line| {
                !line.trim().is_empty()
                    && !parse_entry(line).is_some_and(|entry| {
                        entry.marker.is_none()
                            && entry.key_type == key_type
                            && names(&entry.hosts, host)
                    })
            })
            .map(str::to_owned)
            .collect();
        let temp = PathBuf::from(format!("{}.{}.tmp", file.display(), std::process::id()));
        let write = (|| -> Result<(), String> {
            let mut handle = std::fs::File::create(&temp).map_err(|e| e.to_string())?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                handle
                    .set_permissions(std::fs::Permissions::from_mode(0o600))
                    .map_err(|e| e.to_string())?;
            }
            let mut body = kept.join("\n");
            if !body.is_empty() {
                body.push('\n');
            }
            body.push_str(&format!("{host} {key_type} {key}\n"));
            handle
                .write_all(body.as_bytes())
                .map_err(|e| e.to_string())?;
            drop(handle);
            std::fs::rename(&temp, file).map_err(|e| e.to_string())
        })();
        if write.is_err() {
            drop(std::fs::remove_file(&temp));
        }
        write
    })
}

/// One ssh_config line as ssh splits it (v1
/// `sshConfigLine`): `Key value`, `Key=value`, quoted
/// values kept whole, `#` outside quotes ends the line,
/// keyword lowercased.
pub fn ssh_config_line(line: &str) -> Option<(String, Vec<String>)> {
    let mut tokens: Vec<String> = Vec::new();
    let mut current = String::new();
    let (mut quoted, mut open, mut equals) = (false, false, false);
    for ch in line.chars() {
        if ch == '"' {
            quoted = !quoted;
            open = true;
            continue;
        }
        if !quoted && ch == '#' {
            break;
        }
        let separator = ch == '=' && !equals && tokens.len() + usize::from(open) == 1;
        if separator {
            equals = true;
        }
        if !quoted && (ch.is_whitespace() || separator) {
            if open {
                tokens.push(std::mem::take(&mut current));
            }
            open = false;
            continue;
        }
        current.push(ch);
        open = true;
    }
    if open {
        tokens.push(current);
    }
    let mut tokens = tokens.into_iter();
    let key = tokens.next()?.to_lowercase();
    Some((key, tokens.collect()))
}

/// Host aliases from one config text (v1
/// `sshConfigHosts`): wildcard/negated patterns are not
/// choices, quoted values count, first-seen order.
pub fn ssh_config_hosts(text: &str) -> Vec<String> {
    let mut hosts: Vec<String> = Vec::new();
    for line in text.lines() {
        let Some((key, values)) = ssh_config_line(line) else {
            continue;
        };
        if key != "host" {
            continue;
        }
        for host in values {
            if let Ok(parsed) = crate::machines_rpc::parse_ssh_target(&host)
                && !hosts.contains(&parsed.target)
            {
                hosts.push(parsed.target);
            }
        }
    }
    hosts
}

/// Hosts + unread includes from a config walk (v1
/// `readSshConfigHosts` result).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct SshConfigHosts {
    /// Pickable host aliases, first-seen order.
    pub hosts: Vec<String>,
    /// Included files that could not be read, named.
    pub skipped: Vec<String>,
}

fn glob_segment(pattern: &str, name: &str) -> bool {
    // `*`/`?` within one segment (v1 expandInclude regex).
    let (p, n): (Vec<char>, Vec<char>) = (pattern.chars().collect(), name.chars().collect());
    let mut dp = vec![vec![false; n.len() + 1]; p.len() + 1];
    dp[0][0] = true;
    for i in 1..=p.len() {
        dp[i][0] = p[i - 1] == '*' && dp[i - 1][0];
    }
    for i in 1..=p.len() {
        for j in 1..=n.len() {
            dp[i][j] = match p[i - 1] {
                '*' => dp[i - 1][j] || dp[i][j - 1],
                '?' => dp[i - 1][j - 1],
                c => c == n[j - 1] && dp[i - 1][j - 1],
            };
        }
    }
    dp[p.len()][n.len()]
}

fn expand_include(pattern: &Path) -> Vec<PathBuf> {
    let mut found = vec![
        pattern
            .ancestors()
            .last()
            .filter(|_| pattern.is_absolute())
            .map_or_else(|| PathBuf::from("."), Path::to_path_buf),
    ];
    for part in pattern.components() {
        let part = part.as_os_str().to_string_lossy().into_owned();
        if part == "/" || part.is_empty() {
            continue;
        }
        if !part.contains(['*', '?']) {
            found = found.iter().map(|dir| dir.join(&part)).collect();
            continue;
        }
        let mut next = Vec::new();
        for dir in &found {
            let mut names: Vec<String> = std::fs::read_dir(dir)
                .map(|entries| {
                    entries
                        .filter_map(Result::ok)
                        .map(|entry| entry.file_name().to_string_lossy().into_owned())
                        .filter(|name| !name.starts_with('.') && glob_segment(&part, name))
                        .collect()
                })
                .unwrap_or_default();
            names.sort();
            next.extend(names.iter().map(|name| dir.join(name)));
        }
        found = next;
    }
    found
}

/// Host aliases from an ssh_config and every file it
/// includes, the way ssh reads them (v1
/// `readSshConfigHosts`): relative includes resolve from
/// `~/.ssh` (`/etc/ssh` for the system file), `~` is home,
/// quoted paths keep spaces, one line names several files,
/// nesting stops at depth 16, cycles visited once. An
/// unreadable include is named in `skipped`; a glob
/// matching nothing is not an error.
pub fn read_ssh_config_hosts(file: &Path, home: &Path) -> SshConfigHosts {
    let mut found = SshConfigHosts::default();
    let mut seen: HashSet<PathBuf> = HashSet::new();
    let base = if file.starts_with("/etc/ssh") {
        PathBuf::from("/etc/ssh")
    } else {
        home.join(".ssh")
    };
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    fn visit(
        current: &Path,
        depth: usize,
        included: bool,
        home: &Path,
        base: &Path,
        seen: &mut HashSet<PathBuf>,
        found: &mut SshConfigHosts,
    ) {
        if depth > 16 || !seen.insert(current.to_path_buf()) {
            return;
        }
        let Ok(text) = std::fs::read_to_string(current) else {
            if included {
                found.skipped.push(current.display().to_string());
            }
            return;
        };
        for host in ssh_config_hosts(&text) {
            if !found.hosts.contains(&host) {
                found.hosts.push(host);
            }
        }
        for line in text.lines() {
            let Some((key, values)) = ssh_config_line(line) else {
                continue;
            };
            if key != "include" {
                continue;
            }
            for value in values {
                let expanded = if value == "~" {
                    home.to_path_buf()
                } else if let Some(rest) = value
                    .strip_prefix("~/")
                    .or_else(|| value.strip_prefix("~\\"))
                {
                    home.join(rest)
                } else {
                    PathBuf::from(&value)
                };
                let pattern = if expanded.is_absolute() {
                    expanded
                } else {
                    base.join(expanded)
                };
                let matches = if pattern.to_string_lossy().contains(['*', '?']) {
                    expand_include(&pattern)
                } else {
                    vec![pattern]
                };
                for matched in matches {
                    visit(&matched, depth + 1, true, home, base, seen, found);
                }
            }
        }
    }
    visit(file, 0, false, home, &base, &mut seen, &mut found);
    found
}

/// Short key name for the question card (v1 `keyName`).
pub fn key_name(key_type: &str) -> String {
    if key_type.starts_with("ecdsa") {
        return "ecdsa".to_owned();
    }
    key_type
        .strip_prefix("ssh-")
        .unwrap_or(key_type)
        .strip_suffix("-cert-v01@openssh.com")
        .unwrap_or_else(|| key_type.strip_prefix("ssh-").unwrap_or(key_type))
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    // v1 hostKeys.test.ts throwaway keys + ssh-keygen prints.
    const OLD: &str = "AAAAC3NzaC1lZDI1NTE5AAAAIPDUGtG4ibQyTFHdfG8nTQzmwnntZ8aaS+ZSOtOOLdMm";
    const OLD_FP: &str = "SHA256:L9FPomjzWVN0koQ1+hvhWWcUGCgHKkHOH/S0Tn54PAM";
    const NEW: &str = "AAAAC3NzaC1lZDI1NTE5AAAAIKMA8jyTwxIGu3EqVCxBuuZZ1rFXlmfChcOSH3xYQJ/Y";
    const NEW_FP: &str = "SHA256:VZ2iF6A0ZQMrTWNKVATNyHMGwYZOUW2GdFMelE9o7S4";
    const OFFERED: &str = "debug1: kex: host key algorithm: ssh-ed25519\ndebug1: Server host key: ssh-ed25519 SHA256:VZ2iF6A0ZQMrTWNKVATNyHMGwYZOUW2GdFMelE9o7S4\n";

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("koko-r61-{name}-{}", std::process::id()));
        drop(std::fs::remove_dir_all(&dir));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn fingerprints_and_strict_arguments_match_v1() {
        assert_eq!(fingerprint_of(OLD).as_deref(), Some(OLD_FP));
        assert_eq!(fingerprint_of(NEW).as_deref(), Some(NEW_FP));
        let args = ssh_arguments(Path::new("/tmp/koko/ssh_known_hosts"), Some(2222));
        assert!(args.contains(&"StrictHostKeyChecking=yes".to_owned()));
        assert!(!args.join(" ").contains("accept-new"));
        assert!(args.iter().any(
            |arg| arg.starts_with("GlobalKnownHostsFile=\"") && arg.contains("ssh_known_hosts")
        ));
        assert!(args.contains(&"UpdateHostKeys=no".to_owned()));
        assert_eq!(args.last().map(String::as_str), Some("2222"));
        assert!(refused_host_key(
            "No ED25519 host key is known for dev and you have requested strict checking.\nHost key verification failed."
        ));
        assert!(!refused_host_key("dev: Permission denied (publickey)."));
    }

    #[test]
    fn refusal_states_match_v1() {
        let problem = read_refusal(
            &format!(
                "{OFFERED}No ED25519 host key is known for [10.0.0.4]:2222 and you have requested strict checking.\nHost key verification failed."
            ),
            vec!["-p".into(), "2222".into()],
            "me@10.0.0.4".into(),
            Path::new("/store"),
        )
        .unwrap();
        assert_eq!(problem.state, HostKeyState::Unknown);
        assert_eq!(problem.host, "[10.0.0.4]:2222");
        assert_eq!(problem.fingerprint, NEW_FP);
        assert_eq!(problem.algorithm.as_deref(), Some("ssh-ed25519"));
        assert!(problem.recorded.is_empty());
        assert!(problem.message().contains("has not trusted"));

        let dir = scratch("changed");
        let yours = dir.join("known_hosts");
        let store = dir.join("ssh_known_hosts");
        std::fs::write(&yours, format!("# mine\ndev ssh-ed25519 {OLD}\n")).unwrap();
        std::fs::write(&store, format!("dev ssh-ed25519 {OLD}\n")).unwrap();
        let stderr = format!(
            "{OFFERED}@    WARNING: REMOTE HOST IDENTIFICATION HAS CHANGED!     @\nOffending ED25519 key in {}:2\nOffending ED25519 key in {}:1\nHost key for dev has changed and you have requested strict checking.\nHost key verification failed.",
            yours.display(),
            store.display()
        );
        let problem = read_refusal(&stderr, vec![], "dev".into(), &store).unwrap();
        assert_eq!(problem.state, HostKeyState::Changed);
        assert_eq!(
            problem.recorded,
            [RecordedKey {
                key_type: "ssh-ed25519".into(),
                fingerprint: OLD_FP.into(),
                yours: true,
            }]
        );

        let revoked = read_refusal(
            &format!(
                "{OFFERED}@       WARNING: REVOKED HOST KEY DETECTED!               @\nThe ED25519 host key for dev is marked as revoked.\nOffending ED25519 key in /nowhere:1\nHost key for dev has changed"
            ),
            vec![],
            "dev".into(),
            &store,
        )
        .unwrap();
        assert_eq!(revoked.state, HostKeyState::Revoked);
        assert!(revoked.recorded.is_empty());
        assert!(revoked.message().contains("revoked"));

        assert!(
            read_refusal(
                &format!("{OFFERED}debug1: Authentications that can continue: publickey"),
                vec![],
                "dev".into(),
                &store,
            )
            .is_none()
        );
        drop(std::fs::remove_dir_all(&dir));
    }

    #[test]
    fn record_replaces_only_host_and_type_and_stays_private() {
        let dir = scratch("record");
        let store = dir.join("koko/ssh_known_hosts");
        std::fs::create_dir_all(store.parent().unwrap()).unwrap();
        // Hashed [dev]:2222 entry (HMAC-SHA1, salt fixed).
        let salt = [7u8; 20];
        let key = ring::hmac::Key::new(ring::hmac::HMAC_SHA1_FOR_LEGACY_USE_ONLY, &salt);
        let hashed = format!(
            "|1|{}|{}",
            crate::terminal::base64_encode(&salt),
            crate::terminal::base64_encode(ring::hmac::sign(&key, b"[dev]:2222").as_ref())
        );
        std::fs::write(
            &store,
            [
                "# kept comment".to_owned(),
                format!("{hashed} ssh-ed25519 {OLD}"),
                "[dev]:2222 ecdsa-sha2-nistp256 AAAAE2VjZHNh".to_owned(),
                format!("other ssh-ed25519 {OLD}"),
                format!("@revoked [dev]:2222 ssh-ed25519 {OLD}"),
                format!("dev ssh-ed25519 {OLD}"),
            ]
            .join("\n")
                + "\n",
        )
        .unwrap();
        record_host_key("[dev]:2222", "ssh-ed25519", NEW, &store).unwrap();
        let text = std::fs::read_to_string(&store).unwrap();
        let lines: Vec<&str> = text.trim().lines().collect();
        assert_eq!(
            lines,
            [
                "# kept comment",
                "[dev]:2222 ecdsa-sha2-nistp256 AAAAE2VjZHNh",
                &format!("other ssh-ed25519 {OLD}"),
                &format!("@revoked [dev]:2222 ssh-ed25519 {OLD}"),
                &format!("dev ssh-ed25519 {OLD}"),
                &format!("[dev]:2222 ssh-ed25519 {NEW}"),
            ]
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(&store).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
        // Missing store starts empty; unreadable fails named.
        let fresh = dir.join("new/ssh_known_hosts");
        assert_eq!(read_store(&fresh).unwrap(), "");
        record_host_key("dev", "ssh-ed25519", NEW, &fresh).unwrap();
        assert_eq!(
            std::fs::read_to_string(&fresh).unwrap(),
            format!("dev ssh-ed25519 {NEW}\n")
        );
        assert!(
            read_store(&dir)
                .unwrap_err()
                .contains("cannot read its SSH host key list")
        );
        drop(std::fs::remove_dir_all(&dir));
    }

    #[test]
    fn include_walk_matches_v1() {
        let home = scratch("config");
        let ssh = home.join(".ssh");
        let app = home.join("Library/Application Support/tool");
        std::fs::create_dir_all(ssh.join("config.d")).unwrap();
        std::fs::create_dir_all(&app).unwrap();
        std::fs::write(
            ssh.join("config"),
            [
                "Host main".to_owned(),
                "Include \"~/Library/Application Support/tool/ssh_config\" config.d/* missing.conf"
                    .to_owned(),
                "include=nested".to_owned(),
                "Host = \"quoted\" *.wild !neg # comment".to_owned(),
            ]
            .join("\n"),
        )
        .unwrap();
        std::fs::write(app.join("ssh_config"), "Host from-space\n").unwrap();
        std::fs::write(ssh.join("config.d/b"), "HOST from-glob-b\n").unwrap();
        std::fs::write(ssh.join("config.d/a"), "Host from-glob-a other\n").unwrap();
        std::fs::write(ssh.join("nested"), "Host nested\nInclude config\n").unwrap();
        let found = read_ssh_config_hosts(&ssh.join("config"), &home);
        let mut hosts = found.hosts.clone();
        hosts.sort();
        assert_eq!(
            hosts,
            [
                "from-glob-a",
                "from-glob-b",
                "from-space",
                "main",
                "nested",
                "other",
                "quoted"
            ]
        );
        assert_eq!(
            found.skipped,
            [ssh.join("missing.conf").display().to_string()]
        );
        assert_eq!(
            read_ssh_config_hosts(
                Path::new("/nonexistent/koko/config"),
                Path::new("/nonexistent")
            ),
            SshConfigHosts::default()
        );
        drop(std::fs::remove_dir_all(&home));
    }
}
