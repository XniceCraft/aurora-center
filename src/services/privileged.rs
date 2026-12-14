use std::collections::HashMap;
use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::fs::{FileTypeExt as _, MetadataExt as _, PermissionsExt as _};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

use rustix::net::UCred;
use rustix::net::sockopt::socket_peercred;

use crate::services::error::ServiceError;
use crate::services::process;

pub const HELPER_FLAG: &str = "--privileged-helper";

const SOCKET_PATH: &str = "/run/aurora-center/helper.sock";
const ACTION_ID: &str = "org.aurora.center.manage";
const IO_TIMEOUT: Duration = Duration::from_secs(180);
const AUTHORIZE_TIMEOUT: Duration = Duration::from_secs(180);

const REQUEST_FIREWALL_ON: &str = "SET_FIREWALL 1";
const REQUEST_FIREWALL_OFF: &str = "SET_FIREWALL 0";
const REQUEST_CLEAN_PACKAGE_CACHE: &str = "CLEAN_PACKAGE_CACHE";
const REQUEST_VACUUM_JOURNAL: &str = "VACUUM_JOURNAL";

const PKCHECK_CANDIDATES: [&str; 3] = ["/usr/bin/pkcheck", "/bin/pkcheck", "/usr/sbin/pkcheck"];
const UFW_CANDIDATES: [&str; 3] = ["/usr/sbin/ufw", "/usr/bin/ufw", "/sbin/ufw"];
const APT_GET_CANDIDATES: [&str; 3] = ["/usr/bin/apt-get", "/bin/apt-get", "/usr/sbin/apt-get"];
const JOURNALCTL_CANDIDATES: [&str; 3] = [
    "/usr/bin/journalctl",
    "/bin/journalctl",
    "/usr/sbin/journalctl",
];

pub trait PrivilegedService: Send + Sync {
    fn set_firewall(&self, enabled: bool) -> Result<(), ServiceError>;
    fn clean_package_cache(&self) -> Result<(), ServiceError>;
    fn vacuum_journal(&self) -> Result<(), ServiceError>;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct HelperClient;

impl PrivilegedService for HelperClient {
    fn set_firewall(&self, enabled: bool) -> Result<(), ServiceError> {
        let request = if enabled {
            REQUEST_FIREWALL_ON
        } else {
            REQUEST_FIREWALL_OFF
        };
        call(request)
    }

    fn clean_package_cache(&self) -> Result<(), ServiceError> {
        call(REQUEST_CLEAN_PACKAGE_CACHE)
    }

    fn vacuum_journal(&self) -> Result<(), ServiceError> {
        call(REQUEST_VACUUM_JOURNAL)
    }
}

type SessionMark = (u64, u64);

#[derive(Default)]
struct Grants {
    sessions: HashMap<u32, SessionMark>,
}

fn socket_path() -> PathBuf {
    PathBuf::from(SOCKET_PATH)
}

fn call(request: &str) -> Result<(), ServiceError> {
    let stream = connect()?;
    exchange(stream, request)
}

fn connect() -> Result<UnixStream, ServiceError> {
    let stream = UnixStream::connect(socket_path()).map_err(connect_error)?;
    stream
        .set_read_timeout(Some(IO_TIMEOUT))
        .map_err(ServiceError::Io)?;
    stream
        .set_write_timeout(Some(IO_TIMEOUT))
        .map_err(ServiceError::Io)?;

    if peer_credentials(&stream).map(|credentials| credentials.uid.as_raw()) != Some(0) {
        return Err(ServiceError::PermissionDenied(
            "aurora-center-helper".to_string(),
        ));
    }

    Ok(stream)
}

fn connect_error(error: std::io::Error) -> ServiceError {
    match error.kind() {
        std::io::ErrorKind::NotFound | std::io::ErrorKind::ConnectionRefused => {
            ServiceError::Unavailable("aurora-center-helper".to_string())
        }
        _ => ServiceError::Io(error),
    }
}

fn exchange(mut stream: UnixStream, request: &str) -> Result<(), ServiceError> {
    stream
        .write_all(request.as_bytes())
        .and_then(|()| stream.write_all(b"\n"))
        .and_then(|()| stream.flush())
        .map_err(ServiceError::Io)?;

    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).map_err(ServiceError::Io)?;
    parse_response(line.trim())
}

fn parse_response(line: &str) -> Result<(), ServiceError> {
    if line == "OK" {
        return Ok(());
    }

    let Some(rest) = line.strip_prefix("ERR ") else {
        return Err(ServiceError::CommandFailed(line.to_string()));
    };
    let (code, message) = rest
        .split_once(' ')
        .map_or((rest, ""), |(code, message)| (code, message));
    let message = message.to_string();
    Err(match code {
        "permission" => ServiceError::PermissionDenied(message),
        "unavailable" => ServiceError::Unavailable(message),
        "timeout" => ServiceError::Timeout(message),
        _ => ServiceError::CommandFailed(message),
    })
}

fn error_code(error: &ServiceError) -> &'static str {
    match error {
        ServiceError::PermissionDenied(_) => "permission",
        ServiceError::Unavailable(_) => "unavailable",
        ServiceError::Timeout(_) => "timeout",
        _ => "failed",
    }
}

fn error_line(error: &ServiceError) -> String {
    let message = error.to_string().replace(['\n', '\r'], " ");
    format!("ERR {} {message}", error_code(error))
}

fn peer_credentials(stream: &UnixStream) -> Option<UCred> {
    socket_peercred(stream).ok()
}

pub fn run_helper() -> ! {
    if let Err(error) = serve() {
        eprintln!("aurora-center-helper: {error}");
        std::process::exit(1);
    }
    std::process::exit(0)
}

fn serve() -> std::io::Result<()> {
    let path = socket_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let listener = bind_listener(&path)?;
    let mut grants = Grants::default();

    for stream in listener.incoming() {
        let Ok(stream) = stream else {
            continue;
        };
        _ = stream.set_read_timeout(Some(IO_TIMEOUT));
        handle(&stream, &mut grants);
    }

    Ok(())
}

fn bind_listener(path: &Path) -> std::io::Result<UnixListener> {
    let listener = match UnixListener::bind(path) {
        Ok(listener) => listener,
        Err(error) if error.kind() == std::io::ErrorKind::AddrInUse => {
            let is_socket = std::fs::symlink_metadata(path)
                .is_ok_and(|metadata| metadata.file_type().is_socket());
            if !is_socket {
                return Err(error);
            }
            std::fs::remove_file(path)?;
            UnixListener::bind(path)?
        }
        Err(error) => return Err(error),
    };

    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o666))?;
    Ok(listener)
}

fn handle(stream: &UnixStream, grants: &mut Grants) {
    let Some(credentials) = peer_credentials(stream) else {
        return;
    };
    let uid = credentials.uid.as_raw();
    let pid = credentials.pid.as_raw_pid();

    let mut line = String::new();
    if BufReader::new(stream).read_line(&mut line).is_err() {
        return;
    }

    let response = match authorize(uid, pid, grants) {
        Ok(()) => respond(line.trim()),
        Err(error) => error_line(&error),
    };

    let mut writer = stream;
    _ = writer.write_all(response.as_bytes());
    _ = writer.write_all(b"\n");
    _ = writer.flush();
}

fn authorize(uid: u32, pid: i32, grants: &mut Grants) -> Result<(), ServiceError> {
    let current = session_mark(uid);
    if let Some(cached) = grants.sessions.get(&uid)
        && current == Some(*cached)
    {
        return Ok(());
    }

    run_pkcheck(uid, pid)?;

    match current {
        Some(mark) => {
            grants.sessions.insert(uid, mark);
        }
        None => {
            grants.sessions.remove(&uid);
        }
    }
    Ok(())
}

fn session_mark(uid: u32) -> Option<SessionMark> {
    let metadata = std::fs::metadata(format!("/run/user/{uid}")).ok()?;
    Some((metadata.dev(), metadata.ino()))
}

fn run_pkcheck(uid: u32, pid: i32) -> Result<(), ServiceError> {
    let program = resolve(&PKCHECK_CANDIDATES)?;
    let start = process_start_time(pid)
        .ok_or_else(|| ServiceError::CommandFailed("process start time".to_string()))?;
    let process = format!("{pid},{start},{uid}");
    let args = [
        "--action-id",
        ACTION_ID,
        "--process",
        process.as_str(),
        "--allow-user-interaction",
    ];
    let output = process::run(program, &args, AUTHORIZE_TIMEOUT)?;

    if output.success {
        return Ok(());
    }

    let message = output.stderr.trim();
    Err(ServiceError::PermissionDenied(if message.is_empty() {
        "polkit".to_string()
    } else {
        message.to_string()
    }))
}

fn process_start_time(pid: i32) -> Option<u64> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    parse_start_time(&stat)
}

fn parse_start_time(stat: &str) -> Option<u64> {
    let rest = stat.rsplit_once(')')?.1;
    rest.split_whitespace().nth(19)?.parse().ok()
}

fn respond(request: &str) -> String {
    match execute(request) {
        Ok(()) => "OK".to_string(),
        Err(error) => error_line(&error),
    }
}

fn execute(request: &str) -> Result<(), ServiceError> {
    match request {
        REQUEST_FIREWALL_ON => run(&UFW_CANDIDATES, &["--force", "enable"]),
        REQUEST_FIREWALL_OFF => run(&UFW_CANDIDATES, &["--force", "disable"]),
        REQUEST_CLEAN_PACKAGE_CACHE => run(&APT_GET_CANDIDATES, &["clean"]),
        REQUEST_VACUUM_JOURNAL => run(&JOURNALCTL_CANDIDATES, &["--vacuum-time=7d"]),
        _ => Err(ServiceError::CommandFailed("unknown request".to_string())),
    }
}

fn run(candidates: &[&'static str], args: &[&str]) -> Result<(), ServiceError> {
    let program = resolve(candidates)?;
    process::run_checked(program, args, IO_TIMEOUT)?;
    Ok(())
}

fn resolve(candidates: &[&'static str]) -> Result<&'static str, ServiceError> {
    candidates
        .iter()
        .copied()
        .find(|path| std::path::Path::new(path).exists())
        .ok_or_else(|| {
            ServiceError::Unavailable(candidates.first().copied().unwrap_or("").to_string())
        })
}

#[cfg(test)]
mod tests {
    use super::{error_code, error_line, parse_response, process_start_time};
    use crate::services::error::ServiceError;

    #[test]
    fn accepts_ok_response() {
        assert!(parse_response("OK").is_ok());
    }

    #[test]
    fn maps_permission_response() {
        assert!(matches!(
            parse_response("ERR permission denied by policy"),
            Err(ServiceError::PermissionDenied(_))
        ));
    }

    #[test]
    fn maps_unavailable_response() {
        assert!(matches!(
            parse_response("ERR unavailable ufw"),
            Err(ServiceError::Unavailable(_))
        ));
    }

    #[test]
    fn rejects_unknown_response() {
        assert!(matches!(
            parse_response("garbage"),
            Err(ServiceError::CommandFailed(_))
        ));
    }

    #[test]
    fn maps_error_code() {
        assert_eq!(
            error_code(&ServiceError::PermissionDenied(String::new())),
            "permission"
        );
        assert_eq!(error_code(&ServiceError::Timeout(String::new())), "timeout");
        assert_eq!(
            error_code(&ServiceError::CommandFailed(String::new())),
            "failed"
        );
    }

    #[test]
    fn error_line_stays_single_line() {
        let line = error_line(&ServiceError::CommandFailed("a\nb\r\nc".to_string()));
        assert!(!line.contains('\n'));
        assert!(!line.contains('\r'));
    }

    #[test]
    fn parses_process_start_time() {
        let stat = "1234 (aurora-center) S 1 1234 1234 0 -1 4194560 100 0 0 0 1 2 0 0 20 0 4 0 987654 1000 100";
        assert_eq!(super::parse_start_time(stat), Some(987_654));
    }

    #[test]
    fn reads_current_process_start_time() {
        assert!(process_start_time(std::process::id().cast_signed()).is_some());
    }

    #[test]
    fn exchanges_request() -> Result<(), Box<dyn std::error::Error>> {
        use std::io::{BufRead as _, BufReader, Write as _};
        use std::os::linux::net::SocketAddrExt as _;
        use std::os::unix::net::{SocketAddr, UnixListener, UnixStream};

        let name = format!("aurora-center-test-{}", std::process::id());
        let address = SocketAddr::from_abstract_name(name.as_bytes())?;
        let listener = UnixListener::bind_addr(&address)?;

        let server = std::thread::spawn(move || -> std::io::Result<String> {
            let (mut stream, _) = listener.accept()?;
            let mut request = String::new();
            BufReader::new(&stream).read_line(&mut request)?;
            stream.write_all(b"OK\n")?;
            Ok(request)
        });

        let stream = UnixStream::connect_addr(&address)?;
        super::exchange(stream, "PING")?;
        let request = server
            .join()
            .map_err(|_| std::io::Error::other("server thread"))??;
        assert_eq!(request, "PING\n");
        Ok(())
    }
}
